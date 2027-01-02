//! Standalone trace emitter for the human behavior layer.
//!
//! Compiles the exact `rust/src/humanize.rs` module with plain rustc and
//! writes the same JSON trace schema as `fastink-engine humanize`, so the
//! bench can run on machines where a full cargo build is queued behind
//! another crate. Build:
//!   rustc -O bench/humanize/gen.rs -o /tmp/humanize-gen
//! Usage:
//!   humanize-gen --kind mouse|keys|scroll --count 50 --seed 1 --out <file>

#[path = "../../rust/src/humanize.rs"]
mod humanize;

use std::env;
use std::fs;

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut kind = String::from("mouse");
    let mut count = 1usize;
    let mut seed = 1u64;
    let mut out: Option<String> = None;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--kind" => {
                kind = args[index + 1].clone();
                index += 2;
            }
            "--count" => {
                count = args[index + 1].parse().unwrap_or(1);
                index += 2;
            }
            "--seed" => {
                seed = args[index + 1].parse().unwrap_or(1);
                index += 2;
            }
            "--out" => {
                out = Some(args[index + 1].clone());
                index += 2;
            }
            _ => index += 1,
        }
    }
    let text = "please enter your shipping address and then continue to checkout and add a short delivery note before you finish now okay";
    let mut traces: Vec<String> = Vec::new();
    for item in 0..count {
        let trace_seed = seed.wrapping_mul(1_000_003).wrapping_add(item as u64);
        let mut rng = humanize::Rng::new(trace_seed);
        match kind.as_str() {
            "mouse" => {
                let distance = rng.lognormal(250.0, 0.45).clamp(100.0, 600.0);
                let angle = rng.range(0.0, std::f64::consts::TAU);
                let width = rng.range(24.0, 64.0);
                let from = (rng.range(0.0, 900.0), rng.range(0.0, 600.0));
                let to = (
                    from.0 + distance * angle.cos(),
                    from.1 + distance * angle.sin(),
                );
                let samples = humanize::mouse_path(from, to, width, trace_seed);
                let points: Vec<String> = samples
                    .iter()
                    .map(|sample| format!("[{},{}]", round2(sample.x), round2(sample.y)))
                    .collect();
                let gaps: Vec<String> = samples
                    .iter()
                    .skip(1)
                    .map(|sample| format!("{}", round3(sample.gap_ms)))
                    .collect();
                traces.push(format!(
                    "{{\"seed\":{},\"distance\":{},\"target_width\":{},\"points\":[{}],\"gaps\":[{}]}}",
                    trace_seed,
                    round2(distance),
                    round2(width),
                    points.join(","),
                    gaps.join(",")
                ));
            }
            "keys" => {
                let events = humanize::key_events(text, trace_seed);
                let latencies: Vec<String> = events
                    .iter()
                    .skip(1)
                    .map(|event| format!("{}", round3(event.gap_ms)))
                    .collect();
                let holds: Vec<String> = events
                    .iter()
                    .map(|event| format!("{}", round3(event.hold_ms)))
                    .collect();
                traces.push(format!(
                    "{{\"seed\":{},\"text\":\"{}\",\"latencies\":[{}],\"holds\":[{}]}}",
                    trace_seed,
                    text,
                    latencies.join(","),
                    holds.join(",")
                ));
            }
            _ => {
                let magnitude = rng.range(150.0, 1500.0);
                let direction = if rng.chance(0.85) { 1.0 } else { -1.0 };
                let events = humanize::wheel_sequence(direction * magnitude, trace_seed);
                let gaps: Vec<String> = events
                    .iter()
                    .skip(1)
                    .map(|event| format!("{}", round3(event.gap_ms)))
                    .collect();
                let deltas: Vec<String> = events
                    .iter()
                    .map(|event| format!("{}", round2(event.delta_y)))
                    .collect();
                let directions: Vec<String> = events
                    .iter()
                    .map(|event| if event.delta_y < 0.0 { "-1" } else { "1" }.to_string())
                    .collect();
                traces.push(format!(
                    "{{\"seed\":{},\"distance\":{},\"deltas\":[{}],\"gaps\":[{}],\"directions\":[{}]}}",
                    trace_seed,
                    round2(direction * magnitude),
                    deltas.join(","),
                    gaps.join(","),
                    directions.join(",")
                ));
            }
        }
    }
    let body = format!("[\n{}\n]", traces.join(",\n"));
    match out {
        Some(path) => fs::write(path, body).unwrap(),
        None => println!("{body}"),
    }
}
