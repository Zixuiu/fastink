//! End-to-end tests for dynamic pages: SPA pushState routes, lazy-loaded
//! lists, virtual lists and `wait_for` conditions.
//!
//! Every test boots fastink-engine with the real obscura engine binary and a
//! local 127.0.0.1 fixture server (`OBSCURA_SSRF_ALLOWLIST=127.0.0.1,::1`),
//! then drives the live page through the HTTP `/page/*` endpoints plus the CLI
//! and MCP entry points. When no engine binary is available the tests print a
//! skip notice instead of faking a pass.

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
use serde_json::{json, Value};
use tokio::sync::Mutex;

const SPA: &str = r#"<!doctype html>
<html><head><title>SPA Home</title></head>
<body>
<nav>
  <a href="/spa/about" id="to-about" onclick="event.preventDefault(); history.pushState({}, '', '/spa/about'); render('about');">About</a>
  <a href="/spa/contact" id="to-contact" onclick="event.preventDefault(); history.pushState({}, '', '/spa/contact'); render('contact');">Contact</a>
</nav>
<main id="view"><h1>Home view</h1><p id="home-only">home content</p></main>
<button id="back" onclick="history.back()">Back</button>
<script>
  function render(route) {
    var view = document.getElementById('view');
    if (route === 'about') {
      view.innerHTML = '<h1>About view</h1><p id="about-only">about content</p>';
      document.title = 'SPA About';
    } else if (route === 'contact') {
      view.innerHTML = '<h1>Contact view</h1><p id="contact-only">contact content</p>';
      document.title = 'SPA Contact';
    } else {
      view.innerHTML = '<h1>Home view</h1><p id="home-only">home content</p>';
      document.title = 'SPA Home';
    }
  }
  window.addEventListener('popstate', function () {
    render(location.pathname.split('/').pop());
  });
  if (location.pathname !== '/spa') {
    render(location.pathname.split('/').pop());
  }
</script>
</body></html>"#;

const LAZY: &str = r#"<!doctype html>
<html><head><title>Lazy Feed</title><style>body{margin:0} li{padding:8px;border-bottom:1px solid #eee}</style></head>
<body>
<ul id="feed">
  <li data-index="0">Item 1</li>
  <li data-index="1">Item 2</li>
  <li data-index="2">Item 3</li>
</ul>
<div style="height:800px"></div>
<script>
  var count = 3;
  var loading = false;
  function append() {
    if (loading || count >= 9) return;
    loading = true;
    setTimeout(function () {
      var ul = document.getElementById('feed');
      for (var i = 0; i < 3; i++) {
        count++;
        var li = document.createElement('li');
        li.setAttribute('data-index', String(count - 1));
        li.textContent = 'Item ' + count;
        ul.appendChild(li);
      }
      loading = false;
    }, 150);
  }
  window.addEventListener('scroll', function () {
    if (window.innerHeight + window.scrollY >= document.documentElement.scrollHeight - 120) {
      append();
    }
  });
</script>
</body></html>"#;

const VIRTUAL: &str = r#"<!doctype html>
<html><head><title>Virtual List</title><style>body{margin:0}</style></head>
<body>
<div id="vlist" role="list" style="position:relative; height:4000px;"></div>
<script>
  var TOTAL = 100;
  var H = 40;
  var list = document.getElementById('vlist');
  function render() {
    var start = Math.floor(window.scrollY / H);
    var visible = Math.ceil(window.innerHeight / H) + 1;
    var end = Math.min(TOTAL, start + visible);
    list.innerHTML = '';
    for (var i = start; i < end; i++) {
      var row = document.createElement('div');
      row.setAttribute('role', 'listitem');
      row.setAttribute('data-index', String(i));
      row.style.position = 'absolute';
      row.style.top = (i * H) + 'px';
      row.style.height = H + 'px';
      row.textContent = 'Row ' + i;
      list.appendChild(row);
    }
  }
  window.addEventListener('scroll', render);
  render();
</script>
</body></html>"#;

const WAIT_FETCH: &str = r#"<!doctype html>
<html><head><title>Wait Fetch</title></head>
<body>
<div id="status">fetching</div>
<script>
  fetch('/api/delay').then(function (r) { return r.text(); }).then(function () {
    document.getElementById('status').textContent = 'fetch done';
  });
</script>
</body></html>"#;

const WAIT: &str = r#"<!doctype html>
<html><head><title>Wait Fixture</title></head>
<body>
<div id="host"></div>
<div id="status">idle</div>
<button id="spawn" onclick="setTimeout(function () { var el = document.createElement('div'); el.id = 'late'; el.textContent = 'late text arrived'; document.getElementById('host').appendChild(el); }, 250)">spawn</button>
<button id="remove-late" onclick="setTimeout(function () { var host = document.getElementById('host'); host.innerHTML = ''; }, 200)">remove</button>
<button id="spawn-text" onclick="setTimeout(function () { document.getElementById('status').textContent = 'ready now'; }, 250)">text</button>
<button id="arm-js" onclick="setTimeout(function () { window.__flag = true; }, 250)">arm</button>
<button id="start-fetch" onclick="fetch('/api/delay').then(function (r) { return r.text(); }).then(function () { document.getElementById('status').textContent = 'fetch done'; })">fetch</button>
<button id="start-poll" onclick="window.__poll = setInterval(function () { fetch('/api/ping?t=' + Date.now()); }, 80)">poll</button>
<button id="stop-poll" onclick="clearInterval(window.__poll)">stop</button>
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
        .route("/spa", get(|| async { Html(SPA) }))
        .route("/spa/about", get(|| async { Html(SPA) }))
        .route("/spa/contact", get(|| async { Html(SPA) }))
        .route("/lazy", get(|| async { Html(LAZY) }))
        .route("/virtual", get(|| async { Html(VIRTUAL) }))
        .route("/wait", get(|| async { Html(WAIT) }))
        .route("/wait-fetch", get(|| async { Html(WAIT_FETCH) }))
        .route(
            "/api/delay",
            get(|| async {
                tokio::time::sleep(Duration::from_millis(300)).await;
                "delayed"
            }),
        )
        .route(
            "/api/ping",
            get(|| async {
                tokio::time::sleep(Duration::from_millis(30)).await;
                "pong"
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
        .env("OBSCURA_SSRF_ALLOWLIST", "127.0.0.1,::1")
        .process_group(0)
        .spawn()
        .expect("spawn fastink-engine service");
    let harness = Arc::new(Harness {
        child,
        base: format!("http://127.0.0.1:{port}"),
        fixture: format!("http://127.0.0.1:{fixture_port}"),
        client: reqwest::Client::builder()
            .timeout(Duration::from_secs(120))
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
            eprintln!("skipping real-engine dynamic page test: no engine binary available");
            return;
        };
        let _guard = SERIAL.lock().await;
        harness
    }};
}

fn item_texts(snap: &Value) -> Vec<String> {
    snap["data"]["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["text"].as_str().map(str::to_string))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn d01_spa_pushstate_route_reflected_in_snapshot() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/spa").await;
    let home = snapshot(&harness, &session).await;
    assert!(home["data"]["url"]
        .as_str()
        .unwrap_or_default()
        .ends_with("/spa"));
    assert!(home["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("Home view"));

    // pushState route change without a document reload.
    let (status, click) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#to-about"}}),
    )
    .await;
    assert_eq!(status, 200, "{click}");
    assert_eq!(click["ok"], true, "{click}");

    let about = snapshot(&harness, &session).await;
    assert!(
        about["data"]["url"]
            .as_str()
            .unwrap_or_default()
            .ends_with("/spa/about"),
        "snapshot did not see the pushState URL: {about}"
    );
    let aria = about["data"]["aria"].as_str().unwrap_or_default();
    assert!(aria.contains("About view"), "aria: {aria}");
    assert!(
        !aria.contains("Home view"),
        "old view still present: {aria}"
    );
    assert_eq!(about["data"]["route"]["changed"], true, "{about}");
    assert_eq!(about["data"]["route"]["previous_url"], home["data"]["url"]);
    assert_eq!(about["data"]["title"], "SPA About");

    // A second pushState route with the same document.
    let (_, click) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#to-contact"}}),
    )
    .await;
    assert_eq!(click["ok"], true, "{click}");
    let contact = snapshot(&harness, &session).await;
    assert!(contact["data"]["url"]
        .as_str()
        .unwrap_or_default()
        .ends_with("/spa/contact"));
    assert!(contact["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("Contact view"));

    // popstate back to the previous route.
    let (_, back) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#back"}}),
    )
    .await;
    assert_eq!(back["ok"], true, "{back}");
    tokio::time::sleep(Duration::from_millis(200)).await;
    let restored = snapshot(&harness, &session).await;
    assert!(
        restored["data"]["url"]
            .as_str()
            .unwrap_or_default()
            .ends_with("/spa/about"),
        "popstate did not restore the about route: {restored}"
    );
    assert!(restored["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("About view"));

    // Direct navigate to a SPA route URL serves the shell and renders the route.
    let (status, nav) = post_page(
        &harness,
        "navigate",
        json!({
            "session_id": session,
            "url": format!("{}/spa/contact", harness.fixture),
            "wait_for": {"kind": "selector", "selector": "#contact-only"},
            "timeout_ms": 5000
        }),
    )
    .await;
    assert_eq!(status, 200, "{nav}");
    assert_eq!(nav["ok"], true, "{nav}");
    assert_eq!(
        nav["data"]["wait_for"]["elapsed_ms"].as_u64().is_some(),
        true
    );
    let direct = snapshot(&harness, &session).await;
    assert!(direct["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("Contact view"));
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn d02_lazy_list_grows_after_two_scrolls_and_scroll_to_bottom() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/lazy").await;
    let before = snapshot(&harness, &session).await;
    let before_items = before["data"]["items"].as_array().unwrap().len();
    assert_eq!(before_items, 3, "initial feed: {before}");

    for _ in 0..2 {
        let (status, scroll) = post_page(
            &harness,
            "scroll",
            json!({"session_id": session, "delta_px": 600}),
        )
        .await;
        assert!(
            status == 200 || scroll["data"]["at_bottom"] == true,
            "scroll failed unexpectedly: {scroll}"
        );
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    let after = snapshot(&harness, &session).await;
    let after_items = after["data"]["items"].as_array().unwrap().len();
    assert!(
        after_items > before_items,
        "lazy feed did not grow after two scrolls: {before_items} -> {after_items}"
    );
    assert!(item_texts(&after).iter().any(|text| text == "Item 4"));
    assert!(item_texts(&after).iter().any(|text| text == "Item 6"));

    // Scroll-to-bottom waits for the remaining lazy batches and stops at the end.
    let (status, bottom) = post_page(
        &harness,
        "scroll",
        json!({"session_id": session, "to_bottom": true, "max_steps": 5, "timeout_ms": 6000}),
    )
    .await;
    assert_eq!(status, 200, "{bottom}");
    assert_eq!(bottom["ok"], true, "{bottom}");
    assert_eq!(bottom["data"]["mode"], "to_bottom");
    assert!(bottom["data"]["steps"].as_u64().unwrap() >= 1);
    assert!(bottom["data"]["max_steps"].as_u64().unwrap() == 5);
    assert!(
        bottom["data"]["height_after"].as_f64().unwrap()
            >= bottom["data"]["height_before"].as_f64().unwrap()
    );
    let final_snap = snapshot(&harness, &session).await;
    let final_items = final_snap["data"]["items"].as_array().unwrap().len();
    assert_eq!(final_items, 9, "lazy feed should settle at 9 items");
    assert!(item_texts(&final_snap).iter().any(|text| text == "Item 9"));
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn d03_wait_for_conditions_hit_and_time_out() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/wait").await;

    // selector appears (timeout would be Missing)
    let (_, click) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#spawn"}}),
    )
    .await;
    assert_eq!(click["ok"], true, "{click}");
    let (status, hit) = post_page(
        &harness,
        "wait",
        json!({
            "session_id": session,
            "wait_for": {"kind": "selector", "selector": "#late"},
            "timeout_ms": 3000
        }),
    )
    .await;
    assert_eq!(status, 200, "{hit}");
    assert_eq!(hit["ok"], true, "{hit}");
    assert!(hit["data"]["elapsed_ms"].as_u64().unwrap() < 3000);

    // selector disappears
    let (_, click) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#remove-late"}}),
    )
    .await;
    assert_eq!(click["ok"], true, "{click}");
    let (status, gone) = post_page(
        &harness,
        "wait",
        json!({
            "session_id": session,
            "wait_for": {"kind": "selector", "selector": "#late", "state": "absent"},
            "timeout_ms": 3000
        }),
    )
    .await;
    assert_eq!(status, 200, "{gone}");
    assert_eq!(gone["ok"], true, "{gone}");

    // selector timeout -> Missing
    let (status, miss) = post_page(
        &harness,
        "wait",
        json!({
            "session_id": session,
            "wait_for": {"kind": "selector", "selector": "#never"},
            "timeout_ms": 300
        }),
    )
    .await;
    assert_eq!(status, 422, "{miss}");
    assert_eq!(miss["ok"], false);
    assert_eq!(miss["data"]["error_kind"], "Missing");
    assert!(miss["reason"]
        .as_str()
        .unwrap_or_default()
        .contains("Missing"));

    // text appears + timeout
    let (_, click) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#spawn-text"}}),
    )
    .await;
    assert_eq!(click["ok"], true, "{click}");
    let (status, text_hit) = post_page(
        &harness,
        "wait",
        json!({
            "session_id": session,
            "wait_for": {"kind": "text", "text": "ready now"},
            "timeout_ms": 3000
        }),
    )
    .await;
    assert_eq!(status, 200, "{text_hit}");
    assert_eq!(text_hit["ok"], true, "{text_hit}");
    let (status, text_miss) = post_page(
        &harness,
        "wait",
        json!({
            "session_id": session,
            "wait_for": {"kind": "text", "text": "no-such-text-xyz"},
            "timeout_ms": 300
        }),
    )
    .await;
    assert_eq!(status, 422, "{text_miss}");
    assert_eq!(text_miss["data"]["error_kind"], "Missing");

    // js expression truthy + timeout
    let (_, click) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#arm-js"}}),
    )
    .await;
    assert_eq!(click["ok"], true, "{click}");
    let (status, js_hit) = post_page(
        &harness,
        "wait",
        json!({
            "session_id": session,
            "wait_for": {"kind": "js", "expression": "window.__flag === true"},
            "timeout_ms": 3000
        }),
    )
    .await;
    assert_eq!(status, 200, "{js_hit}");
    assert_eq!(js_hit["ok"], true, "{js_hit}");
    let (status, js_miss) = post_page(
        &harness,
        "wait",
        json!({
            "session_id": session,
            "wait_for": {"kind": "js", "expression": "window.__never === true"},
            "timeout_ms": 300
        }),
    )
    .await;
    assert_eq!(status, 422, "{js_miss}");
    assert_eq!(js_miss["data"]["error_kind"], "TimeoutError");
    assert!(js_miss["reason"]
        .as_str()
        .unwrap_or_default()
        .contains("TimeoutError"));

    // network idle timeout while polling keeps the network busy
    let (_, click) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#start-poll"}}),
    )
    .await;
    assert_eq!(click["ok"], true, "{click}");
    let (status, idle_miss) = post_page(
        &harness,
        "wait",
        json!({
            "session_id": session,
            "wait_for": {"kind": "network_idle", "idle_ms": 400},
            "timeout_ms": 600
        }),
    )
    .await;
    assert_eq!(status, 422, "{idle_miss}");
    assert_eq!(idle_miss["data"]["error_kind"], "TimeoutError");
    let (_, click) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#stop-poll"}}),
    )
    .await;
    assert_eq!(click["ok"], true, "{click}");

    // network idle hit: a page that fires a 300ms fetch on load must finish
    // the request before the page counts as idle.
    navigate(&harness, &session, "/wait-fetch").await;
    let (status, idle_hit) = post_page(
        &harness,
        "wait",
        json!({
            "session_id": session,
            "wait_for": {"kind": "network_idle", "idle_ms": 150},
            "timeout_ms": 4000
        }),
    )
    .await;
    assert_eq!(status, 200, "{idle_hit}");
    assert_eq!(idle_hit["ok"], true, "{idle_hit}");
    assert!(
        idle_hit["data"]["elapsed_ms"].as_u64().unwrap() >= 150,
        "network idle returned before its quiet window elapsed: {idle_hit}"
    );
    let (status, fetched) = post_page(
        &harness,
        "wait",
        json!({
            "session_id": session,
            "wait_for": {"kind": "text", "text": "fetch done"},
            "timeout_ms": 3000
        }),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(fetched["ok"], true, "{fetched}");

    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn d04_virtual_list_scroll_to_bottom_reads_last_row() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/virtual").await;
    let top = snapshot(&harness, &session).await;
    let top_items = item_texts(&top);
    assert!(
        top_items.iter().any(|text| text == "Row 0"),
        "virtual list did not render top rows: {top_items:?}"
    );
    assert!(
        !top_items.iter().any(|text| text == "Row 99"),
        "top window should not contain the last row: {top_items:?}"
    );

    let (status, bottom) = post_page(
        &harness,
        "scroll",
        json!({"session_id": session, "to_bottom": true, "max_steps": 3, "timeout_ms": 5000}),
    )
    .await;
    assert_eq!(status, 200, "{bottom}");
    assert_eq!(bottom["ok"], true, "{bottom}");
    assert_eq!(bottom["data"]["reached_bottom"], true, "{bottom}");
    let last = snapshot(&harness, &session).await;
    let last_items = last["data"]["items"].as_array().unwrap();
    assert!(
        last_items
            .iter()
            .any(|item| item["text"] == "Row 99" && item["index"] == 99),
        "virtual list did not expose the last rendered row: {last_items:?}"
    );
    assert!(
        item_texts(&last).iter().any(|text| text == "Row 99"),
        "virtual list item texts: {:?}",
        item_texts(&last)
    );
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn d05_scroll_into_view_and_cli_mcp_wait_entrypoints() {
    let harness = require_harness!();
    let binary = env!("CARGO_BIN_EXE_fastink-engine");
    let session = open(&harness).await;
    navigate(&harness, &session, "/lazy").await;

    // Scroll a specific item into view using a locator.
    let (status, into) = post_page(
        &harness,
        "scroll",
        json!({"session_id": session, "locator": {"selector": "#feed li:nth-child(3)"}, "block": "center"}),
    )
    .await;
    assert_eq!(status, 200, "{into}");
    assert_eq!(into["ok"], true, "{into}");
    assert_eq!(into["data"]["mode"], "into_view");
    assert_eq!(into["data"]["in_viewport"], true, "{into}");

    // Missing locator scroll is classified as Missing.
    let (status, missing) = post_page(
        &harness,
        "scroll",
        json!({"session_id": session, "locator": {"selector": "#no-such-row"}}),
    )
    .await;
    assert_eq!(status, 422, "{missing}");
    assert_eq!(missing["data"]["error_kind"], "Missing");

    // CLI: scroll --to-bottom and navigate --wait-for shorthand.
    let cli_bottom = Command::new(binary)
        .args([
            "page",
            "scroll",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--to-bottom",
            "--max-steps",
            "4",
            "--timeout-ms",
            "5000",
            "--json",
        ])
        .output()
        .expect("run cli page scroll");
    assert!(
        cli_bottom.status.success(),
        "cli scroll failed: {}",
        String::from_utf8_lossy(&cli_bottom.stderr)
    );
    let bottom_json: Value = serde_json::from_slice(&cli_bottom.stdout).expect("cli scroll json");
    assert_eq!(bottom_json["ok"], true, "{bottom_json}");
    assert_eq!(bottom_json["data"]["mode"], "to_bottom");

    let cli_nav = Command::new(binary)
        .args([
            "page",
            "navigate",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--url",
            &format!("{}/spa", harness.fixture),
            "--wait-for",
            "selector:#to-about",
            "--timeout-ms",
            "5000",
            "--json",
        ])
        .output()
        .expect("run cli page navigate");
    assert!(
        cli_nav.status.success(),
        "cli navigate --wait-for failed: {}",
        String::from_utf8_lossy(&cli_nav.stderr)
    );
    let nav_json: Value = serde_json::from_slice(&cli_nav.stdout).expect("cli navigate json");
    assert_eq!(nav_json["ok"], true, "{nav_json}");

    let cli_wait = Command::new(binary)
        .args([
            "page",
            "wait",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--wait-for",
            "js:document.querySelector('#to-about') !== null",
            "--timeout-ms",
            "3000",
            "--json",
        ])
        .output()
        .expect("run cli page wait");
    assert!(
        cli_wait.status.success(),
        "cli wait failed: {}",
        String::from_utf8_lossy(&cli_wait.stderr)
    );
    let wait_json: Value = serde_json::from_slice(&cli_wait.stdout).expect("cli wait json");
    assert_eq!(wait_json["ok"], true, "{wait_json}");

    // MCP: page_wait tool returns ok and the tool list exposes wait_for.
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
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{
                "name":"page_wait",
                "arguments":{
                    "session_id": session,
                    "wait_for":{"kind":"selector","selector":"#to-about"},
                    "timeout_ms": 3000
                }
            }})
        )
        .unwrap();
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{
                "name":"page_scroll",
                "arguments":{
                    "session_id": session,
                    "locator":{"selector":"#to-contact"},
                    "block":"center"
                }
            }})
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
    assert!(names.contains(&"page_wait"), "missing page_wait: {names:?}");
    let wait_reply = lines
        .iter()
        .find(|line| line["id"] == 3)
        .expect("page_wait reply");
    assert_eq!(wait_reply["result"]["isError"], false, "{wait_reply}");
    let wait_body: Value = serde_json::from_str(
        wait_reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default(),
    )
    .expect("page_wait ActionResult");
    assert_eq!(wait_body["ok"], true, "{wait_body}");
    let scroll_reply = lines
        .iter()
        .find(|line| line["id"] == 4)
        .expect("page_scroll reply");
    assert_eq!(scroll_reply["result"]["isError"], false, "{scroll_reply}");
    let scroll_body: Value = serde_json::from_str(
        scroll_reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default(),
    )
    .expect("page_scroll ActionResult");
    assert_eq!(scroll_body["ok"], true, "{scroll_body}");
    assert_eq!(scroll_body["data"]["mode"], "into_view");
    close(&harness, &session).await;
}
