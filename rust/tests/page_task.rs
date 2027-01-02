//! Real-engine end-to-end tests for element semantics and `POST /page/task`.
//!
//! Boots fastink-engine with the real obscura engine binary and a local
//! 127.0.0.1 fixture server (allowlisted through `OBSCURA_SSRF_ALLOWLIST`),
//! then drives the task endpoint, its CLI and MCP entry points. Without an
//! engine binary the tests print a skip notice instead of faking a pass.

use std::io::Write;
use std::net::TcpListener;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::response::Html;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::sync::Mutex;

const FIXTURE: &str = r#"<!doctype html>
<html><head><title>Task fixture</title></head>
<body>
<a href="/page2">Next page</a>
<button id="login" type="button" onclick="document.getElementById('status').textContent='登录成功'">登录</button>
<div id="status">idle</div>
<label for="search">搜索</label>
<input id="search" name="q" placeholder="搜索关键词" oninput="document.getElementById('typed-out').textContent=this.value">
<div id="typed-out"></div>
<button id="confirm" type="button" onclick="document.getElementById('status').textContent='已确认'">确认下单操作</button>
<form id="signup" action="/submitted" method="get">
  <label for="user">用户名</label>
  <input id="user" name="user" type="text">
  <input id="agree" type="checkbox" name="agree">
  <label for="agree">同意协议</label>
  <select id="plan" name="plan"><option value="free">免费</option><option value="pro">专业</option></select>
  <button id="submit" type="submit">提交</button>
</form>
</body></html>"#;

const PAGE_TWO: &str = r#"<!doctype html>
<html><head><title>Second page</title></head>
<body><h1>Second page body</h1></body></html>"#;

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

async fn harness_with_env(envs: &[(&str, String)]) -> Option<Arc<Harness>> {
    let engine = engine_binary()?;
    let fixture_port = free_port();
    let fixture_listener = tokio::net::TcpListener::bind(("127.0.0.1", fixture_port))
        .await
        .expect("bind fixture port");
    let fixture_app = Router::new()
        .route("/", get(|| async { Html(FIXTURE) }))
        .route("/page2", get(|| async { Html(PAGE_TWO) }))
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
    let mut command = Command::new(binary);
    command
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
        .process_group(0);
    for (key, value) in envs {
        command.env(key, value);
    }
    let child = command.spawn().expect("spawn fastink-engine service");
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

async fn harness() -> Option<Arc<Harness>> {
    harness_with_env(&[]).await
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
    body
}

async fn close(harness: &Harness, session: &str) {
    let _ = post_page(harness, "close", json!({"session_id": session})).await;
}

macro_rules! require_harness {
    () => {{
        let Some(harness) = harness().await else {
            eprintln!("skipping real-engine task test: no engine binary available");
            return;
        };
        let _guard = SERIAL.lock().await;
        harness
    }};
}

fn find_by_selector<'a>(snap: &'a Value, selector: &str) -> &'a Value {
    snap["data"]["refs"]
        .as_object()
        .expect("refs map")
        .values()
        .find(|entry| entry["selector"] == selector)
        .unwrap_or_else(|| panic!("no ref with selector {selector}: {snap}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t01_snapshot_carries_element_semantics() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let snap = snapshot(&harness, &session).await;

    let login = find_by_selector(&snap, "#login");
    assert_eq!(login["role"], "button");
    assert_eq!(login["name"], "登录");
    assert_eq!(login["text"], "登录");
    assert_eq!(login["tag"], "button");
    assert_eq!(login["actions"], json!(["click"]));
    assert_eq!(login["visible"], true);
    assert_eq!(login["enabled"], true);
    assert_eq!(login["clickable"], true);
    assert_eq!(login["in_viewport"], true);
    assert!(login["form"].is_null());

    let search = find_by_selector(&snap, "#search");
    assert_eq!(search["role"], "textbox");
    assert_eq!(search["name"], "搜索");
    assert_eq!(search["placeholder"], "搜索关键词");
    let actions = search["actions"].as_array().unwrap();
    assert!(actions.iter().any(|action| action == "fill"));
    assert!(actions.iter().any(|action| action == "type_text"));
    assert!(search["form"].is_null());

    let user = find_by_selector(&snap, "#user");
    assert_eq!(user["role"], "textbox");
    assert_eq!(user["name"], "用户名");
    assert_eq!(user["form"]["id"], "signup");
    assert_eq!(user["form"]["action"], "/submitted");
    assert_eq!(user["form"]["method"], "get");

    let agree = find_by_selector(&snap, "#agree");
    assert_eq!(agree["role"], "checkbox");
    assert_eq!(agree["name"], "同意协议");

    let plan = find_by_selector(&snap, "#plan");
    assert_eq!(plan["role"], "select");

    let link = find_by_selector(&snap, "a[href]");
    assert_eq!(link["role"], "link");
    assert_eq!(link["name"], "Next page");
    assert_eq!(link["href"], "/page2");

    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t02_task_opens_clicks_fills_and_screenshots() {
    let harness = require_harness!();
    let session = open(&harness).await;
    let (status, body) = post_page(
        &harness,
        "task",
        json!({
            "session": session,
            "url": format!("{}/", harness.fixture),
            "task": "点击登录按钮，在搜索框输入 Rust，然后截图",
            "limits": {"max_steps": 10, "timeout_ms": 20000}
        }),
    )
    .await;
    assert_eq!(status, 200, "task failed: {body}");
    assert_eq!(body["ok"], true, "{body}");
    assert_eq!(body["action"], "task");
    assert_eq!(body["session_id"], session);
    assert_eq!(body["data"]["planner"], "deterministic");
    let steps = body["data"]["steps"].as_array().expect("steps");
    assert_eq!(steps.len(), 4, "{steps:?}");
    assert_eq!(steps[0]["op"], "navigate");
    assert_eq!(steps[0]["ok"], true);
    assert_eq!(steps[1]["op"], "click");
    assert_eq!(steps[1]["ok"], true);
    assert_eq!(steps[1]["resolved"]["name"], "登录");
    assert_eq!(steps[1]["locator"]["selector"], "#login");
    assert_eq!(steps[2]["op"], "fill");
    assert_eq!(steps[2]["ok"], true);
    assert_eq!(steps[2]["resolved"]["name"], "搜索");
    assert_eq!(steps[2]["data"]["value"], "Rust");
    assert_eq!(steps[3]["op"], "screenshot");
    assert_eq!(steps[3]["ok"], true);
    assert!(steps[3]["data"]["bytes"].as_u64().unwrap() > 0);
    assert!(!steps[3]["data"]["png_base64"]
        .as_str()
        .unwrap_or_default()
        .is_empty());

    let after = snapshot(&harness, &session).await;
    let aria = after["data"]["aria"].as_str().unwrap_or_default();
    assert!(
        aria.contains("登录成功"),
        "aria missing click effect: {aria}"
    );
    assert!(aria.contains("Rust"), "aria missing fill value: {aria}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t03_task_reports_semantics_and_auto_session_lifecycle() {
    let harness = require_harness!();
    let (status, body) = post_page(
        &harness,
        "task",
        json!({
            "url": format!("{}/", harness.fixture),
            "task": "截图",
            "limits": {"timeout_ms": 20000}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["ok"], true, "{body}");
    let session = body["session_id"].as_str().expect("session id");
    assert!(session.starts_with("p-"), "{session}");
    let steps = body["data"]["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0]["op"], "navigate");
    assert_eq!(steps[1]["op"], "screenshot");
    // the owned session is closed when the task finishes
    let (status, snap) = post_page(&harness, "snapshot", json!({"session_id": session})).await;
    assert_eq!(status, 422, "owned session should be closed: {snap}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t04_locate_failure_retries_once_with_broader_strategy() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let (status, body) = post_page(
        &harness,
        "task",
        json!({
            "session": session,
            "task": "点击确认下单按钮",
            "limits": {"max_steps": 6, "timeout_ms": 20000}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["ok"], true, "{body}");
    let steps = body["data"]["steps"].as_array().expect("steps");
    assert_eq!(steps.len(), 2, "{steps:?}");
    assert_eq!(steps[0]["ok"], false);
    assert_eq!(steps[0]["attempt"], 1);
    assert_eq!(steps[0]["strategy"], "primary");
    assert!(steps[0]["reason"]
        .as_str()
        .unwrap_or_default()
        .contains("no element matches target"));
    assert_eq!(steps[1]["ok"], true);
    assert_eq!(steps[1]["attempt"], 2);
    assert_eq!(steps[1]["strategy"], "fallback");
    assert_eq!(steps[1]["retry_of"], 1);
    assert_eq!(steps[1]["resolved"]["name"], "确认下单操作");

    let after = snapshot(&harness, &session).await;
    let aria = after["data"]["aria"].as_str().unwrap_or_default();
    assert!(aria.contains("已确认"), "retry click did not land: {aria}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t05_missing_element_fails_after_one_retry() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let (status, body) = post_page(
        &harness,
        "task",
        json!({
            "session": session,
            "task": "点击不存在的按钮",
            "limits": {"max_steps": 6, "timeout_ms": 20000}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["ok"], false);
    let reason = body["reason"].as_str().unwrap_or_default();
    assert!(reason.contains("click failed"), "{reason}");
    let steps = body["data"]["steps"].as_array().expect("steps");
    assert_eq!(steps.len(), 2, "{steps:?}");
    assert_eq!(steps[0]["attempt"], 1);
    assert_eq!(steps[1]["attempt"], 2);
    assert_eq!(steps[1]["retry_of"], 1);
    assert_eq!(steps[1]["ok"], false);
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t06_task_times_out_within_limit() {
    let harness = require_harness!();
    let session = open(&harness).await;
    let started = Instant::now();
    let (status, body) = post_page(
        &harness,
        "task",
        json!({
            "session": session,
            "url": format!("{}/hang", harness.fixture),
            "task": "点击登录按钮",
            "limits": {"max_steps": 4, "timeout_ms": 1500}
        }),
    )
    .await;
    let elapsed = started.elapsed();
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["ok"], false);
    let reason = body["reason"].as_str().unwrap_or_default();
    assert!(reason.contains("timed out"), "{reason}");
    assert!(reason.contains("1500ms"), "{reason}");
    assert!(
        elapsed < Duration::from_secs(12),
        "timeout took too long: {elapsed:?}"
    );
    let steps = body["data"]["steps"].as_array().expect("steps");
    assert_eq!(steps.last().unwrap()["ok"], false);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t07_task_rejects_malformed_requests_like_page_endpoints() {
    let harness = require_harness!();
    let (status, missing) = post_page(&harness, "task", json!({"session": "x"})).await;
    assert_eq!(status, 422, "{missing}");
    assert_eq!(missing["reason"], "task is required");

    let (status, bad_limit) = post_page(
        &harness,
        "task",
        json!({"task": "截图", "limits": {"max_steps": 0}}),
    )
    .await;
    assert_eq!(status, 422, "{bad_limit}");
    assert!(bad_limit["reason"]
        .as_str()
        .unwrap_or_default()
        .contains("max_steps"));

    let (status, unparseable) = post_page(&harness, "task", json!({"task": "今天天气不错"})).await;
    assert_eq!(status, 422, "{unparseable}");
    assert!(unparseable["reason"]
        .as_str()
        .unwrap_or_default()
        .starts_with("planner could not parse task"));

    let (status, endpoint) = post_page(&harness, "nope", json!({})).await;
    assert_eq!(status, 404, "{endpoint}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t08_cli_and_mcp_expose_page_task() {
    let harness = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let binary = env!("CARGO_BIN_EXE_fastink-engine");

    let cli = Command::new(binary)
        .args([
            "page",
            "task",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--task",
            "点击登录按钮，然后截图",
            "--max-steps",
            "5",
            "--timeout-ms",
            "15000",
            "--json",
        ])
        .output()
        .expect("run cli page task");
    assert!(
        cli.status.success(),
        "cli page task failed: {}",
        String::from_utf8_lossy(&cli.stderr)
    );
    let body: Value = serde_json::from_slice(&cli.stdout).expect("cli task json");
    assert_eq!(body["ok"], true, "{body}");
    assert_eq!(body["action"], "task");
    let steps = body["data"]["steps"].as_array().unwrap();
    assert_eq!(steps[0]["op"], "click");
    assert_eq!(steps[1]["op"], "screenshot");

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
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"page_task","arguments":{
                "session_id": session,
                "task": "截图",
                "limits": {"max_steps": 3, "timeout_ms": 15000}
            }}})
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
    assert!(names.contains(&"page_task"), "missing page_task: {names:?}");
    let call_reply = lines
        .iter()
        .find(|line| line["id"] == 3)
        .expect("page_task reply");
    assert_eq!(call_reply["result"]["isError"], false, "{call_reply}");
    let call_text = call_reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    let call_body: Value = serde_json::from_str(call_text).expect("mcp ActionResult json");
    assert_eq!(call_body["ok"], true, "{call_body}");
    assert_eq!(call_body["data"]["steps"][0]["op"], "screenshot");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn t09_model_planner_used_when_configured_and_falls_back_on_error() {
    let Some(_engine) = engine_binary() else {
        eprintln!("skipping real-engine task test: no engine binary available");
        return;
    };
    let _guard = SERIAL.lock().await;

    let model_port = free_port();
    let model_app = Router::new().route(
        "/v1/chat/completions",
        post(|body: Json<Value>| async move {
            let text = body.0.to_string();
            if text.contains("FAIL_MODEL") {
                return (
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error": "boom"})),
                );
            }
            let content = json!({
                "steps": [{"op": "click", "target": {"role": "button", "name": "登录"}}, {"op": "screenshot"}]
            })
            .to_string();
            (
                axum::http::StatusCode::OK,
                Json(json!({
                    "choices": [{"message": {"role": "assistant", "content": content}}]
                })),
            )
        }),
    );
    let model_listener = tokio::net::TcpListener::bind(("127.0.0.1", model_port))
        .await
        .expect("bind model port");
    tokio::spawn(async move {
        let _ = axum::serve(model_listener, model_app).await;
    });

    let Some(harness) = harness_with_env(&[
        ("OPENAI_API_KEY", "test-key".to_string()),
        (
            "OPENAI_BASE_URL",
            format!("http://127.0.0.1:{model_port}/v1"),
        ),
        ("OPENAI_MODEL", "fake-model".to_string()),
    ])
    .await
    else {
        eprintln!("skipping real-engine task test: no engine binary available");
        return;
    };

    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let (status, body) = post_page(
        &harness,
        "task",
        json!({
            "session": session,
            "task": "随便描述一下这个任务",
            "limits": {"max_steps": 5, "timeout_ms": 15000}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["ok"], true, "{body}");
    assert_eq!(body["data"]["planner"], "openai");
    assert!(body["data"].get("planner_error").is_none(), "{body}");
    let steps = body["data"]["steps"].as_array().unwrap();
    assert_eq!(steps[0]["op"], "click");
    assert_eq!(steps[0]["resolved"]["name"], "登录");
    assert_eq!(steps[1]["op"], "screenshot");

    // Provider error → deterministic planner takes over.
    let (status, fallback) = post_page(
        &harness,
        "task",
        json!({
            "session": session,
            "task": "FAIL_MODEL 截图",
            "limits": {"max_steps": 5, "timeout_ms": 15000}
        }),
    )
    .await;
    assert_eq!(status, 200, "{fallback}");
    assert_eq!(fallback["ok"], true, "{fallback}");
    assert_eq!(fallback["data"]["planner"], "deterministic");
    assert!(fallback["data"]["planner_error"]
        .as_str()
        .unwrap_or_default()
        .contains("HTTP 500"));
    assert_eq!(fallback["data"]["steps"][0]["op"], "screenshot");
    close(&harness, &session).await;
}
