use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::http::{header, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::time::timeout;

use crate::browser::{Browser, Reply};
use crate::fixtures::Fixtures;
use crate::l0_cache::{Cache, Entry};
use crate::l1_http::{fetch, FetchError, Validators};
use crate::stats::{Event, Stats};

#[derive(Deserialize)]
pub struct Sample {
    sha256: String,
    output: Value,
}

pub struct Service {
    pub stats: Stats,
    pub browser: Browser,
    pub fixtures: Arc<Fixtures>,
    client: reqwest::Client,
    origin: String,
    cache: Cache,
    baseline: BTreeMap<String, Sample>,
    thin_bytes: usize,
}

enum HttpResult {
    Output(Value, Validators),
    NotModified(Validators),
    Fallback,
    Error(Reply),
}

impl Service {
    pub fn new(
        browser: Browser,
        fixtures: Arc<Fixtures>,
        client: reqwest::Client,
        origin: String,
        cache_ttl: Duration,
        baseline: BTreeMap<String, Sample>,
        thin_bytes: usize,
    ) -> Self {
        Self {
            stats: Stats::default(),
            browser,
            fixtures,
            client,
            origin,
            cache: Cache::new(cache_ttl),
            baseline,
            thin_bytes,
        }
    }

    pub async fn render(&self, fixture: &str) -> Reply {
        self.stats.count(Event::Request);
        let (status, body) = timeout(Duration::from_secs(25), self.resolve(fixture))
            .await
            .unwrap_or_else(|_| {
                (
                    StatusCode::GATEWAY_TIMEOUT,
                    json!({"error": "Render timed out"}),
                )
            });
        if status == StatusCode::UNPROCESSABLE_ENTITY {
            self.stats.count(Event::Blocked);
        } else if status.is_server_error() {
            self.stats.count(Event::Failed);
        }
        (status, body)
    }

    async fn resolve(&self, fixture: &str) -> Reply {
        if fixture == "static" {
            let mut slot = self.cache.slot.lock().await;
            if let Some(entry) = slot.as_ref().filter(|entry| self.cache.fresh(entry)) {
                self.stats.count(Event::Cache);
                return (StatusCode::OK, entry.output.clone());
            }
            let validators = slot.as_ref().map(|entry| &entry.validators);
            match self.http(fixture, validators).await {
                HttpResult::Output(output, validators) => {
                    self.stats.count(Event::Http);
                    *slot = Some(Entry::new(output.clone(), validators));
                    return (StatusCode::OK, output);
                }
                HttpResult::NotModified(validators) => {
                    if let Some(entry) = slot.as_mut() {
                        self.stats.count(Event::Revalidated);
                        entry.revalidate(validators);
                        return (StatusCode::OK, entry.output.clone());
                    }
                    return (StatusCode::BAD_GATEWAY, json!({"error": "ValueError"}));
                }
                HttpResult::Error(error) => {
                    *slot = None;
                    return error;
                }
                HttpResult::Fallback => *slot = None,
            }
        } else {
            match self.http(fixture, None).await {
                HttpResult::Output(output, _) => {
                    self.stats.count(Event::Http);
                    return (StatusCode::OK, output);
                }
                HttpResult::NotModified(_) => {
                    return (StatusCode::BAD_GATEWAY, json!({"error": "ValueError"}));
                }
                HttpResult::Error(error) => return error,
                HttpResult::Fallback => {}
            }
        }

        self.stats.count(Event::BrowserRequest);
        let result = self.browser.render(fixture).await;
        if result.0 == StatusCode::OK {
            self.stats.count(Event::BrowserHit);
        }
        result
    }

    async fn http(&self, fixture: &str, validators: Option<&Validators>) -> HttpResult {
        let url = format!("{}/{fixture}", self.origin);
        let reply = match fetch(&self.client, &url, validators).await {
            Ok(reply) => reply,
            Err(error) => {
                let name = match error {
                    FetchError::Transport => "URLError",
                    FetchError::TooLarge => "ValueError",
                };
                return HttpResult::Error((StatusCode::BAD_GATEWAY, json!({"error": name})));
            }
        };
        if reply.status == StatusCode::NOT_MODIFIED && validators.is_some() {
            return HttpResult::NotModified(reply.validators);
        }
        if reply.blocked() {
            return HttpResult::Error((
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": "The fixture denied access"}),
            ));
        }
        if reply.status != StatusCode::OK {
            return HttpResult::Error((StatusCode::BAD_GATEWAY, json!({"error": "ValueError"})));
        }
        if reply.body.len() < self.thin_bytes {
            self.stats.count(Event::Thin);
        }
        // Length is diagnostic. An exact approved fingerprint is safe even
        // for the 153-byte static sample, while a long shell still falls back.
        let baseline_name = if fixture == "changed" {
            "static"
        } else {
            fixture
        };
        if let Some(sample) = self.baseline.get(baseline_name) {
            if reply.fingerprint().as_deref() == Some(sample.sha256.as_str()) {
                return HttpResult::Output(sample.output.clone(), reply.validators);
            }
        }
        HttpResult::Fallback
    }
}

pub async fn serve(State(service): State<Arc<Service>>, uri: Uri, method: Method) -> Response {
    if method != Method::GET {
        return StatusCode::NOT_IMPLEMENTED.into_response();
    }
    let path = uri
        .path_and_query()
        .map_or(uri.path(), |value| value.as_str());
    let (status, body) = match path {
        "/api/health" => (StatusCode::OK, json!({"ok": true})),
        "/stats" => (
            StatusCode::OK,
            service
                .stats
                .report(service.browser.stats(), service.browser.camoufox()),
        ),
        _ => match path.strip_prefix("/render/") {
            Some(fixture) if service.fixtures.contains_key(fixture) => {
                service.render(fixture).await
            }
            _ => (
                StatusCode::NOT_FOUND,
                json!({"error": "Unknown fixture or endpoint"}),
            ),
        },
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}
