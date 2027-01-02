//! End-to-end tests for crash detection, `/page/recover` and the action-level
//! retry policy. Every test boots the real `fastink-engine` service with the
//! real obscura engine binary and a local fixture server; when no engine
//! binary is available the tests print a skip notice instead of faking a pass.
//!
//! Run:
//!   OBSCURA_SSRF_ALLOWLIST=127.0.0.1,::1 \
//!     FASTINK_TEST_ENGINE=/root/work/rel/obscura \
//!     cargo test --test page_recovery -- --test-threads=1 --nocapture

use std::fs;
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

const ROOT: &str = r#"<!doctype html>
<html><head><title>Recovery fixture</title></head>
<body>
<button id="btn" onclick="document.getElementById('out').textContent='clicked'">Click me</button>
<div id="out">initial</div>
<input id="name" type="text">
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
    for key in ["FASTINK_TEST_ENGINE", "FASTINK_OBSCURA_BIN"] {
        if let Ok(path) = std::env::var(key) {
            let path = PathBuf::from(path);
            if path.exists() {
                return Some(path);
            }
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

async fn harness() -> Option<Arc<Harness>> {
    let engine = engine_binary()?;
    let fixture_port = free_port();
    let fixture_listener = tokio::net::TcpListener::bind(("127.0.0.1", fixture_port))
        .await
        .expect("bind fixture port");
    let fixture_app = Router::new()
        .route("/", get(|| async { Html(ROOT) }))
        .route(
            "/hang",
            get(|| async {
                tokio::time::sleep(Duration::from_secs(60)).await;
                Html("<html><title>late</title></html>")
            }),
        )
        .route(
            "/hang2",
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
            "2",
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

async fn close(harness: &Harness, session: &str) {
    let (status, body) = post_page(harness, "close", json!({"session_id": session})).await;
    assert_eq!(status, 200, "close failed: {body}");
    assert_eq!(body["ok"], true, "close not ok: {body}");
}

/// Parent pid of `pid` from `/proc/<pid>/stat` (`pid (comm) state ppid ...`).
fn parent_pid(pid: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let rest = stat.rsplit_once(')')?.1;
    rest.split_whitespace().nth(1)?.parse().ok()
}

/// The service's browser worker process (`fastink-engine worker ...`): a child
/// of the spawned service whose command line carries the `worker` subcommand.
fn worker_pid(harness: &Harness) -> Option<u32> {
    let parent = harness.child.id();
    fs::read_dir("/proc")
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().to_string_lossy().parse::<u32>().ok())
        .find(|pid| {
            parent_pid(*pid) == Some(parent)
                && fs::read_to_string(format!("/proc/{pid}/cmdline"))
                    .map(|cmdline| cmdline.contains("worker"))
                    .unwrap_or(false)
        })
}

fn kill_worker(harness: &Harness) -> u32 {
    let pid = worker_pid(harness).expect("service has a browser worker");
    unsafe {
        libc::kill(pid as i32, libc::SIGKILL);
    }
    pid
}

macro_rules! require_harness {
    () => {{
        let Some(harness) = harness().await else {
            eprintln!("skipping real-engine recovery test: no engine binary available");
            return;
        };
        harness
    }};
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r01_worker_crash_returns_crashed_and_recover_rebuilds_same_session() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let killed = kill_worker(&harness);
    eprintln!("killed worker pid {killed}");
    tokio::time::sleep(Duration::from_millis(250)).await;

    // The killed worker takes the session with it: the action is classified
    // Crashed after one automatic retry of the retryable failure.
    let (status, snap) = post_page(&harness, "snapshot", json!({"session_id": session})).await;
    assert_eq!(status, 422, "{snap}");
    assert_eq!(snap["ok"], false, "{snap}");
    assert_eq!(snap["error_kind"], "Crashed", "{snap}");
    assert_eq!(snap["attempts"], 2, "{snap}");
    assert_eq!(snap["session_id"], session, "{snap}");

    // The slot is back: with two worker slots both fresh sessions open, while
    // the crashed one still occupies nothing.
    let first = open(&harness).await;
    let second = open(&harness).await;
    close(&harness, &first).await;
    close(&harness, &second).await;

    // Recover rebuilds page/context under the original session id and
    // reopens the last URL the session visited.
    let (status, recovered) = post_page(&harness, "recover", json!({"session_id": session})).await;
    assert_eq!(status, 200, "{recovered}");
    assert_eq!(recovered["ok"], true, "{recovered}");
    assert_eq!(recovered["action"], "recover", "{recovered}");
    assert_eq!(recovered["session_id"], session, "{recovered}");
    assert_eq!(recovered["data"]["reopened"], true, "{recovered}");
    assert_eq!(
        recovered["data"]["url"],
        format!("{}/", harness.fixture),
        "{recovered}"
    );

    // The same session keeps working after recovery.
    let (status, snap) = post_page(&harness, "snapshot", json!({"session_id": session})).await;
    assert_eq!(status, 200, "{snap}");
    assert_eq!(snap["ok"], true, "{snap}");
    assert_eq!(snap["data"]["title"], "Recovery fixture", "{snap}");
    let (status, click) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#btn"}}),
    )
    .await;
    assert_eq!(status, 200, "{click}");
    assert_eq!(click["ok"], true, "{click}");
    let (_, after) = post_page(&harness, "snapshot", json!({"session_id": session})).await;
    assert!(
        after["data"]["aria"]
            .as_str()
            .unwrap_or_default()
            .contains("clicked"),
        "{after}"
    );
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r02_timeout_is_retried_once_and_attempts_are_reported() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;

    let started = Instant::now();
    let (status, timeout) = post_page(
        &harness,
        "navigate",
        json!({
            "session_id": session,
            "url": format!("{}/hang", harness.fixture),
            "timeout_ms": 400,
        }),
    )
    .await;
    assert_eq!(status, 422, "{timeout}");
    assert_eq!(timeout["ok"], false, "{timeout}");
    assert_eq!(timeout["error_kind"], "TimeoutError", "{timeout}");
    assert_eq!(timeout["attempts"], 2, "{timeout}");
    // The retry runs against a page whose first navigation is still pending;
    // the engine blocks Runtime.evaluate until its own CDP timeout, so the
    // second attempt takes tens of seconds on that stuck page. Still bounded.
    assert!(
        started.elapsed() < Duration::from_secs(75),
        "retry should be bounded, took {:?}",
        started.elapsed()
    );

    // max_retries=0 turns the automatic retry off.
    let (status, single) = post_page(
        &harness,
        "navigate",
        json!({
            "session_id": session,
            "url": format!("{}/hang2", harness.fixture),
            "timeout_ms": 300,
            "max_retries": 0,
        }),
    )
    .await;
    assert_eq!(status, 422, "{single}");
    assert_eq!(single["error_kind"], "TimeoutError", "{single}");
    assert_eq!(single["attempts"], 1, "{single}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r03_missing_element_is_not_retried() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let (status, missing) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#does-not-exist"}}),
    )
    .await;
    assert_eq!(status, 422, "{missing}");
    assert_eq!(missing["ok"], false, "{missing}");
    assert_eq!(missing["error_kind"], "Missing", "{missing}");
    assert_eq!(missing["attempts"], 1, "{missing}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r04_cli_and_mcp_expose_recover() {
    let harness = require_harness!();
    let binary = env!("CARGO_BIN_EXE_fastink-engine");

    let cli_open = Command::new(binary)
        .args(["page", "open", "-e", &harness.base, "--json"])
        .output()
        .expect("run cli page open");
    assert!(cli_open.status.success());
    let opened: Value = serde_json::from_slice(&cli_open.stdout).expect("cli open json");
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

    kill_worker(&harness);
    tokio::time::sleep(Duration::from_millis(250)).await;
    let cli_recover = Command::new(binary)
        .args([
            "page",
            "recover",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--json",
        ])
        .output()
        .expect("run cli page recover");
    assert!(
        cli_recover.status.success(),
        "cli recover failed: {}",
        String::from_utf8_lossy(&cli_recover.stderr)
    );
    let recovered: Value = serde_json::from_slice(&cli_recover.stdout).expect("cli recover json");
    assert_eq!(recovered["ok"], true, "{recovered}");
    assert_eq!(recovered["session_id"], session, "{recovered}");
    assert_eq!(recovered["data"]["reopened"], true, "{recovered}");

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
    assert_eq!(snap["data"]["title"], "Recovery fixture", "{snap}");

    kill_worker(&harness);
    tokio::time::sleep(Duration::from_millis(250)).await;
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
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"page_recover","arguments":{"session_id":session}}})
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
    assert!(
        names.contains(&"page_recover"),
        "missing MCP tool page_recover: {names:?}"
    );
    let call_reply = lines
        .iter()
        .find(|line| line["id"] == 3)
        .expect("page_recover reply");
    assert_eq!(call_reply["result"]["isError"], false, "{call_reply}");
    let call_text = call_reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    let call_body: Value = serde_json::from_str(call_text).expect("mcp ActionResult json");
    assert_eq!(call_body["ok"], true, "{call_body}");
    assert_eq!(call_body["session_id"], session, "{call_body}");
    close(&harness, &session).await;
}
