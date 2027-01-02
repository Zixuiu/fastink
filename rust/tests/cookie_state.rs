//! End-to-end tests for cookie management (`/page/cookies`) and login-state
//! persistence (`/page/state`).
//!
//! Every test boots fastink-engine with the real obscura engine binary, a
//! local 127.0.0.1 fixture server and a private `OBSCURA_STATE_DIR`, then
//! drives the live page through HTTP, the CLI and the MCP tool. When no engine
//! binary is available the tests print a skip notice instead of faking a pass.

use std::io::Write;
use std::net::TcpListener;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::http::header::SET_COOKIE;
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};
use tokio::sync::Mutex;

const HOME: &str = r#"<!doctype html>
<html><head><title>booting</title></head>
<body>
<h1 id="status">loading</h1>
<div id="raw">no-cookie</div>
<div id="ls">empty</div>
<script>
  (function () {
    var jar = {};
    (document.cookie || '').split('; ').filter(Boolean).forEach(function (pair) {
      var index = pair.indexOf('=');
      if (index > 0) jar[pair.slice(0, index)] = pair.slice(index + 1);
    });
    var token = localStorage.getItem('token') || '';
    var user = localStorage.getItem('user') || '';
    var loggedIn = jar.session === 'abc123' || token === 't-1';
    document.title = loggedIn ? 'logged-in' : 'anonymous';
    document.getElementById('status').textContent = loggedIn ? 'logged-in' : 'anonymous';
    document.getElementById('raw').textContent = document.cookie || 'no-cookie';
    document.getElementById('ls').textContent = token ? user + ':' + token : 'empty';
  })();
</script>
</body></html>"#;

const LOGIN: &str = r#"<!doctype html>
<html><head><title>login</title></head>
<body>
<h1>login fixture</h1>
<script>
  localStorage.setItem('token', 't-1');
  localStorage.setItem('user', 'alice');
</script>
</body></html>"#;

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
        .route("/", get(|| async { Html(HOME) }))
        .route(
            "/login",
            get(|| async {
                (
                    [(
                        SET_COOKIE,
                        "session=abc123; Path=/; HttpOnly; SameSite=Lax; Max-Age=3600",
                    )],
                    Html(LOGIN),
                )
                    .into_response()
            }),
        )
        .route(
            "/whoami",
            get(|headers: axum::http::HeaderMap| async move {
                let cookie = headers
                    .get(axum::http::header::COOKIE)
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or("none")
                    .to_string();
                Html(format!(
                    "<!doctype html><html><head><title>whoami</title></head><body><div id=\"cookie\">{cookie}</div></body></html>"
                ))
            }),
        );
    tokio::spawn(async move {
        let _ = axum::serve(fixture_listener, fixture_app).await;
    });
    let state_dir = std::env::temp_dir().join(format!(
        "fastink-state-e2e-{}-{}",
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
        .env_remove("OBSCURA_ALLOW_PRIVATE_NETWORK")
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
            eprintln!("skipping real-engine cookie/state test: no engine binary available");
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

async fn open(harness: &Harness) -> String {
    let (status, body) = post_page(harness, "open", json!({})).await;
    assert_eq!(status, 200, "open failed: {body}");
    body["session_id"].as_str().expect("session id").to_string()
}

async fn navigate(harness: &Harness, session: &str, path: &str) -> Value {
    let (status, body) = post_page(
        harness,
        "navigate",
        json!({"session_id": session, "url": format!("{}{path}", harness.fixture)}),
    )
    .await;
    assert_eq!(status, 200, "navigate failed: {body}");
    assert_eq!(body["ok"], true, "navigate not ok: {body}");
    body
}

async fn snapshot(harness: &Harness, session: &str) -> Value {
    let (status, body) = post_page(harness, "snapshot", json!({"session_id": session})).await;
    assert_eq!(status, 200, "snapshot failed: {body}");
    assert_eq!(body["ok"], true, "snapshot not ok: {body}");
    body
}

async fn title(harness: &Harness, session: &str) -> String {
    snapshot(harness, session).await["data"]["title"]
        .as_str()
        .unwrap_or("")
        .to_string()
}

async fn close(harness: &Harness, session: &str) {
    let (status, body) = post_page(harness, "close", json!({"session_id": session})).await;
    assert_eq!(status, 200, "close failed: {body}");
    assert_eq!(body["ok"], true, "close not ok: {body}");
}

async fn set_cookie(harness: &Harness, session: &str, cookie: Value) -> (u16, Value) {
    let mut body = json!({"session_id": session, "action": "set"});
    if let (Some(target), Some(fields)) = (body.as_object_mut(), cookie.as_object()) {
        for (key, value) in fields {
            target.insert(key.clone(), value.clone());
        }
    }
    post_page(harness, "cookies", body).await
}

fn state_files(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn c01_set_cookie_survives_reload_and_reports_fields() {
    let (harness, _serial) = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    assert_eq!(title(&harness, &session).await, "anonymous");

    let expires = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
        + 3600.0;
    let (status, set) = set_cookie(
        &harness,
        &session,
        json!({
            "name": "session",
            "value": "abc123",
            "domain": "127.0.0.1",
            "path": "/",
            "expires": expires,
            "same_site": "Lax"
        }),
    )
    .await;
    assert_eq!(status, 200, "cookie set failed: {set}");
    assert_eq!(set["ok"], true, "{set}");
    assert_eq!(set["data"]["stored"], true, "{set}");
    let cookie = &set["data"]["cookie"];
    assert_eq!(cookie["domain"], "127.0.0.1");
    assert_eq!(cookie["path"], "/");
    assert!((cookie["expires"].as_f64().unwrap() - expires).abs() < 1.0);
    assert_eq!(cookie["http_only"], false);
    assert_eq!(cookie["secure"], false);
    assert_eq!(cookie["same_site"], "Lax");

    navigate(&harness, &session, "/").await;
    assert_eq!(title(&harness, &session).await, "logged-in");
    let snap = snapshot(&harness, &session).await;
    let aria = snap["data"]["aria"].as_str().unwrap_or_default();
    assert!(aria.contains("logged-in"), "aria: {aria}");
    assert!(aria.contains("session=abc123"), "aria: {aria}");

    let (status, hidden) = set_cookie(
        &harness,
        &session,
        json!({
            "name": "secret",
            "value": "s3",
            "domain": "127.0.0.1",
            "path": "/",
            "http_only": true,
            "secure": true
        }),
    )
    .await;
    assert_eq!(status, 200, "httpOnly cookie set failed: {hidden}");
    assert_eq!(hidden["data"]["cookie"]["http_only"], true, "{hidden}");
    assert_eq!(hidden["data"]["cookie"]["secure"], true, "{hidden}");
    assert_eq!(hidden["data"]["cookie"]["same_site"], "Lax", "{hidden}");

    let (status, listed) = post_page(
        &harness,
        "cookies",
        json!({"session_id": session, "action": "get"}),
    )
    .await;
    assert_eq!(status, 200, "cookie get failed: {listed}");
    let names: Vec<&str> = listed["data"]["cookies"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|cookie| cookie["name"].as_str())
        .collect();
    assert!(names.contains(&"session"), "{listed}");
    assert!(names.contains(&"secret"), "{listed}");

    navigate(&harness, &session, "/").await;
    let snap = snapshot(&harness, &session).await;
    let aria = snap["data"]["aria"].as_str().unwrap_or_default();
    assert!(aria.contains("session=abc123"), "aria: {aria}");
    assert!(
        !aria.contains("secret=s3"),
        "httpOnly cookie leaked into document.cookie: {aria}"
    );
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn c02_cookie_clear_drops_the_session_jar() {
    let (harness, _serial) = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/").await;
    let (status, _) = set_cookie(
        &harness,
        &session,
        json!({"name": "session", "value": "abc123", "domain": "127.0.0.1", "path": "/"}),
    )
    .await;
    assert_eq!(status, 200);
    navigate(&harness, &session, "/").await;
    assert_eq!(title(&harness, &session).await, "logged-in");

    let (status, cleared) = post_page(
        &harness,
        "cookies",
        json!({"session_id": session, "action": "clear"}),
    )
    .await;
    assert_eq!(status, 200, "clear failed: {cleared}");
    assert_eq!(cleared["ok"], true, "{cleared}");
    assert_eq!(cleared["data"]["remaining"], 0, "{cleared}");
    assert!(
        cleared["data"]["cleared"].as_u64().unwrap() >= 1,
        "{cleared}"
    );

    let (_, listed) = post_page(
        &harness,
        "cookies",
        json!({"session_id": session, "action": "get"}),
    )
    .await;
    assert_eq!(listed["data"]["count"], 0, "{listed}");
    navigate(&harness, &session, "/").await;
    assert_eq!(title(&harness, &session).await, "anonymous");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn c03_cookie_jars_do_not_leak_between_sessions() {
    let (harness, _serial) = require_harness!();
    let one = open(&harness).await;
    let two = open(&harness).await;
    navigate(&harness, &one, "/").await;
    navigate(&harness, &two, "/").await;

    let (status, set) = set_cookie(
        &harness,
        &one,
        json!({"name": "session", "value": "abc123", "domain": "127.0.0.1", "path": "/"}),
    )
    .await;
    assert_eq!(status, 200, "{set}");

    navigate(&harness, &two, "/").await;
    assert_eq!(title(&harness, &two).await, "anonymous");
    let (_, listed) = post_page(
        &harness,
        "cookies",
        json!({"session_id": two, "action": "get"}),
    )
    .await;
    assert_eq!(listed["data"]["count"], 0, "{listed}");

    navigate(&harness, &one, "/").await;
    assert_eq!(title(&harness, &one).await, "logged-in");
    let (_, listed) = post_page(
        &harness,
        "cookies",
        json!({"session_id": one, "action": "get"}),
    )
    .await;
    assert_eq!(listed["data"]["count"], 1, "{listed}");
    close(&harness, &one).await;
    close(&harness, &two).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn c04_state_save_load_clear_restores_login() {
    let (harness, _serial) = require_harness!();
    let one = open(&harness).await;
    navigate(&harness, &one, "/login").await;
    navigate(&harness, &one, "/").await;
    assert_eq!(title(&harness, &one).await, "logged-in");

    let (status, saved) = post_page(
        &harness,
        "state",
        json!({"session_id": one, "action": "save", "name": "alice"}),
    )
    .await;
    assert_eq!(status, 200, "state save failed: {saved}");
    assert_eq!(saved["ok"], true, "{saved}");
    assert!(saved["data"]["cookies"].as_u64().unwrap() >= 1, "{saved}");
    assert!(
        saved["data"]["local_storage_keys"].as_u64().unwrap() >= 2,
        "{saved}"
    );
    let files = state_files(&harness.state_dir);
    assert_eq!(files.len(), 1, "state dir files: {files:?}");
    assert!(files[0].starts_with("alice-") && files[0].ends_with(".json"));
    assert!(
        !saved.to_string().contains("abc123"),
        "cookie leaked: {saved}"
    );
    assert!(
        !saved.to_string().contains("t-1"),
        "storage leaked: {saved}"
    );

    let two = open(&harness).await;
    navigate(&harness, &two, "/").await;
    assert_eq!(title(&harness, &two).await, "anonymous");

    let (status, loaded) = post_page(
        &harness,
        "state",
        json!({"session_id": two, "action": "load", "name": "alice"}),
    )
    .await;
    assert_eq!(status, 200, "state load failed: {loaded}");
    assert_eq!(loaded["ok"], true, "{loaded}");
    assert!(loaded["data"]["cookies"].as_u64().unwrap() >= 1, "{loaded}");
    assert!(
        loaded["data"]["local_storage_keys"].as_u64().unwrap() >= 2,
        "{loaded}"
    );

    assert_eq!(title(&harness, &two).await, "logged-in");
    let snap = snapshot(&harness, &two).await;
    let aria = snap["data"]["aria"].as_str().unwrap_or_default();
    assert!(aria.contains("alice:t-1"), "aria: {aria}");

    navigate(&harness, &two, "/whoami").await;
    let snap = snapshot(&harness, &two).await;
    let aria = snap["data"]["aria"].as_str().unwrap_or_default();
    assert!(
        aria.contains("session=abc123"),
        "restored cookie was not sent to the page: {aria}"
    );

    let (_, listed) = post_page(
        &harness,
        "cookies",
        json!({"session_id": two, "action": "get"}),
    )
    .await;
    let restored = listed["data"]["cookies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|cookie| cookie["name"] == "session")
        .expect("restored session cookie");
    assert_eq!(restored["value"], "abc123", "{restored}");
    assert_eq!(restored["http_only"], true, "{restored}");
    assert_eq!(restored["same_site"], "Lax", "{restored}");

    let (status, cleared) = post_page(
        &harness,
        "state",
        json!({"session_id": two, "action": "clear", "name": "alice"}),
    )
    .await;
    assert_eq!(status, 200, "state clear failed: {cleared}");
    assert_eq!(cleared["data"]["removed"], true, "{cleared}");
    assert!(state_files(&harness.state_dir).is_empty());

    let (status, missing) = post_page(
        &harness,
        "state",
        json!({"session_id": two, "action": "load", "name": "alice"}),
    )
    .await;
    assert_eq!(status, 422, "load after clear must fail: {missing}");
    assert_eq!(missing["ok"], false, "{missing}");
    assert!(
        missing["reason"]
            .as_str()
            .unwrap_or_default()
            .contains("not found"),
        "{missing}"
    );

    let (status, cleared) = post_page(
        &harness,
        "cookies",
        json!({"session_id": two, "action": "clear"}),
    )
    .await;
    assert_eq!(status, 200, "{cleared}");
    navigate(&harness, &two, "/whoami").await;
    let snap = snapshot(&harness, &two).await;
    let aria = snap["data"]["aria"].as_str().unwrap_or_default();
    assert!(
        aria.contains("none") && !aria.contains("session=abc123"),
        "cookie was still sent after clear: {aria}"
    );
    close(&harness, &one).await;
    close(&harness, &two).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn c05_state_name_traversal_is_rejected() {
    let (harness, _serial) = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/login").await;
    let long_name = "x".repeat(65);
    for bad in [
        "../evil",
        "..\\evil",
        "a/b",
        ".secret",
        "..",
        "name with space",
        long_name.as_str(),
    ] {
        for action in ["save", "load", "clear"] {
            let (status, body) = post_page(
                &harness,
                "state",
                json!({"session_id": session, "action": action, "name": bad}),
            )
            .await;
            assert_eq!(status, 422, "action={action} name={bad}: {body}");
            assert_eq!(body["ok"], false, "action={action} name={bad}: {body}");
            assert_eq!(body["action"], "state", "{body}");
            assert!(
                !body["reason"].as_str().unwrap_or_default().is_empty(),
                "{body}"
            );
        }
    }
    assert!(state_files(&harness.state_dir).is_empty());
    let escaped = harness
        .state_dir
        .parent()
        .map(|parent| parent.join("evil.json").exists())
        .unwrap_or(false);
    assert!(!escaped, "state write escaped the state directory");

    let (status, saved) = post_page(
        &harness,
        "state",
        json!({"session_id": session, "action": "save", "name": "safe.name_1"}),
    )
    .await;
    assert_eq!(status, 200, "valid name save failed: {saved}");
    let files = state_files(&harness.state_dir);
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(files[0].starts_with("safe.name_1-"), "{files:?}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn c06_cli_and_mcp_expose_cookies_and_state() {
    let (harness, _serial) = require_harness!();
    let binary = env!("CARGO_BIN_EXE_fastink-engine");

    let cli_open = Command::new(binary)
        .args(["page", "open", "-e", &harness.base, "--json"])
        .output()
        .expect("run cli page open");
    assert!(
        cli_open.status.success(),
        "cli open failed: {}",
        String::from_utf8_lossy(&cli_open.stderr)
    );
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
    assert!(cli_nav.status.success());

    let cli_set = Command::new(binary)
        .args([
            "page",
            "cookies",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--action",
            "set",
            "--name",
            "session",
            "--value",
            "abc123",
            "--domain",
            "127.0.0.1",
            "--path",
            "/",
            "--same-site",
            "Lax",
            "--json",
        ])
        .output()
        .expect("run cli page cookies set");
    assert!(
        cli_set.status.success(),
        "cli cookies set failed: {}",
        String::from_utf8_lossy(&cli_set.stderr)
    );
    let set: Value = serde_json::from_slice(&cli_set.stdout).expect("cli cookies json");
    assert_eq!(set["ok"], true, "{set}");
    assert_eq!(set["data"]["cookie"]["name"], "session", "{set}");

    let cli_get = Command::new(binary)
        .args([
            "page",
            "cookies",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--action",
            "get",
            "--json",
        ])
        .output()
        .expect("run cli page cookies get");
    assert!(cli_get.status.success());
    let get: Value = serde_json::from_slice(&cli_get.stdout).expect("cli cookies get json");
    assert_eq!(get["data"]["count"], 1, "{get}");

    let cli_save = Command::new(binary)
        .args([
            "page",
            "state",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--action",
            "save",
            "--name",
            "cli-login",
            "--json",
        ])
        .output()
        .expect("run cli page state save");
    assert!(
        cli_save.status.success(),
        "cli state save failed: {}",
        String::from_utf8_lossy(&cli_save.stderr)
    );
    let saved: Value = serde_json::from_slice(&cli_save.stdout).expect("cli state json");
    assert_eq!(saved["ok"], true, "{saved}");
    assert_eq!(saved["data"]["cookies"], 1, "{saved}");

    let cli_load = Command::new(binary)
        .args([
            "page",
            "state",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--action",
            "load",
            "--name",
            "cli-login",
            "--json",
        ])
        .output()
        .expect("run cli page state load");
    assert!(
        cli_load.status.success(),
        "cli state load failed: {}",
        String::from_utf8_lossy(&cli_load.stderr)
    );
    let loaded: Value = serde_json::from_slice(&cli_load.stdout).expect("cli state load json");
    assert_eq!(loaded["data"]["cookies"], 1, "{loaded}");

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
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"page_cookies","arguments":{"session_id":session,"action":"get"}}})
        )
        .unwrap();
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"page_state","arguments":{"session_id":session,"action":"load","name":"cli-login"}}})
        )
        .unwrap();
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().expect("mcp output");
    let text = String::from_utf8_lossy(&output.stdout);
    let replies: Vec<Value> = text
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .collect();
    let listed = replies
        .iter()
        .find(|reply| reply["id"] == 2)
        .expect("tools/list reply");
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(names.contains(&"page_cookies"), "{names:?}");
    assert!(names.contains(&"page_state"), "{names:?}");
    for id in [3, 4] {
        let reply = replies
            .iter()
            .find(|reply| reply["id"] == id)
            .unwrap_or_else(|| panic!("missing mcp reply {id}"));
        assert_eq!(reply["result"]["isError"], false, "{reply}");
        let content = reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default();
        assert!(content.contains("\"ok\": true"), "{content}");
    }
    let (_, out) = post_page(&harness, "close", json!({"session_id": session})).await;
    assert_eq!(out["ok"], true);
}
