//! `POST /dom/query`: locate elements on a page or in an HTML source.
//!
//! The static backend parses the HTML in pure Rust (`browser_core::StaticDom`)
//! and resolves CSS selectors, ids and text. The live backend drives a
//! rendered page through the worker so coordinate hit-testing
//! (`elementFromPoint`) and layout boxes (`getBoundingClientRect`) are exact.

use axum::body::Bytes;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use browser_core::{DomElement, DomError, ElementLocator, LocatorQuery, StaticDom};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::l1_http;
use crate::service::Service;

#[derive(Debug, Deserialize)]
pub struct DomQueryRequest {
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub html: Option<String>,
    pub query: LocatorQuery,
    #[serde(default)]
    pub backend: Option<String>,
}

pub async fn handle(service: &Service, body: &Bytes) -> Response {
    let request: DomQueryRequest = match serde_json::from_slice(body) {
        Ok(request) => request,
        Err(error) => {
            return error_response(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                format!("invalid JSON body: {error}"),
            )
        }
    };
    let backend = request.backend.as_deref().unwrap_or("static");
    if backend != "static" && backend != "live" {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            format!("unknown backend: {backend}"),
        );
    }
    if let Some(html) = request.html.as_deref() {
        if backend != "static" {
            return error_response(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                "html queries only run on the static backend",
            );
        }
        return match StaticDom::parse(html).locate(&request.query).await {
            Ok(elements) => ok_response(elements, backend),
            Err(error) => dom_error_response(&error),
        };
    }
    let Some(url) = request.url.as_deref() else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "request needs a `url` or an `html` string",
        );
    };
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "url must be an absolute http or https URL",
        );
    };
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return error_response(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "url must be http or https",
        );
    }
    if let Err(blocked) = crate::ssrf::check_url_async(&parsed).await {
        return (
            StatusCode::FORBIDDEN,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({"ok": false, "error": "BlockedBySSRF", "reason": blocked.to_string()})),
        )
            .into_response();
    }
    if backend == "live" {
        return live_query(service, url, &request.query).await;
    }
    let reply = match l1_http::fetch(&service.client, url, None).await {
        Ok(reply) => reply,
        Err(_) => {
            return error_response(StatusCode::BAD_GATEWAY, "fetch_failed", "page fetch failed")
        }
    };
    if reply.challenged() {
        return (
            StatusCode::CONFLICT,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({"ok": false, "error": "challenge detected", "challenge_detected": true})),
        )
            .into_response();
    }
    if !reply.status.is_success() {
        return error_response(
            StatusCode::BAD_GATEWAY,
            "fetch_failed",
            format!("page returned HTTP {}", reply.status.as_u16()),
        );
    }
    let html = String::from_utf8_lossy(&reply.body);
    match StaticDom::parse(&html).locate(&request.query).await {
        Ok(elements) => ok_response(elements, backend),
        Err(error) => dom_error_response(&error),
    }
}

async fn live_query(service: &Service, url: &str, query: &LocatorQuery) -> Response {
    let session = match service.acquire_session().await {
        Ok(session) => session,
        Err(_) => {
            return error_response(
                StatusCode::BAD_GATEWAY,
                "backend",
                "no browser session available",
            )
        }
    };
    let (status, body) = session.engine.dom_query(url, query).await;
    if !status.is_success() {
        let kind = body
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("dom query failed");
        return (
            status,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({"ok": false, "error": kind})),
        )
            .into_response();
    }
    let elements: Vec<DomElement> = match body.get("elements").cloned() {
        Some(value) => match serde_json::from_value(value) {
            Ok(elements) => elements,
            Err(error) => {
                return error_response(
                    StatusCode::BAD_GATEWAY,
                    "backend",
                    format!("worker returned malformed elements: {error}"),
                )
            }
        },
        None => Vec::new(),
    };
    ok_response(elements, "live")
}

fn ok_response(elements: Vec<DomElement>, backend: &str) -> Response {
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({
            "ok": true,
            "backend": backend,
            "count": elements.len(),
            "elements": elements,
        })),
    )
        .into_response()
}

fn dom_error_response(error: &DomError) -> Response {
    let status = match error {
        DomError::InvalidQuery(_) | DomError::InvalidSelector(_) => StatusCode::BAD_REQUEST,
        DomError::ElementNotFound => StatusCode::NOT_FOUND,
        DomError::Unsupported(_) | DomError::Ambiguous { .. } | DomError::Timeout { .. } => {
            StatusCode::UNPROCESSABLE_ENTITY
        }
        DomError::StaleElementRef { .. } => StatusCode::CONFLICT,
        DomError::Backend(_) | DomError::Source(_) => StatusCode::BAD_GATEWAY,
    };
    error_response(status, error.kind(), error.to_string())
}

fn error_response(status: StatusCode, kind: &str, message: impl Into<String>) -> Response {
    let message = message.into();
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({"ok": false, "error": message, "kind": kind})),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::time::Duration;

    use axum::http::header;
    use axum::routing::get;
    use axum::Router;
    use serde_json::Value;

    use super::*;
    use crate::browser::{BoxFuture, BrowserStats, Engine, Reply};
    use crate::service::Settings;
    use crate::session::{Policy, SessionManager};

    struct StubEngine {
        dom_reply: Reply,
    }

    impl Engine for StubEngine {
        fn stats(&self) -> BrowserStats {
            BrowserStats::default()
        }

        fn worker_pid(&self) -> Option<u32> {
            None
        }

        fn render<'a>(&'a self, _fixture: &'a str) -> BoxFuture<'a, Reply> {
            Box::pin(async {
                (
                    StatusCode::BAD_GATEWAY,
                    serde_json::json!({"error": "not implemented"}),
                )
            })
        }

        fn render_target<'a>(
            &'a self,
            _target: &'a crate::targets::Target,
            _token: Option<String>,
        ) -> BoxFuture<'a, Reply> {
            Box::pin(async {
                (
                    StatusCode::BAD_GATEWAY,
                    serde_json::json!({"error": "not implemented"}),
                )
            })
        }

        fn dom_query<'a>(
            &'a self,
            _url: &'a str,
            _query: &'a LocatorQuery,
        ) -> BoxFuture<'a, Reply> {
            Box::pin(async move { self.dom_reply.clone() })
        }

        fn shutdown<'a>(&'a self) -> BoxFuture<'a, ()> {
            Box::pin(async {})
        }
    }

    fn service_with(engine: Arc<dyn Engine>) -> Service {
        let sessions = SessionManager::new(
            Policy::Economy,
            Duration::from_secs(2400),
            Vec::new(),
            Vec::new(),
            Box::new(move |_seed| Ok(Arc::clone(&engine))),
        );
        Service::new(
            sessions,
            Arc::new(BTreeMap::new()),
            BTreeMap::new(),
            crate::l1_http::client().unwrap(),
            None,
            Settings {
                origin: "http://127.0.0.1:1".into(),
                cache_ttl: Duration::from_secs(30),
                cache_max_bytes: 1024 * 1024,
                baseline: BTreeMap::new(),
                thin_bytes: 10,
                worker_slots: 2,
                queue_capacity: 16,
            },
        )
    }

    fn service() -> Service {
        let engine = Arc::new(StubEngine {
            dom_reply: (
                StatusCode::NOT_IMPLEMENTED,
                serde_json::json!({"error": "not implemented"}),
            ),
        });
        service_with(engine)
    }

    async fn post(service: &Service, payload: Value) -> (StatusCode, Value) {
        let response = handle(service, &Bytes::from(payload.to_string())).await;
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, body)
    }

    const HTML: &str = r#"<html><head><title>DOM fixture</title></head><body>
      <main id="app"><h1>FastInk DOM</h1>
      <button id="go" class="primary">Sign in</button>
      <a class="row" href="/a">Alpha</a><a class="row" href="/b">Beta</a></main>
    </body></html>"#;

    #[tokio::test]
    async fn css_query_on_inline_html_returns_the_first_match() {
        let service = service();
        let (status, body) = post(
            &service,
            serde_json::json!({"html": HTML, "query": {"kind": "css", "selector": "h1"}}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["ok"], true);
        assert_eq!(body["backend"], "static");
        assert_eq!(body["count"], 1);
        assert_eq!(body["elements"][0]["tag"], "h1");
        assert_eq!(body["elements"][0]["text"], "FastInk DOM");
    }

    #[tokio::test]
    async fn selector_all_id_and_text_queries_are_answered() {
        let service = service();
        let (_, body) = post(
            &service,
            serde_json::json!({"html": HTML, "query": {"kind": "css", "selector": "a.row", "all": true}}),
        )
        .await;
        let texts: Vec<&str> = body["elements"]
            .as_array()
            .unwrap()
            .iter()
            .map(|element| element["text"].as_str().unwrap())
            .collect();
        assert_eq!(texts, vec!["Alpha", "Beta"]);

        let (_, body) = post(
            &service,
            serde_json::json!({"html": HTML, "query": {"kind": "id", "id": "go"}}),
        )
        .await;
        assert_eq!(body["elements"][0]["tag"], "button");
        assert_eq!(body["elements"][0]["classes"][0], "primary");

        let (_, body) = post(
            &service,
            serde_json::json!({"html": HTML, "query": {"kind": "text", "text": "sign IN", "exact": true, "tag": "button"}}),
        )
        .await;
        assert_eq!(body["count"], 1);
        assert_eq!(body["elements"][0]["id"], "go");
    }

    #[tokio::test]
    async fn layout_queries_need_the_live_backend() {
        let service = service();
        for query in [
            serde_json::json!({"kind": "point", "x": 10, "y": 10}),
            serde_json::json!({"kind": "box", "selector": "h1"}),
        ] {
            let (status, body) =
                post(&service, serde_json::json!({"html": HTML, "query": query})).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(body["ok"], false);
            assert_eq!(body["kind"], "unsupported");
        }
    }

    #[tokio::test]
    async fn malformed_requests_and_selectors_are_client_errors() {
        let service = service();
        let response = handle(&service, &Bytes::from_static(b"{not json")).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let (status, body) = post(
            &service,
            serde_json::json!({"html": HTML, "query": {"kind": "css", "selector": "li["}}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["kind"], "invalid_selector");

        let (status, _) = post(
            &service,
            serde_json::json!({"query": {"kind": "css", "selector": "h1"}}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let (status, _) = post(
            &service,
            serde_json::json!({"html": HTML, "backend": "live", "query": {"kind": "css", "selector": "h1"}}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let (status, _) = post(
            &service,
            serde_json::json!({"html": HTML, "backend": "magic", "query": {"kind": "css", "selector": "h1"}}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn url_queries_fetch_the_page_and_match_nothing_as_an_empty_list() {
        // The test page listens on loopback; the SSRF policy blocks private
        // destinations unless they are listed in the allowlist.
        let _guard = crate::ssrf::ENV_LOCK.lock().unwrap();
        std::env::set_var(crate::ssrf::ALLOWLIST_ENV, "127.0.0.1,::1");
        let page = Router::new().route(
            "/page",
            get(|| async {
                (
                    StatusCode::OK,
                    [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
                    HTML,
                )
            }),
        );
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            let _ = axum::serve(listener, page).await;
        });
        let service = service();
        let url = format!("http://127.0.0.1:{port}/page");
        let (status, body) = post(
            &service,
            serde_json::json!({"url": url, "query": {"kind": "css", "selector": "a.row", "all": true}}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["count"], 2);

        let (status, body) = post(
            &service,
            serde_json::json!({"url": url, "query": {"kind": "css", "selector": ".missing"}}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["count"], 0);
        assert!(body["elements"].as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn live_backend_returns_worker_elements_with_rects() {
        let _guard = crate::ssrf::ENV_LOCK.lock().unwrap();
        std::env::set_var(crate::ssrf::ALLOWLIST_ENV, "127.0.0.1,::1");
        let engine = Arc::new(StubEngine {
            dom_reply: (
                StatusCode::OK,
                serde_json::json!({
                    "count": 1,
                    "elements": [{
                        "tag": "button",
                        "id": "go",
                        "classes": ["primary"],
                        "text": "Sign in",
                        "rect": {"x": 10.0, "y": 20.0, "width": 80.0, "height": 30.0}
                    }]
                }),
            ),
        });
        let service = service_with(engine);
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let port = listener.local_addr().unwrap().port();
        let url = format!("http://127.0.0.1:{port}/page");
        let (status, body) = post(
            &service,
            serde_json::json!({"url": url, "backend": "live", "query": {"kind": "point", "x": 20, "y": 30}}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["backend"], "live");
        assert_eq!(body["elements"][0]["rect"]["width"], 80.0);
    }

    #[tokio::test]
    async fn live_backend_without_worker_support_reports_the_engine_status() {
        let _guard = crate::ssrf::ENV_LOCK.lock().unwrap();
        std::env::set_var(crate::ssrf::ALLOWLIST_ENV, "127.0.0.1,::1");
        let service = service();
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let port = listener.local_addr().unwrap().port();
        let url = format!("http://127.0.0.1:{port}/page");
        let (status, body) = post(
            &service,
            serde_json::json!({"url": url, "backend": "live", "query": {"kind": "css", "selector": "h1"}}),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_IMPLEMENTED);
        assert_eq!(body["ok"], false);
    }

    #[tokio::test]
    async fn url_queries_apply_service_side_ssrf_to_both_backends() {
        let service = service();
        for backend in ["static", "live"] {
            let (status, body) = post(
                &service,
                serde_json::json!({
                    "url": "http://169.254.169.254/latest/meta-data/",
                    "backend": backend,
                    "query": {"kind": "css", "selector": "h1"},
                }),
            )
            .await;
            assert_eq!(status, StatusCode::FORBIDDEN);
            assert_eq!(body["error"], "BlockedBySSRF");
        }
    }
}
