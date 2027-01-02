//! End-to-end tests for file upload (`/page/upload`) and download
//! (`/page/download`) against the real obscura engine binary.
//!
//! Every test boots fastink-engine with a local 127.0.0.1 fixture and private
//! `OBSCURA_UPLOAD_DIR` / `OBSCURA_DOWNLOAD_DIR` directories, then drives the
//! live page through HTTP, the CLI and MCP. When no engine binary is available
//! the tests print a skip notice instead of faking a pass.

use std::io::Write;
use std::net::TcpListener;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::http::header;
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;

const UPLOAD_HTML: &str = r#"<!doctype html>
<html><head><title>upload</title></head>
<body>
<form><input type="file" id="file" name="file"></form>
<div id="names">none</div>
<script>
document.getElementById('file').addEventListener('change', function (event) {
  var names = Array.from(event.target.files).map(function (file) { return file.name; }).join(',');
  document.getElementById('names').textContent = names || 'none';
  document.title = names || 'none';
});
</script>
</body></html>"#;

const DOWNLOAD_HTML: &str = r#"<!doctype html>
<html><head><title>download</title></head>
<body><a id="dl" href="/files/sample.bin" download="sample.bin">sample</a></body></html>"#;

const DOWNLOAD_BIG_HTML: &str = r#"<!doctype html>
<html><head><title>download-big</title></head>
<body><a id="dl" href="/files/big.bin" download="big.bin">big</a></body></html>"#;

const SAMPLE_BYTES: usize = 256;
const BIG_BYTES: usize = 8192;
const MAX_UPLOAD_BYTES: u64 = 1024;
const MAX_UPLOAD_TOTAL_BYTES: u64 = 1536;
const MAX_DOWNLOAD_BYTES: u64 = 2048;

fn sample_payload() -> Vec<u8> {
    (0..SAMPLE_BYTES).map(|index| (index % 251) as u8).collect()
}

fn big_payload() -> Vec<u8> {
    (0..BIG_BYTES).map(|index| (index % 239) as u8).collect()
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

struct Harness {
    child: Child,
    base: String,
    fixture: String,
    upload_dir: PathBuf,
    download_dir: PathBuf,
    scratch: PathBuf,
    client: reqwest::Client,
}

impl Drop for Harness {
    fn drop(&mut self) {
        unsafe {
            libc::kill(-(self.child.id() as i32), libc::SIGKILL);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.scratch);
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

fn scratch_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "fastink-files-{tag}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

async fn fixture_server() -> (String, tokio::task::JoinHandle<()>) {
    let sample = sample_payload();
    let big = big_payload();
    let app = Router::new()
        .route("/upload", get(|| async { Html(UPLOAD_HTML) }))
        .route("/download", get(|| async { Html(DOWNLOAD_HTML) }))
        .route("/download-big", get(|| async { Html(DOWNLOAD_BIG_HTML) }))
        .route(
            "/files/sample.bin",
            get(move || {
                let body = sample.clone();
                async move {
                    (
                        [
                            (header::CONTENT_TYPE, "application/octet-stream"),
                            (
                                header::CONTENT_DISPOSITION,
                                "attachment; filename=\"sample.bin\"",
                            ),
                        ],
                        body,
                    )
                        .into_response()
                }
            }),
        )
        .route(
            "/files/big.bin",
            get(move || {
                let body = big.clone();
                async move {
                    (
                        [
                            (header::CONTENT_TYPE, "application/octet-stream"),
                            (
                                header::CONTENT_DISPOSITION,
                                "attachment; filename=\"big.bin\"",
                            ),
                        ],
                        body,
                    )
                        .into_response()
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("bind fixture server");
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), task)
}

async fn harness_with_limits() -> Option<Arc<Harness>> {
    let engine = engine_binary()?;
    let (fixture, fixture_task) = fixture_server().await;
    std::mem::forget(fixture_task);
    let scratch = scratch_dir("e2e");
    let upload_dir = scratch.join("uploads");
    let download_dir = scratch.join("downloads");
    std::fs::create_dir_all(&upload_dir).unwrap();
    std::fs::create_dir_all(&download_dir).unwrap();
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
        .env("OBSCURA_ALLOW_PRIVATE_NETWORK", "1")
        .env("OBSCURA_SSRF_ALLOWLIST", "127.0.0.1,::1")
        .env("OBSCURA_UPLOAD_DIR", &upload_dir)
        .env("OBSCURA_DOWNLOAD_DIR", &download_dir)
        .env("OBSCURA_UPLOAD_MAX_BYTES", MAX_UPLOAD_BYTES.to_string())
        .env(
            "OBSCURA_UPLOAD_MAX_TOTAL_BYTES",
            MAX_UPLOAD_TOTAL_BYTES.to_string(),
        )
        .env("OBSCURA_DOWNLOAD_MAX_BYTES", MAX_DOWNLOAD_BYTES.to_string())
        .process_group(0)
        .spawn()
        .expect("spawn fastink-engine service");
    let harness = Arc::new(Harness {
        child,
        base: format!("http://127.0.0.1:{port}"),
        fixture,
        upload_dir,
        download_dir,
        scratch,
        client: reqwest::Client::builder()
            .timeout(Duration::from_secs(90))
            .build()
            .unwrap(),
    });
    wait_healthy(&harness).await;
    Some(harness)
}

async fn harness_unconfigured() -> Option<Arc<Harness>> {
    let engine = engine_binary()?;
    let (fixture, fixture_task) = fixture_server().await;
    std::mem::forget(fixture_task);
    let scratch = scratch_dir("unconfigured");
    let upload_dir = scratch.join("uploads");
    let download_dir = scratch.join("downloads");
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
        .env_remove("OBSCURA_UPLOAD_DIR")
        .env_remove("OBSCURA_DOWNLOAD_DIR")
        .env_remove("OBSCURA_ALLOW_PRIVATE_NETWORK")
        .env("OBSCURA_ALLOW_PRIVATE_NETWORK", "1")
        .env("OBSCURA_SSRF_ALLOWLIST", "127.0.0.1,::1")
        .process_group(0)
        .spawn()
        .expect("spawn fastink-engine service");
    let harness = Arc::new(Harness {
        child,
        base: format!("http://127.0.0.1:{port}"),
        fixture,
        upload_dir,
        download_dir,
        scratch,
        client: reqwest::Client::builder()
            .timeout(Duration::from_secs(90))
            .build()
            .unwrap(),
    });
    wait_healthy(&harness).await;
    Some(harness)
}

async fn wait_healthy(harness: &Harness) {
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
}

macro_rules! require_harness {
    () => {{
        let guard = SERIAL.lock().await;
        let Some(harness) = harness_with_limits().await else {
            drop(guard);
            eprintln!("skipping real-engine upload/download test: no engine binary available");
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn u01_upload_sets_input_files_and_verifies_readback() {
    let (harness, _serial) = require_harness!();
    let report = b"fastink upload fixture\n";
    std::fs::write(harness.upload_dir.join("report.txt"), report).unwrap();
    let session = open(&harness).await;
    navigate(&harness, &session, "/upload").await;

    let (status, body) = post_page(
        &harness,
        "upload",
        json!({
            "session_id": session,
            "selector": "#file",
            "files": ["report.txt"]
        }),
    )
    .await;
    assert_eq!(status, 200, "upload failed: {body}");
    assert_eq!(body["ok"], true, "{body}");
    assert_eq!(body["action"], "upload", "{body}");
    assert_eq!(body["data"]["count"], 1, "{body}");
    let file = &body["data"]["files"][0];
    assert_eq!(file["name"], "report.txt", "{body}");
    assert_eq!(file["size"], report.len(), "{body}");
    assert_eq!(file["sha256"], sha256_hex(report), "{body}");
    let path = file["path"].as_str().unwrap();
    assert!(
        Path::new(path).starts_with(harness.upload_dir.canonicalize().unwrap()),
        "upload path escaped root: {path}"
    );
    let input = &body["data"]["input_files"][0];
    assert_eq!(input["name"], "report.txt", "{body}");
    assert_eq!(input["size"], report.len(), "{body}");

    let snap = snapshot(&harness, &session).await;
    let title = snap["data"]["title"].as_str().unwrap_or_default();
    assert!(
        title.contains("report.txt"),
        "page did not read the uploaded file name: {title:?} ({snap})"
    );
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn u02_download_lands_on_disk_with_sha256() {
    let (harness, _serial) = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/download").await;

    let (status, body) = post_page(
        &harness,
        "download",
        json!({"session_id": session, "selector": "#dl"}),
    )
    .await;
    assert_eq!(status, 200, "download failed: {body}");
    assert_eq!(body["ok"], true, "{body}");
    assert_eq!(body["action"], "download", "{body}");
    let payload = sample_payload();
    let path = PathBuf::from(body["data"]["path"].as_str().unwrap());
    let root = harness.download_dir.canonicalize().unwrap();
    assert!(path.is_absolute(), "download path not absolute: {path:?}");
    assert!(path.starts_with(&root), "download escaped root: {path:?}");
    assert_eq!(body["data"]["name"], "sample.bin", "{body}");
    assert_eq!(body["data"]["bytes"], payload.len(), "{body}");
    assert_eq!(body["data"]["sha256"], sha256_hex(&payload), "{body}");
    let on_disk = std::fs::read(&path).expect("read downloaded file");
    assert_eq!(on_disk, payload, "downloaded bytes differ");

    navigate(&harness, &session, "/download").await;
    let (status, nested) = post_page(
        &harness,
        "download",
        json!({"session_id": session, "selector": "#dl", "save_dir": "reports/2027"}),
    )
    .await;
    assert_eq!(status, 200, "nested download failed: {nested}");
    assert_eq!(nested["ok"], true, "{nested}");
    let nested_path = PathBuf::from(nested["data"]["path"].as_str().unwrap());
    assert!(
        nested_path.starts_with(root.join("reports/2027")),
        "{nested}"
    );
    assert_eq!(nested["data"]["sha256"], sha256_hex(&payload), "{nested}");
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn u03_upload_rejects_traversal_symlink_denylist_and_oversize() {
    let (harness, _serial) = require_harness!();
    std::fs::write(harness.upload_dir.join("ok.txt"), b"ok").unwrap();
    std::fs::write(harness.upload_dir.join("evil.exe"), b"MZ").unwrap();
    std::fs::write(harness.upload_dir.join("big.txt"), vec![b'x'; 2048]).unwrap();
    std::fs::write(harness.upload_dir.join("a.txt"), vec![b'a'; 900]).unwrap();
    std::fs::write(harness.upload_dir.join("b.txt"), vec![b'b'; 900]).unwrap();
    let outside = harness.scratch.join("outside.txt");
    std::fs::write(&outside, b"secret").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, harness.upload_dir.join("escape.txt")).unwrap();

    let session = open(&harness).await;
    navigate(&harness, &session, "/upload").await;

    let bad_cases = [
        json!(["../outside.txt"]),
        json!([outside.to_str().unwrap()]),
        json!(["escape.txt"]),
        json!(["evil.exe"]),
        json!(["big.txt"]),
        json!(["a.txt", "b.txt"]),
        json!([]),
    ];
    for files in bad_cases {
        let (status, body) = post_page(
            &harness,
            "upload",
            json!({"session_id": session, "selector": "#file", "files": files}),
        )
        .await;
        assert_eq!(status, 422, "files={files} must be rejected: {body}");
        assert_eq!(body["ok"], false, "files={files}: {body}");
        assert_eq!(body["action"], "upload", "{body}");
        assert!(
            !body["reason"].as_str().unwrap_or_default().is_empty(),
            "files={files}: {body}"
        );
    }
    // A bad target is also a 422, never a fake success.
    let (status, body) = post_page(
        &harness,
        "upload",
        json!({"session_id": session, "selector": "#missing", "files": ["ok.txt"]}),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["ok"], false, "{body}");

    let snap = snapshot(&harness, &session).await;
    let title = snap["data"]["title"].as_str().unwrap_or_default();
    assert_eq!(
        title, "upload",
        "no rejected upload reached the page: {title}"
    );
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn u04_download_rejects_traversal_save_dir_and_oversize() {
    let (harness, _serial) = require_harness!();
    let session = open(&harness).await;
    navigate(&harness, &session, "/download").await;

    for save_dir in ["../escape", "/tmp", "a/../../escape"] {
        let (status, body) = post_page(
            &harness,
            "download",
            json!({"session_id": session, "selector": "#dl", "save_dir": save_dir}),
        )
        .await;
        assert_eq!(status, 422, "save_dir={save_dir}: {body}");
        assert_eq!(body["ok"], false, "{body}");
    }
    let escaped = harness.download_dir.join("..").join("escape");
    assert!(!escaped.exists(), "download escaped the root: {escaped:?}");

    navigate(&harness, &session, "/download-big").await;
    let (status, body) = post_page(
        &harness,
        "download",
        json!({"session_id": session, "selector": "#dl"}),
    )
    .await;
    assert_eq!(status, 422, "oversize download must fail: {body}");
    assert_eq!(body["ok"], false, "{body}");
    assert!(
        body["reason"]
            .as_str()
            .unwrap_or_default()
            .contains("limit"),
        "{body}"
    );
    let leftovers: Vec<String> = std::fs::read_dir(&harness.download_dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        leftovers.is_empty(),
        "oversize download was left on disk: {leftovers:?}"
    );
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn u05_unconfigured_dirs_return_422() {
    let _guard = SERIAL.lock().await;
    let Some(harness) = harness_unconfigured().await else {
        eprintln!("skipping real-engine upload/download test: no engine binary available");
        return;
    };
    let session = open(&harness).await;
    navigate(&harness, &session, "/upload").await;
    let (status, body) = post_page(
        &harness,
        "upload",
        json!({"session_id": session, "selector": "#file", "files": ["x.txt"]}),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["ok"], false, "{body}");
    assert!(
        body["reason"]
            .as_str()
            .unwrap_or_default()
            .contains("OBSCURA_UPLOAD_DIR"),
        "{body}"
    );

    navigate(&harness, &session, "/download").await;
    let (status, body) = post_page(
        &harness,
        "download",
        json!({"session_id": session, "selector": "#dl"}),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["ok"], false, "{body}");
    assert!(
        body["reason"]
            .as_str()
            .unwrap_or_default()
            .contains("OBSCURA_DOWNLOAD_DIR"),
        "{body}"
    );
    close(&harness, &session).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn u06_cli_and_mcp_expose_upload_and_download() {
    let (harness, _serial) = require_harness!();
    let report = b"cli upload fixture\n";
    std::fs::write(harness.upload_dir.join("cli.txt"), report).unwrap();
    let binary = env!("CARGO_BIN_EXE_fastink-engine");

    let cli_open = Command::new(binary)
        .args(["page", "open", "-e", &harness.base, "--json"])
        .output()
        .expect("run cli page open");
    assert!(cli_open.status.success());
    let opened: Value = serde_json::from_slice(&cli_open.stdout).expect("cli open json");
    let session = opened["session_id"].as_str().unwrap().to_string();

    let cli_nav = Command::new(binary)
        .args([
            "page",
            "navigate",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--url",
            &format!("{}/upload", harness.fixture),
            "--json",
        ])
        .output()
        .expect("run cli navigate");
    assert!(cli_nav.status.success());

    let cli_upload = Command::new(binary)
        .args([
            "page",
            "upload",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--selector",
            "#file",
            "--file",
            "cli.txt",
            "--json",
        ])
        .output()
        .expect("run cli page upload");
    assert!(
        cli_upload.status.success(),
        "cli upload failed: {}",
        String::from_utf8_lossy(&cli_upload.stderr)
    );
    let uploaded: Value = serde_json::from_slice(&cli_upload.stdout).expect("cli upload json");
    assert_eq!(uploaded["ok"], true, "{uploaded}");
    assert_eq!(uploaded["data"]["files"][0]["sha256"], sha256_hex(report));

    let cli_nav = Command::new(binary)
        .args([
            "page",
            "navigate",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--url",
            &format!("{}/download", harness.fixture),
            "--json",
        ])
        .output()
        .expect("run cli navigate");
    assert!(cli_nav.status.success());

    let cli_download = Command::new(binary)
        .args([
            "page",
            "download",
            "-e",
            &harness.base,
            "--session",
            &session,
            "--selector",
            "#dl",
            "--json",
        ])
        .output()
        .expect("run cli page download");
    assert!(
        cli_download.status.success(),
        "cli download failed: {}",
        String::from_utf8_lossy(&cli_download.stderr)
    );
    let downloaded: Value =
        serde_json::from_slice(&cli_download.stdout).expect("cli download json");
    assert_eq!(downloaded["ok"], true, "{downloaded}");
    assert_eq!(
        downloaded["data"]["sha256"],
        sha256_hex(&sample_payload()),
        "{downloaded}"
    );

    navigate(&harness, &session, "/upload").await;
    let mcp_output = run_mcp(
        binary,
        &harness.base,
        vec![
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"page_upload","arguments":{"session_id":session,"locator":{"selector":"#file"},"files":["cli.txt"]}}}),
        ],
    );
    let listed = mcp_output
        .iter()
        .find(|reply| reply["id"] == 2)
        .expect("tools/list reply");
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(names.contains(&"page_upload"), "{names:?}");
    assert!(names.contains(&"page_download"), "{names:?}");
    let uploaded = mcp_output
        .iter()
        .find(|reply| reply["id"] == 3)
        .expect("mcp upload reply");
    assert_eq!(uploaded["result"]["isError"], false, "{uploaded}");
    let content = uploaded["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(content.contains("\"ok\": true"), "{content}");
    assert!(content.contains("cli.txt"), "{content}");

    navigate(&harness, &session, "/download").await;
    let mcp_output = run_mcp(
        binary,
        &harness.base,
        vec![
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"page_download","arguments":{"session_id":session,"locator":{"selector":"#dl"},"save_dir":"mcp"}}}),
        ],
    );
    let downloaded = mcp_output
        .iter()
        .find(|reply| reply["id"] == 2)
        .expect("mcp download reply");
    assert_eq!(downloaded["result"]["isError"], false, "{downloaded}");
    let content = downloaded["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(content.contains("\"ok\": true"), "{content}");
    assert!(content.contains("sample.bin"), "{content}");
    assert!(
        content.contains(&sha256_hex(&sample_payload())),
        "{content}"
    );
    close(&harness, &session).await;
}

fn run_mcp(binary: &str, base: &str, messages: Vec<Value>) -> Vec<Value> {
    let mut child = Command::new(binary)
        .args(["mcp", "-e", base])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn mcp");
    {
        let stdin = child.stdin.as_mut().expect("mcp stdin");
        for message in messages {
            writeln!(stdin, "{}", message).unwrap();
        }
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().expect("mcp output");
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .collect()
}
