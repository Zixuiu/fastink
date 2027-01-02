//! Real-engine integration test for the unified locator chain and the
//! `ElementRef` lifecycle: XPath, ARIA role/name, ambiguity, timeout and
//! stale-ref detection against a live Obscura page.
//!
//! Skipped (with a message) when no engine binary is available.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use axum::routing::get;
use axum::Router;
use browser_core::{
    locate_target, AmbiguityPolicy, ChannelKind, ElementLocator, LiveRefDom, LocatorQuery,
    RefError, RefRegistry, RoleQuery, TargetQuery,
};
use serde_json::Value;

use crate::worker::engine::Launched;
use crate::worker::page::{Page, PageContext};

fn engine_binary() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("FASTINK_OBSCURA_BIN") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    [
        "/root/bin/obscura",
        "/root/fg/obscura-base",
        "/opt/obscura/obscura",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|path| path.is_file())
}

const PAGE_HTML: &str = r#"<!doctype html><html><head><title>Locator Lab</title></head><body>
<main>
  <h1>Locator Lab</h1>
  <ul id="list">
    <li data-kind="a">Alpha</li>
    <li data-kind="b">Beta</li>
    <li data-kind="c">Gamma</li>
  </ul>
  <button id="go" aria-label="Submit order">Go</button>
  <button class="dup">Repeat</button>
  <button class="dup">Repeat</button>
  <input id="agree" type="checkbox"><label for="agree">Agree to terms</label>
  <a href="/second">Docs</a>
  <div id="late-slot"></div>
</main>
<script>
setTimeout(() => {
  const button = document.createElement('button');
  button.id = 'late';
  button.textContent = 'Late';
  document.getElementById('late-slot').appendChild(button);
}, 150);
</script>
</body></html>"#;

const SECOND_HTML: &str = r#"<!doctype html><html><head><title>Second Page</title></head><body><h1>Second Page</h1><button>Next</button></body></html>"#;

fn mutate_html() -> String {
    let mut spans = String::new();
    for index in 0..80 {
        spans.push_str(&format!("<span class=\"tick\">tick {index}</span>"));
    }
    format!(
        r#"<!doctype html><html><head><title>Mutate</title></head><body><div id="host">{spans}</div><button id="keep">Keep</button></body></html>"#
    )
}

async fn serve_fixture() -> (String, tokio::task::JoinHandle<()>) {
    let app = Router::new()
        .route(
            "/page",
            get(|| async { ([(axum::http::header::CONTENT_TYPE, "text/html")], PAGE_HTML) }),
        )
        .route(
            "/second",
            get(|| async {
                (
                    [(axum::http::header::CONTENT_TYPE, "text/html")],
                    SECOND_HTML,
                )
            }),
        )
        .route(
            "/mutate",
            get(|| async {
                (
                    [(axum::http::header::CONTENT_TYPE, "text/html")],
                    mutate_html(),
                )
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), task)
}

struct PageEvaluator<'a> {
    page: &'a Page,
}

impl browser_core::JsEvaluator for PageEvaluator<'_> {
    async fn evaluate(&self, expression: &str) -> Result<Value, browser_core::DomError> {
        self.page
            .evaluate(expression)
            .await
            .map_err(browser_core::DomError::Backend)
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn locator_chain_and_element_ref_lifecycle_against_real_engine() {
    let Some(binary) = engine_binary() else {
        eprintln!("skipping real-engine locator test: no obscura binary found");
        return;
    };
    // The engine's SSRF policy default-denies loopback; allow the fixture.
    if std::env::var_os("OBSCURA_SSRF_ALLOWLIST").is_none() {
        std::env::set_var("OBSCURA_SSRF_ALLOWLIST", "127.0.0.1");
    }
    let (base, server) = serve_fixture().await;
    let launched = Launched::launch_obscura(&binary, 1, false)
        .await
        .expect("launch engine");
    let cdp = launched.cdps[0].clone();
    let context = PageContext::new(&cdp).await.expect("browser context");
    let page = context.new_page().await.expect("page");
    page.goto(&format!("{base}/page"), Duration::from_secs(15))
        .await
        .expect("navigate fixture");

    let evaluator = PageEvaluator { page: &page };
    let mut dom = LiveRefDom::new(&evaluator, "sess-1", "page-1");

    // Role + accessible name (aria-label, label[for], implicit roles).
    let target = TargetQuery {
        role: Some(RoleQuery::named("button", "submit order")),
        ..TargetQuery::default()
    };
    let located = locate_target(&dom, &target, Some(dom.registry()))
        .await
        .expect("role locate");
    assert_eq!(located.channel, ChannelKind::Role);
    assert_eq!(located.element.id.as_deref(), Some("go"));
    eprintln!(
        "MEASURED role button name=submit order -> tag={} id={:?}",
        located.element.tag, located.element.id
    );

    let target = TargetQuery {
        role: Some(RoleQuery::named("checkbox", "Agree to terms")),
        ..TargetQuery::default()
    };
    let located = locate_target(&dom, &target, Some(dom.registry()))
        .await
        .expect("checkbox role");
    assert_eq!(located.element.id.as_deref(), Some("agree"));

    // XPath.
    let target = TargetQuery {
        xpath: Some("//li[@data-kind='b']".into()),
        ..TargetQuery::default()
    };
    let located = locate_target(&dom, &target, Some(dom.registry()))
        .await
        .expect("xpath locate");
    assert_eq!(located.channel, ChannelKind::XPath);
    assert_eq!(located.element.tag, "li");
    assert_eq!(located.element.text, "Beta");
    eprintln!(
        "MEASURED xpath //li[@data-kind='b'] -> {} {:?}",
        located.element.tag, located.element.text
    );

    // CSS missing falls through to role.
    let target = TargetQuery {
        css: Some("#missing".into()),
        role: Some(RoleQuery::named("button", "Submit order")),
        ..TargetQuery::default()
    };
    let located = locate_target(&dom, &target, Some(dom.registry()))
        .await
        .expect("fallback to role");
    assert_eq!(located.channel, ChannelKind::Role);
    assert_eq!(located.element.id.as_deref(), Some("go"));

    // Ambiguity: error by default, first with note under `first`.
    let target = TargetQuery::css("li");
    let error = locate_target(&dom, &target, Some(dom.registry()))
        .await
        .unwrap_err();
    assert_eq!(error.kind(), "ambiguous_locator");
    match &error {
        browser_core::DomError::Ambiguous { count, .. } => assert_eq!(*count, 3),
        other => panic!("unexpected error: {other}"),
    }
    let target = TargetQuery::css("li").with_ambiguity(AmbiguityPolicy::First);
    let located = locate_target(&dom, &target, Some(dom.registry()))
        .await
        .expect("first ambiguity");
    assert_eq!(located.element.text, "Alpha");
    assert_eq!(located.matched, 3);
    assert!(located.ambiguous);
    eprintln!(
        "MEASURED ambiguity css li -> count=3 first={:?} note={:?}",
        located.element.text, located.note
    );

    // Not found vs timeout.
    let error = locate_target(&dom, &TargetQuery::css("#nope"), Some(dom.registry()))
        .await
        .unwrap_err();
    assert_eq!(error.kind(), "element_not_found");
    let started = Instant::now();
    let error = locate_target(
        &dom,
        &TargetQuery::css("#nope").with_timeout(300).with_poll(40),
        Some(dom.registry()),
    )
    .await
    .unwrap_err();
    let waited = started.elapsed();
    assert_eq!(error.kind(), "timeout");
    assert!(waited >= Duration::from_millis(280), "waited {waited:?}");
    eprintln!(
        "MEASURED timeout 300ms -> kind={} elapsed_ms={}",
        error.kind(),
        waited.as_millis()
    );

    // Waiting for a late element succeeds once it appears.
    let started = Instant::now();
    let located = locate_target(
        &dom,
        &TargetQuery::css("#late").with_timeout(2000).with_poll(40),
        Some(dom.registry()),
    )
    .await
    .expect("late element");
    assert_eq!(located.element.text, "Late");
    eprintln!(
        "MEASURED wait for #late -> tag={} elapsed_ms={}",
        located.element.tag,
        started.elapsed().as_millis()
    );

    // ElementRef snapshot + resolution through the priority chain.
    let refs = dom.snapshot(Some("#go")).await.expect("snapshot");
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].ref_id, "e1");
    assert_eq!(refs[0].token, "e1#d1v1");
    let reference = refs[0].clone();
    let resolved = dom.resolve_ref("e1").await.expect("resolve ref");
    assert_eq!(resolved.tag, "button");
    assert_eq!(resolved.text, "Go");
    let target = TargetQuery::element_ref("e1")
        .with_timeout(500)
        .with_ambiguity(AmbiguityPolicy::First);
    let located = locate_target(&dom, &target, Some(dom.registry()))
        .await
        .expect("ref chain");
    assert_eq!(located.channel, ChannelKind::ElementRef);
    assert_eq!(located.element.id.as_deref(), Some("go"));
    eprintln!(
        "MEASURED snapshot ref e1={} resolved tag={} text={:?}",
        reference.token, resolved.tag, resolved.text
    );

    // Cross-session/page refs are rejected.
    let other_scope = RefRegistry::new("sess-1", "page-2");
    let error = other_scope.validate(&reference).unwrap_err();
    assert!(matches!(error, RefError::CrossScope { .. }));
    assert!(error.reason().contains("page `page-2`"));

    // Navigation expires the ref: the old ref errors without falling back to CSS.
    page.goto(&format!("{base}/second"), Duration::from_secs(15))
        .await
        .expect("navigate second");
    let target = TargetQuery {
        element_ref: Some("e1".into()),
        css: Some("h1".into()),
        ..TargetQuery::default()
    };
    let error = locate_target(&dom, &target, Some(dom.registry()))
        .await
        .unwrap_err();
    assert_eq!(error.kind(), "stale_element_ref");
    assert!(format!("{error}").contains("navigation"));
    let probe_error = dom.resolve_ref("e1").await.unwrap_err();
    assert_eq!(probe_error.kind(), "stale_element_ref");
    eprintln!("MEASURED stale after navigation -> {error}");
    assert_eq!(dom.on_navigation().document_id, 2);

    // Large DOM mutation expires the ref through the observer budget.
    page.goto(&format!("{base}/mutate"), Duration::from_secs(15))
        .await
        .expect("navigate mutate");
    dom.on_navigation();
    let refs = dom.snapshot(Some("#keep")).await.expect("snapshot mutate");
    assert_eq!(refs[0].ref_id, "e1");
    assert_eq!(dom.resolve_ref("e1").await.unwrap().text, "Keep");
    page.evaluate("Array.from(document.querySelectorAll('.tick')).forEach((el) => el.remove())")
        .await
        .expect("remove ticks");
    let error = dom.resolve_ref("e1").await.unwrap_err();
    assert_eq!(error.kind(), "stale_element_ref");
    assert!(
        format!("{error}").contains("DOM changed significantly"),
        "unexpected error: {error}"
    );
    eprintln!("MEASURED stale after 80 node removals -> {error}");

    // Small DOM change that removes just the referenced element.
    dom.on_navigation();
    let refs = dom.snapshot(Some("#keep")).await.expect("snapshot keep");
    assert_eq!(refs[0].ref_id, "e1");
    page.evaluate("document.getElementById('keep').remove()")
        .await
        .expect("remove keep");
    let error = dom.resolve_ref("e1").await.unwrap_err();
    assert_eq!(error.kind(), "stale_element_ref");
    assert!(
        format!("{error}").contains("no longer attached"),
        "unexpected error: {error}"
    );
    eprintln!("MEASURED stale after element removal -> {error}");

    // Sanity: the shared LocatorQuery::Ref path matches the same attribute.
    dom.on_navigation();
    page.goto(&format!("{base}/page"), Duration::from_secs(15))
        .await
        .expect("navigate back");
    dom.on_navigation();
    let refs = dom.snapshot(Some("#go")).await.expect("snapshot back");
    let resolved = dom
        .locate(&LocatorQuery::Ref {
            ref_id: refs[0].ref_id.clone(),
        })
        .await
        .expect("locate ref");
    assert_eq!(resolved[0].id.as_deref(), Some("go"));

    page.close().await;
    context.close().await;
    server.abort();
}
