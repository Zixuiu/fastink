//! Deterministic per-profile raster noise kernel.
//!
//! Same seed, same pixels: the hash is a pure function of
//! `(seed, x, y, channel)`, so two processes with the same profile seed produce
//! byte-identical canvas and audio output. The engine calls these from the
//! ROP/JS binding layer after rasterisation instead of running the arithmetic
//! in the page's JavaScript realm.

/// SplitMix-style unit hash in `[0, 1)`.
pub fn noise_unit(seed: u32, x: u32, y: u32, c: u32) -> f64 {
    let mut h = seed
        ^ x.wrapping_mul(374_761_393)
        ^ y.wrapping_mul(668_265_263)
        ^ c.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    let h = h ^ (h >> 16);
    h as f64 / 4_294_967_296.0
}

/// Alpha ±1 on the non-empty pixels of the `x0..x1`, `y0..y1` rectangle.
#[allow(clippy::too_many_arguments)]
pub fn alpha_rect_noise(
    pixels: &mut [u8],
    width: usize,
    height: usize,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    seed: u32,
) -> bool {
    if width == 0 || height == 0 || pixels.len() < width * height * 4 {
        return false;
    }
    let clamp = |value: f64, low: f64, high: f64| value.max(low).min(high);
    let x0 = clamp(x0.floor(), 0.0, width as f64) as usize;
    let y0 = clamp(y0.floor(), 0.0, height as f64) as usize;
    let x1 = clamp(x1.ceil(), 0.0, width as f64) as usize;
    let y1 = clamp(y1.ceil(), 0.0, height as f64) as usize;
    if x0 >= x1 || y0 >= y1 {
        return false;
    }
    for y in y0..y1 {
        let row = y * width;
        for x in x0..x1 {
            let index = (row + x) * 4 + 3;
            let alpha = pixels[index];
            if alpha == 0 {
                continue;
            }
            let bit = noise_unit(seed, x as u32, y as u32, 1);
            if bit < 0.25 {
                pixels[index] = alpha - 1;
            } else if bit > 0.75 && alpha < 255 {
                pixels[index] = alpha + 1;
            }
        }
    }
    true
}

/// Nudge a few pixels of a read-back canvas image (toDataURL / getImageData).
pub fn image_noise(pixels: &mut [u8], width: usize, height: usize, seed: u32) -> bool {
    let n = width.saturating_mul(height);
    if n == 0 || pixels.len() < n * 4 {
        return false;
    }
    let k = n.min(16);
    for i in 0..k {
        let px = (noise_unit(seed, i as u32, 9100, 0) * n as f64) as usize;
        let offset = px * 4;
        if offset + 3 >= pixels.len() || pixels[offset + 3] == 0 {
            continue;
        }
        let channel = (noise_unit(seed, i as u32, 9200, 0) * 3.0) as usize;
        let delta = if noise_unit(seed, i as u32, 9300, 0) < 0.5 {
            -1i32
        } else {
            1i32
        };
        let value = pixels[offset + channel] as i32 + delta;
        pixels[offset + channel] = value.clamp(0, 255) as u8;
    }
    true
}

/// Perturb the first 4096 samples of one rendered audio channel. The channel
/// arrives as the raw little-endian bytes of a `Float32Array`.
pub fn audio_channel_noise(samples: &mut [u8], channel: u32, seed: u32) -> bool {
    let count = (samples.len() / 4).min(4096);
    for i in 0..count {
        let offset = i * 4;
        let mut value = f32::from_le_bytes([
            samples[offset],
            samples[offset + 1],
            samples[offset + 2],
            samples[offset + 3],
        ]);
        let unit = noise_unit(seed, i as u32, channel, 7);
        value += ((unit - 0.5) * 4e-5) as f32;
        samples[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    samples.len() % 4 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_deterministic_and_bounded() {
        let mut first = vec![10u8; 64 * 64 * 4];
        let mut second = first.clone();
        assert!(alpha_rect_noise(
            &mut first, 64, 64, 0.0, 0.0, 64.0, 64.0, 7
        ));
        assert!(alpha_rect_noise(
            &mut second,
            64,
            64,
            0.0,
            0.0,
            64.0,
            64.0,
            7
        ));
        assert_eq!(first, second);
        let mut other = vec![10u8; 64 * 64 * 4];
        assert!(alpha_rect_noise(
            &mut other, 64, 64, 0.0, 0.0, 64.0, 64.0, 8
        ));
        assert_ne!(first, other);
        for alpha in first.iter().skip(3).step_by(4) {
            assert!(*alpha >= 9 && *alpha <= 11);
        }
    }

    #[test]
    fn audio_and_image_noise_are_deterministic() {
        let mut a = vec![0.5f32; 128]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<u8>>();
        let mut b = a.clone();
        assert!(audio_channel_noise(&mut a, 0, 3));
        assert!(audio_channel_noise(&mut b, 0, 3));
        assert_eq!(a, b);
        let original = vec![0.25f32; 8192]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<u8>>();
        let mut long = original.clone();
        let mut copy = original.clone();
        assert!(audio_channel_noise(&mut long, 0, 3));
        assert!(audio_channel_noise(&mut copy, 0, 3));
        assert_eq!(long, copy);
        assert_ne!(&long[..4096 * 4], &original[..4096 * 4]);
        assert_eq!(&long[4096 * 4..], &original[4096 * 4..]);
        let mut image = vec![200u8; 32 * 32 * 4];
        let mut copy = image.clone();
        assert!(image_noise(&mut image, 32, 32, 3));
        assert!(image_noise(&mut copy, 32, 32, 3));
        assert_eq!(image, copy);
        assert_ne!(image, vec![200u8; 32 * 32 * 4]);
    }
}
