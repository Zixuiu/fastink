//! End-to-end tests for L2 navigation and failure handling: redirect chain
//! tracking + hop budget, JavaScript dialogs (auto-accept + /page/dialog),
//! and the structured error classes (DnsError / ConnectionRefused / TlsError /
//! TimeoutError / TooManyRedirects / HttpError / Missing).
//!
//! Every test boots fastink-engine with the real obscura engine binary and a
//! local 127.0.0.1 fixture server. When no engine binary is available the
//! tests print a skip notice instead of faking a pass.

use std::net::TcpListener;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};
use tokio::sync::Mutex;

const HOME: &str = r#"<!doctype html><html><head><title>home</title></head><body><h1>home</h1><button id="btn">Go</button></body></html>"#;

const FINAL_HOP: &str = r#"<!doctype html><html><head><title>final</title></head><body><h1 id="final">final hop</h1></body></html>"#;

const ALERT_PAGE: &str = r#"<!doctype html><html><head><title>before</title></head><body>
<div id="out">none</div>
<script>
  alert('auto notice');
  var c = confirm('proceed?');
  var p = prompt('name?', 'dflt');
  document.title = c + '|' + p;
  document.getElementById('out').textContent = c + '|' + p;
</script>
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
        .route("/", get(|| async { Html(HOME) }))
        .route(
            "/hop1",
            get(|| async {
                (
                    StatusCode::FOUND,
                    [(axum::http::header::LOCATION, "/hop2")],
                    Html(""),
                )
            }),
        )
        .route(
            "/hop2",
            get(|| async {
                (
                    StatusCode::MOVED_PERMANENTLY,
                    [(axum::http::header::LOCATION, "/hop3")],
                    Html(""),
                )
            }),
        )
        .route("/hop3", get(|| async { Html(FINAL_HOP) }))
        .route(
            "/chain/{n}",
            get(
                |axum::extract::Path(n): axum::extract::Path<u32>| async move {
                    (
                        StatusCode::FOUND,
                        [(axum::http::header::LOCATION, format!("/chain/{}", n + 1))],
                        Html(""),
                    )
                },
            ),
        )
        .route(
            "/short/{n}",
            get(
                |axum::extract::Path(n): axum::extract::Path<u32>| async move {
                    if n < 2 {
                        Response::builder()
                            .status(StatusCode::FOUND)
                            .header(axum::http::header::LOCATION, format!("/short/{}", n + 1))
                            .body(axum::body::Body::empty())
                            .unwrap()
                    } else {
                        Html(FINAL_HOP).into_response()
                    }
                },
            ),
        )
        .route("/alert", get(|| async { Html(ALERT_PAGE) }))
        .route(
            "/slow",
            get(|| async {
                tokio::time::sleep(Duration::from_secs(3)).await;
                Html(HOME)
            }),
        )
        .route(
            "/empty429",
            get(|| async { (StatusCode::TOO_MANY_REQUESTS, "") }),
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
        .env_remove("OBSCURA_ALLOW_PRIVATE_NETWORK")
        .env("OBSCURA_SSRF_ALLOWLIST", "127.0.0.1,::1")
        .env_remove("FASTINK_DIALOG_AUTO_ACCEPT")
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

macro_rules! require_harness {
    () => {{
        let guard = SERIAL.lock().await;
        let Some(harness) = harness().await else {
            drop(guard);
            eprintln!("skipping real-engine nav/dialog test: no engine binary available");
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

async fn navigate(harness: &Harness, session: &str, path: &str) -> (u16, Value) {
    post_page(
        harness,
        "navigate",
        json!({"session_id": session, "url": format!("{}{path}", harness.fixture)}),
    )
    .await
}

async fn navigate_opts(harness: &Harness, session: &str, path: &str, extra: Value) -> (u16, Value) {
    let mut body = json!({"session_id": session, "url": format!("{}{path}", harness.fixture)});
    if let (Some(target), Some(extra)) = (body.as_object_mut(), extra.as_object()) {
        for (key, value) in extra {
            target.insert(key.clone(), value.clone());
        }
    }
    post_page(harness, "navigate", body).await
}

async fn close(harness: &Harness, session: &str) {
    let (status, body) = post_page(harness, "close", json!({"session_id": session})).await;
    assert_eq!(status, 200, "close failed: {body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn h01_redirect_chain_is_tracked() {
    let (harness, _serial) = require_harness!();
    let session = open(&harness).await;
    let (status, nav) = navigate(&harness, &session, "/hop1").await;
    assert_eq!(status, 200, "{nav}");
    assert_eq!(nav["ok"], true, "{nav}");
    assert_eq!(nav["data"]["status"], 200, "{nav}");
    assert!(
        nav["data"]["url"].as_str().unwrap().ends_with("/hop3"),
        "{nav}"
    );
    assert_eq!(nav["data"]["redirect_count"], 2, "{nav}");
    let redirects = nav["data"]["redirects"]
        .as_array()
        .expect("redirects array");
    assert_eq!(redirects.len(), 2, "{redirects:?}");
    assert_eq!(redirects[0]["status"], 302, "{redirects:?}");
    assert_eq!(redirects[0]["method"], "GET", "{redirects:?}");
    assert!(
        redirects[0]["url"].as_str().unwrap().ends_with("/hop1"),
        "{redirects:?}"
    );
    assert!(
        redirects[0]["location"]
            .as_str()
            .unwrap()
            .ends_with("/hop2"),
        "{redirects:?}"
    );
    assert_eq!(redirects[1]["status"], 301, "{redirects:?}");
    assert!(
        redirects[1]["url"].as_str().unwrap().ends_with("/hop2"),
        "{redirects:?}"
    );
    assert!(
        redirects[1]["location"]
            .as_str()
            .unwrap()
            .ends_with("/hop3"),
        "{redirects:?}"
    );

    let (_, direct) = navigate(&harness, &session, "/hop3").await;
    assert_eq!(direct["ok"], true, "{direct}");
    assert_eq!(direct["data"]["redirect_count"], 0, "{direct}");
    assert_eq!(direct["data"]["redirects"], json!([]), "{direct}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn h02_too_many_redirects_is_refused() {
    let (harness, _serial) = require_harness!();
    let session = open(&harness).await;

    let (status, looped) = navigate(&harness, &session, "/chain/0").await;
    assert_eq!(status, 422, "{looped}");
    assert_eq!(looped["ok"], false, "{looped}");
    assert_eq!(looped["error"]["kind"], "TooManyRedirects", "{looped}");
    assert!(
        looped["reason"]
            .as_str()
            .unwrap_or_default()
            .contains("TooManyRedirects"),
        "{looped}"
    );
    assert_eq!(looped["data"]["max_redirects"], 10, "{looped}");
    assert!(
        looped["data"]["redirects"].as_array().unwrap().len() > 10,
        "{looped}"
    );

    let (status, capped) =
        navigate_opts(&harness, &session, "/chain/0", json!({"max_redirects": 2})).await;
    assert_eq!(status, 422, "{capped}");
    assert_eq!(capped["error"]["kind"], "TooManyRedirects", "{capped}");

    let (status, ok) =
        navigate_opts(&harness, &session, "/short/0", json!({"max_redirects": 2})).await;
    assert_eq!(status, 200, "{ok}");
    assert_eq!(ok["ok"], true, "{ok}");
    assert_eq!(ok["data"]["redirect_count"], 2, "{ok}");

    let (status, refused) =
        navigate_opts(&harness, &session, "/short/0", json!({"max_redirects": 1})).await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["error"]["kind"], "TooManyRedirects", "{refused}");

    let (status, invalid) = navigate_opts(
        &harness,
        &session,
        "/short/0",
        json!({"max_redirects": "many"}),
    )
    .await;
    assert_eq!(status, 422, "{invalid}");
    assert_eq!(invalid["ok"], false, "{invalid}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn h03_dialogs_auto_accept_and_manual_answer() {
    let (harness, _serial) = require_harness!();
    let session = open(&harness).await;
    let (status, nav) = navigate(&harness, &session, "/alert").await;
    assert_eq!(status, 200, "{nav}");
    assert_eq!(nav["ok"], true, "{nav}");
    let dialogs = nav["data"]["dialogs"]
        .as_array()
        .expect("dialogs in navigate result");
    assert_eq!(dialogs.len(), 3, "{dialogs:?}");
    assert_eq!(dialogs[0]["type"], "alert", "{dialogs:?}");
    assert_eq!(dialogs[0]["message"], "auto notice", "{dialogs:?}");
    assert_eq!(dialogs[0]["accepted"], true, "{dialogs:?}");
    assert_eq!(dialogs[0]["handled"], "auto_accept", "{dialogs:?}");
    assert_eq!(dialogs[1]["type"], "confirm", "{dialogs:?}");
    assert_eq!(dialogs[1]["message"], "proceed?", "{dialogs:?}");
    assert_eq!(dialogs[1]["accepted"], true, "{dialogs:?}");
    assert_eq!(dialogs[2]["type"], "prompt", "{dialogs:?}");
    assert_eq!(dialogs[2]["message"], "name?", "{dialogs:?}");
    assert_eq!(dialogs[2]["default_prompt"], "dflt", "{dialogs:?}");

    let (_, snap) = post_page(&harness, "snapshot", json!({"session_id": session})).await;
    assert_eq!(
        snap["data"]["title"], "true|dflt",
        "confirm/prompt were not auto-accepted: {snap}"
    );

    let (status, listed) = post_page(
        &harness,
        "dialog",
        json!({"session_id": session, "action": "list"}),
    )
    .await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["ok"], true, "{listed}");
    assert_eq!(listed["data"]["last_dialog"]["type"], "prompt", "{listed}");
    assert_eq!(
        listed["data"]["last_dialog"]["message"], "name?",
        "{listed}"
    );
    assert_eq!(listed["data"]["policy"]["auto_accept"], true, "{listed}");

    let (status, dismissed) = post_page(
        &harness,
        "dialog",
        json!({"session_id": session, "action": "dismiss"}),
    )
    .await;
    assert_eq!(status, 200, "{dismissed}");
    assert_eq!(
        dismissed["data"]["last_dialog"]["accepted"], false,
        "{dismissed}"
    );
    assert_eq!(
        dismissed["data"]["last_dialog"]["handled"], "manual",
        "{dismissed}"
    );
    assert_eq!(dismissed["data"]["policy"]["accept"], false, "{dismissed}");

    let (_, off) = post_page(
        &harness,
        "dialog",
        json!({"session_id": session, "auto_accept": false}),
    )
    .await;
    assert_eq!(off["data"]["policy"]["auto_accept"], false, "{off}");
    let (_, nav2) = navigate(&harness, &session, "/alert").await;
    let dialogs2 = nav2["data"]["dialogs"]
        .as_array()
        .expect("dialogs after policy off");
    assert_eq!(dialogs2[0]["accepted"], false, "{dialogs2:?}");
    assert_eq!(dialogs2[0]["handled"], "policy", "{dialogs2:?}");
    let (_, snap2) = post_page(&harness, "snapshot", json!({"session_id": session})).await;
    assert_eq!(
        snap2["data"]["title"], "false|null",
        "dismissed policy must answer no: {snap2}"
    );

    let (_, accepted) = post_page(
        &harness,
        "dialog",
        json!({"session_id": session, "action": "accept"}),
    )
    .await;
    assert_eq!(
        accepted["data"]["last_dialog"]["accepted"], true,
        "{accepted}"
    );
    assert_eq!(
        accepted["data"]["last_dialog"]["handled"], "manual",
        "{accepted}"
    );
    let (_, nav3) = navigate(&harness, &session, "/alert").await;
    assert_eq!(nav3["data"]["dialogs"][1]["accepted"], true, "{nav3}");
    let (_, snap3) = post_page(&harness, "snapshot", json!({"session_id": session})).await;
    assert_eq!(
        snap3["data"]["title"], "true|dflt",
        "accepted policy must answer yes: {snap3}"
    );
    close(&harness, &session).await;
}

fn openssl_available() -> bool {
    Command::new("openssl")
        .arg("version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn h04_self_signed_certificate_is_tls_error() {
    let (harness, _serial) = require_harness!();
    if !openssl_available() {
        eprintln!("skipping TLS check: openssl not available");
        return;
    }
    let dir = std::env::temp_dir().join(format!("fastink-tls-e2e-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let cert = dir.join("cert.pem");
    let key = dir.join("key.pem");
    let generated = Command::new("openssl")
        .args([
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-keyout",
            key.to_str().unwrap(),
            "-out",
            cert.to_str().unwrap(),
            "-days",
            "2",
            "-subj",
            "/CN=127.0.0.1",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("run openssl req");
    assert!(generated.success(), "openssl req failed");
    let port = free_port();
    let mut server = Command::new("openssl")
        .args([
            "s_server",
            "-accept",
            &format!("127.0.0.1:{port}"),
            "-cert",
            cert.to_str().unwrap(),
            "-key",
            key.to_str().unwrap(),
            "-www",
            "-quiet",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn openssl s_server");
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let session = open(&harness).await;
    let (status, tls) = post_page(
        &harness,
        "navigate",
        json!({
            "session_id": session,
            "url": format!("https://127.0.0.1:{port}/"),
            "timeout_ms": 10000
        }),
    )
    .await;
    let _ = server.kill();
    let _ = server.wait();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(status, 422, "{tls}");
    assert_eq!(tls["ok"], false, "{tls}");
    assert_eq!(tls["error"]["kind"], "TlsError", "{tls}");
    assert!(
        !tls["reason"].as_str().unwrap_or_default().is_empty(),
        "{tls}"
    );
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn h05_connection_refused_and_timeout_and_http_error() {
    let (harness, _serial) = require_harness!();
    let session = open(&harness).await;

    let closed_port = free_port();
    let (status, refused) = post_page(
        &harness,
        "navigate",
        json!({
            "session_id": session,
            "url": format!("http://127.0.0.1:{closed_port}/"),
            "timeout_ms": 8000
        }),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["ok"], false, "{refused}");
    assert_eq!(refused["error"]["kind"], "ConnectionRefused", "{refused}");

    let started = Instant::now();
    let (status, timed_out) =
        navigate_opts(&harness, &session, "/slow", json!({"timeout_ms": 400})).await;
    assert_eq!(status, 422, "{timed_out}");
    assert_eq!(timed_out["ok"], false, "{timed_out}");
    assert_eq!(timed_out["error"]["kind"], "TimeoutError", "{timed_out}");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "timeout classification took too long: {:?}",
        started.elapsed()
    );

    let (status, http) = navigate(&harness, &session, "/empty429").await;
    assert_eq!(status, 422, "{http}");
    assert_eq!(http["ok"], false, "{http}");
    assert_eq!(http["error"]["kind"], "HttpError", "{http}");
    assert_eq!(http["error"]["status"], 429, "{http}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn h06_dns_error_and_missing_locator_classification() {
    let (harness, _serial) = require_harness!();
    let session = open(&harness).await;
    let (status, dns) = post_page(
        &harness,
        "navigate",
        json!({
            "session_id": session,
            "url": "http://fastink-does-not-exist.invalid/",
            "timeout_ms": 8000
        }),
    )
    .await;
    assert_eq!(status, 422, "{dns}");
    assert_eq!(dns["ok"], false, "{dns}");
    assert_eq!(dns["error"]["kind"], "DnsError", "{dns}");

    let (_, nav) = navigate(&harness, &session, "/").await;
    assert_eq!(nav["ok"], true, "{nav}");
    let (status, missing) = post_page(
        &harness,
        "click",
        json!({"session_id": session, "locator": {"selector": "#does-not-exist"}}),
    )
    .await;
    assert_eq!(status, 422, "{missing}");
    assert_eq!(missing["error"]["kind"], "Missing", "{missing}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn h07_cli_exposes_redirects_and_dialog() {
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
            &format!("{}/hop1", harness.fixture),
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
    assert_eq!(nav["data"]["redirect_count"], 2, "{nav}");

    let cli_dialog = Command::new(binary)
        .args([
            "page",
            "dialog",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--action",
            "list",
            "--json",
        ])
        .output()
        .expect("run cli page dialog");
    assert!(
        cli_dialog.status.success(),
        "cli dialog failed: {}",
        String::from_utf8_lossy(&cli_dialog.stderr)
    );
    let dialog: Value = serde_json::from_slice(&cli_dialog.stdout).expect("cli dialog json");
    assert_eq!(dialog["ok"], true, "{dialog}");
    assert_eq!(dialog["data"]["policy"]["auto_accept"], true, "{dialog}");

    let (status, _) = post_page(&harness, "close", json!({"session_id": session})).await;
    assert_eq!(status, 200);
}
