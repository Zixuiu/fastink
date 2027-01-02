//! L2 performance baseline over a real fastink-engine (Obscura) binary and
//! local fixtures: per-action latency percentiles, snapshot cost against
//! element count, concurrent-session throughput and engine PSS.
//!
//! Run:
//!   OBSCURA_ALLOW_PRIVATE_NETWORK=1 \
//!   FASTINK_OBSCURA_BIN=/root/work/rel/obscura \
//!     cargo test --release --locked --bin fastink-engine control::perf_bench \
//!       -- --ignored --nocapture --test-threads=1
//!
//! `FASTINK_PERF_ITERS` sets the per-action sample count (minimum 20, default
//! 25). `FASTINK_PERF_OUT` sets the result JSON path; the default is
//! `bench/perf/baseline-<date>-<host>.json` under the repository root.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};
use tokio::net::TcpListener;
use tokio::sync::Barrier;

use super::Locator;
use crate::worker::engine::Launched;
use crate::worker::page::{Page, PageContext};
use crate::worker::page_ops::{self as ops, Seed};

const MIN_ITERS: usize = 20;
const DEFAULT_ITERS: usize = 25;
const ROUNDS: usize = 30;
const SEQ_PAIRS: usize = 8;

const ACTION_NAMES: [&str; 8] = [
    "navigate",
    "snapshot",
    "click",
    "fill",
    "type_text",
    "press_key",
    "scroll",
    "screenshot",
];

const SMALL_HTML: &str = r#"<!doctype html><html><head><title>Perf Small</title>
<style>body{margin:0;font:16px sans-serif}button{display:block;width:180px;height:40px}
input{display:block;width:240px;height:32px}#pad{height:2600px}</style></head><body>
<h1 id="title">Perf Benchmark</h1>
<button id="go">Go</button>
<div id="out">0</div>
<input id="name" placeholder="name">
<button id="remove">Remove Me</button>
<div id="keys">0</div>
<div id="pad"></div>
<script>
let clicks = 0;
document.getElementById('go').addEventListener('click', () => {
  clicks += 1;
  document.getElementById('out').textContent = String(clicks);
});
window.addEventListener('keydown', () => {
  document.getElementById('keys').textContent = String(Number(document.getElementById('keys').textContent) + 1);
});
</script></body></html>"#;

const SEQ_HTML: &str = r#"<!doctype html><html><head><title>Perf Sequence</title>
<style>body{margin:0;font:16px sans-serif}input{display:block;width:240px;height:32px}
button{display:block;width:180px;height:40px}</style></head><body>
<h1>Perf Sequence</h1>
<input id="val" placeholder="value">
<button id="set">Set</button>
<div id="log"></div>
<div id="tall" style="height:2600px"></div>
<script>
window.__log = [];
document.getElementById('set').addEventListener('click', () => {
  window.__log.push(document.getElementById('val').value);
  document.getElementById('log').textContent = window.__log.join(',');
});
</script></body></html>"#;

/// A fixture with the same control ids as `SMALL_HTML` plus `LARGE_ELEMENTS`
/// interactive elements, so snapshot cost can be compared by element scale.
const LARGE_ELEMENTS: usize = 400;

fn large_html() -> String {
    let mut body = String::from(
        r#"<!doctype html><html><head><title>Perf Large</title>
<style>body{margin:0;font:16px sans-serif}button{display:block;width:180px;height:32px}
input{display:block;width:240px;height:28px}</style></head><body>
<h1 id="title">Perf Large</h1>
<button id="go">Go</button>
<div id="out">0</div>
<input id="name" placeholder="name">
<button id="remove">Remove Me</button>
<div id="keys">0</div>
<div id="pad" style="height:2600px"></div>
"#,
    );
    for index in 0..LARGE_ELEMENTS {
        match index % 4 {
            0 => body.push_str(&format!(
                "<button id=\"b{index}\" class=\"item\">Button {index}</button>\n"
            )),
            1 => body.push_str(&format!(
                "<input id=\"i{index}\" class=\"item\" placeholder=\"field {index}\">\n"
            )),
            2 => body.push_str(&format!(
                "<a id=\"a{index}\" href=\"#link-{index}\" class=\"item\">Link {index}</a>\n"
            )),
            _ => body.push_str(&format!(
                "<div id=\"d{index}\" class=\"item\"><span>Row {index}</span></div>\n"
            )),
        }
    }
    body.push_str(
        r#"<script>
let clicks = 0;
document.getElementById('go').addEventListener('click', () => {
  clicks += 1;
  document.getElementById('out').textContent = String(clicks);
});
window.addEventListener('keydown', () => {
  document.getElementById('keys').textContent = String(Number(document.getElementById('keys').textContent) + 1);
});
</script></body></html>"#,
    );
    body
}

fn percentile(values: &[f64], fraction: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut ordered = values.to_vec();
    ordered.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let index = ((fraction * ordered.len() as f64).ceil() as usize)
        .saturating_sub(1)
        .min(ordered.len() - 1);
    ordered[index]
}

fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut ordered = values.to_vec();
    ordered.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mid = ordered.len() / 2;
    if ordered.len() % 2 == 0 {
        (ordered[mid - 1] + ordered[mid]) / 2.0
    } else {
        ordered[mid]
    }
}

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn summary(values: &[f64]) -> Value {
    let mean = if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    };
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    json!({
        "n": values.len(),
        "p50": round3(percentile(values, 0.50)),
        "p95": round3(percentile(values, 0.95)),
        "p99": round3(percentile(values, 0.99)),
        "mean": round3(mean),
        "min": round3(if values.is_empty() { 0.0 } else { min }),
        "max": round3(if values.is_empty() { 0.0 } else { max }),
    })
}

fn engine_binary() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("FASTINK_OBSCURA_BIN") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    [
        "/root/bin/obscura",
        "/opt/obscura/obscura",
        "/root/work/rel/obscura",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|path| path.is_file())
}

fn tree_pss_mib(root: u32) -> f64 {
    let mut total = 0.0;
    let mut queue = vec![root];
    while let Some(pid) = queue.pop() {
        if let Ok(text) = fs::read_to_string(format!("/proc/{pid}/smaps_rollup")) {
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("Pss:") {
                    if let Some(kib) = rest
                        .split_whitespace()
                        .next()
                        .and_then(|value| value.parse::<f64>().ok())
                    {
                        total += kib / 1024.0;
                    }
                    break;
                }
            }
        }
        if let Ok(text) = fs::read_to_string(format!("/proc/{pid}/task/{pid}/children")) {
            for child in text.split_whitespace() {
                if let Ok(child_pid) = child.parse::<u32>() {
                    queue.push(child_pid);
                }
            }
        }
    }
    (total * 10.0).round() / 10.0
}

struct PssTracker {
    pid: u32,
    peak: f64,
}

impl PssTracker {
    fn new(pid: u32) -> Self {
        Self { pid, peak: 0.0 }
    }

    fn sample(&mut self) -> f64 {
        let value = tree_pss_mib(self.pid);
        if value > self.peak {
            self.peak = value;
        }
        value
    }
}

fn civil_date(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    format!("{year:04}-{month:02}-{day:02}")
}

fn iso_utc(unix_secs: u64) -> String {
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        civil_date(unix_secs),
        (unix_secs / 3_600) % 24,
        (unix_secs / 60) % 60,
        unix_secs % 60
    )
}

fn read_trimmed(path: &str) -> String {
    fs::read_to_string(path)
        .map(|text| text.trim().to_string())
        .unwrap_or_default()
}

fn machine_info() -> Value {
    let hostname = read_trimmed("/proc/sys/kernel/hostname");
    let kernel = read_trimmed("/proc/sys/kernel/osrelease");
    let loadavg = read_trimmed("/proc/loadavg");
    let os = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|text| {
            text.lines()
                .find(|line| line.starts_with("PRETTY_NAME="))
                .map(|line| {
                    line.trim_start_matches("PRETTY_NAME=")
                        .trim_matches('"')
                        .to_string()
                })
        })
        .unwrap_or_default();
    let cpu_count = fs::read_to_string("/proc/cpuinfo")
        .map(|text| {
            text.lines()
                .filter(|line| line.starts_with("processor"))
                .count()
        })
        .unwrap_or(0);
    let memory_total_mib = fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|text| {
            text.lines()
                .find(|line| line.starts_with("MemTotal:"))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|value| value.parse::<f64>().ok())
        })
        .map(|kib| (kib / 1024.0).round())
        .unwrap_or(0.0);
    json!({
        "hostname": hostname,
        "cpu_count": cpu_count,
        "os": os,
        "kernel": kernel,
        "loadavg": loadavg,
        "memory_total_mib": memory_total_mib,
    })
}

fn engine_version(binary: &std::path::Path) -> String {
    std::process::Command::new(binary)
        .arg("--version")
        .output()
        .ok()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_default()
}

async fn serve_fixture() -> (String, tokio::task::JoinHandle<()>) {
    let large = large_html();
    let app = Router::new()
        .route(
            "/control",
            get(|| async {
                (
                    [(axum::http::header::CONTENT_TYPE, "text/html")],
                    SMALL_HTML,
                )
            }),
        )
        .route(
            "/seq",
            get(|| async { ([(axum::http::header::CONTENT_TYPE, "text/html")], SEQ_HTML) }),
        )
        .route(
            "/large",
            get(move || {
                let html = large.clone();
                async move { ([(axum::http::header::CONTENT_TYPE, "text/html")], html) }
            }),
        );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), task)
}

fn selector(selector: &str) -> Locator {
    Locator {
        selector: Some(selector.to_string()),
        ref_id: None,
        x: None,
        y: None,
    }
}

fn require(result: crate::control::ActionResult, label: &str) -> Value {
    assert!(
        result.ok,
        "{label} failed: {}",
        result.reason.unwrap_or_default()
    );
    result.data
}

async fn measure_action_latency(
    page: &Page,
    session: &str,
    base: &str,
    iters: usize,
    seed: &Seed,
    pss: &mut PssTracker,
) -> Value {
    let control = format!("{base}/control");
    let mut results = serde_json::Map::new();

    // navigate
    require(
        ops::navigate(page, session, &control, Duration::from_secs(10), seed).await,
        "warmup navigate",
    );
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let started = Instant::now();
        let result = ops::navigate(page, session, &control, Duration::from_secs(10), seed).await;
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        require(result, "navigate");
        samples.push(elapsed);
        pss.sample();
    }
    results.insert("navigate".into(), summary(&samples));

    // snapshot
    require(ops::snapshot(page, session).await, "warmup snapshot");
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let started = Instant::now();
        let result = ops::snapshot(page, session).await;
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        require(result, "snapshot");
        samples.push(elapsed);
        pss.sample();
    }
    results.insert("snapshot".into(), summary(&samples));

    // click
    require(
        ops::click(page, session, &selector("#go"), seed).await,
        "warmup click",
    );
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let started = Instant::now();
        let result = ops::click(page, session, &selector("#go"), seed).await;
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        require(result, "click");
        samples.push(elapsed);
        pss.sample();
    }
    results.insert("click".into(), summary(&samples));

    // fill
    require(
        ops::fill(page, session, &selector("#name"), "alice", seed).await,
        "warmup fill",
    );
    let mut samples = Vec::with_capacity(iters);
    for index in 0..iters {
        let started = Instant::now();
        let result = ops::fill(
            page,
            session,
            &selector("#name"),
            &format!("alice-{index}"),
            seed,
        )
        .await;
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        require(result, "fill");
        samples.push(elapsed);
        pss.sample();
    }
    results.insert("fill".into(), summary(&samples));

    // type_text (an editable field has to be focused first, outside the timed window)
    let focus_script = "(() => { const el = document.getElementById('name'); el.focus(); \
        el.setSelectionRange(el.value.length, el.value.length); return 'ok'; })()";
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        page.evaluate(focus_script).await.expect("focus field");
        let started = Instant::now();
        let result = ops::type_text(page, session, "x", seed).await;
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        require(result, "type_text");
        samples.push(elapsed);
        pss.sample();
    }
    results.insert("type_text".into(), summary(&samples));

    // press_key
    require(
        ops::press_key(page, session, "Enter", seed).await,
        "warmup press_key",
    );
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let started = Instant::now();
        let result = ops::press_key(page, session, "Enter", seed).await;
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        require(result, "press_key");
        samples.push(elapsed);
        pss.sample();
    }
    results.insert("press_key".into(), summary(&samples));

    // scroll
    page.evaluate("window.scrollTo(0, 0)")
        .await
        .expect("reset scroll");
    require(ops::scroll(page, session, 400, seed).await, "warmup scroll");
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        page.evaluate("window.scrollTo(0, 0)")
            .await
            .expect("reset scroll");
        let started = Instant::now();
        let result = ops::scroll(page, session, 400, seed).await;
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        require(result, "scroll");
        samples.push(elapsed);
        pss.sample();
    }
    results.insert("scroll".into(), summary(&samples));

    // screenshot
    require(
        ops::screenshot(page, session, false).await,
        "warmup screenshot",
    );
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let started = Instant::now();
        let result = ops::screenshot(page, session, false).await;
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        require(result, "screenshot");
        samples.push(elapsed);
        pss.sample();
    }
    results.insert("screenshot".into(), summary(&samples));

    Value::Object(results)
}

fn ref_count(snapshot: &Value) -> usize {
    snapshot
        .get("refs")
        .and_then(Value::as_object)
        .map(|refs| refs.len())
        .unwrap_or(0)
}

async fn measure_snapshot_scale(
    page: &Page,
    session: &str,
    base: &str,
    iters: usize,
    seed: &Seed,
    pss: &mut PssTracker,
) -> Value {
    let mut phases = serde_json::Map::new();
    for (label, path) in [("small", "/control"), ("large", "/large")] {
        let url = format!("{base}{path}");
        require(
            ops::navigate(page, session, &url, Duration::from_secs(10), seed).await,
            "snapshot scale navigate",
        );
        require(ops::snapshot(page, session).await, "snapshot warmup");
        let mut samples = Vec::with_capacity(iters);
        let mut elements = 0usize;
        for _ in 0..iters {
            let started = Instant::now();
            let result = ops::snapshot(page, session).await;
            let elapsed = started.elapsed().as_secs_f64() * 1000.0;
            let data = require(result, "snapshot scale");
            samples.push(elapsed);
            elements = elements.max(ref_count(&data));
            pss.sample();
        }
        let mut stats = summary(&samples);
        if let Some(map) = stats.as_object_mut() {
            map.insert("elements".into(), json!(elements));
        }
        phases.insert(label.into(), stats);
    }
    let small_p50 = phases
        .get("small")
        .and_then(|value| value.get("p50"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let large_p50 = phases
        .get("large")
        .and_then(|value| value.get("p50"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    phases.insert(
        "p50_ratio".into(),
        json!(if small_p50 > 0.0 {
            round3(large_p50 / small_p50)
        } else {
            0.0
        }),
    );
    Value::Object(phases)
}

async fn measure_throughput(
    cdp: &crate::worker::cdp::Cdp,
    base: &str,
    sessions: usize,
    seed: &Seed,
    pss: &mut PssTracker,
) -> Value {
    let url = format!("{base}/seq");
    let mut contexts = Vec::with_capacity(sessions);
    let mut pages = Vec::with_capacity(sessions);
    for _ in 0..sessions {
        let context = PageContext::new(cdp).await.expect("throughput context");
        let page = context.new_page().await.expect("throughput page");
        require(
            ops::navigate(&page, "perf-thr", &url, Duration::from_secs(10), seed).await,
            "throughput navigate",
        );
        require(
            ops::fill(&page, "perf-thr", &selector("#val"), "warm", seed).await,
            "throughput warmup fill",
        );
        require(
            ops::click(&page, "perf-thr", &selector("#set"), seed).await,
            "throughput warmup click",
        );
        page.evaluate("window.__log = []; document.getElementById('log').textContent = ''")
            .await
            .expect("reset log");
        contexts.push(context);
        pages.push(page);
    }
    let barrier = Arc::new(Barrier::new(sessions + 1));
    let mut handles = Vec::with_capacity(sessions);
    for (index, page) in pages.iter().enumerate() {
        let page = page.clone();
        let barrier = Arc::clone(&barrier);
        let session = format!("perf-t{index}");
        let task_seed = Seed::new(11 + index as u64);
        handles.push(tokio::spawn(async move {
            barrier.wait().await;
            for round in 0..SEQ_PAIRS {
                require(
                    ops::fill(
                        &page,
                        &session,
                        &selector("#val"),
                        &format!("v-{index}-{round}"),
                        &task_seed,
                    )
                    .await,
                    "throughput fill",
                );
                require(
                    ops::click(&page, &session, &selector("#set"), &task_seed).await,
                    "throughput click",
                );
            }
        }));
    }
    barrier.wait().await;
    let started = Instant::now();
    for handle in handles {
        handle.await.expect("throughput task");
    }
    let elapsed_s = started.elapsed().as_secs_f64();
    pss.sample();
    let actions = SEQ_PAIRS * 2 * sessions;
    for (index, page) in pages.iter().enumerate() {
        let log = page
            .evaluate("window.__log")
            .await
            .expect("read session log");
        let entries = log.as_array().cloned().unwrap_or_default();
        assert_eq!(
            entries.len(),
            SEQ_PAIRS,
            "session {index} logged {} values",
            entries.len()
        );
        for (round, entry) in entries.iter().enumerate() {
            assert_eq!(
                entry.as_str(),
                Some(format!("v-{index}-{round}").as_str()),
                "session {index} log crossed"
            );
        }
    }
    for (page, context) in pages.iter().zip(contexts.iter()) {
        page.close().await;
        context.close().await;
    }
    json!({
        "sessions": sessions,
        "actions_per_session": SEQ_PAIRS * 2,
        "total_actions": actions,
        "elapsed_ms": round3(elapsed_s * 1000.0),
        "actions_per_sec": round3(actions as f64 / elapsed_s.max(f64::MIN_POSITIVE)),
    })
}

async fn measure_memory_rounds(
    page: &Page,
    session: &str,
    base: &str,
    seed: &Seed,
    pss: &mut PssTracker,
    baseline_mib: f64,
) -> Value {
    let control = format!("{base}/control");
    let mut samples = Vec::with_capacity(ROUNDS);
    let mut failures = 0u32;
    for round in 0..ROUNDS {
        let steps = [
            ops::navigate(page, session, &control, Duration::from_secs(10), seed)
                .await
                .ok,
            ops::snapshot(page, session).await.ok,
            ops::click(page, session, &selector("#go"), seed).await.ok,
            ops::fill(
                page,
                session,
                &selector("#name"),
                &format!("round-{round}"),
                seed,
            )
            .await
            .ok,
            ops::type_text(page, session, "x", seed).await.ok,
            ops::press_key(page, session, "Enter", seed).await.ok,
            ops::scroll(page, session, 400, seed).await.ok,
            ops::screenshot(page, session, false).await.ok,
        ];
        if steps.iter().any(|ok| !ok) {
            failures += 1;
        }
        samples.push(pss.sample());
    }
    assert_eq!(failures, 0, "some baseline rounds failed");
    let steady = median(&samples);
    let steady_p95 = percentile(&samples, 0.95);
    let third = ROUNDS / 3;
    let first_third = percentile(&samples[..third], 0.95);
    let last_third = percentile(&samples[ROUNDS - third..], 0.95);
    json!({
        "rounds": ROUNDS,
        "actions_per_round": ACTION_NAMES.len(),
        "baseline_mib": round3(baseline_mib),
        "peak_mib": round3(pss.peak),
        "steady_median_mib": round3(steady),
        "steady_p95_mib": round3(steady_p95),
        "first_third_p95_mib": round3(first_third),
        "last_third_p95_mib": round3(last_third),
        "growth_mib": round3(last_third - first_third),
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs a real fastink engine binary; run with --ignored"]
async fn l2_perf_benchmark() {
    let Some(binary) = engine_binary() else {
        eprintln!("skipping perf benchmark: no engine binary found");
        return;
    };
    let iters = std::env::var("FASTINK_PERF_ITERS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(DEFAULT_ITERS)
        .max(MIN_ITERS);
    let (base, server) = serve_fixture().await;
    let launched = Launched::launch_obscura(&binary, 1, false)
        .await
        .expect("launch engine");
    let engine_pid = launched.pid;
    let cdp = launched.cdps[0].clone();
    let seed = Seed::new(11);
    let mut pss = PssTracker::new(engine_pid);
    let baseline_pss = pss.sample();
    eprintln!("MEASURED perf_baseline_pss_mib={baseline_pss:.1}");

    let context = PageContext::new(&cdp).await.expect("browser context");
    let page = context.new_page().await.expect("page");
    require(
        ops::navigate(
            &page,
            "perf",
            &format!("{base}/control"),
            Duration::from_secs(10),
            &seed,
        )
        .await,
        "initial navigate",
    );

    let action_latency = measure_action_latency(&page, "perf", &base, iters, &seed, &mut pss).await;
    let snapshot_scale = measure_snapshot_scale(&page, "perf", &base, iters, &seed, &mut pss).await;
    page.close().await;
    context.close().await;

    let mut throughput = Vec::new();
    for sessions in [1usize, 2, 4] {
        throughput.push(measure_throughput(&cdp, &base, sessions, &seed, &mut pss).await);
    }

    let mem_context = PageContext::new(&cdp).await.expect("memory context");
    let mem_page = mem_context.new_page().await.expect("memory page");
    let memory =
        measure_memory_rounds(&mem_page, "perf-mem", &base, &seed, &mut pss, baseline_pss).await;
    mem_page.close().await;
    mem_context.close().await;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let date = civil_date(now);
    let machine = machine_info();
    let hostname = machine
        .get("hostname")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string();
    let report = json!({
        "date": date,
        "timestamp_utc": iso_utc(now),
        "machine": machine,
        "engine": {
            "binary": binary.display().to_string(),
            "version": engine_version(&binary),
        },
        "iterations": iters,
        "action_latency_ms": action_latency,
        "snapshot_scale": snapshot_scale,
        "throughput": throughput,
        "memory_pss_mib": memory,
    });

    let out_path = std::env::var("FASTINK_PERF_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("bench")
                .join("perf")
                .join(format!("baseline-{date}-{hostname}.json"))
        });
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).expect("create bench output directory");
    }
    fs::write(
        &out_path,
        serde_json::to_string_pretty(&report).unwrap() + "\n",
    )
    .expect("write perf baseline json");
    eprintln!("MEASURED perf_json_path={}", out_path.display());

    for name in ACTION_NAMES {
        if let Some(stats) = action_latency.get(name) {
            eprintln!(
                "MEASURED perf_action name={name} n={} p50_ms={} p95_ms={} p99_ms={}",
                stats["n"], stats["p50"], stats["p95"], stats["p99"]
            );
        }
    }
    eprintln!(
        "MEASURED perf_snapshot_scale small_p50_ms={} large_p50_ms={} ratio={} small_elements={} large_elements={}",
        snapshot_scale["small"]["p50"],
        snapshot_scale["large"]["p50"],
        snapshot_scale["p50_ratio"],
        snapshot_scale["small"]["elements"],
        snapshot_scale["large"]["elements"]
    );
    for entry in &throughput {
        eprintln!(
            "MEASURED perf_throughput sessions={} total_actions={} elapsed_ms={} actions_per_sec={}",
            entry["sessions"], entry["total_actions"], entry["elapsed_ms"], entry["actions_per_sec"]
        );
    }
    eprintln!(
        "MEASURED perf_memory baseline_mib={} peak_mib={} steady_median_mib={} steady_p95_mib={} growth_mib={}",
        memory["baseline_mib"],
        memory["peak_mib"],
        memory["steady_median_mib"],
        memory["steady_p95_mib"],
        memory["growth_mib"]
    );

    launched.close().await;
    server.abort();
}
