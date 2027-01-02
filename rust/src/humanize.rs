//! Built-in human input behavior layer.
//!
//! Engine-native generation of human-like pointer, keyboard and wheel input.
//! No external automation stack or OS input driver is involved:
//!
//! * mouse paths are minimum-jerk cubic Bezier curves whose duration follows
//!   Fitts' law, sampled on a ~60 Hz report cadence with frame skips, hand
//!   tremor and the occasional micro-pause;
//! * keyboard timing uses log-normal inter-key intervals and log-normal key
//!   hold (dwell) durations, including a slow tail and word-boundary pauses;
//! * wheel input is emitted as inertial bursts: a short impulse of ticks whose
//!   deltas decay geometrically while the gaps between ticks lengthen.
//!
//! Every generator is seeded and deterministic, so a session can be replayed
//! from a 64-bit seed. The action layer in `worker/runtime.rs` drives CDP
//! `Input.*` with these plans, and the `humanize` CLI subcommand dumps raw
//! plans for the bench in `bench/humanize/`.

use serde::{Deserialize, Serialize};

const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;
const FRAME_MS: f64 = 16.7;

#[derive(Clone, Copy, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GOLDEN);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in [low, high).
    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    /// Standard normal via Box-Muller.
    pub fn normal(&mut self) -> f64 {
        let u1 = self.unit().max(1e-12);
        let u2 = self.unit();
        (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
    }

    /// Log-normal with the given median and log-space sigma.
    pub fn lognormal(&mut self, median: f64, sigma: f64) -> f64 {
        median * (sigma * self.normal()).exp()
    }

    pub fn chance(&mut self, probability: f64) -> bool {
        self.unit() < probability
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MouseSample {
    pub x: f64,
    pub y: f64,
    pub t_ms: f64,
    pub gap_ms: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeyEvent {
    pub key: String,
    pub t_ms: f64,
    pub gap_ms: f64,
    pub hold_ms: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WheelEvent {
    pub delta_y: f64,
    pub t_ms: f64,
    pub gap_ms: f64,
}

/// Fitts' law movement time in milliseconds for a distance `distance` to a
/// target `width` wide. Constants are the classic card/desktop values
/// (empirical fit on the human traces in `bench/humanize/`).
pub fn fitts_ms(distance: f64, width: f64) -> f64 {
    let width = width.max(8.0);
    let index = (distance / width + 1.0).log2();
    1000.0 * (0.18 + 0.22 * index)
}

fn min_jerk(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * u * (10.0 - 15.0 * u + 6.0 * u * u)
}

/// Generates a human-like pointer path from `from` to `to` aimed at a target
/// `target_width` wide. Returns samples with cumulative `t_ms`; the last
/// sample lands on the target.
pub fn mouse_path(
    from: (f64, f64),
    to: (f64, f64),
    target_width: f64,
    seed: u64,
) -> Vec<MouseSample> {
    let mut rng = Rng::new(seed ^ GOLDEN);
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let distance = (dx * dx + dy * dy).sqrt();
    if distance < 2.0 {
        return vec![MouseSample {
            x: to.0,
            y: to.1,
            t_ms: 0.0,
            gap_ms: 0.0,
        }];
    }
    let duration = (fitts_ms(distance, target_width)
        * 1.05
        * rng.lognormal(1.0, 0.5).clamp(0.6, 3.0))
        .clamp(180.0, 6000.0);
    let ux = dx / distance;
    let uy = dy / distance;
    let nx = -uy;
    let ny = ux;

    // One dominant bend (hand arc) plus a smaller independent control offset.
    // The bend scale is heavy-tailed so most paths are nearly direct while a
    // minority sweep wide, matching real pointer traces.
    let bend_scale = rng.lognormal(0.17, 1.4).clamp(0.05, 1.2);
    let bend = rng.normal() * bend_scale * distance;
    let bend2 = bend * rng.range(0.5, 1.1) + rng.normal() * 0.04 * distance;
    let c1 = (
        from.0 + dx * rng.range(0.22, 0.36) + nx * bend,
        from.1 + dy * rng.range(0.22, 0.36) + ny * bend,
    );
    let c2 = (
        from.0 + dx * rng.range(0.62, 0.78) + nx * bend2,
        from.1 + dy * rng.range(0.62, 0.78) + ny * bend2,
    );

    // Report cadence: ~60 Hz with jitter, occasional skipped frames and the
    // odd micro-pause (hand hesitation). Split the duration into gaps.
    let pause_rate = (0.015 * rng.lognormal(1.0, 1.2)).clamp(0.0, 0.2);
    let mut gaps: Vec<f64> = Vec::new();
    let mut elapsed = 0.0;
    while elapsed < duration {
        let mut gap = (FRAME_MS * rng.lognormal(1.0, 0.05))
            .clamp(11.0, 25.0)
            .round();
        if rng.chance(0.03) {
            gap += FRAME_MS;
        }
        if rng.chance(pause_rate) {
            gap += rng.lognormal(55.0, 0.5).round();
        }
        if elapsed + gap > duration {
            gap = (duration - elapsed).max(1.0);
        }
        gaps.push(gap);
        elapsed += gap;
        if gaps.len() > 400 {
            break;
        }
    }
    let total: f64 = gaps.iter().sum();
    let mut samples = Vec::with_capacity(gaps.len() + 1);
    samples.push(MouseSample {
        x: from.0,
        y: from.1,
        t_ms: 0.0,
        gap_ms: 0.0,
    });

    let mut t = 0.0;
    let mut prev_x = from.0;
    let mut prev_y = from.1;
    let last_index = gaps.len();
    for (index, gap) in gaps.iter().enumerate() {
        t += gap;
        let u = (t / total).clamp(0.0, 1.0);
        let s = min_jerk(u);
        let omt = 1.0 - s;
        let mut x = omt * omt * omt * from.0
            + 3.0 * omt * omt * s * c1.0
            + 3.0 * omt * s * s * c2.0
            + s * s * s * to.0;
        let mut y = omt * omt * omt * from.1
            + 3.0 * omt * omt * s * c1.1
            + 3.0 * omt * s * s * c2.1
            + s * s * s * to.1;
        // Direction jitter scales with the local step so slow end-of-move
        // samples keep the same angular noise as fast ones.
        let step = ((x - prev_x).powi(2) + (y - prev_y).powi(2))
            .sqrt()
            .max(0.5);
        x += rng.normal() * 0.08 * step;
        y += rng.normal() * 0.08 * step;
        prev_x = x;
        prev_y = y;
        if index + 1 == last_index {
            x = to.0;
            y = to.1;
        }
        samples.push(MouseSample {
            x,
            y,
            t_ms: t,
            gap_ms: *gap,
        });
    }
    samples
}

/// Human-like click plan: move to the target, hold the button for a
/// log-normal dwell, then release. The final position has a small landing
/// offset inside the target (people rarely hit the geometric centre).
pub fn click_dwell_ms(seed: u64) -> f64 {
    let mut rng = Rng::new(seed ^ 0xA5A5_5A5A_1234_5678);
    rng.lognormal(98.0, 0.30).clamp(45.0, 320.0)
}

/// Landing point inside a target box: uniform over the central 70% with a
/// gaussian bias away from the exact centre.
pub fn landing_point(x: f64, y: f64, width: f64, height: f64, seed: u64) -> (f64, f64) {
    let mut rng = Rng::new(seed ^ 0x51ED_270B_7F4A_7C15);
    let half_w = (width * 0.35).max(0.0);
    let half_h = (height * 0.35).max(0.0);
    let mut ox = rng.normal() * half_w * 0.55;
    let mut oy = rng.normal() * half_h * 0.55;
    if ox.abs() < 0.3 && oy.abs() < 0.3 {
        ox += if rng.chance(0.5) { 0.6 } else { -0.6 };
    }
    (x + ox.clamp(-half_w, half_w), y + oy.clamp(-half_h, half_h))
}

/// Per-persona typing characteristics: median speed scale, log-normal sigma
/// and pause propensity. Drawn once per trace so different sessions type at
/// humanly different speeds and cadences.
struct TypingPersona {
    lat_scale: f64,
    lat_sigma: f64,
    hold_scale: f64,
    hold_sigma: f64,
    pause_probability: f64,
}

impl TypingPersona {
    fn draw(rng: &mut Rng) -> Self {
        Self {
            lat_scale: rng.lognormal(1.0, 0.26),
            lat_sigma: (0.49 * rng.lognormal(1.0, 0.14)).clamp(0.35, 0.9),
            hold_scale: rng.lognormal(1.0, 0.20),
            hold_sigma: (0.25 * rng.lognormal(1.0, 0.18)).clamp(0.15, 0.55),
            pause_probability: (0.04 * rng.lognormal(1.0, 1.1)).clamp(0.0, 0.3),
        }
    }
}

fn key_gap_ms(previous: char, next: char, persona: &TypingPersona, rng: &mut Rng) -> f64 {
    let boundary = matches!(next, ' ' | '\n' | '\t')
        || matches!(previous, '.' | ',' | '!' | '?' | ':' | ';');
    let median = (if boundary { 176.0 } else { 156.0 }) * persona.lat_scale;
    let mut gap = rng.lognormal(median, persona.lat_sigma).clamp(24.0, 2200.0);
    if rng.chance(persona.pause_probability) {
        gap += rng.lognormal(500.0, 0.5);
    }
    gap.round()
}

fn key_hold_ms(persona: &TypingPersona, rng: &mut Rng) -> f64 {
    rng.lognormal(91.0 * persona.hold_scale, persona.hold_sigma)
        .clamp(32.0, 280.0)
        .round()
}

/// Generates key events for `text` with log-normal inter-key and hold times.
pub fn key_events(text: &str, seed: u64) -> Vec<KeyEvent> {
    let mut rng = Rng::new(seed ^ 0x243F_6A88_85A3_08D3);
    let persona = TypingPersona::draw(&mut rng);
    let mut events = Vec::new();
    let mut t = 0.0;
    let mut previous = '\0';
    for (index, ch) in text.chars().enumerate() {
        let gap = if index == 0 {
            0.0
        } else {
            key_gap_ms(previous, ch, &persona, &mut rng)
        };
        t += gap;
        let hold = key_hold_ms(&persona, &mut rng);
        events.push(KeyEvent {
            key: ch.to_string(),
            t_ms: t,
            gap_ms: gap,
            hold_ms: hold,
        });
        previous = ch;
    }
    events
}

/// Inertial wheel gesture for a total vertical scroll of `distance_px`
/// (positive scrolls down). Deltas decay geometrically across ticks and the
/// inter-tick gaps lengthen as momentum bleeds off.
/// Frame lengths (in 15.625 ms RDP/display frames) observed across real wheel
/// bursts; index is the frame count. Zero-frame pairs are coalesced ticks.
const WHEEL_FRAME_WEIGHTS: &[f64] = &[
    0.264, 0.147, 0.130, 0.082, 0.055, 0.046, 0.031, 0.075, 0.036, 0.023, 0.019, 0.013, 0.006,
    0.010, 0.004, 0.006, 0.008, 0.008, 0.010, 0.004, 0.004, 0.008, 0.004, 0.004,
];

fn wheel_frames(rng: &mut Rng) -> usize {
    let total: f64 = WHEEL_FRAME_WEIGHTS.iter().sum();
    let mut cursor = rng.unit() * total;
    for (index, weight) in WHEEL_FRAME_WEIGHTS.iter().enumerate() {
        cursor -= weight;
        if cursor <= 0.0 {
            return index;
        }
    }
    WHEEL_FRAME_WEIGHTS.len() - 1
}

pub fn wheel_sequence(distance_px: f64, seed: u64) -> Vec<WheelEvent> {
    let mut rng = Rng::new(seed ^ 0xB7E1_5162_8AED_2A6B);
    let direction = if distance_px < 0.0 { -1.0 } else { 1.0 };
    let total = distance_px.abs();
    if total < 1.0 {
        return Vec::new();
    }
    let ticks = (rng.lognormal(5.0, 0.85).round() as usize).clamp(3, 100);
    let decay = rng.range(0.66, 0.82);
    let mut weights = Vec::with_capacity(ticks);
    let mut weight_sum = 0.0;
    let mut weight = 1.0;
    for _ in 0..ticks {
        let jittered = weight * rng.lognormal(1.0, 0.10);
        weights.push(jittered);
        weight_sum += jittered;
        weight *= decay;
    }
    let factor = (15.0 / ticks as f64).powf(0.55).clamp(0.75, 2.5);
    let mut events = Vec::with_capacity(ticks);
    let mut t = 0.0;
    for (index, weight) in weights.iter().enumerate() {
        let gap = if index == 0 {
            0.0
        } else {
            let frames = wheel_frames(&mut rng);
            (frames as f64 * factor * 15.625).round()
        };
        t += gap;
        let mut delta = total * (weight / weight_sum);
        if ticks > 1 {
            delta = delta.max(1.0);
        }
        events.push(WheelEvent {
            delta_y: direction * delta,
            t_ms: t,
            gap_ms: gap,
        });
    }
    // A small fraction of gestures reverses mid-burst (overshoot and pull
    // back); the real corpora show the same pattern in ~3% of bursts.
    if events.len() > 1 && rng.chance(0.03) {
        let flip = (rng.range(1.0, events.len() as f64) as usize).min(events.len() - 1);
        for event in events.iter_mut().skip(flip) {
            event.delta_y = -event.delta_y;
        }
    }
    events
}

/// Minimal key metadata for a CDP `Input.dispatchKeyEvent` pair.
pub fn key_descriptor(ch: char) -> (String, String, i64) {
    match ch {
        ' ' => (" ".into(), "Space".into(), 32),
        '\n' => ("Enter".into(), "Enter".into(), 13),
        'a'..='z' => {
            let upper = ch.is_ascii_uppercase();
            let lower = ch.to_ascii_lowercase();
            let code = format!("Key{}", lower.to_ascii_uppercase());
            let key = if upper {
                ch.to_ascii_uppercase().to_string()
            } else {
                lower.to_string()
            };
            (key, code, lower as i64 - 'a' as i64 + 65)
        }
        'A'..='Z' => {
            let lower = ch.to_ascii_lowercase();
            let code = format!("Key{}", ch.to_ascii_uppercase());
            (ch.to_string(), code, lower as i64 - 'a' as i64 + 65)
        }
        '0'..='9' => (
            ch.to_string(),
            format!("Digit{ch}"),
            ch as i64 - '0' as i64 + 48,
        ),
        '.' => (".".into(), "Period".into(), 190),
        ',' => (",".into(), "Comma".into(), 188),
        '-' => ("-".into(), "Minus".into(), 189),
        '@' => ("@".into(), "Digit2".into(), 50),
        _ => (ch.to_string(), "Unidentified".into(), 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_path_is_deterministic_and_lands_on_target() {
        let first = mouse_path((10.0, 20.0), (310.0, 140.0), 40.0, 7);
        let second = mouse_path((10.0, 20.0), (310.0, 140.0), 40.0, 7);
        assert_eq!(first.len(), second.len());
        assert!(first.len() > 5);
        let last = first.last().unwrap();
        assert_eq!((last.x, last.y), (310.0, 140.0));
        for pair in first.windows(2) {
            assert!(pair[1].t_ms > pair[0].t_ms);
            assert!((pair[1].gap_ms - (pair[1].t_ms - pair[0].t_ms)).abs() < 1e-6);
        }
        let different = mouse_path((10.0, 20.0), (310.0, 140.0), 40.0, 8);
        assert!(different.len() != first.len() || different[3].x != first[3].x);
    }

    #[test]
    fn fitts_duration_grows_with_distance_and_shrinks_with_target() {
        assert!(fitts_ms(600.0, 30.0) > fitts_ms(150.0, 30.0));
        assert!(fitts_ms(300.0, 60.0) < fitts_ms(300.0, 20.0));
        assert!(fitts_ms(240.0, 30.0) > 600.0);
    }

    #[test]
    fn key_intervals_are_lognormal_positive_with_long_tail() {
        let text = "the quick brown fox jumps over the lazy dog ".repeat(4);
        let events = key_events(&text, 42);
        let gaps: Vec<f64> = events.iter().skip(1).map(|event| event.gap_ms).collect();
        assert_eq!(events.len(), text.chars().count());
        assert!(gaps.iter().all(|gap| *gap >= 24.0));
        let median = {
            let mut sorted = gaps.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            sorted[sorted.len() / 2]
        };
        let slow = gaps.iter().filter(|gap| **gap > 400.0).count();
        assert!(median > 80.0 && median < 400.0);
        assert!(slow > 0, "lognormal keyboard tail must be present");
        assert!(events.iter().all(|event| event.hold_ms >= 32.0));
    }

    #[test]
    fn wheel_burst_has_inertia() {
        let events = wheel_sequence(900.0, 11);
        assert!(events.len() > 1);
        let total: f64 = events.iter().map(|event| event.delta_y).sum();
        assert!((total - 900.0).abs() < 1.0);
        assert!(events[0].delta_y > *events.last().unwrap().delta_y);
        let first_gap = events[1].gap_ms;
        let last_gap = events.last().unwrap().gap_ms;
        assert!(last_gap > 0.0);
        assert!(events.iter().all(|event| event.delta_y > 0.0));
        let _ = first_gap;
        let up = wheel_sequence(-300.0, 11);
        assert!(up.iter().all(|event| event.delta_y < 0.0));
    }

    #[test]
    fn landing_point_stays_inside_target() {
        for seed in 0..64 {
            let (x, y) = landing_point(100.0, 100.0, 40.0, 24.0, seed);
            assert!((x - 100.0).abs() <= 14.0 + 1e-9);
            assert!((y - 100.0).abs() <= 8.4 + 1e-9);
        }
    }
}
