//! L2 stability and performance acceptance over a real fastink-engine
//! (Obscura) binary and local fixtures. No mocked page state: every action
//! goes through CDP input/evaluate on a real page.
//!
//! Run:
//!   FASTINK_OBSCURA_BIN=/root/work/rel/obscura \
//!     cargo test --release control::acceptance -- --ignored --nocapture
//!
//! Memory is reported as PSS in MiB from `/proc/<pid>/smaps_rollup` over the
//! engine process tree (the same source `smem` and `memory_pss.py` read), and
//! judged against the existing gate: steady p95 <= 110 MiB, peak <= 110 MiB.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};
use tokio::net::TcpListener;

use super::wait::{CancelToken, SelectorState, WaitError, WaitUntil};
use crate::agent::locator::Locator;
use crate::agent::recovery::FailureKind;
use crate::agent::{Action, ActionEngine};
use crate::worker::engine::Launched;
use crate::worker::page::{Page, PageContext};
use crate::worker::runtime::TargetPage;

const STEADY_GATE_MIB: f64 = 110.0;
const PEAK_GATE_MIB: f64 = 110.0;
const GROWTH_GATE_MIB: f64 = 10.0;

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
    .find(|path| Path::new(path).is_file())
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
                        .and_then(|v| v.parse::<f64>().ok())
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

const CONTROL_HTML: &str = r#"<!doctype html><html><head><title>L2 Control</title>
<style>body{margin:0;font:16px sans-serif}button{display:block;width:180px;height:40px}
input{display:block;width:240px;height:32px}#pad{height:2600px}</style></head><body>
<h1 id="title">L2 Acceptance</h1>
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

const CONC_HTML: &str = r#"<!doctype html><html><head><title>{{TITLE}}</title>
<style>body{margin:0;font:16px sans-serif}input{display:block;width:240px;height:32px}
button{display:block;width:180px;height:40px}</style></head><body>
<h1>{{TITLE}}</h1>
<input id="val" placeholder="value">
<button id="set">Set</button>
<div id="log"></div>
<div id="tall" style="height:2600px"></div>
<script>
window.__log = [];
document.getElementById('set').addEventListener('click', () => {
  const value = document.getElementById('val').value;
  window.__log.push(value);
  document.getElementById('log').textContent = window.__log.join(',');
});
</script></body></html>"#;

fn page_html(title: &str) -> String {
    CONC_HTML.replace("{{TITLE}}", title)
}

async fn serve_fixture() -> (String, tokio::task::JoinHandle<()>) {
    let page_a = page_html("Page A");
    let page_b = page_html("Page B");
    let isolation = page_html("Isolation Page");
    let app = Router::new()
        .route(
            "/control",
            get(|| async {
                (
                    [(axum::http::header::CONTENT_TYPE, "text/html")],
                    CONTROL_HTML,
                )
            }),
        )
        .route(
            "/a",
            get(move || {
                let html = page_a.clone();
                async move { ([(axum::http::header::CONTENT_TYPE, "text/html")], html) }
            }),
        )
        .route(
            "/b",
            get(move || {
                let html = page_b.clone();
                async move { ([(axum::http::header::CONTENT_TYPE, "text/html")], html) }
            }),
        )
        .route(
            "/isolation",
            get(move || {
                let html = isolation.clone();
                async move { ([(axum::http::header::CONTENT_TYPE, "text/html")], html) }
            }),
        )
        .route(
            "/slow",
            get(|| async {
                tokio::time::sleep(Duration::from_secs(2)).await;
                (
                    [(axum::http::header::CONTENT_TYPE, "text/html")],
                    "<html><title>Slow</title><body>slow</body></html>",
                )
            }),
        );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), task)
}

fn engine_engine(page: &Page) -> ActionEngine {
    ActionEngine::new(Arc::new(TargetPage::cdp(page.clone())))
}

fn parse_action(value: Value) -> Action {
    serde_json::from_value(value).expect("valid action")
}

async fn evaluate_json(page: &Page, expression: &str) -> Value {
    page.evaluate(expression).await.expect("evaluate")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs a real fastink engine binary; run with --ignored"]
async fn l2_stability_and_performance_acceptance() {
    let Some(binary) = engine_binary() else {
        eprintln!("skipping L2 acceptance: no engine binary found");
        return;
    };
    let (base, server) = serve_fixture().await;
    let launched = Launched::launch_obscura(&binary, 1, false)
        .await
        .expect("launch engine");
    let engine_pid = launched.pid;
    let cdp = launched.cdps[0].clone();
    let cancel = CancelToken::new();

    let baseline_pss = tree_pss_mib(engine_pid);
    eprintln!("MEASURED engine_baseline_pss_mib={baseline_pss:.1}");

    // ---------------------------------------------------------- 8 actions
    let context = PageContext::new(&cdp).await.expect("browser context");
    let page = context.new_page().await.expect("page");
    let engine = engine_engine(&page);

    let started = Instant::now();
    let nav = page
        .navigate(
            &format!("{base}/control"),
            WaitUntil::Load,
            Duration::from_secs(10),
            &cancel,
        )
        .await
        .expect("navigate");
    assert_eq!(nav.status, 200);
    let navigate_ms = started.elapsed().as_millis() as u64;

    let started = Instant::now();
    let snapshot = page.aria_snapshot().await.expect("snapshot");
    assert!(snapshot.contains("L2 Acceptance"), "snapshot: {snapshot}");
    let refs = page.refs().await.expect("refs");
    assert!(refs.get("e1").is_some(), "refs: {refs}");
    let snapshot_ms = started.elapsed().as_millis() as u64;

    let started = Instant::now();
    engine
        .execute(&Action::Click(
            serde_json::from_value(json!({"locator": "#go"})).unwrap(),
        ))
        .await
        .expect("click #go");
    let out = evaluate_json(&page, "document.getElementById('out').textContent").await;
    assert_eq!(out, json!("1"), "click did not reach the page: {out}");
    let click_ms = started.elapsed().as_millis() as u64;

    let started = Instant::now();
    engine
        .execute(&parse_action(
            json!({"action": "fill", "locator": "#name", "value": "alice"}),
        ))
        .await
        .expect("fill #name");
    let filled = evaluate_json(&page, "document.getElementById('name').value").await;
    assert_eq!(filled, json!("alice"));
    let fill_ms = started.elapsed().as_millis() as u64;

    let started = Instant::now();
    engine
        .execute(&parse_action(
            json!({"action": "type", "locator": "#name", "text": "!"}),
        ))
        .await
        .expect("type text");
    let typed = evaluate_json(&page, "document.getElementById('name').value").await;
    assert_eq!(typed, json!("alice!"));
    let type_ms = started.elapsed().as_millis() as u64;

    let started = Instant::now();
    engine
        .execute(&parse_action(json!({"action": "press", "key": "Enter"})))
        .await
        .expect("press key");
    let keys = evaluate_json(&page, "document.getElementById('keys').textContent").await;
    assert!(
        keys.as_str()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0)
            >= 1,
        "press key did not reach the page: {keys}"
    );
    let press_ms = started.elapsed().as_millis() as u64;

    let started = Instant::now();
    engine
        .execute(&parse_action(json!({"action": "scroll", "delta_y": 500})))
        .await
        .expect("scroll");
    let scroll_y = evaluate_json(&page, "window.scrollY")
        .await
        .as_f64()
        .unwrap_or(0.0);
    assert!(scroll_y > 0.0, "scroll did not move: {scroll_y}");
    page.scroll_to(0.0, 0.0).await.expect("scroll to top");
    let scroll_ms = started.elapsed().as_millis() as u64;

    let started = Instant::now();
    let viewport = page
        .screenshot_viewport()
        .await
        .expect("viewport screenshot");
    assert!(viewport.bytes.len() > 1000);
    assert_eq!(&viewport.bytes[..4], b"\x89PNG");
    let screenshot_ms = started.elapsed().as_millis() as u64;
    eprintln!(
        "MEASURED actions8 navigate_ms={navigate_ms} snapshot_ms={snapshot_ms} click_ms={click_ms} fill_ms={fill_ms} type_text_ms={type_ms} press_key_ms={press_ms} scroll_ms={scroll_ms} screenshot_ms={screenshot_ms} viewport_png_bytes={}",
        viewport.bytes.len()
    );

    // ------------------------------------------- element missing + timeouts
    let started = Instant::now();
    let missing = engine
        .execute(&Action::Click(
            serde_json::from_value(json!({"locator": "#does-not-exist", "timeout_ms": 300}))
                .unwrap(),
        ))
        .await
        .expect_err("missing element must fail");
    let missing_elapsed = started.elapsed().as_millis() as u64;
    assert_eq!(missing.kind, FailureKind::Missing, "{missing:?}");
    assert!(missing.message.contains("not found"), "{}", missing.message);
    assert!(
        (250..1500).contains(&missing_elapsed),
        "missing element should stop at its timeout, took {missing_elapsed}ms"
    );
    eprintln!(
        "MEASURED missing_element kind={:?} elapsed_ms={missing_elapsed} message={}",
        missing.kind, missing.message
    );

    let started = Instant::now();
    let slow = page
        .navigate(
            &format!("{base}/slow"),
            WaitUntil::Load,
            Duration::from_millis(300),
            &cancel,
        )
        .await;
    let slow_elapsed = started.elapsed().as_millis() as u64;
    assert!(slow.is_err(), "slow navigation should time out");
    let slow_text = match &slow {
        Err(error) => format!("{error}"),
        Ok(_) => panic!("slow navigation should time out"),
    };
    assert!(
        slow_text.contains("Timeout"),
        "expected a timeout error, got {slow_text}"
    );
    assert!(
        slow_elapsed < 2000,
        "navigation timeout overshoot: {slow_elapsed}ms"
    );
    let wait_timeout = page
        .wait_for_selector(
            "#never",
            SelectorState::Present,
            Duration::from_millis(250),
            &cancel,
        )
        .await;
    assert!(matches!(wait_timeout, Err(WaitError::Timeout { .. })));
    eprintln!("MEASURED navigation_timeout elapsed_ms={slow_elapsed} error={slow_text}");

    // ----------------------------------------------------- stale refs
    page.navigate(
        &format!("{base}/control"),
        WaitUntil::Load,
        Duration::from_secs(10),
        &cancel,
    )
    .await
    .expect("navigate back");
    let refs = page.refs().await.expect("refs");
    let remove_ref = refs
        .as_object()
        .and_then(|map| {
            map.iter().find_map(|(id, entry)| {
                (entry.get("name").and_then(Value::as_str) == Some("Remove Me")).then(|| id.clone())
            })
        })
        .expect("Remove Me ref");
    let keep_ref = refs
        .as_object()
        .and_then(|map| {
            map.iter().find_map(|(id, entry)| {
                (entry.get("name").and_then(Value::as_str) == Some("Go")).then(|| id.clone())
            })
        })
        .expect("Go ref");
    // A live ref works before the element disappears.
    engine
        .execute(&Action::Click(
            serde_json::from_value(json!({"locator": format!("ref:{keep_ref}")})).unwrap(),
        ))
        .await
        .expect("live ref click");
    let out_before = evaluate_json(&page, "document.getElementById('out').textContent").await;
    evaluate_json(
        &page,
        "Boolean(document.getElementById('remove').remove() || true)",
    )
    .await;
    let started = Instant::now();
    let stale = engine
        .execute(&Action::Click(
            serde_json::from_value(
                json!({"locator": format!("ref:{remove_ref}"), "timeout_ms": 500}),
            )
            .unwrap(),
        ))
        .await
        .expect_err("removed element ref must fail");
    let stale_elapsed = started.elapsed().as_millis() as u64;
    assert_eq!(stale.kind, FailureKind::Stale, "{stale:?}");
    let out_after = evaluate_json(&page, "document.getElementById('out').textContent").await;
    assert_eq!(out_before, out_after, "stale ref clicked another element");
    eprintln!(
        "MEASURED stale_ref kind={:?} elapsed_ms={stale_elapsed} message={}",
        stale.kind, stale.message
    );

    // ---------------------------------------------- multi-page isolation
    let page_a = context.new_page().await.expect("page A");
    let page_b = context.new_page().await.expect("page B");
    page_a
        .navigate(
            &format!("{base}/a"),
            WaitUntil::Load,
            Duration::from_secs(10),
            &cancel,
        )
        .await
        .expect("navigate A");
    page_b
        .navigate(
            &format!("{base}/b"),
            WaitUntil::Load,
            Duration::from_secs(10),
            &cancel,
        )
        .await
        .expect("navigate B");
    evaluate_json(
        &page_a,
        "window.__marker = 'A-only'; document.getElementById('val').value = 'A'",
    )
    .await;
    evaluate_json(&page_b, "document.getElementById('val').value = 'B'").await;
    page_a.scroll_to(0.0, 300.0).await.expect("scroll A");
    let a_state = evaluate_json(
        &page_a,
        "({title: document.title, marker: String(window.__marker), val: document.getElementById('val').value, y: window.scrollY})",
    )
    .await;
    let b_state = evaluate_json(
        &page_b,
        "({title: document.title, marker: typeof window.__marker, val: document.getElementById('val').value, y: window.scrollY})",
    )
    .await;
    assert_eq!(a_state["title"], json!("Page A"));
    assert_eq!(b_state["title"], json!("Page B"));
    assert_eq!(a_state["marker"], json!("A-only"));
    assert_eq!(b_state["marker"], json!("undefined"));
    assert_eq!(a_state["val"], json!("A"));
    assert_eq!(b_state["val"], json!("B"));
    assert!(a_state["y"].as_f64().unwrap() > 0.0);
    assert!(b_state["y"].as_f64().unwrap() < 1.0);
    eprintln!("MEASURED multi_page a={a_state} b={b_state}");

    // ------------------------------------------------- session isolation
    let session_a = PageContext::new(&cdp).await.expect("context A");
    let session_b = PageContext::new(&cdp).await.expect("context B");
    let iso_a = session_a.new_page().await.expect("page iso A");
    let iso_b = session_b.new_page().await.expect("page iso B");
    iso_a
        .navigate(
            &format!("{base}/isolation"),
            WaitUntil::Load,
            Duration::from_secs(10),
            &cancel,
        )
        .await
        .expect("navigate iso A");
    iso_b
        .navigate(
            &format!("{base}/isolation"),
            WaitUntil::Load,
            Duration::from_secs(10),
            &cancel,
        )
        .await
        .expect("navigate iso B");
    evaluate_json(
        &iso_a,
        "document.cookie = 'fastink_session=A; path=/'; localStorage.setItem('fastink_session', 'A'); sessionStorage.setItem('fastink_session', 'A'); 'ok'",
    )
    .await;
    let cookie_a = evaluate_json(&iso_a, "document.cookie").await;
    let cookie_b = evaluate_json(&iso_b, "document.cookie").await;
    let storage_a = evaluate_json(&iso_a, "localStorage.getItem('fastink_session')").await;
    let storage_b = evaluate_json(&iso_b, "localStorage.getItem('fastink_session')").await;
    assert!(cookie_a
        .as_str()
        .unwrap_or("")
        .contains("fastink_session=A"));
    assert!(
        !cookie_b
            .as_str()
            .unwrap_or("")
            .contains("fastink_session=A"),
        "cookie leaked: {cookie_b}"
    );
    assert_eq!(storage_a, json!("A"));
    assert!(storage_b.is_null(), "localStorage leaked: {storage_b}");
    eprintln!("MEASURED session_isolation cookie_a={cookie_a} cookie_b={cookie_b} storage_a={storage_a} storage_b={storage_b}");

    // ------------------------------------------------ stale sessions off
    // Close the two extra contexts and confirm their targets are gone.
    session_a.close().await;
    session_b.close().await;
    let targets_after = cdp
        .call("Target.getTargets", json!({}), None)
        .await
        .ok()
        .and_then(|value| value.get("targetInfos").and_then(Value::as_array).cloned())
        .unwrap_or_default();
    let page_targets = targets_after
        .iter()
        .filter(|target| target.get("type").and_then(Value::as_str) == Some("page"))
        .count();
    eprintln!("MEASURED targets_after_context_close page_targets={page_targets}");
    assert!(
        page_targets <= 4,
        "closed contexts left page targets: {page_targets}"
    );

    // ------------------------------------------- page close and recycle
    let before_recycle_pss = tree_pss_mib(engine_pid);
    let mut cycle_pss = Vec::new();
    for cycle in 0..3 {
        let loop_context = PageContext::new(&cdp).await.expect("loop context");
        let loop_page = loop_context.new_page().await.expect("loop page");
        loop_page
            .navigate(
                &format!("{base}/control"),
                WaitUntil::Load,
                Duration::from_secs(10),
                &cancel,
            )
            .await
            .expect("loop navigate");
        let _ = loop_page.aria_snapshot().await.expect("loop snapshot");
        let _ = loop_page
            .screenshot_viewport()
            .await
            .expect("loop screenshot");
        loop_page.close().await;
        loop_context.close().await;
        tokio::time::sleep(Duration::from_millis(150)).await;
        cycle_pss.push(tree_pss_mib(engine_pid));
        eprintln!(
            "MEASURED recycle_cycle={} pss_mib={:.1}",
            cycle + 1,
            cycle_pss[cycle]
        );
    }
    let recycle_after = tree_pss_mib(engine_pid);
    let recycle_delta = recycle_after - before_recycle_pss;
    assert!(
        recycle_delta <= 15.0,
        "closed page resources were not released: {recycle_delta:.1} MiB"
    );
    assert!(
        recycle_after <= STEADY_GATE_MIB,
        "PSS after closing pages is {recycle_after:.1} MiB, above {STEADY_GATE_MIB}"
    );
    eprintln!(
        "MEASURED page_close before_pss_mib={before_recycle_pss:.1} after_pss_mib={recycle_after:.1} delta_mib={recycle_delta:.1}"
    );

    // ---------------------------------- repeated operations and memory
    page.navigate(
        &format!("{base}/control"),
        WaitUntil::Load,
        Duration::from_secs(10),
        &cancel,
    )
    .await
    .expect("navigate for loop");
    let mut samples = Vec::new();
    let mut peak = 0.0f64;
    let rounds = 30usize;
    let mut operation_failures = 0u32;
    let started = Instant::now();
    for round in 0..rounds {
        let steps = vec![
            page.navigate(
                &format!("{base}/control"),
                WaitUntil::Load,
                Duration::from_secs(10),
                &cancel,
            )
            .await
            .is_ok(),
            page.aria_snapshot().await.is_ok(),
            engine
                .execute(&Action::Click(
                    serde_json::from_value(json!({"locator": "#go"})).unwrap(),
                ))
                .await
                .is_ok(),
            engine
                .execute(&parse_action(
                    json!({"action": "fill", "locator": "#name", "value": format!("round-{round}")}),
                ))
                .await
                .is_ok(),
            engine
                .execute(&parse_action(json!({"action": "type", "locator": "#name", "text": "x"})))
                .await
                .is_ok(),
            engine
                .execute(&parse_action(json!({"action": "press", "key": "Enter"})))
                .await
                .is_ok(),
            engine
                .execute(&parse_action(json!({"action": "scroll", "delta_y": 400})))
                .await
                .is_ok(),
            page.screenshot_viewport().await.is_ok(),
        ];
        if steps.iter().any(|ok| !ok) {
            operation_failures += 1;
        }
        let pss = tree_pss_mib(engine_pid);
        if pss > peak {
            peak = pss;
        }
        samples.push(pss);
    }
    let loop_elapsed = started.elapsed().as_secs_f64();
    assert_eq!(operation_failures, 0, "some repeated operations failed");
    let steady = median(&samples);
    let steady_p95 = percentile(&samples, 0.95);
    let third = rounds / 3;
    let first_third = percentile(&samples[..third], 0.95);
    let last_third = percentile(&samples[rounds - third..], 0.95);
    let growth = last_third - first_third;
    eprintln!(
        "MEASURED repeated_ops rounds={rounds} actions_per_round=8 failures={operation_failures} elapsed_ms={:.0} steady_median_pss_mib={steady:.1} steady_p95_pss_mib={steady_p95:.1} peak_pss_mib={peak:.1} first_third_p95={first_third:.1} last_third_p95={last_third:.1} growth_mib={growth:.1}",
        loop_elapsed * 1000.0
    );
    assert!(
        steady_p95 <= STEADY_GATE_MIB,
        "steady PSS {steady_p95} MiB above gate {STEADY_GATE_MIB}"
    );
    assert!(
        peak <= PEAK_GATE_MIB,
        "peak PSS {peak} MiB above gate {PEAK_GATE_MIB}"
    );
    assert!(
        growth <= GROWTH_GATE_MIB,
        "PSS grew {growth:.1} MiB across rounds (gate {GROWTH_GATE_MIB})"
    );

    // ------------------------------------- concurrent operations per page
    page_a
        .navigate(
            &format!("{base}/a"),
            WaitUntil::Load,
            Duration::from_secs(10),
            &cancel,
        )
        .await
        .expect("navigate A conc");
    page_b
        .navigate(
            &format!("{base}/b"),
            WaitUntil::Load,
            Duration::from_secs(10),
            &cancel,
        )
        .await
        .expect("navigate B conc");
    let engine_a = Arc::new(engine_engine(&page_a));
    let engine_b = Arc::new(engine_engine(&page_b));
    let mut pages_task = Vec::new();
    for (engine, prefix) in [(Arc::clone(&engine_a), "A"), (Arc::clone(&engine_b), "B")] {
        pages_task.push(tokio::spawn(async move {
            for round in 0..8 {
                let value = format!("{prefix}-{round}");
                engine
                    .execute(&parse_action(
                        json!({"action": "fill", "locator": "#val", "value": value}),
                    ))
                    .await
                    .expect("fill");
                engine
                    .execute(&Action::Click(
                        serde_json::from_value(json!({"locator": "#set"})).unwrap(),
                    ))
                    .await
                    .expect("click");
            }
        }));
    }
    for task in pages_task {
        task.await.expect("concurrent page task");
    }
    let log_a = evaluate_json(&page_a, "window.__log").await;
    let log_b = evaluate_json(&page_b, "window.__log").await;
    let values_a: Vec<String> = log_a
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|entry| entry.as_str().map(String::from))
        .collect();
    let values_b: Vec<String> = log_b
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|entry| entry.as_str().map(String::from))
        .collect();
    assert_eq!(values_a.len(), 8, "page A got {values_a:?}");
    assert_eq!(values_b.len(), 8, "page B got {values_b:?}");
    assert!(
        values_a.iter().all(|value| value.starts_with("A-")),
        "A crossed: {values_a:?}"
    );
    assert!(
        values_b.iter().all(|value| value.starts_with("B-")),
        "B crossed: {values_b:?}"
    );
    let expected_a: Vec<String> = (0..8).map(|round| format!("A-{round}")).collect();
    let expected_b: Vec<String> = (0..8).map(|round| format!("B-{round}")).collect();
    assert_eq!(values_a, expected_a, "page A order/content drifted");
    assert_eq!(values_b, expected_b, "page B order/content drifted");
    eprintln!("MEASURED concurrent_pages tasks=2 rounds_per_page=8 page_a_log={values_a:?} page_b_log={values_b:?}");

    // ------------------------------- L2 BrowserPage ops (page_ops entry)
    let l2_page = context.new_page().await.expect("l2 page");
    let l2_session = "l2-acceptance";
    let seed = crate::worker::page_ops::Seed::new(7);
    let l2_started = Instant::now();
    let mut l2_timings = Vec::new();

    let step = Instant::now();
    let nav = crate::worker::page_ops::navigate(
        &l2_page,
        l2_session,
        &format!("{base}/control"),
        Duration::from_secs(10),
        &seed,
    )
    .await;
    assert!(nav.ok, "l2 navigate failed: {:?}", nav.reason);
    l2_timings.push(("navigate", step.elapsed().as_millis() as u64));

    let mut dom = crate::worker::page_ops::PageRefs::new(
        crate::worker::page_ops::PageEvaluator::new(&l2_page),
        l2_session,
        l2_session,
    );
    let step = Instant::now();
    let snap = crate::worker::page_ops::snapshot(&l2_page, l2_session, &mut dom).await;
    assert!(snap.ok, "l2 snapshot failed: {:?}", snap.reason);
    let refs = snap.data.get("refs").cloned().unwrap_or(Value::Null);
    let find_ref = |name: &str| -> String {
        refs.as_object()
            .and_then(|map| {
                map.iter().find_map(|(id, entry)| {
                    (entry.get("text").and_then(Value::as_str) == Some(name)).then(|| id.clone())
                })
            })
            .unwrap_or_else(|| panic!("no ref named {name}: {refs}"))
    };
    let go_ref = find_ref("Go");
    let remove_page_ref = find_ref("Remove Me");
    l2_timings.push(("snapshot", step.elapsed().as_millis() as u64));

    let locator = |selector: Option<&str>, ref_id: Option<&str>| crate::control::Locator {
        selector: selector.map(String::from),
        ref_id: ref_id.map(String::from),
        ..crate::control::Locator::default()
    };

    let step = Instant::now();
    let click = crate::worker::page_ops::click(
        &l2_page,
        l2_session,
        &locator(None, Some(&go_ref)),
        &seed,
        &mut dom,
    )
    .await;
    assert!(click.ok, "l2 click failed: {:?}", click.reason);
    let out = evaluate_json(&l2_page, "document.getElementById('out').textContent").await;
    assert_eq!(out, json!("1"));
    l2_timings.push(("click", step.elapsed().as_millis() as u64));

    let step = Instant::now();
    let fill = crate::worker::page_ops::fill(
        &l2_page,
        l2_session,
        &locator(Some("#name"), None),
        "bob",
        &seed,
        &mut dom,
    )
    .await;
    assert!(fill.ok, "l2 fill failed: {:?}", fill.reason);
    let filled = evaluate_json(&l2_page, "document.getElementById('name').value").await;
    assert_eq!(filled, json!("bob"));
    l2_timings.push(("fill", step.elapsed().as_millis() as u64));

    evaluate_json(
        &l2_page,
        "(() => { const el = document.getElementById('name'); el.focus(); el.setSelectionRange(el.value.length, el.value.length); return true; })()",
    )
    .await;
    let step = Instant::now();
    let typed = crate::worker::page_ops::type_text(&l2_page, l2_session, "!", &seed).await;
    assert!(typed.ok, "l2 type_text failed: {:?}", typed.reason);
    let typed_value = evaluate_json(&l2_page, "document.getElementById('name').value").await;
    assert_eq!(typed_value, json!("bob!"));
    l2_timings.push(("type_text", step.elapsed().as_millis() as u64));

    let step = Instant::now();
    let pressed = crate::worker::page_ops::press_key(&l2_page, l2_session, "Enter", &seed).await;
    assert!(pressed.ok, "l2 press_key failed: {:?}", pressed.reason);
    l2_timings.push(("press_key", step.elapsed().as_millis() as u64));

    let step = Instant::now();
    let scrolled = crate::worker::page_ops::scroll(&l2_page, l2_session, 600, &seed).await;
    assert!(scrolled.ok, "l2 scroll failed: {:?}", scrolled.reason);
    let scrolled_y = scrolled
        .data
        .get("scroll_y_after")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    assert!(scrolled_y > 0.0, "l2 scroll did not move: {scrolled_y}");
    l2_timings.push(("scroll", step.elapsed().as_millis() as u64));

    let step = Instant::now();
    let shot = crate::worker::page_ops::screenshot(&l2_page, l2_session, false).await;
    assert!(shot.ok, "l2 screenshot failed: {:?}", shot.reason);
    let bytes = shot.data.get("bytes").and_then(Value::as_u64).unwrap_or(0);
    assert!(bytes > 1000, "l2 screenshot too small: {bytes}");
    l2_timings.push(("screenshot", step.elapsed().as_millis() as u64));

    // The page_ops ref stays bound to its element; removing it makes the next
    // click fail as stale instead of hitting another button.
    let out_before = evaluate_json(&l2_page, "document.getElementById('out').textContent").await;
    evaluate_json(
        &l2_page,
        "Boolean(document.getElementById('remove').remove() || true)",
    )
    .await;
    let stale_l2 = crate::worker::page_ops::click(
        &l2_page,
        l2_session,
        &locator(None, Some(&remove_page_ref)),
        &seed,
        &mut dom,
    )
    .await;
    assert!(!stale_l2.ok, "stale l2 ref must fail");
    let stale_reason = stale_l2.reason.clone().unwrap_or_default();
    assert!(
        stale_reason.contains("stale"),
        "expected stale reason, got {stale_reason}"
    );
    let out_after = evaluate_json(&l2_page, "document.getElementById('out').textContent").await;
    assert_eq!(
        out_before, out_after,
        "stale l2 ref clicked another element"
    );
    let l2_total_ms = l2_started.elapsed().as_millis() as u64;
    let l2_timing_text = l2_timings
        .iter()
        .map(|(name, ms)| format!("{name}={ms}ms"))
        .collect::<Vec<_>>()
        .join(" ");
    eprintln!(
        "MEASURED l2_page_ops total_ms={l2_total_ms} {l2_timing_text} stale_reason={stale_reason}"
    );
    l2_page.close().await;

    // ------------------------------------------------------------- teardown
    page_a.close().await;
    page_b.close().await;
    page.close().await;
    context.close().await;
    iso_a.close().await;
    iso_b.close().await;
    let end_pss = tree_pss_mib(engine_pid);
    eprintln!("MEASURED teardown_pss_mib={end_pss:.1}");
    launched.close().await;
    server.abort();
}
