//! Real-CDP integration tests for session retirement and worker slot lifecycle.
//!
//! Both tests launch `fastink-engine` against an actual Obscura engine process
//! (`FASTINK_OBSCURA` or `obscura` on PATH) and render pages through CDP; they
//! are skipped when no engine executable is available.

use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::response::Html;
use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::time::timeout;

struct Origin {
    slow_requests: AtomicUsize,
}

async fn ok_page() -> Html<&'static str> {
    Html(
        "<!doctype html><html><head><title>OK</title></head><body><main><h1>Ready</h1>\
         <p>plain page rendered through real CDP</p></main></body></html>",
    )
}

async fn slow_page(State(origin): State<Arc<Origin>>) -> Html<&'static str> {
    origin.slow_requests.fetch_add(1, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(4000)).await;
    Html(
        "<!doctype html><html><head><title>Slow</title></head><body><main><h1>Slow</h1>\
         <p>slow page keeps the render in flight</p></main></body></html>",
    )
}

async fn challenge_page() -> Html<&'static str> {
    // The markers only exist after page JS runs, so the HTTP probe lets the
    // request reach the renderer where CDP reports a clean 409 challenge.
    Html(
        "<!doctype html><html><head><title>Loading</title></head><body><div id=\"app\">Loading</div>\
         <script>(function(){var d=document.createElement('div');d.id='px-'+'captcha';\
         document.body.appendChild(d);document.title='just a '+'moment...';})();</script>\
         </body></html>",
    )
}

async fn start_origin() -> (u16, Arc<Origin>) {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("bind test origin");
    let port = listener.local_addr().unwrap().port();
    let origin = Arc::new(Origin {
        slow_requests: AtomicUsize::new(0),
    });
    let app = Router::new()
        .route("/ok", get(ok_page))
        .route("/slow", get(slow_page))
        .route("/challenge", get(challenge_page))
        .with_state(Arc::clone(&origin));
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve test origin");
    });
    (port, origin)
}

fn engine_path() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("FASTINK_OBSCURA") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join("obscura"))
        .find(|candidate| candidate.is_file())
}

fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("bind ephemeral port");
    listener.local_addr().unwrap().port()
}

fn render_url(service_port: u16, target: &str) -> String {
    let encoded: String = url::form_urlencoded::byte_serialize(target.as_bytes()).collect();
    format!("http://127.0.0.1:{service_port}/render?url={encoded}")
}

async fn wait_ready(client: &reqwest::Client, service_port: u16) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Ok(reply) = client
            .get(format!("http://127.0.0.1:{service_port}/api/health"))
            .send()
            .await
        {
            if reply.status().is_success() {
                return;
            }
        }
        assert!(Instant::now() < deadline, "service did not become ready");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

async fn stop(mut child: Child) {
    let _ = child.kill().await;
    let _ = child.wait().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_render_survives_409_burn() {
    let Some(engine) = engine_path() else {
        eprintln!("skipping: no obscura engine executable (set FASTINK_OBSCURA)");
        return;
    };
    let (origin_port, origin) = start_origin().await;
    let service_port = free_port();
    let child = Command::new(env!("CARGO_BIN_EXE_fastink-engine"))
        .arg("--port")
        .arg(service_port.to_string())
        .arg("--workers")
        .arg("2")
        .arg("--engine-executable")
        .arg(&engine)
        .arg("--no-prewarm")
        .arg("--cache-ttl-seconds")
        .arg("0")
        .arg("--idle-seconds")
        .arg("600")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn fastink-engine");
    let client = reqwest::Client::new();
    wait_ready(&client, service_port).await;

    let slow_url = render_url(
        service_port,
        &format!("http://127.0.0.1:{origin_port}/slow"),
    );
    let slow_client = client.clone();
    let slow = tokio::spawn(async move {
        let reply = slow_client
            .get(slow_url)
            .send()
            .await
            .expect("slow render request");
        let status = reply.status().as_u16();
        let _ = reply.text().await;
        status
    });
    // Count 1 is the HTTP probe; count 2 is the CDP render in flight.
    let deadline = Instant::now() + Duration::from_secs(20);
    while origin.slow_requests.load(Ordering::SeqCst) < 2 {
        assert!(Instant::now() < deadline, "slow render never reached CDP");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    tokio::time::sleep(Duration::from_millis(150)).await;

    let challenge_url = render_url(
        service_port,
        &format!("http://127.0.0.1:{origin_port}/challenge"),
    );
    let challenge = client
        .get(&challenge_url)
        .send()
        .await
        .expect("challenge render request");
    let challenge_status = challenge.status().as_u16();
    let challenge_body = challenge.text().await.unwrap_or_default();
    assert_eq!(
        challenge_status, 409,
        "challenge page should burn the session with 409, body={challenge_body}"
    );

    let slow_status = timeout(Duration::from_secs(20), slow)
        .await
        .expect("slow render finishes")
        .expect("slow render task");
    assert_eq!(
        slow_status, 200,
        "in-flight render on the burned session must not turn into 502"
    );

    let ok_url = render_url(service_port, &format!("http://127.0.0.1:{origin_port}/ok"));
    let ok = client.get(&ok_url).send().await.expect("follow-up request");
    let ok_status = ok.status().as_u16();
    let ok_body = ok.text().await.unwrap_or_default();
    assert_eq!(ok_status, 200, "fresh session after burn works: {ok_body}");
    stop(child).await;
}

async fn next_reply(
    lines: &mut tokio::io::Lines<BufReader<tokio::process::ChildStdout>>,
    id: u64,
) -> Value {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let line = timeout(remaining, lines.next_line())
            .await
            .expect("worker reply before deadline")
            .expect("read worker stdout")
            .expect("worker stdout closed");
        let value: Value = serde_json::from_str(&line).expect("worker JSON reply");
        if value.get("id").and_then(Value::as_u64) == Some(id) {
            return value;
        }
    }
}

async fn send_request(
    stdin: &mut tokio::process::ChildStdin,
    id: u64,
    url: &str,
    actions: Option<Value>,
) {
    let mut target = json!({
        "kind": "target",
        "url": url,
        "main_selector": "main",
    });
    if let Some(actions) = actions {
        target["actions"] = actions;
    }
    let line = json!({
        "id": id,
        "target": target,
    })
    .to_string()
        + "\n";
    stdin
        .write_all(line.as_bytes())
        .await
        .expect("write worker job");
    stdin.flush().await.expect("flush worker job");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn timed_out_job_releases_worker_slot() {
    let Some(engine) = engine_path() else {
        eprintln!("skipping: no obscura engine executable (set FASTINK_OBSCURA)");
        return;
    };
    let (origin_port, _) = start_origin().await;
    let mut worker = Command::new(env!("CARGO_BIN_EXE_fastink-engine"))
        .arg("worker")
        .arg("--fixture-port")
        .arg(origin_port.to_string())
        .arg("--contexts")
        .arg("1")
        .arg("--idle-seconds")
        .arg("600")
        .arg("--rss-mib")
        .arg("512")
        .arg("--engine-executable")
        .arg(&engine)
        .env("FASTINK_RENDER_TIMEOUT_MS", "2000")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn fastink-engine worker");
    let mut stdin = worker.stdin.take().expect("worker stdin");
    let mut lines = BufReader::new(worker.stdout.take().expect("worker stdout")).lines();

    // The render navigates the real page and then sleeps past the 2 s render
    // deadline, so the slot has to be released on timeout.
    let slow_action = json!([{"wait_ms": 10_000}]);
    send_request(
        &mut stdin,
        1,
        &format!("http://127.0.0.1:{origin_port}/ok"),
        Some(slow_action),
    )
    .await;
    let stalled = next_reply(&mut lines, 1).await;
    assert_eq!(
        stalled.get("status").and_then(Value::as_u64),
        Some(504),
        "stalled render times out: {stalled}"
    );

    send_request(
        &mut stdin,
        2,
        &format!("http://127.0.0.1:{origin_port}/ok"),
        None,
    )
    .await;
    let second = next_reply(&mut lines, 2).await;
    assert_eq!(
        second.get("status").and_then(Value::as_u64),
        Some(200),
        "timed-out job must free its worker slot: {second}"
    );
    let snapshot = second
        .pointer("/body/snapshot")
        .and_then(Value::as_str)
        .unwrap_or_default();
    assert!(
        snapshot.contains("Ready"),
        "second render should come from real CDP: {second}"
    );
    stop(worker).await;
}
