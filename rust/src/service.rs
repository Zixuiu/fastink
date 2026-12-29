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
use crate::l1_5_js::{valid_output, Stage};
use crate::l1_http::{fetch, FetchError, Validators};
use crate::stats::{Event, Stats};
use crate::targets::{Target, Targets};

#[derive(Deserialize)]
pub struct Sample {
    pub sha256: String,
    output: Value,
}

impl Sample {
    pub fn matches(&self, output: &Value) -> bool {
        &self.output == output
    }

    pub fn valid(&self) -> bool {
        self.sha256.len() == 64
            && self
                .sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
            && valid_output(&self.output)
    }
}

pub struct Service {
    pub stats: Stats,
    pub browser: Browser,
    pub fixtures: Arc<Fixtures>,
    pub chromium: Option<Browser>,
    pub targets: Targets,
    js: Stage,
    pub client: reqwest::Client,
    origin: String,
    cache: Cache,
    baseline: BTreeMap<String, Sample>,
    thin_bytes: usize,
}

pub struct Settings {
    pub origin: String,
    pub cache_ttl: Duration,
    pub baseline: BTreeMap<String, Sample>,
    pub thin_bytes: usize,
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
        chromium: Option<Browser>,
        fixtures: Arc<Fixtures>,
        targets: Targets,
        client: reqwest::Client,
        settings: Settings,
    ) -> Self {
        Self {
            stats: Stats::default(),
            browser,
            fixtures,
            targets,
            chromium,
            js: Stage::new(),
            client,
            origin: settings.origin,
            cache: Cache::new(settings.cache_ttl),
            baseline: settings.baseline,
            thin_bytes: settings.thin_bytes,
        }
    }

    pub async fn render(&self, fixture: &str) -> Reply {
        self.tracked(self.resolve(fixture), 25).await
    }

    pub fn l3(&self) -> &Browser {
        self.chromium.as_ref().unwrap_or(&self.browser)
    }

    async fn tracked(
        &self,
        operation: impl std::future::Future<Output = Reply>,
        seconds: u64,
    ) -> Reply {
        self.stats.count(Event::Request);
        let (status, body) = timeout(Duration::from_secs(seconds), operation)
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

    async fn render_target(&self, target: &Target) -> Reply {
        let reply = match fetch(&self.client, target.url.as_str(), None).await {
            Ok(reply) => reply,
            Err(error) => return fetch_error(error),
        };
        if reply.blocked() {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": "The origin denied access"}),
            );
        }
        if reply.status != StatusCode::OK || !reply.is_html() {
            return (
                StatusCode::BAD_GATEWAY,
                json!({"error": "Expected a 200 HTML response"}),
            );
        }
        if reply.body.len() < self.thin_bytes {
            self.stats.count(Event::Thin);
        }
        if let Some(sample) = &target.approved {
            if crate::l1_http::digest(&reply.body) == sample.sha256 {
                self.stats.count(Event::Http);
                return (StatusCode::OK, sample.output.clone());
            }
        }
        if let Some(source) = &target.transform {
            if let Some(output) = self.js.transform(source, &reply.body).await {
                self.stats.count(Event::Js);
                return (StatusCode::OK, output);
            }
        }

        self.stats.count(Event::BrowserRequest);
        self.stats.count(Event::L3);
        let mut result = self.l3().render_target(target).await;
        if self.chromium.is_some()
            && matches!(
                result.0,
                StatusCode::BAD_GATEWAY | StatusCode::GATEWAY_TIMEOUT
            )
        {
            self.stats.count(Event::L4);
            result = self.browser.render_target(target).await;
        }
        if result.0 == StatusCode::OK {
            self.stats.count(Event::BrowserHit);
            if let Some(fields) = result.1.as_object_mut() {
                fields.remove("main_sha256");
            }
        }
        result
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
        self.stats.count(if self.browser.camoufox() {
            Event::L4
        } else {
            Event::Legacy
        });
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
            Err(error) => return HttpResult::Error(fetch_error(error)),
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

fn fetch_error(error: FetchError) -> Reply {
    let name = match error {
        FetchError::Transport => "URLError",
        FetchError::TooLarge => "ValueError",
    };
    (StatusCode::BAD_GATEWAY, json!({"error": name}))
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
            service.stats.report(
                service.browser.stats(),
                service.chromium.as_ref().map(Browser::stats),
                service.browser.camoufox(),
            ),
        ),
        _ => match path.strip_prefix("/render/") {
            Some(fixture) if service.fixtures.contains_key(fixture) => {
                service.render(fixture).await
            }
            _ => match path
                .strip_prefix("/render/")
                .and_then(|name| service.targets.get(name))
            {
                Some(target) => service.tracked(service.render_target(target), 50).await,
                None => (
                    StatusCode::NOT_FOUND,
                    json!({"error": "Unknown fixture or endpoint"}),
                ),
            },
        },
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}
