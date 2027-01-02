#!/usr/bin/env python3
"""Add a fast CSSOM box-metric path for font-probing pages.

Sites such as BrowserLeaks' font page rewrite a single text-only inline
element's font-family thousands of times and read offsetWidth/offsetHeight
after each write. A full document re-layout per probe turns the scan into
tens of seconds, longer than the page's own task budget, so the fingerprint
is never written. When the only pending style mutation is a font-family write
on the queried inline text-only node, shape that text directly and return the
box metrics; the mutation stays queued so the next real layout reconciles it.

Usage:
  python3 perf_patch.py <obscura-source-root>

Idempotent: skips any file already carrying the fast path helper.
"""
import sys
from pathlib import Path

OPS_HELPER = '''/// A font-probing page may rewrite a text-only inline element's font-family
/// thousands of times and read its offsetWidth/offsetHeight after each write.
/// Rebuilding the whole document for every probe turns that into seconds of
/// layout work. For that exact shape of mutation (a single style write on the
/// queried node that only changes font-family, with no whitespace or break
/// opportunities in its text) shape the text directly with the document's
/// text engine. The pending style mutation stays queued, so any later paint,
/// snapshot, geometry read of another node, or non-font change still performs
/// the full document layout and reconciles the box.
#[cfg(feature = "render")]
fn fast_inline_font_metrics(gs: &mut ObscuraState, nid: NodeId) -> Option<(f64, f64)> {
    if gs.pending_style_mutations.len() != 1 { return None; }
    let obscura_render::RetainedStyleMutation::Attribute(mutation) = &gs.pending_style_mutations[0] else {
        return None;
    };
    if mutation.node != nid || !mutation.name.eq_ignore_ascii_case("style") { return None; }
    fn declarations(text: &str) -> Vec<(String, String)> {
        text.split(';').filter_map(|part| {
            let (name, value) = part.split_once(':')?;
            let name = name.trim().to_ascii_lowercase();
            (!name.is_empty()).then(|| (name, value.trim().to_string()))
        }).collect()
    }
    let old = declarations(mutation.old_value.as_deref().unwrap_or(""));
    let new = declarations(mutation.new_value.as_deref().unwrap_or(""));
    let mut family = None;
    for (name, value) in &new {
        let previous = old.iter().find(|(old_name, _)| old_name == name).map(|(_, old_value)| old_value);
        if previous != Some(value) {
            if name != "font-family" { return None; }
            family = Some(value.clone());
        }
    }
    for (name, _) in &old {
        if !new.iter().any(|(new_name, _)| new_name == name) { return None; }
    }
    let family = family?;
    let dom = gs.dom.as_ref()?;
    let mut text = String::new();
    for child in dom.children(nid) {
        let kind = dom.with_node(child, |node| match &node.data {
            NodeData::Text { contents } => { text.push_str(contents); Some(1u8) }
            NodeData::Element { .. } => Some(2u8),
            _ => None,
        })??;
        if kind == 2 { return None; }
    }
    if text.is_empty() || text.chars().any(|ch| ch.is_whitespace() || ch == '-' || ch == '\\u{00ad}') {
        return None;
    }
    let prepared = gs.prepared_render.as_mut()?;
    let (width, height) = prepared.fast_inline_font_metrics(nid, &family, &text)?;
    Some((f64::from(width), f64::from(height)))
}

'''

PAINT_METHOD = '''    /// Re-measure a plain inline element's text after a font-family-only
    /// inline style change, without rebuilding the document layout.
    pub fn fast_inline_font_metrics(
        &mut self,
        node: NodeId,
        family: &str,
        text: &str,
    ) -> Option<(f32, f32)> {
        let style = self.layout.styles.get(&node)?.clone();
        if style.display != crate::Display::Inline { return None; }
        let (width, height) = self.layout.text_engine.fast_measure_font_family(&style, family, text)?;
        let width = width
            + style.padding.left + style.padding.right
            + style.border.left + style.border.right;
        let height = height
            + style.padding.top + style.padding.bottom
            + style.border.top + style.border.bottom;
        Some((width.round(), height.round()))
    }

'''

INLINE_METHOD = '''    /// Measure a single run of text after an inline font-family change,
    /// reusing the existing font database and shaping caches.
    pub(crate) fn fast_measure_font_family(
        &mut self,
        base: &LayoutStyle,
        family: &str,
        text: &str,
    ) -> Option<(f32, f32)> {
        let mut style = base.clone();
        style.font_family = Some(family.to_string());
        let font = resolve_loaded_font(
            style.font_family.as_deref(),
            crate::style::used_font_weight(&style),
            style.font_style_italic.unwrap_or(false),
            &self.loaded_families,
        );
        let mut collector = Collector::new();
        let ctx = base_span_ctx(&style, font, &mut collector);
        let line_height = ctx.line_height;
        let attrs = SpanAttrs {
            font_size: ctx.font_size,
            line_height: ctx.line_height,
            letter_spacing: ctx.letter_spacing,
            word_spacing: ctx.word_spacing,
            letter_spacing_non_normal: ctx.letter_spacing_non_normal,
            weight: ctx.weight,
            optical_sizing: ctx.optical_sizing,
            font_id: ctx.font_id,
            variations: ctx.variations.clone(),
            italic: ctx.italic,
            synthetic_italic: ctx.synthetic_italic,
            underline: ctx.underline,
            overline: ctx.overline,
            line_through: ctx.line_through,
            color: ctx.color,
            family: Arc::clone(&ctx.family),
            clip_fill: ctx.clip_fill,
            white_space: ctx.white_space,
            overflow_wrap: ctx.overflow_wrap,
            word_break: ctx.word_break,
        };
        let mut spans = Vec::with_capacity(1);
        let mut text_collector = Collector::new();
        push_text(text, ctx.transform, ctx.white_space, &attrs, &mut spans, &mut text_collector, None);
        let idx = self.push_shaped_item(
            &style,
            line_height,
            spans,
            text_collector.clip_fills,
            text_collector.owner_ranges,
            text_collector.owner_boxes,
            text_collector.boundary_events,
            text_collector.clear_breaks,
        )?;
        let measured = self.measure(idx, None);
        self.items.pop();
        Some(measured)
    }

'''


def patch_ops(root: Path) -> int:
    path = root / "crates/obscura-js/src/ops.rs"
    src = path.read_text(encoding="utf-8")
    if "fn fast_inline_font_metrics" in src:
        print(f"already patched: {path}")
        return 0
    old = '''    if let Some(rect) = gs.cold_table_geometry().and_then(|table| table.rect(nid)) {
        return serde_json::json!({
            "clientWidth": rect.width, "clientHeight": rect.height,
            "offsetWidth": rect.width, "offsetHeight": rect.height,
        }).to_string();
    }
    let __fast_probe = 0;'''
    anchor_block = '''    if let Some(rect) = gs.cold_table_geometry().and_then(|table| table.rect(nid)) {
        return serde_json::json!({
            "clientWidth": rect.width, "clientHeight": rect.height,
            "offsetWidth": rect.width, "offsetHeight": rect.height,
        }).to_string();
    }
    let Some(prepared) = ensure_prepared_box_metrics(&mut gs, nid) else {'''
    replacement = '''    if let Some(rect) = gs.cold_table_geometry().and_then(|table| table.rect(nid)) {
        return serde_json::json!({
            "clientWidth": rect.width, "clientHeight": rect.height,
            "offsetWidth": rect.width, "offsetHeight": rect.height,
        }).to_string();
    }
    if let Some((width, height)) = fast_inline_font_metrics(&mut gs, nid) {
        return serde_json::json!({
            "clientWidth": width,
            "clientHeight": height,
            "offsetWidth": width,
            "offsetHeight": height,
        }).to_string();
    }
    let Some(prepared) = ensure_prepared_box_metrics(&mut gs, nid) else {'''
    count = src.count(anchor_block)
    if count != 1:
        print(f"FAIL ops anchor found {count} times")
        return 1
    src = src.replace(anchor_block, replacement, 1)
    marker = "// Called after the box and its computed fixed position have been resolved."
    if src.count(marker) != 1:
        print(f"FAIL ops marker found {src.count(marker)} times")
        return 1
    src = src.replace(marker, OPS_HELPER + marker, 1)
    path.write_text(src, encoding="utf-8")
    print(f"patched {path}")
    return 0


def patch_paint(root: Path) -> int:
    path = root / "crates/obscura-render/src/paint.rs"
    src = path.read_text(encoding="utf-8")
    if "fn fast_inline_font_metrics" in src:
        print(f"already patched: {path}")
        return 0
    anchor = "    pub fn canvas_font_units(&mut self, inherited: &str) -> Option<(f32, f32)> {"
    if src.count(anchor) != 1:
        print(f"FAIL paint anchor found {src.count(anchor)} times")
        return 1
    src = src.replace(anchor, PAINT_METHOD + anchor, 1)
    path.write_text(src, encoding="utf-8")
    print(f"patched {path}")
    return 0


def patch_inline(root: Path) -> int:
    path = root / "crates/obscura-render/src/inline.rs"
    src = path.read_text(encoding="utf-8")
    if "fn fast_measure_font_family" in src:
        print(f"already patched: {path}")
        return 0
    anchor = "    pub(crate) fn push_generated_text(&mut self, text: &str, style: &LayoutStyle) -> Option<usize> {"
    if src.count(anchor) != 1:
        print(f"FAIL inline anchor found {src.count(anchor)} times")
        return 1
    src = src.replace(anchor, INLINE_METHOD + anchor, 1)
    path.write_text(src, encoding="utf-8")
    print(f"patched {path}")
    return 0


def main():
    if len(sys.argv) < 2:
        print("Usage: perf_patch.py <obscura-source-root>")
        return 2
    root = Path(sys.argv[1])
    for step in (patch_ops, patch_paint, patch_inline):
        rc = step(root)
        if rc:
            return rc
    print("perf patch done")
    return 0


if __name__ == "__main__":
    sys.exit(main())
