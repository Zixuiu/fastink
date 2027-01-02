//! Real-engine integration test for the BrowserPage control layer.
//!
//! It boots the fastink-engine service with the obscura engine binary and
//! drives a local fixture site through the HTTP /page/* endpoints: click
//! changes text, fill + submit a form navigates, scroll reaches the bottom
//! and the screenshot is a non-empty PNG. When no engine binary is available
//! the test reports that it was skipped instead of faking a pass.

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use axum::response::Html;
use axum::routing::get;
use axum::Router;
use base64::Engine as _;
use serde_json::{json, Value};

const ROOT: &str = r#"<!doctype html>
<html><head><title>Control fixture</title></head>
<body>
<a href="/next">Next page</a>
<button id="btn" onclick="document.getElementById('out').textContent='clicked'">Click me</button>
<div id="out">initial</div>
</body></html>"#;

const FORM: &str = r#"<!doctype html>
<html><head><title>Form fixture</title></head>
<body>
<form action="/submitted" method="get">
  <input id="name" name="name" type="text">
  <button id="submit" type="submit">Send</button>
</form>
</body></html>"#;

const TALL: &str = r#"<!doctype html>
<html><head><title>Tall fixture</title></head>
<body>
<div style="height:3200px">spacer</div>
<p id="bottom">bottom marker</p>
</body></html>"#;

struct ServiceGuard {
    child: Child,
    base: String,
}

impl Drop for ServiceGuard {
    fn drop(&mut self) {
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

async fn post_page(client: &reqwest::Client, base: &str, op: &str, body: Value) -> (u16, Value) {
    let response = client
        .post(format!("{base}/page/{op}"))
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

async fn snapshot(client: &reqwest::Client, base: &str, session: &str) -> Value {
    let (status, body) = post_page(client, base, "snapshot", json!({"session_id": session})).await;
    assert_eq!(status, 200, "snapshot failed: {body}");
    assert_eq!(body["ok"], true, "snapshot not ok: {body}");
    body
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn browser_page_drives_a_real_engine_end_to_end() {
    let Some(engine) = engine_binary() else {
        eprintln!("skipping real-engine page test: no engine binary available");
        return;
    };

    let fixture_port = free_port();
    let fixture_listener = tokio::net::TcpListener::bind(("127.0.0.1", fixture_port))
        .await
        .expect("bind fixture port");
    let fixture_app = Router::new()
        .route("/", get(|| async { Html(ROOT) }))
        .route("/form", get(|| async { Html(FORM) }))
        .route(
            "/submitted",
            get(|axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>| async move {
                let name = params.get("name").cloned().unwrap_or_default();
                Html(format!(
                    "<!doctype html><html><head><title>Submitted</title></head><body><h1>Submitted {name}</h1></body></html>"
                ))
            }),
        )
        .route("/tall", get(|| async { Html(TALL) }));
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
            "1",
            "--no-prewarm",
            "--engine-executable",
            engine.to_string_lossy().as_ref(),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn fastink-engine service");
    let guard = ServiceGuard {
        child,
        base: format!("http://127.0.0.1:{port}"),
    };
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut healthy = false;
    while Instant::now() < deadline {
        if let Ok(response) = client
            .get(format!("{}/api/health", guard.base))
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

    let (status, open) = post_page(&client, &guard.base, "open", json!({})).await;
    assert_eq!(status, 200, "open failed: {open}");
    assert_eq!(open["ok"], true, "open not ok: {open}");
    let session = open["session_id"].as_str().expect("session id").to_string();
    let fixture = format!("http://127.0.0.1:{fixture_port}");

    let (status, nav) = post_page(
        &client,
        &guard.base,
        "navigate",
        json!({"session_id": session, "url": format!("{fixture}/")}),
    )
    .await;
    assert_eq!(status, 200, "navigate failed: {nav}");
    assert_eq!(nav["ok"], true, "navigate not ok: {nav}");
    assert_eq!(nav["data"]["status"], 200);
    assert_eq!(nav["state_change"]["changed"], true, "{nav}");

    let snap = snapshot(&client, &guard.base, &session).await;
    assert_eq!(snap["data"]["title"], "Control fixture");
    assert_eq!(snap["data"]["ready_state"], "complete");
    assert!(snap["data"]["aria"]
        .as_str()
        .unwrap_or_default()
        .contains("Click me"));
    assert!(snap["data"]["refs"].as_object().unwrap().len() >= 2);
    assert!(snap["data"]["visible_text_len"].as_u64().unwrap() > 0);
    assert_eq!(snap["data"]["dom_hash"].as_str().unwrap().len(), 64);

    let (status, click) = post_page(
        &client,
        &guard.base,
        "click",
        json!({"session_id": session, "locator": {"selector": "#btn"}}),
    )
    .await;
    assert_eq!(status, 200, "click failed: {click}");
    assert_eq!(click["ok"], true, "click not ok: {click}");
    assert_eq!(click["data"]["element"]["kind"], "selector");
    assert_eq!(click["state_change"]["dom_changed"], true, "{click}");
    let after_click = snapshot(&client, &guard.base, &session).await;
    assert!(
        after_click["data"]["aria"]
            .as_str()
            .unwrap_or_default()
            .contains("clicked"),
        "click did not change the page text: {after_click}"
    );
    assert_ne!(
        after_click["data"]["dom_hash"], snap["data"]["dom_hash"],
        "dom hash must move after the click"
    );

    let (status, by_ref) = post_page(
        &client,
        &guard.base,
        "click",
        json!({"session_id": session, "locator": {"ref": "e1"}}),
    )
    .await;
    assert_eq!(status, 200, "ref click failed: {by_ref}");
    assert_eq!(by_ref["ok"], true, "{by_ref}");
    assert_eq!(by_ref["data"]["element"]["kind"], "ref");

    let (status, missing) = post_page(
        &client,
        &guard.base,
        "click",
        json!({"session_id": session, "locator": {"selector": "#does-not-exist"}}),
    )
    .await;
    assert_eq!(status, 422, "missing selector must fail: {missing}");
    assert_eq!(missing["ok"], false);
    assert!(missing["reason"]
        .as_str()
        .unwrap_or_default()
        .contains("matched no element"));

    let (_, to_form) = post_page(
        &client,
        &guard.base,
        "navigate",
        json!({"session_id": session, "url": format!("{fixture}/form")}),
    )
    .await;
    assert_eq!(to_form["ok"], true, "{to_form}");
    let (status, fill) = post_page(
        &client,
        &guard.base,
        "fill",
        json!({"session_id": session, "locator": {"selector": "#name"}, "text": "Rust"}),
    )
    .await;
    assert_eq!(status, 200, "fill failed: {fill}");
    assert_eq!(fill["ok"], true, "fill not ok: {fill}");
    assert_eq!(fill["data"]["value"], "Rust");
    let (status, enter) = post_page(
        &client,
        &guard.base,
        "press_key",
        json!({"session_id": session, "key": "Enter"}),
    )
    .await;
    assert_eq!(status, 200, "press_key failed: {enter}");
    assert_eq!(enter["ok"], true, "press_key not ok: {enter}");
    let mut submitted = false;
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let (_, snap) = post_page(
            &client,
            &guard.base,
            "snapshot",
            json!({"session_id": session}),
        )
        .await;
        if snap["ok"] == true
            && snap["data"]["url"]
                .as_str()
                .unwrap_or_default()
                .contains("/submitted")
        {
            let aria = snap["data"]["aria"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            if aria.contains("Submitted Rust") {
                submitted = true;
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(120)).await;
    }
    assert!(submitted, "form submit did not reach /submitted?name=Rust");

    let (_, to_tall) = post_page(
        &client,
        &guard.base,
        "navigate",
        json!({"session_id": session, "url": format!("{fixture}/tall")}),
    )
    .await;
    assert_eq!(to_tall["ok"], true, "{to_tall}");
    let mut at_bottom = false;
    for _ in 0..6 {
        let (status, scroll) = post_page(
            &client,
            &guard.base,
            "scroll",
            json!({"session_id": session, "delta_px": 1200}),
        )
        .await;
        assert_eq!(status, 200, "scroll failed: {scroll}");
        if scroll["ok"] == true && scroll["data"]["at_bottom"] == true {
            at_bottom = true;
            break;
        }
        // At the bottom a further scroll legitimately reports no movement;
        // stop once the probe says the viewport already reached the bottom.
        let (_, snap) = post_page(
            &client,
            &guard.base,
            "snapshot",
            json!({"session_id": session}),
        )
        .await;
        assert_eq!(snap["ok"], true);
    }
    assert!(
        at_bottom,
        "scroll never reached the bottom of the tall page"
    );

    let (status, shot) = post_page(
        &client,
        &guard.base,
        "screenshot",
        json!({"session_id": session, "full_page": false}),
    )
    .await;
    assert_eq!(status, 200, "screenshot failed: {shot}");
    assert_eq!(shot["ok"], true, "screenshot not ok: {shot}");
    let bytes = shot["data"]["bytes"].as_u64().unwrap_or(0);
    assert!(bytes > 1000, "screenshot is suspiciously small: {bytes}");
    let encoded = shot["data"]["png_base64"].as_str().unwrap_or_default();
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(encoded.as_bytes())
        .expect("screenshot base64");
    assert_eq!(&decoded[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(decoded.len() as u64, bytes);
    assert!(shot["data"]["width"].as_u64().unwrap() > 0);

    let (status, closed) = post_page(
        &client,
        &guard.base,
        "close",
        json!({"session_id": session}),
    )
    .await;
    assert_eq!(status, 200, "close failed: {closed}");
    assert_eq!(closed["ok"], true, "{closed}");
    let (status, after_close) = post_page(
        &client,
        &guard.base,
        "snapshot",
        json!({"session_id": session}),
    )
    .await;
    assert_eq!(status, 422);
    assert_eq!(after_close["ok"], false);
    assert!(after_close["reason"]
        .as_str()
        .unwrap_or_default()
        .contains("not found"));
}
