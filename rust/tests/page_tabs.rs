//! End-to-end tests for multi-tab page sessions.
//!
//! Boots fastink-engine with the real obscura engine binary and a local
//! 127.0.0.1 fixture (SSRF allowlisted via OBSCURA_SSRF_ALLOWLIST), then
//! drives tabs over `POST /page/tab` and the `/page/<op>` endpoints, plus the
//! CLI and MCP entry points. When no engine binary is available the tests
//! print a skip notice instead of faking a pass.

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

const TAB_A: &str = r#"<!doctype html>
<html><head><title>Tab A</title></head>
<body>
<h1 id="which">tab-a</h1>
<button id="btn" onclick="document.getElementById('which').textContent='clicked-a'">Go</button>
</body></html>"#;

const TAB_B: &str = r#"<!doctype html>
<html><head><title>Tab B</title></head>
<body><h1 id="which">tab-b</h1></body></html>"#;

const TAB_C: &str = r#"<!doctype html>
<html><head><title>Tab C</title></head>
<body><h1 id="which">tab-c</h1></body></html>"#;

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

async fn harness(workers: u16) -> Option<Arc<Harness>> {
    let engine = engine_binary()?;
    let fixture_port = free_port();
    let fixture_listener = tokio::net::TcpListener::bind(("127.0.0.1", fixture_port))
        .await
        .expect("bind fixture port");
    let fixture_app = Router::new()
        .route("/a", get(|| async { Html(TAB_A) }))
        .route("/b", get(|| async { Html(TAB_B) }))
        .route("/c", get(|| async { Html(TAB_C) }));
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
            &workers.to_string(),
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

async fn open(harness: &Harness) -> (String, String) {
    let (status, body) = post_page(harness, "open", json!({})).await;
    assert_eq!(status, 200, "open failed: {body}");
    assert_eq!(body["ok"], true, "open not ok: {body}");
    let session = body["session_id"]
        .as_str()
        .expect("session id")
        .to_string();
    let tab = body["data"]["tab_id"].as_str().expect("tab id").to_string();
    (session, tab)
}

async fn tab(harness: &Harness, body: Value) -> (u16, Value) {
    post_page(harness, "tab", body).await
}

async fn navigate(harness: &Harness, session: &str, tab_id: Option<&str>, path: &str) -> Value {
    let mut body = json!({"session_id": session, "url": format!("{}{path}", harness.fixture)});
    if let Some(tab_id) = tab_id {
        body["tab_id"] = json!(tab_id);
    }
    let (status, reply) = post_page(harness, "navigate", body).await;
    assert_eq!(status, 200, "navigate failed: {reply}");
    assert_eq!(reply["ok"], true, "navigate not ok: {reply}");
    reply
}

async fn snapshot(harness: &Harness, session: &str, tab_id: Option<&str>) -> Value {
    let mut body = json!({"session_id": session});
    if let Some(tab_id) = tab_id {
        body["tab_id"] = json!(tab_id);
    }
    let (status, reply) = post_page(harness, "snapshot", body).await;
    assert_eq!(status, 200, "snapshot failed: {reply}");
    assert_eq!(reply["ok"], true, "snapshot not ok: {reply}");
    reply
}

async fn close_session(harness: &Harness, session: &str) {
    let (status, body) = post_page(harness, "close", json!({"session_id": session})).await;
    assert_eq!(status, 200, "close failed: {body}");
    assert_eq!(body["ok"], true, "close not ok: {body}");
}

fn tab_ids(list: &Value) -> Vec<String> {
    list["data"]["tabs"]
        .as_array()
        .expect("tabs array")
        .iter()
        .map(|tab| tab["tab_id"].as_str().expect("tab id").to_string())
        .collect()
}

macro_rules! require_harness {
    ($workers:expr) => {{
        let Some(harness) = harness($workers).await else {
            eprintln!("skipping real-engine tab test: no engine binary available");
            return;
        };
        let _guard = SERIAL.lock().await;
        harness
    }};
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tabs_open_navigate_switch_close_and_report_codes() {
    let harness = require_harness!(2);
    let (session, first) = open(&harness).await;

    navigate(&harness, &session, None, "/a").await;
    let snap = snapshot(&harness, &session, None).await;
    assert_eq!(snap["data"]["title"], "Tab A");
    assert_eq!(snap["data"]["tab_id"], first);

    let (status, created) = tab(
        &harness,
        json!({"session_id": session, "action": "new", "url": format!("{}/b", harness.fixture)}),
    )
    .await;
    assert_eq!(status, 200, "tab new failed: {created}");
    assert_eq!(created["ok"], true, "tab new not ok: {created}");
    let second = created["data"]["tab_id"]
        .as_str()
        .expect("new tab id")
        .to_string();
    assert_ne!(second, first);
    assert_eq!(created["data"]["active_tab_id"], second);
    assert_eq!(created["data"]["count"], 2);
    let second_entry = created["data"]["tabs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["tab_id"] == second)
        .expect("second tab entry");
    assert_eq!(second_entry["url"], format!("{}/b", harness.fixture));
    assert_eq!(second_entry["active"], true);

    let snap = snapshot(&harness, &session, None).await;
    assert_eq!(snap["data"]["title"], "Tab B");
    let snap_first = snapshot(&harness, &session, Some(&first)).await;
    assert_eq!(snap_first["data"]["title"], "Tab A");
    assert_eq!(snap_first["data"]["tab_id"], first);

    let (status, clicked) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "tab_id": first, "locator": {"selector": "#btn"}}),
    )
    .await;
    assert_eq!(status, 200, "{clicked}");
    assert_eq!(clicked["ok"], true, "click by tab_id failed: {clicked}");
    let snap_first = snapshot(&harness, &session, Some(&first)).await;
    assert!(snap_first["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("clicked-a"));

    let (status, listed) = tab(&harness, json!({"session_id": session, "action": "list"})).await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["ok"], true);
    assert_eq!(listed["data"]["active_tab_id"], second);
    assert_eq!(listed["data"]["count"], 2);
    assert_eq!(tab_ids(&listed), vec![first.clone(), second.clone()]);

    let (status, switched) = tab(
        &harness,
        json!({"session_id": session, "action": "switch", "tab_id": first}),
    )
    .await;
    assert_eq!(status, 200, "{switched}");
    assert_eq!(switched["ok"], true);
    assert_eq!(switched["data"]["active_tab_id"], first);
    let active_flags: Vec<bool> = switched["data"]["tabs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["active"].as_bool().unwrap())
        .collect();
    assert_eq!(active_flags, vec![true, false]);
    let snap = snapshot(&harness, &session, None).await;
    assert_eq!(snap["data"]["title"], "Tab A");

    let (status, closed) = tab(
        &harness,
        json!({"session_id": session, "action": "close", "tab_id": second}),
    )
    .await;
    assert_eq!(status, 200, "{closed}");
    assert_eq!(closed["ok"], true);
    assert_eq!(closed["data"]["closed_tab_id"], second);
    assert_eq!(closed["data"]["count"], 1);
    assert_eq!(closed["data"]["active_tab_id"], first);

    let (status, gone) = post_page(
        &harness,
        "snapshot",
        json!({"session_id": session, "tab_id": second}),
    )
    .await;
    assert_eq!(status, 422, "{gone}");
    assert_eq!(gone["ok"], false);
    assert_eq!(gone["code"], "tab_closed");
    assert!(gone["reason"].as_str().unwrap_or_default().contains("closed"));

    let (status, gone_switch) = tab(
        &harness,
        json!({"session_id": session, "action": "switch", "tab_id": second}),
    )
    .await;
    assert_eq!(status, 422, "{gone_switch}");
    assert_eq!(gone_switch["code"], "tab_closed");

    let (status, last) = tab(
        &harness,
        json!({"session_id": session, "action": "close", "tab_id": first}),
    )
    .await;
    assert_eq!(status, 422, "{last}");
    assert_eq!(last["ok"], false);
    assert_eq!(last["code"], "tab_last_open");
    let snap = snapshot(&harness, &session, None).await;
    assert_eq!(snap["data"]["title"], "Tab A");

    let (status, missing) = tab(
        &harness,
        json!({"session_id": session, "action": "switch"}),
    )
    .await;
    assert_eq!(status, 422, "{missing}");
    assert_eq!(missing["code"], "tab_id_required");

    let (status, bogus) = tab(
        &harness,
        json!({"session_id": session, "action": "teleport"}),
    )
    .await;
    assert_eq!(status, 422, "{bogus}");
    assert_eq!(bogus["code"], "invalid_tab_action");

    close_session(&harness, &session).await;
    let (status, after) = post_page(&harness, "snapshot", json!({"session_id": session})).await;
    assert_eq!(status, 422, "{after}");
    assert_eq!(after["ok"], false);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sessions_isolate_tabs_and_release_slots_on_close() {
    let harness = require_harness!(2);
    let (alpha, alpha_first) = open(&harness).await;
    let (beta, beta_first) = open(&harness).await;
    navigate(&harness, &alpha, None, "/a").await;
    navigate(&harness, &beta, None, "/c").await;

    let (_, created) = tab(&harness, json!({"session_id": alpha, "action": "new"})).await;
    assert_eq!(created["ok"], true, "{created}");
    let alpha_second = created["data"]["tab_id"]
        .as_str()
        .unwrap()
        .to_string();
    navigate(&harness, &alpha, Some(&alpha_second), "/b").await;

    let (_, alpha_list) = tab(&harness, json!({"session_id": alpha, "action": "list"})).await;
    assert_eq!(alpha_list["data"]["count"], 2);
    assert_eq!(tab_ids(&alpha_list), vec![alpha_first.clone(), alpha_second.clone()]);
    let (_, beta_list) = tab(&harness, json!({"session_id": beta, "action": "list"})).await;
    assert_eq!(beta_list["data"]["count"], 1);
    assert_eq!(tab_ids(&beta_list), vec![beta_first.clone()]);

    let (status, foreign) = post_page(
        &harness,
        "snapshot",
        json!({"session_id": beta, "tab_id": alpha_second}),
    )
    .await;
    assert_eq!(status, 422, "{foreign}");
    assert_eq!(foreign["code"], "tab_not_found");

    let (_, beta_snap) = post_page(&harness, "snapshot", json!({"session_id": beta})).await;
    assert_eq!(beta_snap["data"]["title"], "Tab C");

    close_session(&harness, &alpha).await;
    let (_, beta_list) = tab(&harness, json!({"session_id": beta, "action": "list"})).await;
    assert_eq!(beta_list["data"]["count"], 1);
    let snap = snapshot(&harness, &beta, Some(&beta_first)).await;
    assert_eq!(snap["data"]["title"], "Tab C");

    close_session(&harness, &beta).await;

    let first = open(&harness).await;
    let second = open(&harness).await;
    let (_, listed) = tab(&harness, json!({"session_id": first.0, "action": "list"})).await;
    assert_eq!(listed["ok"], true, "{listed}");
    assert_eq!(listed["data"]["count"], 1);
    close_session(&harness, &first.0).await;
    close_session(&harness, &second.0).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn same_session_requests_serialize_across_tabs() {
    let harness = require_harness!(2);
    let (session, first) = open(&harness).await;
    navigate(&harness, &session, None, "/a").await;
    let (_, created) = tab(
        &harness,
        json!({"session_id": session, "action": "new", "url": format!("{}/b", harness.fixture)}),
    )
    .await;
    assert_eq!(created["ok"], true, "{created}");
    let second = created["data"]["tab_id"].as_str().unwrap().to_string();

    let (a, b, c, d) = tokio::join!(
        snapshot(&harness, &session, Some(&first)),
        snapshot(&harness, &session, Some(&second)),
        snapshot(&harness, &session, Some(&first)),
        snapshot(&harness, &session, Some(&second)),
    );
    assert_eq!(a["data"]["title"], "Tab A");
    assert_eq!(b["data"]["title"], "Tab B");
    assert_eq!(c["data"]["title"], "Tab A");
    assert_eq!(d["data"]["title"], "Tab B");
    close_session(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_and_mcp_tab_entry_points_match_http() {
    let harness = require_harness!(2);
    let binary = env!("CARGO_BIN_EXE_fastink-engine");
    let (session, first) = open(&harness).await;
    navigate(&harness, &session, None, "/a").await;

    let cli_new = Command::new(binary)
        .args([
            "page",
            "tab",
            "--op",
            "new",
            "--session",
            &session,
            "--url",
            &format!("{}/b", harness.fixture),
            "-e",
            &harness.base,
            "--json",
        ])
        .output()
        .expect("run cli page tab new");
    assert!(
        cli_new.status.success(),
        "cli page tab new failed: {}",
        String::from_utf8_lossy(&cli_new.stderr)
    );
    let created: Value = serde_json::from_slice(&cli_new.stdout).expect("cli tab new json");
    assert_eq!(created["ok"], true, "{created}");
    let second = created["data"]["tab_id"].as_str().unwrap().to_string();
    assert_ne!(second, first);

    let cli_list = Command::new(binary)
        .args([
            "page",
            "tab",
            "--op",
            "list",
            "--session",
            &session,
            "-e",
            &harness.base,
            "--json",
        ])
        .output()
        .expect("run cli page tab list");
    assert!(cli_list.status.success());
    let listed: Value = serde_json::from_slice(&cli_list.stdout).expect("cli tab list json");
    assert_eq!(listed["data"]["count"], 2);
    assert_eq!(listed["data"]["active_tab_id"], second);

    let cli_switch = Command::new(binary)
        .args([
            "page",
            "tab",
            "--op",
            "switch",
            "--session",
            &session,
            "--tab-id",
            &first,
            "-e",
            &harness.base,
            "--json",
        ])
        .output()
        .expect("run cli page tab switch");
    assert!(cli_switch.status.success());
    let switched: Value = serde_json::from_slice(&cli_switch.stdout).expect("cli tab switch json");
    assert_eq!(switched["data"]["active_tab_id"], first);

    let cli_close = Command::new(binary)
        .args([
            "page",
            "tab",
            "--op",
            "close",
            "--session",
            &session,
            "--tab-id",
            &second,
            "-e",
            &harness.base,
            "--json",
        ])
        .output()
        .expect("run cli page tab close");
    assert!(cli_close.status.success());
    let closed: Value = serde_json::from_slice(&cli_close.stdout).expect("cli tab close json");
    assert_eq!(closed["data"]["closed_tab_id"], second);
    assert_eq!(closed["data"]["count"], 1);

    let cli_closed = Command::new(binary)
        .args([
            "page",
            "snapshot",
            "--session",
            &session,
            "--tab-id",
            &second,
            "-e",
            &harness.base,
            "--json",
        ])
        .output()
        .expect("run cli page snapshot on closed tab");
    assert!(!cli_closed.status.success());
    let stderr = String::from_utf8_lossy(&cli_closed.stderr);
    let stdout = String::from_utf8_lossy(&cli_closed.stdout);
    assert!(
        stderr.contains("closed") || stdout.contains("tab_closed"),
        "closed tab error not surfaced: stderr={stderr} stdout={stdout}"
    );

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
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"page_tab","arguments":{"session_id":session,"action":"list"}}})
        )
        .unwrap();
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"page_tab","arguments":{"session_id":session,"action":"close","tab_id":first}}})
        )
        .unwrap();
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"page_tab","arguments":{"session_id":session,"action":"new","url":format!("{}/c", harness.fixture)}}})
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
    assert!(names.contains(&"page_tab"), "missing page_tab: {names:?}");

    let list_reply = lines
        .iter()
        .find(|line| line["id"] == 3)
        .expect("page_tab list reply");
    assert_eq!(list_reply["result"]["isError"], false, "{list_reply}");
    let list_body: Value =
        serde_json::from_str(list_reply["result"]["content"][0]["text"].as_str().unwrap())
            .expect("mcp tab list body");
    assert_eq!(list_body["ok"], true, "{list_body}");
    assert_eq!(list_body["data"]["count"], 1);

    let last_reply = lines
        .iter()
        .find(|line| line["id"] == 4)
        .expect("page_tab close last reply");
    assert_eq!(last_reply["result"]["isError"], true, "{last_reply}");
    let last_text = last_reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        last_text.contains("tab_last_open"),
        "MCP last-tab error missing code: {last_text}"
    );

    let new_reply = lines
        .iter()
        .find(|line| line["id"] == 5)
        .expect("page_tab new reply");
    assert_eq!(new_reply["result"]["isError"], false, "{new_reply}");
    let new_body: Value =
        serde_json::from_str(new_reply["result"]["content"][0]["text"].as_str().unwrap())
            .expect("mcp tab new body");
    assert_eq!(new_body["ok"], true, "{new_body}");
    let added = new_body["data"]["tab_id"].as_str().unwrap().to_string();

    let snap = snapshot(&harness, &session, Some(&added)).await;
    assert_eq!(snap["data"]["title"], "Tab C");
    close_session(&harness, &session).await;
}
