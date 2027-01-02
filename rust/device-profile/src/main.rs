use std::collections::BTreeMap;
use std::io::Write;

use device_profile::{DeviceProfile, WireClaim, MIN_COHERENCE_SCORE};

fn usage() -> ! {
    eprintln!(
        "usage: device-profile --seed <u64> [--os windows|macos|linux] [--format native|compat] [--pretty]\n\
         \x20      device-profile --stats <n> [--os windows|macos|linux]\n\
         \x20      device-profile --seed <u64> --wire-claim [--os windows|macos|linux]\n\
         Prints one coherent device profile as JSON, or the coherence_score / rejection statistics."
    );
    std::process::exit(2);
}

fn bucket(score: f64) -> &'static str {
    if score >= 0.9 {
        "0.9-1.0"
    } else if score >= 0.7 {
        "0.7-0.9"
    } else if score >= 0.5 {
        "0.5-0.7"
    } else {
        "0.0-0.5"
    }
}

fn stats(count: u64, os: Option<&str>) {
    let mut raw_buckets: BTreeMap<&str, u64> = BTreeMap::new();
    let mut raw_sum = 0.0f64;
    let mut raw_rejected = 0u64;
    let mut raw_os: BTreeMap<String, u64> = BTreeMap::new();
    let mut accepted_scores: Vec<f64> = Vec::new();
    let mut accepted_failures = 0u64;
    let mut accepted_os: BTreeMap<String, u64> = BTreeMap::new();
    let mut memory_counts: BTreeMap<u32, u64> = BTreeMap::new();
    let mut concurrency_counts: BTreeMap<u32, u64> = BTreeMap::new();
    let mut speech_counts: BTreeMap<usize, u64> = BTreeMap::new();
    let mut plugin_counts: BTreeMap<usize, u64> = BTreeMap::new();
    let mut battery_charging = 0u64;
    for seed in 0..count {
        let raw = DeviceProfile::raw_sample(seed, os).expect("raw sample");
        let score = raw.coherence_score;
        *raw_buckets.entry(bucket(score)).or_insert(0) += 1;
        raw_sum += score;
        if score < MIN_COHERENCE_SCORE {
            raw_rejected += 1;
        }
        *raw_os.entry(raw.os.clone()).or_insert(0) += 1;
        match DeviceProfile::from_seed(seed, os) {
            Ok(profile) => {
                accepted_scores.push(profile.coherence_score);
                *accepted_os.entry(profile.os.clone()).or_insert(0) += 1;
                *memory_counts.entry(profile.device_memory).or_insert(0) += 1;
                *concurrency_counts
                    .entry(profile.hw_concurrency)
                    .or_insert(0) += 1;
                *speech_counts
                    .entry(profile.speech_voices.len())
                    .or_insert(0) += 1;
                *plugin_counts.entry(profile.plugins.len()).or_insert(0) += 1;
                if profile.battery.charging {
                    battery_charging += 1;
                }
            }
            Err(_) => accepted_failures += 1,
        }
    }
    accepted_scores.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let percentile = |p: f64| -> f64 {
        if accepted_scores.is_empty() {
            return 0.0;
        }
        let index = ((accepted_scores.len() - 1) as f64 * p).round() as usize;
        accepted_scores[index]
    };
    let report = serde_json::json!({
        "samples": count,
        "raw_sampler": {
            "rejected_below_min": raw_rejected,
            "rejection_rate": raw_rejected as f64 / count as f64,
            "mean_coherence_score": raw_sum / count as f64,
            "coherence_buckets": raw_buckets,
            "os_distribution": raw_os,
        },
        "accepted_sampler": {
            "accepted": accepted_scores.len(),
            "rejected": accepted_failures,
            "rejection_rate": accepted_failures as f64 / count as f64,
            "min_coherence_score": accepted_scores.first().copied().unwrap_or(0.0),
            "p50_coherence_score": percentile(0.5),
            "p95_coherence_score": percentile(0.95),
            "max_coherence_score": accepted_scores.last().copied().unwrap_or(0.0),
            "os_distribution": accepted_os,
            "device_memory": memory_counts,
            "hardware_concurrency": concurrency_counts,
            "plugin_count": plugin_counts,
            "speech_voice_count": speech_counts,
            "battery_charging": battery_charging,
        },
    });
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mut seed: Option<u64> = None;
    let mut os: Option<String> = None;
    let mut format = "native".to_string();
    let mut pretty = false;
    let mut stats_count: Option<u64> = None;
    let mut wire_claim = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => {
                i += 1;
                let Some(value) = args.get(i) else { usage() };
                seed = Some(value.parse::<u64>().unwrap_or_else(|_| usage()));
            }
            "--os" => {
                i += 1;
                os = args.get(i).cloned();
                if os.is_none() {
                    usage();
                }
            }
            "--format" => {
                i += 1;
                format = args.get(i).cloned().unwrap_or_else(|| usage());
            }
            "--stats" => {
                i += 1;
                let Some(value) = args.get(i) else { usage() };
                stats_count = Some(value.parse::<u64>().unwrap_or_else(|_| usage()));
            }
            "--pretty" => pretty = true,
            "--wire-claim" => wire_claim = true,
            "-h" | "--help" => usage(),
            other => {
                eprintln!("unknown argument {other}");
                usage();
            }
        }
        i += 1;
    }
    if let Some(count) = stats_count {
        stats(count, os.as_deref());
        return;
    }
    let Some(seed) = seed else { usage() };
    let profile = match DeviceProfile::from_seed(seed, os.as_deref()) {
        Ok(profile) => profile,
        Err(err) => {
            eprintln!("device-profile: {err}");
            std::process::exit(1);
        }
    };
    if wire_claim {
        let claim: WireClaim = device_profile::wire_claim(&profile);
        let value = serde_json::json!({
            "seed": seed,
            "chrome_major": claim.chrome_major,
            "user_agent": claim.user_agent,
            "hints": claim.hints,
        });
        println!("{}", serde_json::to_string(&value).unwrap());
        return;
    }
    let payload = match format.as_str() {
        "native" => {
            if pretty {
                profile.to_pretty_json()
            } else {
                profile.to_json()
            }
        }
        "compat" => profile.to_compat_json(),
        other => {
            eprintln!("unknown --format {other}");
            std::process::exit(2);
        }
    };
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    let _ = writeln!(lock, "{payload}");
}
