//! End-to-end coverage for the MCP `page_*` tools and the CLI `page <op>`
//! actions.
//!
//! Every test boots fastink-engine with the real obscura engine binary and a
//! local 127.0.0.1 fixture server (SSRF allowlist `127.0.0.1,::1`), then drives
//! the live page through the MCP stdio server or the CLI subcommand. When no
//! engine binary is available the tests print a skip notice instead of faking
//! a pass.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::response::Html;
use axum::routing::get;
use axum::Router;
use base64::Engine as _;
use serde_json::{json, Value};
use tokio::sync::Mutex;

const ROOT: &str = r#"<!doctype html>
<html><head><title>Entry fixture</title></head>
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
<body><h1 id="only-two">Second page body</h1></body></html>"#;

const SUBMITTED: &str = r#"<!doctype html>
<html><head><title>Submitted</title></head>
<body><h1>Submitted form</h1></body></html>"#;

struct Harness {
    child: Child,
    base: String,
    fixture: String,
    state_dir: PathBuf,
    client: reqwest::Client,
}

impl Drop for Harness {
    fn drop(&mut self) {
        unsafe {
            libc::kill(-(self.child.id() as i32), libc::SIGKILL);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.state_dir);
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
        .route("/submitted", get(|| async { Html(SUBMITTED) }));
    tokio::spawn(async move {
        let _ = axum::serve(fixture_listener, fixture_app).await;
    });
    let state_dir = std::env::temp_dir().join(format!(
        "fastink-entry-e2e-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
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
        .env("OBSCURA_STATE_DIR", &state_dir)
        .process_group(0)
        .spawn()
        .expect("spawn fastink-engine service");
    let harness = Arc::new(Harness {
        child,
        base: format!("http://127.0.0.1:{port}"),
        fixture: format!("http://127.0.0.1:{fixture_port}"),
        state_dir,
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

macro_rules! require_harness {
    () => {{
        let guard = SERIAL.lock().await;
        let Some(harness) = harness().await else {
            drop(guard);
            eprintln!("skipping real-engine entry test: no engine binary available");
            return;
        };
        (harness, guard)
    }};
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

async fn snapshot(harness: &Harness, session: &str) -> Value {
    let (status, body) = post_page(harness, "snapshot", json!({"session_id": session})).await;
    assert_eq!(status, 200, "snapshot failed: {body}");
    assert_eq!(body["ok"], true, "snapshot not ok: {body}");
    body
}

async fn wait_for_submitted(harness: &Harness, session: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let snap = snapshot(harness, session).await;
        let url = snap["data"]["url"].as_str().unwrap_or_default().to_string();
        if url.contains("/submitted") && url.contains("name=Rust") {
            return;
        }
        tokio::time::sleep(Duration::from_millis(120)).await;
    }
    panic!("form submit did not reach /submitted?name=Rust");
}

struct Mcp {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl Mcp {
    fn start(base: &str) -> Self {
        let binary = env!("CARGO_BIN_EXE_fastink-engine");
        let mut child = Command::new(binary)
            .args(["mcp", "-e", base])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn mcp");
        let stdin = child.stdin.take().expect("mcp stdin");
        let stdout = BufReader::new(child.stdout.take().expect("mcp stdout"));
        Self {
            child,
            stdin: Some(stdin),
            stdout,
            next_id: 1,
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let stdin = self.stdin.as_mut().expect("mcp stdin");
        writeln!(stdin, "{request}").expect("write mcp request");
        stdin.flush().expect("flush mcp request");
        loop {
            let mut line = String::new();
            let read = self.stdout.read_line(&mut line).expect("read mcp reply");
            assert!(read > 0, "mcp closed stdout while waiting for id {id}");
            if let Ok(reply) = serde_json::from_str::<Value>(&line) {
                if reply["id"] == id {
                    return reply;
                }
            }
        }
    }

    fn call(&mut self, name: &str, arguments: Value) -> Value {
        self.request("tools/call", json!({"name": name, "arguments": arguments}))
    }
}

impl Drop for Mcp {
    fn drop(&mut self) {
        drop(self.stdin.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn tool_body(reply: &Value) -> Value {
    assert_eq!(
        reply["result"]["isError"], false,
        "expected a successful MCP tool result: {reply}"
    );
    let text = reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("MCP tool result has no text content: {reply}"));
    serde_json::from_str(text)
        .unwrap_or_else(|error| panic!("MCP tool text is not ActionResult JSON: {error}: {text}"))
}

fn tool_error_text(reply: &Value) -> String {
    assert_eq!(
        reply["result"]["isError"], true,
        "expected an MCP tool error: {reply}"
    );
    reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn cli(args: &[&str]) -> (i32, Value, String) {
    let binary = env!("CARGO_BIN_EXE_fastink-engine");
    let output = Command::new(binary)
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("run cli {args:?}: {error}"));
    let code = output.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let body = serde_json::from_str::<Value>(stdout.trim()).unwrap_or(Value::Null);
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    (code, body, stderr)
}

fn assert_png(shot: &Value) {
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mcp_every_page_tool_drives_the_real_engine() {
    let (harness, _serial) = require_harness!();
    let mut mcp = Mcp::start(&harness.base);

    let init = mcp.request("initialize", json!({"protocolVersion": "2025-06-18"}));
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18", "{init}");
    assert_eq!(init["result"]["serverInfo"]["name"], "fastink", "{init}");
    assert!(
        init["result"]["capabilities"]["tools"].is_object(),
        "{init}"
    );

    let listed = mcp.request("tools/list", json!({}));
    let names: Vec<&str> = listed["result"]["tools"]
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
        "page_cookies",
        "page_state",
        "page_task",
        "page_close",
    ] {
        assert!(
            names.contains(&expected),
            "missing MCP tool {expected}: {names:?}"
        );
    }

    let opened = tool_body(&mcp.call("page_open", json!({})));
    assert_eq!(opened["ok"], true, "{opened}");
    assert_eq!(opened["action"], "open", "{opened}");
    let session = opened["session_id"]
        .as_str()
        .expect("page_open session_id")
        .to_string();

    let nav = tool_body(&mcp.call(
        "page_navigate",
        json!({"session_id": session, "url": format!("{}/", harness.fixture)}),
    ));
    assert_eq!(nav["ok"], true, "{nav}");
    assert_eq!(nav["action"], "navigate", "{nav}");
    assert_eq!(nav["session_id"], session.as_str(), "{nav}");
    assert_eq!(nav["data"]["status"], 200, "{nav}");
    assert_eq!(nav["state_change"]["changed"], true, "{nav}");

    let snap = tool_body(&mcp.call("page_snapshot", json!({"session_id": session})));
    assert_eq!(snap["ok"], true, "{snap}");
    assert_eq!(snap["action"], "snapshot", "{snap}");
    assert_eq!(snap["data"]["title"], "Entry fixture", "{snap}");
    assert_eq!(snap["data"]["ready_state"], "complete", "{snap}");
    assert_eq!(
        snap["data"]["dom_hash"].as_str().unwrap_or_default().len(),
        64
    );
    assert!(
        snap["data"]["refs"].as_object().unwrap().len() >= 2,
        "{snap}"
    );

    let click = tool_body(&mcp.call(
        "page_click",
        json!({"session_id": session, "locator": {"selector": "#btn"}}),
    ));
    assert_eq!(click["ok"], true, "{click}");
    assert_eq!(click["action"], "click", "{click}");
    assert_eq!(click["data"]["element"]["kind"], "selector", "{click}");
    assert_eq!(click["state_change"]["dom_changed"], true, "{click}");
    let after_click = tool_body(&mcp.call("page_snapshot", json!({"session_id": session})));
    assert!(
        after_click["data"]["aria"]
            .as_str()
            .unwrap_or_default()
            .contains("clicked"),
        "{after_click}"
    );

    let fill = tool_body(&mcp.call(
        "page_fill",
        json!({"session_id": session, "locator": {"selector": "#name"}, "text": "mcp-fill"}),
    ));
    assert_eq!(fill["ok"], true, "{fill}");
    assert_eq!(fill["action"], "fill", "{fill}");
    assert_eq!(fill["data"]["value"], "mcp-fill", "{fill}");

    let focused = tool_body(&mcp.call(
        "page_click",
        json!({"session_id": session, "locator": {"selector": "#typed"}}),
    ));
    assert_eq!(focused["ok"], true, "{focused}");
    let typed = tool_body(&mcp.call(
        "page_type_text",
        json!({"session_id": session, "text": "abc"}),
    ));
    assert_eq!(typed["ok"], true, "{typed}");
    assert_eq!(typed["action"], "type_text", "{typed}");
    assert_eq!(typed["data"]["typed_chars"], 3, "{typed}");
    let after_typed = tool_body(&mcp.call("page_snapshot", json!({"session_id": session})));
    assert!(
        after_typed["data"]["aria"]
            .as_str()
            .unwrap_or_default()
            .contains("abc"),
        "{after_typed}"
    );

    let refilled = tool_body(&mcp.call(
        "page_fill",
        json!({"session_id": session, "locator": {"selector": "#name"}, "text": "Rust"}),
    ));
    assert_eq!(refilled["ok"], true, "{refilled}");
    let enter = tool_body(&mcp.call(
        "page_press_key",
        json!({"session_id": session, "key": "Enter"}),
    ));
    assert_eq!(enter["ok"], true, "{enter}");
    assert_eq!(enter["action"], "press_key", "{enter}");
    wait_for_submitted(&harness, &session).await;

    let back = tool_body(&mcp.call(
        "page_navigate",
        json!({"session_id": session, "url": format!("{}/", harness.fixture)}),
    ));
    assert_eq!(back["ok"], true, "{back}");

    let scroll = tool_body(&mcp.call(
        "page_scroll",
        json!({"session_id": session, "delta_px": 1200}),
    ));
    assert_eq!(scroll["ok"], true, "{scroll}");
    assert_eq!(scroll["action"], "scroll", "{scroll}");
    assert!(scroll["data"]["scroll_y_before"].is_number(), "{scroll}");
    assert!(scroll["data"]["scroll_y_after"].is_number(), "{scroll}");
    assert!(scroll["data"]["at_bottom"].is_boolean(), "{scroll}");
    assert!(
        scroll["data"]["scroll_y_after"].as_f64().unwrap()
            >= scroll["data"]["scroll_y_before"].as_f64().unwrap(),
        "{scroll}"
    );

    let shot = tool_body(&mcp.call(
        "page_screenshot",
        json!({"session_id": session, "full_page": false}),
    ));
    assert_eq!(shot["ok"], true, "{shot}");
    assert_eq!(shot["action"], "screenshot", "{shot}");
    assert_png(&shot);

    let task = tool_body(&mcp.call("page_task", json!({"session_id": session, "task": "截图"})));
    assert_eq!(task["ok"], true, "{task}");
    assert_eq!(task["action"], "task", "{task}");
    assert_eq!(task["session_id"], session.as_str(), "{task}");
    assert_eq!(task["data"]["planner"], "deterministic", "{task}");
    assert!(
        task["data"]["steps"]
            .as_array()
            .expect("task steps")
            .iter()
            .any(|step| step["op"] == "screenshot"),
        "{task}"
    );

    let set = tool_body(&mcp.call(
        "page_cookies",
        json!({
            "session_id": session,
            "action": "set",
            "name": "mcp_cookie",
            "value": "v1",
            "domain": "127.0.0.1",
            "path": "/"
        }),
    ));
    assert_eq!(set["ok"], true, "{set}");
    assert_eq!(set["action"], "cookies", "{set}");
    assert_eq!(set["data"]["stored"], true, "{set}");
    assert_eq!(set["data"]["cookie"]["name"], "mcp_cookie", "{set}");
    let get = tool_body(&mcp.call(
        "page_cookies",
        json!({"session_id": session, "action": "get"}),
    ));
    assert_eq!(get["ok"], true, "{get}");
    assert_eq!(get["data"]["count"], 1, "{get}");
    assert_eq!(get["data"]["cookies"][0]["value"], "v1", "{get}");

    let saved = tool_body(&mcp.call(
        "page_state",
        json!({"session_id": session, "action": "save", "name": "mcp-state"}),
    ));
    assert_eq!(saved["ok"], true, "{saved}");
    assert_eq!(saved["action"], "state", "{saved}");
    assert_eq!(saved["data"]["name"], "mcp-state", "{saved}");
    assert_eq!(saved["data"]["cookies"], 1, "{saved}");
    let cleared = tool_body(&mcp.call(
        "page_cookies",
        json!({"session_id": session, "action": "clear"}),
    ));
    assert_eq!(cleared["ok"], true, "{cleared}");
    assert_eq!(cleared["data"]["remaining"], 0, "{cleared}");
    let loaded = tool_body(&mcp.call(
        "page_state",
        json!({"session_id": session, "action": "load", "name": "mcp-state"}),
    ));
    assert_eq!(loaded["ok"], true, "{loaded}");
    assert_eq!(loaded["data"]["cookies"], 1, "{loaded}");
    let dropped = tool_body(&mcp.call(
        "page_state",
        json!({"session_id": session, "action": "clear", "name": "mcp-state"}),
    ));
    assert_eq!(dropped["ok"], true, "{dropped}");
    assert_eq!(dropped["data"]["removed"], true, "{dropped}");

    let closed = tool_body(&mcp.call("page_close", json!({"session_id": session})));
    assert_eq!(closed["ok"], true, "{closed}");
    assert_eq!(closed["action"], "close", "{closed}");
    let after_close = mcp.call("page_snapshot", json!({"session_id": session}));
    let error_text = tool_error_text(&after_close);
    assert!(error_text.contains("not found"), "{error_text}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mcp_reports_bad_arguments_and_unknown_tools() {
    let (harness, _serial) = require_harness!();
    let mut mcp = Mcp::start(&harness.base);
    let opened = tool_body(&mcp.call("page_open", json!({})));
    let session = opened["session_id"]
        .as_str()
        .expect("page_open session_id")
        .to_string();

    let missing_locator = mcp.call("page_click", json!({"session_id": session}));
    let text = tool_error_text(&missing_locator);
    assert!(text.contains("page_click failed"), "{text}");
    assert!(text.contains("422"), "{text}");
    assert!(text.contains("locator"), "{text}");

    let missing_delta = mcp.call("page_scroll", json!({"session_id": session}));
    let text = tool_error_text(&missing_delta);
    assert!(text.contains("page_scroll failed"), "{text}");
    assert!(text.contains("delta_px"), "{text}");

    let missing_url = mcp.call("page_navigate", json!({"session_id": session}));
    let text = tool_error_text(&missing_url);
    assert!(text.contains("page_navigate failed"), "{text}");
    assert!(text.contains("url"), "{text}");

    let missing_session = mcp.call("page_snapshot", json!({}));
    let text = tool_error_text(&missing_session);
    assert!(text.contains("session_id is required"), "{text}");

    let unknown_page = mcp.call("page_teleport", json!({}));
    let text = tool_error_text(&unknown_page);
    assert!(
        text.contains("unknown page endpoint /page/teleport"),
        "{text}"
    );

    let unknown_tool = mcp.call("not_a_tool", json!({}));
    assert_eq!(unknown_tool["error"]["code"], -32602, "{unknown_tool}");
    assert!(
        unknown_tool["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("unknown tool: not_a_tool"),
        "{unknown_tool}"
    );

    let closed = tool_body(&mcp.call("page_close", json!({"session_id": session})));
    assert_eq!(closed["ok"], true, "{closed}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_every_page_action_drives_the_real_engine() {
    let (harness, _serial) = require_harness!();
    let endpoint = harness.base.as_str();

    let (code, open, stderr) = cli(&["page", "open", "-e", endpoint, "--json"]);
    assert_eq!(code, 0, "page open stderr: {stderr}");
    assert_eq!(open["ok"], true, "{open}");
    assert_eq!(open["action"], "open", "{open}");
    let session = open["session_id"]
        .as_str()
        .expect("cli page open session_id")
        .to_string();
    let url = format!("{}/", harness.fixture);

    let (code, nav, stderr) = cli(&[
        "page",
        "navigate",
        "-e",
        endpoint,
        "--session",
        &session,
        "--url",
        &url,
        "--json",
    ]);
    assert_eq!(code, 0, "page navigate stderr: {stderr}");
    assert_eq!(nav["ok"], true, "{nav}");
    assert_eq!(nav["action"], "navigate", "{nav}");
    assert_eq!(nav["data"]["status"], 200, "{nav}");
    assert_eq!(nav["state_change"]["changed"], true, "{nav}");

    let (code, snap, stderr) = cli(&[
        "page",
        "snapshot",
        "-e",
        endpoint,
        "--session",
        &session,
        "--json",
    ]);
    assert_eq!(code, 0, "page snapshot stderr: {stderr}");
    assert_eq!(snap["ok"], true, "{snap}");
    assert_eq!(snap["action"], "snapshot", "{snap}");
    assert_eq!(snap["data"]["title"], "Entry fixture", "{snap}");
    assert_eq!(snap["data"]["ready_state"], "complete", "{snap}");

    let (code, click, stderr) = cli(&[
        "page",
        "click",
        "-e",
        endpoint,
        "--session",
        &session,
        "--selector",
        "#btn",
        "--json",
    ]);
    assert_eq!(code, 0, "page click stderr: {stderr}");
    assert_eq!(click["ok"], true, "{click}");
    assert_eq!(click["action"], "click", "{click}");
    assert_eq!(click["data"]["element"]["kind"], "selector", "{click}");
    assert_eq!(click["state_change"]["dom_changed"], true, "{click}");

    let (code, fill, stderr) = cli(&[
        "page",
        "fill",
        "-e",
        endpoint,
        "--session",
        &session,
        "--selector",
        "#name",
        "--text",
        "cli-fill",
        "--json",
    ]);
    assert_eq!(code, 0, "page fill stderr: {stderr}");
    assert_eq!(fill["ok"], true, "{fill}");
    assert_eq!(fill["action"], "fill", "{fill}");
    assert_eq!(fill["data"]["value"], "cli-fill", "{fill}");

    let (code, focused, stderr) = cli(&[
        "page",
        "click",
        "-e",
        endpoint,
        "--session",
        &session,
        "--selector",
        "#typed",
        "--json",
    ]);
    assert_eq!(code, 0, "focus click stderr: {stderr}");
    assert_eq!(focused["ok"], true, "{focused}");
    let (code, typed, stderr) = cli(&[
        "page",
        "type_text",
        "-e",
        endpoint,
        "--session",
        &session,
        "--text",
        "cli-typed",
        "--json",
    ]);
    assert_eq!(code, 0, "page type_text stderr: {stderr}");
    assert_eq!(typed["ok"], true, "{typed}");
    assert_eq!(typed["action"], "type_text", "{typed}");
    assert_eq!(typed["data"]["typed_chars"], 9, "{typed}");

    let (code, refilled, stderr) = cli(&[
        "page",
        "fill",
        "-e",
        endpoint,
        "--session",
        &session,
        "--selector",
        "#name",
        "--text",
        "Rust",
        "--json",
    ]);
    assert_eq!(code, 0, "refill stderr: {stderr}");
    assert_eq!(refilled["ok"], true, "{refilled}");
    let (code, enter, stderr) = cli(&[
        "page",
        "press_key",
        "-e",
        endpoint,
        "--session",
        &session,
        "--key",
        "Enter",
        "--json",
    ]);
    assert_eq!(code, 0, "page press_key stderr: {stderr}");
    assert_eq!(enter["ok"], true, "{enter}");
    assert_eq!(enter["action"], "press_key", "{enter}");
    wait_for_submitted(&harness, &session).await;

    let (code, back, stderr) = cli(&[
        "page",
        "navigate",
        "-e",
        endpoint,
        "--session",
        &session,
        "--url",
        &url,
        "--json",
    ]);
    assert_eq!(code, 0, "navigate back stderr: {stderr}");
    assert_eq!(back["ok"], true, "{back}");

    let (code, scroll, stderr) = cli(&[
        "page",
        "scroll",
        "-e",
        endpoint,
        "--session",
        &session,
        "--delta-px",
        "1200",
        "--json",
    ]);
    assert_eq!(code, 0, "page scroll stderr: {stderr}");
    assert_eq!(scroll["ok"], true, "{scroll}");
    assert_eq!(scroll["action"], "scroll", "{scroll}");
    assert!(scroll["data"]["scroll_y_before"].is_number(), "{scroll}");
    assert!(scroll["data"]["scroll_y_after"].is_number(), "{scroll}");
    assert!(scroll["data"]["at_bottom"].is_boolean(), "{scroll}");

    let (code, shot, stderr) = cli(&[
        "page",
        "screenshot",
        "-e",
        endpoint,
        "--session",
        &session,
        "--full-page",
        "--json",
    ]);
    assert_eq!(code, 0, "page screenshot stderr: {stderr}");
    assert_eq!(shot["ok"], true, "{shot}");
    assert_eq!(shot["action"], "screenshot", "{shot}");
    assert_png(&shot);

    let (code, task, stderr) = cli(&[
        "page",
        "task",
        "-e",
        endpoint,
        "--session",
        &session,
        "--task",
        "截图",
        "--json",
    ]);
    assert_eq!(code, 0, "page task stderr: {stderr}");
    assert_eq!(task["ok"], true, "{task}");
    assert_eq!(task["action"], "task", "{task}");
    assert_eq!(task["session_id"], session.as_str(), "{task}");
    assert_eq!(task["data"]["planner"], "deterministic", "{task}");
    assert!(
        task["data"]["steps"]
            .as_array()
            .expect("task steps")
            .iter()
            .any(|step| step["op"] == "screenshot"),
        "{task}"
    );

    let (code, set, stderr) = cli(&[
        "page",
        "cookies",
        "-e",
        endpoint,
        "--session",
        &session,
        "--action",
        "set",
        "--name",
        "cli_cookie",
        "--value",
        "v1",
        "--domain",
        "127.0.0.1",
        "--path",
        "/",
        "--json",
    ]);
    assert_eq!(code, 0, "page cookies set stderr: {stderr}");
    assert_eq!(set["ok"], true, "{set}");
    assert_eq!(set["action"], "cookies", "{set}");
    assert_eq!(set["data"]["cookie"]["name"], "cli_cookie", "{set}");
    let (code, get, stderr) = cli(&[
        "page",
        "cookies",
        "-e",
        endpoint,
        "--session",
        &session,
        "--action",
        "get",
        "--json",
    ]);
    assert_eq!(code, 0, "page cookies get stderr: {stderr}");
    assert_eq!(get["ok"], true, "{get}");
    assert_eq!(get["data"]["count"], 1, "{get}");

    let (code, saved, stderr) = cli(&[
        "page",
        "state",
        "-e",
        endpoint,
        "--session",
        &session,
        "--action",
        "save",
        "--name",
        "cli-state",
        "--json",
    ]);
    assert_eq!(code, 0, "page state save stderr: {stderr}");
    assert_eq!(saved["ok"], true, "{saved}");
    assert_eq!(saved["action"], "state", "{saved}");
    assert_eq!(saved["data"]["cookies"], 1, "{saved}");
    let (code, loaded, stderr) = cli(&[
        "page",
        "state",
        "-e",
        endpoint,
        "--session",
        &session,
        "--action",
        "load",
        "--name",
        "cli-state",
        "--json",
    ]);
    assert_eq!(code, 0, "page state load stderr: {stderr}");
    assert_eq!(loaded["ok"], true, "{loaded}");
    assert_eq!(loaded["data"]["cookies"], 1, "{loaded}");
    let (code, cleared, stderr) = cli(&[
        "page",
        "state",
        "-e",
        endpoint,
        "--session",
        &session,
        "--action",
        "clear",
        "--name",
        "cli-state",
        "--json",
    ]);
    assert_eq!(code, 0, "page state clear stderr: {stderr}");
    assert_eq!(cleared["ok"], true, "{cleared}");
    assert_eq!(cleared["data"]["removed"], true, "{cleared}");

    let (code, close, stderr) = cli(&[
        "page",
        "close",
        "-e",
        endpoint,
        "--session",
        &session,
        "--json",
    ]);
    assert_eq!(code, 0, "page close stderr: {stderr}");
    assert_eq!(close["ok"], true, "{close}");
    assert_eq!(close["action"], "close", "{close}");
    let (_, gone) = post_page(&harness, "snapshot", json!({"session_id": session})).await;
    assert_eq!(gone["ok"], false, "{gone}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_reports_failures_with_nonzero_exit_and_json_body() {
    let (harness, _serial) = require_harness!();
    let endpoint = harness.base.as_str();

    let (code, open, stderr) = cli(&["page", "open", "-e", endpoint, "--json"]);
    assert_eq!(code, 0, "page open stderr: {stderr}");
    let session = open["session_id"]
        .as_str()
        .expect("cli page open session_id")
        .to_string();

    let (code, missing, stderr) = cli(&["page", "snapshot", "-e", endpoint, "--json"]);
    assert_ne!(code, 0, "missing session must fail: {missing}");
    assert_eq!(missing["ok"], false, "{missing}");
    assert_eq!(missing["action"], "snapshot", "{missing}");
    assert!(
        missing["reason"]
            .as_str()
            .unwrap_or_default()
            .contains("session_id is required"),
        "{missing}"
    );
    assert!(stderr.contains("session_id is required"), "{stderr}");

    let (code, unknown, stderr) = cli(&["page", "teleport", "-e", endpoint, "--json"]);
    assert_ne!(code, 0, "unknown op must fail: {unknown}");
    assert!(
        stderr.contains("unknown page endpoint /page/teleport"),
        "{stderr}"
    );

    let (code, bad_scroll, stderr) = cli(&[
        "page",
        "scroll",
        "-e",
        endpoint,
        "--session",
        &session,
        "--delta-px",
        "nope",
        "--json",
    ]);
    assert_ne!(code, 0, "non-integer delta must fail: {bad_scroll}");
    assert!(
        stderr.contains("delta-px") || stderr.contains("invalid value"),
        "{stderr}"
    );

    let (code, closed, stderr) = cli(&[
        "page",
        "close",
        "-e",
        endpoint,
        "--session",
        &session,
        "--json",
    ]);
    assert_eq!(code, 0, "page close stderr: {stderr}");
    assert_eq!(closed["ok"], true, "{closed}");
}
