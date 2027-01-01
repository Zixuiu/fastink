//! CPU Canvas2D rasterizer backed by tiny-skia.
//!
//! The JavaScript canvas keeps the API state machine (styles, path, clip
//! stack) but every paint call is rasterized here: path fills and strokes,
//! glyph outlines, arcs and `drawImage` all go through tiny-skia into a
//! per-canvas `Pixmap` that owns the pixels. Each op returns the straight
//! RGBA buffer so the JavaScript mirror stays byte-identical for page paint.
//! `finalize` is the last rasterization step: it demultiplies the pixmap and
//! applies a deterministic per-pixel ±1/255 alpha perturbation derived from
//! the profile's canvas noise seed.

use crate::ops::frame_state;
use deno_core::OpState;
use obscura_dom::NodeId;
use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, GradientStop, IntSize, LineCap, LineJoin,
    LinearGradient, Mask, Paint, Path, PathBuilder, PathSegment, Pixmap, PixmapPaint, Point,
    RadialGradient, Shader, SpreadMode, Stroke, Transform,
};

const MAX_CANVAS_DIMENSION: u32 = 32_767;
const MAX_CANVAS_PIXELS: u64 = 67_108_864;

pub struct SkiaSurface {
    pixmap: Pixmap,
    cache: Option<Vec<u8>>,
}

impl SkiaSurface {
    fn new(width: u32, height: u32) -> Option<Self> {
        let pixmap = Pixmap::new(width, height)?;
        Some(Self { pixmap, cache: None })
    }

    fn dims(&self) -> (u32, u32) {
        (self.pixmap.width(), self.pixmap.height())
    }

    fn straight_pixels(&self) -> Vec<u8> {
        let data = self.pixmap.data();
        let mut out = vec![0u8; data.len()];
        for (dst, src) in out.chunks_exact_mut(4).zip(data.chunks_exact(4)) {
            let a = src[3] as u32;
            if a == 0 {
                continue;
            }
            if a == 255 {
                dst.copy_from_slice(src);
                continue;
            }
            dst[0] = ((src[0] as u32 * 255 + a / 2) / a).min(255) as u8;
            dst[1] = ((src[1] as u32 * 255 + a / 2) / a).min(255) as u8;
            dst[2] = ((src[2] as u32 * 255 + a / 2) / a).min(255) as u8;
            dst[3] = a as u8;
        }
        out
    }

    fn output(&mut self) -> Vec<u8> {
        if let Some(cached) = &self.cache {
            return cached.clone();
        }
        let pixels = self.straight_pixels();
        self.cache = Some(pixels.clone());
        pixels
    }

    fn finish_draw(&mut self) -> Vec<u8> {
        self.cache = None;
        self.output()
    }
}

fn blend_mode(code: u32) -> BlendMode {
    match code {
        0 => BlendMode::SourceOver,
        1 => BlendMode::SourceIn,
        2 => BlendMode::SourceOut,
        3 => BlendMode::SourceAtop,
        4 => BlendMode::DestinationOver,
        5 => BlendMode::DestinationIn,
        6 => BlendMode::DestinationOut,
        7 => BlendMode::DestinationAtop,
        8 => BlendMode::Plus,
        9 => BlendMode::Source,
        10 => BlendMode::Xor,
        11 => BlendMode::Multiply,
        12 => BlendMode::Screen,
        13 => BlendMode::Overlay,
        14 => BlendMode::Darken,
        15 => BlendMode::Lighten,
        16 => BlendMode::ColorDodge,
        17 => BlendMode::ColorBurn,
        18 => BlendMode::HardLight,
        19 => BlendMode::SoftLight,
        20 => BlendMode::Difference,
        21 => BlendMode::Exclusion,
        22 => BlendMode::Hue,
        23 => BlendMode::Saturation,
        24 => BlendMode::Color,
        25 => BlendMode::Luminosity,
        _ => BlendMode::SourceOver,
    }
}

fn unbounded(code: u32) -> bool {
    matches!(code, 1 | 2 | 5 | 7 | 9)
}

fn parse_path(data: &[f32]) -> Option<Path> {
    let mut builder = PathBuilder::new();
    let mut i = 0usize;
    while i < data.len() {
        let code = data[i];
        if !code.is_finite() {
            return None;
        }
        i += 1;
        let code = code as i32;
        match code {
            0 => {
                let (x, y) = (*data.get(i)?, *data.get(i + 1)?);
                i += 2;
                builder.move_to(x, y);
            }
            1 => {
                let (x, y) = (*data.get(i)?, *data.get(i + 1)?);
                i += 2;
                builder.line_to(x, y);
            }
            2 => {
                let (x1, y1, x, y) = (
                    *data.get(i)?,
                    *data.get(i + 1)?,
                    *data.get(i + 2)?,
                    *data.get(i + 3)?,
                );
                i += 4;
                builder.quad_to(x1, y1, x, y);
            }
            3 => {
                let (x1, y1, x2, y2, x, y) = (
                    *data.get(i)?,
                    *data.get(i + 1)?,
                    *data.get(i + 2)?,
                    *data.get(i + 3)?,
                    *data.get(i + 4)?,
                    *data.get(i + 5)?,
                );
                i += 6;
                builder.cubic_to(x1, y1, x2, y2, x, y);
            }
            4 => builder.close(),
            _ => return None,
        }
    }
    builder.finish()
}

fn build_mask(clip: &[f32], width: u32, height: u32) -> Option<Mask> {
    if clip.is_empty() {
        return None;
    }
    if clip.len() < 5 {
        return None;
    }
    let mut mask = Mask::new(width, height)?;
    mask.data_mut().fill(255);
    let shapes = clip[4] as usize;
    let mut i = 5usize;
    for _ in 0..shapes {
        let rule = if *clip.get(i)? == 0.0 {
            FillRule::Winding
        } else {
            FillRule::EvenOdd
        };
        let len = *clip.get(i + 1)? as usize;
        i += 2;
        let end = i.checked_add(len)?;
        if end > clip.len() {
            return None;
        }
        let path = parse_path(&clip[i..end])?;
        i = end;
        mask.intersect_path(&path, rule, true, Transform::identity());
    }
    let left = clip[0].max(0.0).min(width as f32) as u32;
    let top = clip[1].max(0.0).min(height as f32) as u32;
    let right = clip[2].max(0.0).min(width as f32) as u32;
    let bottom = clip[3].max(0.0).min(height as f32) as u32;
    let row = width as usize;
    let data = mask.data_mut();
    for y in 0..height {
        for x in 0..width {
            if x < left || x >= right || y < top || y >= bottom {
                data[y as usize * row + x as usize] = 0;
            }
        }
    }
    Some(mask)
}

fn color_from(r: f32, g: f32, b: f32, a: f32, opacity: f32) -> Color {
    let clamp = |v: f32| v.max(0.0).min(255.0) / 255.0;
    Color::from_rgba(
        clamp(r),
        clamp(g),
        clamp(b),
        clamp(a * opacity),
    )
    .unwrap_or(Color::TRANSPARENT)
}

fn build_shader(paint: &[f32], opacity: f32) -> Option<Shader<'static>> {
    let kind = *paint.first()?;
    match kind as i32 {
        0 => {
            let r = *paint.get(1)?;
            let g = *paint.get(2)?;
            let b = *paint.get(3)?;
            let a = *paint.get(4)?;
            Some(Shader::SolidColor(color_from(r, g, b, a, opacity)))
        }
        1 | 2 => {
            let (start, start_radius, end, end_radius, i) = if kind as i32 == 1 {
                (
                    Point::from_xy(*paint.get(1)?, *paint.get(2)?),
                    0.0,
                    Point::from_xy(*paint.get(3)?, *paint.get(4)?),
                    0.0,
                    5usize,
                )
            } else {
                let cx = *paint.get(1)?;
                let cy = *paint.get(2)?;
                let r = *paint.get(3)?;
                (Point::from_xy(cx, cy), 0.0, Point::from_xy(cx, cy), r, 4usize)
            };
            let count = *paint.get(i)? as usize;
            let mut stops = Vec::with_capacity(count);
            for k in 0..count {
                let base = i + 1 + k * 5;
                let offset = *paint.get(base)?;
                let r = *paint.get(base + 1)?;
                let g = *paint.get(base + 2)?;
                let b = *paint.get(base + 3)?;
                let a = *paint.get(base + 4)?;
                stops.push(GradientStop::new(offset, color_from(r, g, b, a, opacity)));
            }
            if kind as i32 == 1 {
                LinearGradient::new(
                    start,
                    end,
                    stops,
                    SpreadMode::Pad,
                    Transform::identity(),
                )
            } else {
                RadialGradient::new(
                    start,
                    start_radius,
                    end,
                    end_radius.max(0.0),
                    stops,
                    SpreadMode::Pad,
                    Transform::identity(),
                )
            }
        }
        _ => None,
    }
}

fn render_into(
    surface: &mut SkiaSurface,
    mask: Option<&Mask>,
    mode: BlendMode,
    unbounded_mode: bool,
    mut paint: Paint,
    draw: impl Fn(&mut Pixmap, &Paint, Option<&Mask>),
) {
    if unbounded_mode {
        let (w, h) = surface.dims();
        let Some(mut layer) = Pixmap::new(w, h) else {
            return;
        };
        let mut layer_paint = paint.clone();
        layer_paint.blend_mode = BlendMode::SourceOver;
        draw(&mut layer, &layer_paint, mask);
        paint.blend_mode = mode;
        let pixmap_paint = PixmapPaint {
            blend_mode: mode,
            opacity: 1.0,
            quality: FilterQuality::Nearest,
        };
        surface.pixmap.as_mut().draw_pixmap(
            0,
            0,
            layer.as_ref(),
            &pixmap_paint,
            Transform::identity(),
            mask,
        );
        return;
    }
    paint.blend_mode = mode;
    draw(&mut surface.pixmap, &paint, mask);
}

#[deno_core::op2(fast)]
fn op_canvas_skia_init(
    state: &OpState,
    nid: u32,
    frame_id: u32,
    width: u32,
    height: u32,
) -> bool {
    if width > MAX_CANVAS_DIMENSION || height > MAX_CANVAS_DIMENSION {
        return false;
    }
    let pixels = width as u64 * height as u64;
    if pixels == 0 || pixels > MAX_CANVAS_PIXELS {
        return false;
    }
    let shared = frame_state(state, frame_id);
    let mut guard = shared.borrow_mut();
    let node = NodeId::new(nid);
    match SkiaSurface::new(width, height) {
        Some(surface) => {
            guard.canvas_skia.insert(node, surface);
            true
        }
        None => false,
    }
}

#[deno_core::op2]
#[buffer]
fn op_canvas_skia_draw(
    state: &OpState,
    nid: u32,
    frame_id: u32,
    kind: u32,
    #[buffer] path: &[f32],
    #[buffer] paint: &[f32],
    #[buffer] params: &[f32],
    #[buffer] clip: &[f32],
) -> Vec<u8> {
    let shared = frame_state(state, frame_id);
    let mut guard = shared.borrow_mut();
    let Some(surface) = guard.canvas_skia.get_mut(&NodeId::new(nid)) else {
        return Vec::new();
    };
    let (w, h) = surface.dims();
    let mask = build_mask(clip, w, h);
    let mode_code = params.first().copied().unwrap_or(0.0) as u32;
    let opacity = params.get(1).copied().unwrap_or(1.0);
    let mode = blend_mode(mode_code);
    let Some(parsed) = parse_path(path) else {
        return surface.finish_draw();
    };
    match kind {
        0 => {
            let rule = if params.get(2).copied().unwrap_or(0.0) == 0.0 {
                FillRule::Winding
            } else {
                FillRule::EvenOdd
            };
            let Some(shader) = build_shader(paint, opacity) else {
                return surface.finish_draw();
            };
            let mut paint_style = Paint::default();
            paint_style.anti_alias = true;
            paint_style.shader = shader;
            render_into(
                surface,
                mask.as_ref(),
                mode,
                unbounded(mode_code),
                paint_style,
                |pixmap, style, clip_mask| {
                    pixmap
                        .as_mut()
                        .fill_path(&parsed, style, rule, Transform::identity(), clip_mask);
                },
            );
        }
        1 => {
            let line_width = params.get(2).copied().unwrap_or(0.0);
            let cap = match params.get(3).copied().unwrap_or(0.0) as i32 {
                1 => LineCap::Round,
                2 => LineCap::Square,
                _ => LineCap::Butt,
            };
            let join = match params.get(4).copied().unwrap_or(0.0) as i32 {
                1 => LineJoin::Round,
                2 => LineJoin::Bevel,
                _ => LineJoin::Miter,
            };
            let miter = params.get(5).copied().unwrap_or(4.0).max(1.0);
            let dash_count = params.get(6).copied().unwrap_or(0.0).max(0.0) as usize;
            let mut dash = Vec::new();
            for d in 0..dash_count {
                if let Some(v) = params.get(7 + d) {
                    dash.push(*v);
                }
            }
            let Some(shader) = build_shader(paint, opacity) else {
                return surface.finish_draw();
            };
            let mut paint_style = Paint::default();
            paint_style.anti_alias = true;
            paint_style.shader = shader;
            let mut stroke = Stroke {
                width: line_width,
                line_cap: cap,
                line_join: join,
                miter_limit: miter,
                ..Stroke::default()
            };
            if !dash.is_empty() {
                stroke.dash = Some(dash);
            }
            render_into(
                surface,
                mask.as_ref(),
                mode,
                unbounded(mode_code),
                paint_style,
                |pixmap, style, clip_mask| {
                    pixmap.as_mut().stroke_path(
                        &parsed,
                        style,
                        &stroke,
                        Transform::identity(),
                        clip_mask,
                    );
                },
            );
        }
        _ => {
            let mut paint_style = Paint::default();
            paint_style.anti_alias = true;
            paint_style.shader = Shader::SolidColor(Color::TRANSPARENT);
            paint_style.blend_mode = BlendMode::Clear;
            let rule = if params.get(2).copied().unwrap_or(0.0) == 0.0 {
                FillRule::Winding
            } else {
                FillRule::EvenOdd
            };
            surface.pixmap.as_mut().fill_path(
                &parsed,
                &paint_style,
                rule,
                Transform::identity(),
                mask.as_ref(),
            );
        }
    }
    surface.finish_draw()
}

#[deno_core::op2]
#[buffer]
fn op_canvas_skia_image(
    state: &OpState,
    nid: u32,
    frame_id: u32,
    src_w: u32,
    src_h: u32,
    #[buffer] pixels: &[u8],
    #[buffer] params: &[f32],
    #[buffer] clip: &[f32],
) -> Vec<u8> {
    let shared = frame_state(state, frame_id);
    let mut guard = shared.borrow_mut();
    let Some(surface) = guard.canvas_skia.get_mut(&NodeId::new(nid)) else {
        return Vec::new();
    };
    let (w, h) = surface.dims();
    let mask = build_mask(clip, w, h);
    let count = src_w as usize * src_h as usize;
    if pixels.len() < count * 4 {
        return surface.finish_draw();
    }
    let Some(src) = (|| {
        let mut premul = vec![0u8; count * 4];
        for i in 0..count {
            let r = pixels[i * 4] as u32;
            let g = pixels[i * 4 + 1] as u32;
            let b = pixels[i * 4 + 2] as u32;
            let a = pixels[i * 4 + 3] as u32;
            if a == 0 {
                continue;
            }
            premul[i * 4] = ((r * a + 127) / 255) as u8;
            premul[i * 4 + 1] = ((g * a + 127) / 255) as u8;
            premul[i * 4 + 2] = ((b * a + 127) / 255) as u8;
            premul[i * 4 + 3] = a as u8;
        }
        Pixmap::from_vec(premul, IntSize::from_wh(src_w, src_h)?)
    })() else {
        return surface.finish_draw();
    };
    let mode_code = params.first().copied().unwrap_or(0.0) as u32;
    let opacity = params.get(1).copied().unwrap_or(1.0);
    let smooth = params.get(2).copied().unwrap_or(1.0) != 0.0;
    let sx = params.get(3).copied().unwrap_or(0.0);
    let sy = params.get(4).copied().unwrap_or(0.0);
    let sw = params.get(5).copied().unwrap_or(src_w as f32);
    let sh = params.get(6).copied().unwrap_or(src_h as f32);
    let dx = params.get(7).copied().unwrap_or(0.0);
    let dy = params.get(8).copied().unwrap_or(0.0);
    let dw = params.get(9).copied().unwrap_or(sw);
    let dh = params.get(10).copied().unwrap_or(sh);
    if sw == 0.0 || sh == 0.0 || dw == 0.0 || dh == 0.0 {
        return surface.finish_draw();
    }
    let transform = Transform::from_row(
        params.get(11).copied().unwrap_or(1.0),
        params.get(12).copied().unwrap_or(0.0),
        params.get(13).copied().unwrap_or(0.0),
        params.get(14).copied().unwrap_or(1.0),
        params.get(15).copied().unwrap_or(0.0),
        params.get(16).copied().unwrap_or(0.0),
    );
    let transform = transform
        .pre_concat(Transform::from_translate(dx, dy))
        .pre_concat(Transform::from_scale(dw / sw, dh / sh))
        .pre_concat(Transform::from_translate(-sx, -sy));
    let mode = blend_mode(mode_code);
    let pixmap_paint = PixmapPaint {
        opacity: opacity.max(0.0).min(1.0),
        blend_mode: mode,
        quality: if smooth {
            FilterQuality::Bilinear
        } else {
            FilterQuality::Nearest
        },
    };
    if unbounded(mode_code) {
        let mut layer = Pixmap::new(w, h).unwrap();
        let layer_paint = PixmapPaint {
            blend_mode: BlendMode::SourceOver,
            ..pixmap_paint
        };
        layer
            .as_mut()
            .draw_pixmap(0, 0, src.as_ref(), &layer_paint, transform, mask.as_ref());
        let combine = PixmapPaint {
            blend_mode: mode,
            opacity: 1.0,
            quality: FilterQuality::Nearest,
        };
        surface.pixmap.as_mut().draw_pixmap(
            0,
            0,
            layer.as_ref(),
            &combine,
            Transform::identity(),
            mask.as_ref(),
        );
    } else {
        surface.pixmap.as_mut().draw_pixmap(
            0,
            0,
            src.as_ref(),
            &pixmap_paint,
            transform,
            mask.as_ref(),
        );
    }
    surface.finish_draw()
}

#[deno_core::op2]
#[buffer]
fn op_canvas_skia_put_image(
    state: &OpState,
    nid: u32,
    frame_id: u32,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    #[buffer] pixels: &[u8],
) -> Vec<u8> {
    let shared = frame_state(state, frame_id);
    let mut guard = shared.borrow_mut();
    let Some(surface) = guard.canvas_skia.get_mut(&NodeId::new(nid)) else {
        return Vec::new();
    };
    let (w, h) = surface.dims();
    let src_row = width as usize;
    let data = surface.pixmap.data_mut();
    for row in 0..height as i64 {
        let ty = y as i64 + row;
        if ty < 0 || ty >= h as i64 {
            continue;
        }
        for col in 0..width as i64 {
            let tx = x as i64 + col;
            if tx < 0 || tx >= w as i64 {
                continue;
            }
            let si = (row as usize * src_row + col as usize) * 4;
            if si + 3 >= pixels.len() {
                continue;
            }
            let r = pixels[si] as u32;
            let g = pixels[si + 1] as u32;
            let b = pixels[si + 2] as u32;
            let a = pixels[si + 3] as u32;
            let di = (ty as usize * w as usize + tx as usize) * 4;
            data[di] = ((r * a + 127) / 255) as u8;
            data[di + 1] = ((g * a + 127) / 255) as u8;
            data[di + 2] = ((b * a + 127) / 255) as u8;
            data[di + 3] = a as u8;
        }
    }
    surface.finish_draw()
}

fn noise_bit(seed: u32, x: u32, y: u32) -> u32 {
    let mut h = seed
        ^ x.wrapping_mul(374_761_393)
        ^ y.wrapping_mul(668_265_263)
        ^ 2_246_822_519u32;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h ^ (h >> 16)) & 1
}

#[deno_core::op2]
#[buffer]
fn op_canvas_skia_finalize(state: &OpState, nid: u32, frame_id: u32, seed: f64, noise: u32) -> Vec<u8> {
    let shared = frame_state(state, frame_id);
    let mut guard = shared.borrow_mut();
    let Some(surface) = guard.canvas_skia.get_mut(&NodeId::new(nid)) else {
        return Vec::new();
    };
    if let Some(cached) = &surface.cache {
        return cached.clone();
    }
    let (w, _h) = surface.dims();
    let mut pixels = surface.straight_pixels();
    if noise != 0 {
        let seed = seed as u32;
        for (index, pixel) in pixels.chunks_exact_mut(4).enumerate() {
            let alpha = pixel[3];
            if alpha == 0 {
                continue;
            }
            let x = (index % w as usize) as u32;
            let y = (index / w as usize) as u32;
            pixel[3] = if noise_bit(seed, x, y) == 0 {
                alpha.saturating_sub(1)
            } else {
                alpha.saturating_add(1)
            };
        }
    }
    surface.cache = Some(pixels.clone());
    pixels
}

pub(crate) const fn declarations() -> &'static [deno_core::OpDecl] {
    const OPS: &[deno_core::OpDecl] = &[
        op_canvas_skia_init(),
        op_canvas_skia_draw(),
        op_canvas_skia_image(),
        op_canvas_skia_put_image(),
        op_canvas_skia_finalize(),
    ];
    OPS
}

/// Serialize a tiny-skia path into the flat float stream the canvas ops take.
pub(crate) fn encode_path(path: &Path) -> Vec<f32> {
    let mut out = Vec::new();
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(p) => {
                out.push(0.0);
                out.push(p.x);
                out.push(p.y);
            }
            PathSegment::LineTo(p) => {
                out.push(1.0);
                out.push(p.x);
                out.push(p.y);
            }
            PathSegment::QuadTo(p1, p2) => {
                out.push(2.0);
                out.push(p1.x);
                out.push(p1.y);
                out.push(p2.x);
                out.push(p2.y);
            }
            PathSegment::CubicTo(p1, p2, p3) => {
                out.push(3.0);
                out.push(p1.x);
                out.push(p1.y);
                out.push(p2.x);
                out.push(p2.y);
                out.push(p3.x);
                out.push(p3.y);
            }
            PathSegment::Close => out.push(4.0),
        }
    }
    out
}
