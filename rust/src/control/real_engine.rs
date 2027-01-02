//! Integration test of every control primitive against a real fastink-engine
//! (Obscura) binary over CDP. Skipped (with a message) when no engine binary
//! is present so plain `cargo test` stays runnable without the engine.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use axum::routing::get;
use axum::Router;
use tokio::net::TcpListener;

use super::scroll::{LazyScrollOptions, ScrollBlock};
use super::wait::{CancelToken, SelectorState, WaitError, WaitUntil};
use crate::worker::engine::Launched;
use crate::worker::page::PageContext;

fn engine_binary() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("FASTINK_OBSCURA_BIN") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    ["/root/bin/obscura", "/opt/obscura/obscura"]
        .iter()
        .map(PathBuf::from)
        .find(|path| Path::new(path).is_file())
}

const PAGE_HTML: &str = r#"<!doctype html><html><head><title>Control Page</title>
<style>body{margin:0}</style></head><body>
<main>
<h1 id="title">Control</h1>
<div id="late" style="display:none">late</div>
<div id="bottom" style="position:absolute;top:2600px">bottom</div>
<div style="height:2800px"></div>
</main>
<script>
console.error('fixture console error');
setTimeout(() => {
  const el = document.getElementById('late');
  el.style.display = 'block';
  el.style.width = '20px';
  el.style.height = '20px';
}, 150);
setTimeout(() => { throw new Error('fixture uncaught'); }, 250);
</script>
</body></html>"#;

const LAZY_HTML: &str = r#"<!doctype html><html><head><title>Lazy Feed</title>
<style>body{margin:0}.item{height:200px;border-bottom:1px solid #ccc}</style></head>
<body><div id="feed"></div>
<script>
let count = 0, loading = false, finished = false;
const feed = document.getElementById('feed');
function add(n) {
  for (let i = 0; i < n; i++) {
    count++;
    const d = document.createElement('div');
    d.className = 'item';
    d.textContent = 'Item ' + count;
    feed.appendChild(d);
  }
}
add(10);
window.addEventListener('scroll', () => {
  if (finished || loading) return;
  if (window.innerHeight + window.scrollY >= document.documentElement.scrollHeight - 50) {
    loading = true;
    setTimeout(() => {
      add(5);
      loading = false;
      if (count >= 20) finished = true;
    }, 120);
  }
});
</script></body></html>"#;

const SECOND_HTML: &str = r#"<!doctype html><html><head><title>Second Page</title></head>
<body><main><h1>Second</h1></main></body></html>"#;

async fn serve_fixture() -> (String, tokio::task::JoinHandle<()>) {
    let app = Router::new()
        .route(
            "/page",
            get(|| async { ([(axum::http::header::CONTENT_TYPE, "text/html")], PAGE_HTML) }),
        )
        .route(
            "/lazy",
            get(|| async { ([(axum::http::header::CONTENT_TYPE, "text/html")], LAZY_HTML) }),
        )
        .route(
            "/second",
            get(|| async {
                (
                    [(axum::http::header::CONTENT_TYPE, "text/html")],
                    SECOND_HTML,
                )
            }),
        );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), task)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn control_primitives_against_real_engine() {
    let Some(binary) = engine_binary() else {
        eprintln!("skipping real-engine control test: no obscura binary found");
        return;
    };
    let (base, server) = serve_fixture().await;
    let launched = Launched::launch_obscura(&binary, 1, false)
        .await
        .expect("launch engine");
    let cdp = launched.cdps[0].clone();
    let context = PageContext::new(&cdp).await.expect("browser context");
    let page = context.new_page().await.expect("page");
    let cancel = CancelToken::new();

    let nav = page
        .navigate(
            &format!("{base}/page"),
            WaitUntil::NetworkIdle,
            Duration::from_secs(10),
            &cancel,
        )
        .await
        .expect("navigate");
    assert_eq!(nav.status, 200);

    let state = page.page_state().await.expect("page state");
    eprintln!(
        "MEASURED page_state url={} title={:?} ready={} viewport={}x{} document={}x{} max_y={} console_errors={}",
        state.url,
        state.title,
        state.ready_state,
        state.viewport.width,
        state.viewport.height,
        state.document.width,
        state.document.height,
        state.scroll.max_y,
        state.console_errors
    );
    assert!(state.url.ends_with("/page"));
    assert_eq!(state.title, "Control Page");
    assert_eq!(state.ready_state, "complete");
    assert!(state.viewport.width >= 320.0 && state.viewport.height >= 240.0);
    assert!(state.document.height >= 2500.0);
    assert!(state.scroll.max_y >= 1900.0);

    // Wait for the delayed element to become visible; the uncaught error and
    // console.error fired by then must be counted on the page state.
    page.wait_for_selector(
        "#late",
        SelectorState::Visible,
        Duration::from_secs(3),
        &cancel,
    )
    .await
    .expect("late element visible");
    tokio::time::sleep(Duration::from_millis(350)).await;
    let state = page.page_state().await.expect("page state after timers");
    eprintln!(
        "MEASURED console_errors_after_timers={}",
        state.console_errors
    );
    assert!(
        state.console_errors >= 2,
        "expected console.error + uncaught exception, got {}",
        state.console_errors
    );

    let missing = page
        .wait_for_selector(
            "#never-there",
            SelectorState::Present,
            Duration::from_millis(250),
            &cancel,
        )
        .await;
    assert!(matches!(missing, Err(WaitError::Timeout { .. })));

    let token = CancelToken::new();
    let trigger = token.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(80)).await;
        trigger.cancel();
    });
    let started = Instant::now();
    let cancelled = page
        .wait_for_selector(
            "#never-there",
            SelectorState::Present,
            Duration::from_secs(5),
            &token,
        )
        .await;
    let cancel_elapsed = started.elapsed();
    assert!(matches!(cancelled, Err(WaitError::Cancelled { .. })));
    assert!(
        cancel_elapsed < Duration::from_secs(2),
        "cancel took {:?}",
        cancel_elapsed
    );
    eprintln!("MEASURED cancel_latency_ms={}", cancel_elapsed.as_millis());

    // Scroll primitives.
    let position = page.scroll_to(0.0, 500.0).await.expect("scroll_to");
    eprintln!(
        "MEASURED scroll_to y={} max_y={}",
        position.y, position.max_y
    );
    assert!((position.y - 500.0).abs() <= 1.0);
    let position = page.scroll_by(0.0, 120.0).await.expect("scroll_by");
    assert!((position.y - 620.0).abs() <= 1.0);
    let position = page
        .scroll_into_view("#bottom", ScrollBlock::Center)
        .await
        .expect("scroll_into_view");
    assert!(position.y > 1000.0);
    let position = page
        .scroll_to(0.0, 99_999.0)
        .await
        .expect("scroll_to bottom");
    assert!((position.y - position.max_y).abs() <= 1.0);
    assert!(matches!(
        page.scroll_into_view("#nope", ScrollBlock::Start).await,
        Err(crate::worker::error::WorkerError::Failure(ref name)) if name == "ElementNotFound"
    ));

    // Screenshots.
    page.scroll_to(0.0, 0.0).await.expect("scroll to top");
    let viewport = page
        .screenshot_viewport()
        .await
        .expect("viewport screenshot");
    let full = page
        .screenshot_full_page()
        .await
        .expect("full page screenshot");
    eprintln!(
        "MEASURED screenshot viewport={}x{} bytes={} full={}x{} bytes={} doc_height={}",
        viewport.width,
        viewport.height,
        viewport.bytes.len(),
        full.width,
        full.height,
        full.bytes.len(),
        state.document.height
    );
    assert!(viewport.bytes.len() > 1000);
    assert!(viewport.width >= 320 && viewport.height >= 240);
    assert!(full.full_page);
    assert!(
        full.height as f64 >= state.document.height.floor(),
        "full height {} vs document {}",
        full.height,
        state.document.height
    );

    // Navigation: goto another page, back, then reload.
    page.navigate(
        &format!("{base}/second"),
        WaitUntil::Load,
        Duration::from_secs(10),
        &cancel,
    )
    .await
    .expect("navigate second");
    let second = page.page_state().await.expect("second state");
    assert_eq!(second.title, "Second Page");
    let back = page
        .back(Duration::from_secs(5), &cancel)
        .await
        .expect("back");
    eprintln!("MEASURED back url={} title={:?}", back.url, back.title);
    assert!(back.url.ends_with("/page"));
    assert_eq!(back.title, "Control Page");
    let reloaded = page
        .reload(Duration::from_secs(5), &cancel)
        .await
        .expect("reload");
    eprintln!(
        "MEASURED reload url={} title={:?} ready={}",
        reloaded.url, reloaded.title, reloaded.ready_state
    );
    assert!(reloaded.url.ends_with("/page"));
    assert_eq!(reloaded.title, "Control Page");
    assert_eq!(reloaded.ready_state, "complete");

    // Lazy-load scroll.
    page.navigate(
        &format!("{base}/lazy"),
        WaitUntil::NetworkIdle,
        Duration::from_secs(10),
        &cancel,
    )
    .await
    .expect("navigate lazy");
    let report = page
        .scroll_to_bottom(
            LazyScrollOptions {
                max_steps: 10,
                pause: Duration::from_millis(200),
                quiet: Duration::from_millis(200),
                timeout: Duration::from_secs(15),
            },
            &cancel,
        )
        .await
        .expect("lazy scroll");
    eprintln!(
        "MEASURED lazy_scroll steps={} height_before={} height_after={} scroll_y={} reached_bottom={}",
        report.steps, report.height_before, report.height_after, report.scroll_y, report.reached_bottom
    );
    assert!(report.height_after > report.height_before);
    assert!(report.height_after >= 3500.0);
    assert!(report.reached_bottom);
    assert!(report.steps <= 10);

    page.close().await;
    context.close().await;
    launched.close().await;
    server.abort();
}
