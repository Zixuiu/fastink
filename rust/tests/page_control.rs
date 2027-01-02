//! End-to-end tests for the BrowserPage control layer.
//!
//! Every test boots fastink-engine with the real obscura engine binary and a
//! local fixture HTTP server, then drives the live page through the HTTP
//! `/page/*` endpoints (plus the CLI and MCP entry points in the last test).
//! When no engine binary is available the tests print a skip notice instead
//! of faking a pass.

use std::io::Write;
use std::net::TcpListener;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::response::Html;
use axum::routing::get;
use axum::Router;
use base64::Engine as _;
use serde_json::{json, Value};
use tokio::sync::Mutex;

const ROOT: &str = r#"<!doctype html>
<html><head><title>Control fixture</title></head>
<body>
<a href="/page2">Next page</a>
<button id="btn" onclick="document.getElementById('out').textContent='clicked'">Click me</button>
<div id="out">initial</div>
<form action="/submitted" method="get">
  <input id="name" name="name" type="text">
  <button id="submit" type="submit">Send</button>
</form>
<input id="typed" type="text" oninput="document.getElementById('typed-out').textContent=this.value">
<div id="typed-out"></div>
<div style="height:3200px">spacer</div>
<p id="bottom">bottom marker</p>
</body></html>"#;

const PAGE_TWO: &str = r#"<!doctype html>
<html><head><title>Second page</title></head>
<body><h1 id="only-two">Second page body</h1>
<form action="/submitted" method="get">
  <input id="name" name="name" type="text">
  <button id="submit" type="submit">Send</button>
</form>
</body></html>"#;

const SUBMITTED: &str = r#"<!doctype html>
<html><head><title>Submitted</title></head>
<body><h1>Submitted form</h1></body></html>"#;

const LOCATORS_HTML: &str = r#"<!doctype html><html><head><title>Locator fixture</title></head><body>
<button id="first" onclick="document.getElementById('out').textContent='first'">First</button>
<button id="second" onclick="document.getElementById('out').textContent='second'">Second</button>
<button id="xp" data-kind="b" onclick="document.getElementById('out').textContent='xpath'">XPath target</button>
<button id="role-btn" aria-label="Submit order" onclick="document.getElementById('out').textContent='role'">Go</button>
<ul><li data-kind="a">Alpha</li><li data-kind="b">Beta</li></ul>
<div id="out">initial</div>
</body></html>"#;

fn churn_html() -> String {
    let mut spans = String::new();
    for index in 0..80 {
        spans.push_str(&format!("<span class=\"tick\">tick {index}</span>"));
    }
    format!(
        r#"<!doctype html><html><head><title>Churn fixture</title></head><body>
<button id="churn" onclick="document.querySelectorAll('.tick').forEach((el) => el.remove())">Churn</button>
<div id="ticks">{spans}</div>
<div id="out">before</div>
</body></html>"#
    )
}

const DOM_HTML: &str = r#"<!doctype html><html><head><title>DOM fixture</title></head><body>
<button id="go" aria-label="Submit order">Submit order</button>
<button data-fastink-ref="e1">Snapshotted</button>
<ul><li data-kind="a">Alpha</li><li data-kind="b">Beta</li></ul>
</body></html>"#;

struct Harness {
    child: Child,
    base: String,
    fixture: String,
    client: reqwest::Client,
}

impl Drop for Harness {
    fn drop(&mut self) {
        unsafe {
            libc::kill(-(self.child.id() as i32), libc::SIGKILL);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn free_port() -> u16 {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind probe port");
    listener.local_addr().expect("probe addr").port()
}

fn engine_binary() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("FASTINK_TEST_ENGINE") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(path);
        }
    }
    for candidate in [
        "/root/work/rel/obscura",
        "/root/obscura/target/release-dist/obscura",
        "/opt/obscura/obscura",
    ] {
        if Path::new(candidate).exists() {
            return Some(PathBuf::from(candidate));
        }
    }
    None
}

static SERIAL: Mutex<()> = Mutex::const_new(());

async fn harness() -> Option<Arc<Harness>> {
    let engine = engine_binary()?;
    let fixture_port = free_port();
    let fixture_listener = tokio::net::TcpListener::bind(("127.0.0.1", fixture_port))
        .await
        .expect("bind fixture port");
    let fixture_app = Router::new()
        .route("/", get(|| async { Html(ROOT) }))
        .route("/page2", get(|| async { Html(PAGE_TWO) }))
        .route("/submitted", get(|| async { Html(SUBMITTED) }))
        .route("/locators", get(|| async { Html(LOCATORS_HTML) }))
        .route("/churn", get(|| async { Html(churn_html()) }))
        .route("/dom", get(|| async { Html(DOM_HTML) }))
        .route(
            "/hang",
            get(|| async {
                tokio::time::sleep(Duration::from_secs(60)).await;
                Html("<html><title>late</title></html>")
            }),
        );
    tokio::spawn(async move {
        let _ = axum::serve(fixture_listener, fixture_app).await;
    });
    let port = free_port();
    let binary = env!("CARGO_BIN_EXE_fastink-engine");
    let child = Command::new(binary)
        .args([
            "--port",
            &port.to_string(),
            "--policy",
            "economy",
            "--workers",
            "3",
            "--no-prewarm",
            "--engine-executable",
            engine.to_string_lossy().as_ref(),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env("OBSCURA_ALLOW_PRIVATE_NETWORK", "1")
        .env("OBSCURA_SSRF_ALLOWLIST", "127.0.0.1,::1")
        .process_group(0)
        .spawn()
        .expect("spawn fastink-engine service");
    let harness = Arc::new(Harness {
        child,
        base: format!("http://127.0.0.1:{port}"),
        fixture: format!("http://127.0.0.1:{fixture_port}"),
        client: reqwest::Client::builder()
            .timeout(Duration::from_secs(90))
            .build()
            .unwrap(),
    });
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut healthy = false;
    while Instant::now() < deadline {
        if let Ok(response) = harness
            .client
            .get(format!("{}/api/health", harness.base))
            .send()
            .await
        {
            if response.status().is_success() {
                healthy = true;
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(healthy, "service never became healthy");
    Some(harness)
}

async fn post_page(harness: &Harness, op: &str, body: Value) -> (u16, Value) {
    let response = harness
        .client
        .post(format!("{}/page/{op}", harness.base))
        .json(&body)
        .send()
        .await
        .unwrap_or_else(|error| panic!("POST /page/{op} failed: {error}"));
    let status = response.status().as_u16();
    let body = response
        .json::<Value>()
        .await
        .unwrap_or_else(|error| panic!("POST /page/{op} returned non-JSON: {error}"));
    (status, body)
}

async fn open(harness: &Harness) -> String {
    let (status, body) = post_page(harness, "open", json!({})).await;
    assert_eq!(status, 200, "open failed: {body}");
    assert_eq!(body["ok"], true, "open not ok: {body}");
    body["session_id"].as_str().expect("session id").to_string()
}

async fn navigate(harness: &Harness, session: &str, path: &str) {
    let (status, body) = post_page(
        harness,
        "navigate",
        json!({"session_id": session, "url": format!("{}{path}", harness.fixture)}),
    )
    .await;
    assert_eq!(status, 200, "navigate failed: {body}");
    assert_eq!(body["ok"], true, "navigate not ok: {body}");
}

async fn snapshot(harness: &Harness, session: &str) -> Value {
    let (status, body) = post_page(harness, "snapshot", json!({"session_id": session})).await;
    assert_eq!(status, 200, "snapshot failed: {body}");
    assert_eq!(body["ok"], true, "snapshot not ok: {body}");
    body
}

async fn close(harness: &Harness, session: &str) {
    let (status, body) = post_page(harness, "close", json!({"session_id": session})).await;
    assert_eq!(status, 200, "close failed: {body}");
    assert_eq!(body["ok"], true, "close not ok: {body}");
}

macro_rules! require_harness {
    () => {{
        let Some(harness) = harness().await else {
            eprintln!("skipping real-engine page test: no engine binary available");
            return;
        };
        let _guard = SERIAL.lock().await;
        harness
    }};
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e01_navigate_opens_fixture_page() {
    let harness = require_harness!();
    let session = open(&harness).await;
    let (status, nav) = post_page(
        &harness,
        "navigate",
        json!({"session_id": session, "url": format!("{}/", harness.fixture)}),
    )
    .await;
    assert_eq!(status, 200, "{nav}");
    assert_eq!(nav["ok"], true, "{nav}");
    assert_eq!(nav["data"]["status"], 200);
    assert_eq!(nav["state_change"]["changed"], true);
    assert!(
        nav["state_change"]["url_changed"] == true || nav["state_change"]["dom_changed"] == true
    );
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e02_snapshot_reports_dom_state() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let snap = snapshot(&harness, &session).await;
    assert_eq!(snap["data"]["title"], "Control fixture");
    assert_eq!(snap["data"]["ready_state"], "complete");
    assert!(snap["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("Click me"));
    assert!(snap["data"]["refs"].as_object().unwrap().len() >= 2);
    assert!(snap["data"]["visible_text_len"].as_u64().unwrap() > 0);
    assert_eq!(snap["data"]["dom_hash"].as_str().unwrap().len(), 64);
    assert!(snap["data"]["url"]
        .as_str()
        .unwrap_or_default()
        .starts_with(&harness.fixture));
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e03_locate_input_by_selector_and_ref() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let (status, by_selector) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#btn"}}),
    )
    .await;
    assert_eq!(status, 200, "{by_selector}");
    assert_eq!(by_selector["ok"], true, "{by_selector}");
    assert_eq!(by_selector["data"]["element"]["kind"], "selector");
    let (status, by_ref) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"ref": "e1"}}),
    )
    .await;
    assert_eq!(status, 200, "{by_ref}");
    assert_eq!(by_ref["ok"], true, "{by_ref}");
    assert_eq!(by_ref["data"]["element"]["kind"], "ref");
    let (status, missing) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#does-not-exist"}}),
    )
    .await;
    assert_eq!(status, 422, "{missing}");
    assert_eq!(missing["ok"], false);
    assert!(missing["reason"]
        .as_str()
        .unwrap_or_default()
        .contains("matched no element"));
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e04_fill_sets_input_value() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let (status, fill) = post_page(
        &harness,
        "fill",
        json!({"session_id": session, "locator": {"selector": "#name"}, "text": "Rust"}),
    )
    .await;
    assert_eq!(status, 200, "{fill}");
    assert_eq!(fill["ok"], true, "{fill}");
    assert_eq!(fill["data"]["value"], "Rust");
    let (status, bad) = post_page(
        &harness,
        "fill",
        json!({"session_id": session, "locator": {"selector": "#nope"}, "text": "x"}),
    )
    .await;
    assert_eq!(status, 422, "{bad}");
    assert_eq!(bad["ok"], false);
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e05_type_text_types_into_focused_input() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let (_, focused) = post_page(
        &harness,
        "fill",
        json!({"session_id": session, "locator": {"selector": "#typed"}, "text": ""}),
    )
    .await;
    assert_eq!(focused["ok"], true, "{focused}");
    let (status, typed) = post_page(
        &harness,
        "type_text",
        json!({"session_id": session, "text": "abc"}),
    )
    .await;
    assert_eq!(status, 200, "{typed}");
    assert_eq!(typed["ok"], true, "{typed}");
    assert_eq!(typed["data"]["typed_chars"], 3);
    let snap = snapshot(&harness, &session).await;
    assert!(snap["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("abc"));
    navigate(&harness, &session, "/page2").await;
    let (status, no_focus) = post_page(
        &harness,
        "type_text",
        json!({"session_id": session, "text": "x"}),
    )
    .await;
    assert_eq!(status, 422, "{no_focus}");
    assert_eq!(no_focus["ok"], false);
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e06_press_key_enter_submits_form() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let (_, fill) = post_page(
        &harness,
        "fill",
        json!({"session_id": session, "locator": {"selector": "#name"}, "text": "Rust"}),
    )
    .await;
    assert_eq!(fill["ok"], true, "{fill}");
    let (status, enter) = post_page(
        &harness,
        "press_key",
        json!({"session_id": session, "key": "Enter"}),
    )
    .await;
    assert_eq!(status, 200, "{enter}");
    assert_eq!(enter["ok"], true, "{enter}");
    let mut submitted = false;
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let snap = snapshot(&harness, &session).await;
        let url = snap["data"]["url"].as_str().unwrap_or_default().to_string();
        if url.contains("/submitted") && url.contains("name=Rust") {
            submitted = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(120)).await;
    }
    assert!(submitted, "form submit did not reach /submitted?name=Rust");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e07_click_changes_page_state() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let before = snapshot(&harness, &session).await;
    let (status, click) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#btn"}}),
    )
    .await;
    assert_eq!(status, 200, "{click}");
    assert_eq!(click["ok"], true, "{click}");
    assert_eq!(click["state_change"]["dom_changed"], true, "{click}");
    let after = snapshot(&harness, &session).await;
    assert!(after["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("clicked"));
    assert_ne!(after["data"]["dom_hash"], before["data"]["dom_hash"]);
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e08_scroll_moves_viewport_to_bottom() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let mut at_bottom = false;
    for _ in 0..6 {
        let (status, scroll) = post_page(
            &harness,
            "scroll",
            json!({"session_id": session, "delta_px": 1200}),
        )
        .await;
        assert_eq!(status, 200, "{scroll}");
        if scroll["ok"] == true && scroll["data"]["at_bottom"] == true {
            at_bottom = true;
            assert!(
                scroll["data"]["scroll_y_after"].as_f64().unwrap()
                    > scroll["data"]["scroll_y_before"].as_f64().unwrap()
            );
            break;
        }
    }
    assert!(
        at_bottom,
        "scroll never reached the bottom of the tall page"
    );
    let (status, no_move) = post_page(
        &harness,
        "scroll",
        json!({"session_id": session, "delta_px": 1200}),
    )
    .await;
    assert_eq!(status, 422, "{no_move}");
    assert_eq!(no_move["ok"], false);
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e09_screenshot_returns_png() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    for full_page in [false, true] {
        let (status, shot) = post_page(
            &harness,
            "screenshot",
            json!({"session_id": session, "full_page": full_page}),
        )
        .await;
        assert_eq!(status, 200, "{shot}");
        assert_eq!(shot["ok"], true, "{shot}");
        let bytes = shot["data"]["bytes"].as_u64().unwrap_or(0);
        assert!(bytes > 1000, "screenshot is suspiciously small: {bytes}");
        let encoded = shot["data"]["png_base64"].as_str().unwrap_or_default();
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(encoded.as_bytes())
            .expect("screenshot base64");
        assert_eq!(&decoded[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(decoded.len() as u64, bytes);
        assert!(shot["data"]["width"].as_u64().unwrap() > 0);
        assert!(shot["data"]["height"].as_u64().unwrap() > 0);
    }
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e10_multiple_pages_are_isolated() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let first = snapshot(&harness, &session).await;
    assert_eq!(first["data"]["title"], "Control fixture");
    navigate(&harness, &session, "/page2").await;
    let second = snapshot(&harness, &session).await;
    assert_eq!(second["data"]["title"], "Second page");
    assert!(second["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("Second page body"));
    assert!(!second["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("Click me"));
    assert_ne!(first["data"]["dom_hash"], second["data"]["dom_hash"]);
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e11_sessions_are_isolated() {
    let harness = require_harness!();
    let alpha = open(&harness).await;
    let beta = open(&harness).await;
    assert_ne!(alpha, beta);
    navigate(&harness, &alpha, "/").await;
    navigate(&harness, &beta, "/page2").await;
    let (_, fill) = post_page(
        &harness,
        "fill",
        json!({"session_id": alpha, "locator": {"selector": "#name"}, "text": "alpha"}),
    )
    .await;
    assert_eq!(fill["ok"], true, "{fill}");
    let a = snapshot(&harness, &alpha).await;
    let b = snapshot(&harness, &beta).await;
    assert!(a["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("Click me"));
    assert!(!b["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("Click me"));
    assert!(b["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("Second page body"));
    assert_ne!(a["data"]["dom_hash"], b["data"]["dom_hash"]);
    close(&harness, &alpha).await;
    let still = snapshot(&harness, &beta).await;
    assert_eq!(still["data"]["title"], "Second page");
    close(&harness, &beta).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e12_close_releases_session_and_resources() {
    let harness = require_harness!();
    let first = open(&harness).await;
    let second = open(&harness).await;
    let third = open(&harness).await;
    close(&harness, &first).await;
    let (status, gone) = post_page(&harness, "snapshot", json!({"session_id": first})).await;
    assert_eq!(status, 422, "{gone}");
    assert_eq!(gone["ok"], false);
    assert!(gone["reason"]
        .as_str()
        .unwrap_or_default()
        .contains("not found"));
    close(&harness, &second).await;
    close(&harness, &third).await;
    let replacement = open(&harness).await;
    navigate(&harness, &replacement, "/").await;
    let snap = snapshot(&harness, &replacement).await;
    assert_eq!(snap["data"]["title"], "Control fixture");
    close(&harness, &replacement).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e13_timeouts_and_errors_are_reported() {
    let harness = require_harness!();
    let session = open(&harness).await;
    let (status, bad_json) = {
        let response = harness
            .client
            .post(format!("{}/page/open", harness.base))
            .body("{not json")
            .send()
            .await
            .unwrap();
        (
            response.status().as_u16(),
            response.json::<Value>().await.unwrap(),
        )
    };
    assert_eq!(status, 422, "{bad_json}");
    assert_eq!(bad_json["ok"], false);

    let (status, unknown) = post_page(&harness, "teleport", json!({})).await;
    assert_eq!(status, 404, "{unknown}");

    let (status, missing) = post_page(&harness, "snapshot", json!({})).await;
    assert_eq!(status, 422, "{missing}");
    assert_eq!(missing["ok"], false);
    assert!(missing["reason"]
        .as_str()
        .unwrap_or_default()
        .contains("session_id"));

    let (status, ghost) = post_page(
        &harness,
        "snapshot",
        json!({"session_id": "p-does-not-exist"}),
    )
    .await;
    assert_eq!(status, 422, "{ghost}");
    assert_eq!(ghost["ok"], false);

    let (status, bad_locator) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#a", "ref": "e1"}}),
    )
    .await;
    assert_eq!(status, 422, "{bad_locator}");
    assert_eq!(bad_locator["ok"], false);

    navigate(&harness, &session, "/").await;
    let started = Instant::now();
    let (status, timeout) = post_page(
        &harness,
        "navigate",
        json!({"session_id": session, "url": format!("{}/hang", harness.fixture)}),
    )
    .await;
    assert_eq!(status, 422, "{timeout}");
    assert_eq!(timeout["ok"], false);
    assert!(!timeout["reason"].as_str().unwrap_or_default().is_empty());
    assert!(
        started.elapsed() >= Duration::from_secs(5),
        "expected a real timeout, returned in {:?}",
        started.elapsed()
    );
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e14_repeated_actions_are_stable() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    for round in 0..8 {
        let text = format!("round-{round}");
        let (_, fill) = post_page(
            &harness,
            "fill",
            json!({"session_id": session, "locator": {"selector": "#name"}, "text": text}),
        )
        .await;
        assert_eq!(fill["ok"], true, "round {round} fill: {fill}");
        assert_eq!(fill["data"]["value"], text);
        let (_, click) = post_page(
            &harness,
            "click",
            json!({"session_id": session, "locator": {"selector": "#btn"}}),
        )
        .await;
        assert_eq!(click["ok"], true, "round {round} click: {click}");
        let snap = snapshot(&harness, &session).await;
        assert_eq!(snap["data"]["title"], "Control fixture");
        assert!(snap["data"]["aria"]
            .as_str()
            .unwrap_or_default()
            .contains("clicked"));
    }
    let (_, shot) = post_page(
        &harness,
        "screenshot",
        json!({"session_id": session, "full_page": false}),
    )
    .await;
    assert_eq!(shot["ok"], true, "{shot}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e15_concurrent_sessions_operate_correctly() {
    let harness = require_harness!();
    let one = open(&harness).await;
    let two = open(&harness).await;
    let three = open(&harness).await;
    let run = |session: String, marker: &'static str, page: &'static str| {
        let harness = Arc::clone(&harness);
        async move {
            navigate(&harness, &session, page).await;
            let (_, fill) = post_page(
                &harness,
                "fill",
                json!({"session_id": session, "locator": {"selector": "#name"}, "text": marker}),
            )
            .await;
            assert_eq!(fill["ok"], true, "{marker}: {fill}");
            let (_, click) = post_page(
                &harness,
                "click",
                json!({"session_id": session, "locator": {"selector": "#btn"}}),
            )
            .await;
            if page == "/" {
                assert_eq!(click["ok"], true, "{marker}: {click}");
            }
            let snap = snapshot(&harness, &session).await;
            let (_, shot) = post_page(
                &harness,
                "screenshot",
                json!({"session_id": session, "full_page": false}),
            )
            .await;
            assert_eq!(shot["ok"], true, "{marker}: {shot}");
            snap["data"]["title"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        }
    };
    let (a, b, c) = tokio::join!(
        run(one.clone(), "alpha", "/"),
        run(two.clone(), "beta", "/page2"),
        run(three.clone(), "gamma", "/")
    );
    assert_eq!(a, "Control fixture");
    assert_eq!(b, "Second page");
    assert_eq!(c, "Control fixture");
    close(&harness, &one).await;
    close(&harness, &two).await;
    close(&harness, &three).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e16_cli_and_mcp_drive_the_same_page_core() {
    let harness = require_harness!();
    let binary = env!("CARGO_BIN_EXE_fastink-engine");

    let cli_open = Command::new(binary)
        .args(["page", "open", "-e", &harness.base, "--json"])
        .output()
        .expect("run cli page open");
    assert!(
        cli_open.status.success(),
        "cli page open failed: {}",
        String::from_utf8_lossy(&cli_open.stderr)
    );
    let opened: Value = serde_json::from_slice(&cli_open.stdout).expect("cli open json");
    assert_eq!(opened["ok"], true, "{opened}");
    let session = opened["session_id"]
        .as_str()
        .expect("cli session")
        .to_string();
    let cli_nav = Command::new(binary)
        .args([
            "page",
            "navigate",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--url",
            &format!("{}/", harness.fixture),
            "--json",
        ])
        .output()
        .expect("run cli page navigate");
    assert!(
        cli_nav.status.success(),
        "cli navigate failed: {}",
        String::from_utf8_lossy(&cli_nav.stderr)
    );
    let nav: Value = serde_json::from_slice(&cli_nav.stdout).expect("cli navigate json");
    assert_eq!(nav["ok"], true, "{nav}");
    let cli_snap = Command::new(binary)
        .args([
            "page",
            "snapshot",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--json",
        ])
        .output()
        .expect("run cli page snapshot");
    assert!(cli_snap.status.success());
    let snap: Value = serde_json::from_slice(&cli_snap.stdout).expect("cli snapshot json");
    assert_eq!(snap["action"], "snapshot");
    assert_eq!(snap["data"]["title"], "Control fixture");

    let mut child = Command::new(binary)
        .args(["mcp", "-e", &harness.base])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn mcp");
    {
        let stdin = child.stdin.as_mut().expect("mcp stdin");
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}})
        )
        .unwrap();
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})
        )
        .unwrap();
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"page_snapshot","arguments":{"session_id":session}}})
        )
        .unwrap();
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().expect("mcp output");
    let text = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<Value> = text
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .collect();
    let tools_reply = lines
        .iter()
        .find(|line| line["id"] == 2)
        .expect("tools/list reply");
    let names: Vec<&str> = tools_reply["result"]["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    for expected in [
        "render",
        "dom_query",
        "page_open",
        "page_navigate",
        "page_snapshot",
        "page_click",
        "page_fill",
        "page_type_text",
        "page_press_key",
        "page_scroll",
        "page_screenshot",
        "page_close",
    ] {
        assert!(
            names.contains(&expected),
            "missing MCP tool {expected}: {names:?}"
        );
    }
    let call_reply = lines
        .iter()
        .find(|line| line["id"] == 3)
        .expect("page_snapshot reply");
    assert_eq!(call_reply["result"]["isError"], false, "{call_reply}");
    let call_text = call_reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    let call_body: Value = serde_json::from_str(call_text).expect("mcp ActionResult json");
    assert_eq!(call_body["ok"], true, "{call_body}");
    assert_eq!(call_body["data"]["title"], "Control fixture");
    close(&harness, &session).await;
}

fn ref_for_element(snap: &Value, element_id: &str) -> String {
    snap["data"]["refs"]
        .as_object()
        .unwrap_or_else(|| panic!("snapshot refs missing: {snap}"))
        .iter()
        .find_map(|(key, value)| {
            (value.get("element_id").and_then(Value::as_str) == Some(element_id))
                .then(|| key.clone())
        })
        .unwrap_or_else(|| panic!("no ref for #{element_id} in {snap}"))
}

fn mcp_page_call(harness: &Harness, name: &str, arguments: Value) -> Value {
    let binary = env!("CARGO_BIN_EXE_fastink-engine");
    let mut child = Command::new(binary)
        .args(["mcp", "-e", &harness.base])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn mcp");
    {
        let stdin = child.stdin.as_mut().expect("mcp stdin");
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":arguments}})
        )
        .unwrap();
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().expect("mcp output");
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["id"] == 1)
        .unwrap_or_else(|| panic!("no mcp reply for {name}: {text}"))
}

async fn prepare_churn_session(harness: &Harness) -> (String, String) {
    let session = open(harness).await;
    navigate(harness, &session, "/churn").await;
    let snap = snapshot(harness, &session).await;
    let ref_id = ref_for_element(&snap, "churn");
    let (status, clicked) = post_page(
        harness,
        "click",
        json!({"session_id": session, "locator": {"ref": ref_id}}),
    )
    .await;
    assert_eq!(status, 200, "first ref click failed: {clicked}");
    assert_eq!(clicked["ok"], true, "{clicked}");
    (session, ref_id)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e17_priority_chain_xpath_role_and_ref_wins_over_css() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/locators").await;
    let snap = snapshot(&harness, &session).await;
    let ref_id = ref_for_element(&snap, "first");

    // Ref is listed before CSS in the priority chain: even though the CSS
    // selector points at #second, the ref channel must win.
    let (status, by_ref) = post_page(
        &harness,
        "click",
        json!({
            "session_id": session,
            "locator": {"ref": ref_id, "selector": "#second"}
        }),
    )
    .await;
    assert_eq!(status, 200, "{by_ref}");
    assert_eq!(by_ref["ok"], true, "{by_ref}");
    assert_eq!(by_ref["data"]["element"]["kind"], "ref");
    assert_eq!(by_ref["data"]["channel"], "element_ref");
    let snap = snapshot(&harness, &session).await;
    let aria = snap["data"]["aria"].as_str().unwrap_or_default();
    assert!(
        aria.contains("first"),
        "ref should have won over CSS: {aria}"
    );
    assert!(
        !aria.contains("second"),
        "CSS fallback should not have run: {aria}"
    );

    let (status, by_xpath) = post_page(
        &harness,
        "click",
        json!({
            "session_id": session,
            "locator": {"xpath": "//button[@data-kind='b']"}
        }),
    )
    .await;
    assert_eq!(status, 200, "{by_xpath}");
    assert_eq!(by_xpath["ok"], true, "{by_xpath}");
    assert_eq!(by_xpath["data"]["element"]["kind"], "xpath");
    assert_eq!(by_xpath["data"]["channel"], "xpath");

    let (status, by_role) = post_page(
        &harness,
        "click",
        json!({
            "session_id": session,
            "locator": {"role": "button", "name": "Submit order"}
        }),
    )
    .await;
    assert_eq!(status, 200, "{by_role}");
    assert_eq!(by_role["ok"], true, "{by_role}");
    assert_eq!(by_role["data"]["element"]["kind"], "role");
    assert_eq!(by_role["data"]["channel"], "role");

    // Flat fields are accepted just like the nested locator.
    let (status, flat) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "selector": "#second"}),
    )
    .await;
    assert_eq!(status, 200, "{flat}");
    assert_eq!(flat["ok"], true, "{flat}");
    assert_eq!(flat["data"]["element"]["kind"], "selector");
    let (status, flat_role) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "role": "button", "name": "Submit order"}),
    )
    .await;
    assert_eq!(status, 200, "{flat_role}");
    assert_eq!(flat_role["data"]["channel"], "role");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e18_stale_ref_after_dom_change_reports_the_same_code_across_entries() {
    let harness = require_harness!();
    let binary = env!("CARGO_BIN_EXE_fastink-engine");

    // HTTP entry.
    let (session, ref_id) = prepare_churn_session(&harness).await;
    let (status, stale) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"ref": ref_id}}),
    )
    .await;
    assert_eq!(status, 422, "{stale}");
    assert_eq!(stale["ok"], false);
    assert_eq!(stale["kind"], "stale_element_ref", "{stale}");
    assert!(
        stale["reason"]
            .as_str()
            .unwrap_or_default()
            .contains("DOM changed significantly"),
        "{stale}"
    );
    close(&harness, &session).await;

    // MCP entry.
    let (session, ref_id) = prepare_churn_session(&harness).await;
    let mcp_reply = mcp_page_call(
        &harness,
        "page_click",
        json!({"session_id": session, "locator": {"ref": ref_id}}),
    );
    assert_eq!(mcp_reply["result"]["isError"], true, "{mcp_reply}");
    let mcp_text = mcp_reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(mcp_text.contains("stale_element_ref"), "{mcp_text}");
    assert!(mcp_text.contains("DOM changed significantly"), "{mcp_text}");
    close(&harness, &session).await;

    // CLI entry.
    let (session, ref_id) = prepare_churn_session(&harness).await;
    let cli = Command::new(binary)
        .args([
            "page",
            "click",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--ref",
            &ref_id,
            "--json",
        ])
        .output()
        .expect("run cli page click");
    assert!(!cli.status.success(), "stale CLI click must fail");
    let stderr = String::from_utf8_lossy(&cli.stderr);
    assert!(stderr.contains("stale_element_ref"), "{stderr}");
    assert!(stderr.contains("DOM changed significantly"), "{stderr}");
    let body: Value = serde_json::from_slice(&cli.stdout).expect("cli json error body");
    assert_eq!(body["kind"], "stale_element_ref", "{body}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e19_cli_dom_and_mcp_dom_query_support_xpath_role_and_ref() {
    let harness = require_harness!();
    let binary = env!("CARGO_BIN_EXE_fastink-engine");
    let dom_url = format!("{}/dom", harness.fixture);

    let cli_query = |args: &[&str]| -> Vec<Value> {
        let mut command = Command::new(binary);
        command
            .args(["dom", &dom_url, "-e", &harness.base, "--json"])
            .args(args);
        let output = command.output().expect("run cli dom");
        assert!(
            output.status.success(),
            "cli dom failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let body: Value = serde_json::from_slice(&output.stdout).expect("cli dom json");
        body["elements"].as_array().cloned().unwrap_or_default()
    };
    let xpath = cli_query(&["--xpath", "//li[@data-kind='b']"]);
    assert_eq!(xpath.len(), 1);
    assert_eq!(xpath[0]["text"], "Beta");
    let role = cli_query(&["--role", "button", "--name", "Submit order"]);
    assert_eq!(role.len(), 1);
    assert_eq!(role[0]["id"], "go");
    let reference = cli_query(&["--ref", "e1"]);
    assert_eq!(reference.len(), 1);
    assert_eq!(reference[0]["text"], "Snapshotted");

    for (query, expected_id) in [
        (
            json!({"kind": "xpath", "expression": "//li[@data-kind='b']"}),
            None,
        ),
        (
            json!({"kind": "role", "role": "button", "name": "Submit order"}),
            Some("go"),
        ),
        (json!({"kind": "ref", "ref_id": "e1"}), None),
    ] {
        let reply = mcp_page_call(
            &harness,
            "dom_query",
            json!({"url": dom_url, "query": query}),
        );
        assert_eq!(reply["result"]["isError"], false, "{reply}");
        let text = reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default();
        let body: Value = serde_json::from_str(text).expect("dom_query json");
        assert_eq!(body["count"], 1, "{body}");
        if let Some(expected_id) = expected_id {
            assert_eq!(body["elements"][0]["id"], expected_id, "{body}");
        }
    }
}
