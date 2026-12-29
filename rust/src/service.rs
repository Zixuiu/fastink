use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::http::{header, HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::time::timeout;

use crate::browser::{Browser, Reply};
use crate::fixtures::Fixtures;
use crate::l0_cache::{Cache, Entry, Flight, Key as CacheKey};
use crate::l1_5_js::{valid_output, Stage};
use crate::l1_http::{
    digest, fetch, fetch_with, main_digest, Client, FetchError, RequestOptions, Validators,
};
use crate::l2_cfsolve::{Outcome, Stage as L2Stage};
use crate::stats::{Event, Stats};
use crate::targets::{Target, Targets};

#[derive(Deserialize)]
pub struct Sample {
    pub sha256: String,
    pub main_sha256: Option<String>,
    output: Value,
}

impl Sample {
    pub fn matches(&self, output: &Value) -> bool {
        &self.output == output
    }

    pub fn valid(&self) -> bool {
        valid_digest(&self.sha256)
            && self.main_sha256.as_deref().is_none_or(valid_digest)
            && valid_output(&self.output)
    }
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

pub struct Service {
    pub stats: Stats,
    browser: Browser,
    pub fixtures: Arc<Fixtures>,
    secondary_l3: Option<Browser>,
    fallback_l4: Option<Browser>,
    pub targets: Targets,
    js: Stage,
    l2: Option<Arc<L2Stage>>,
    pub client: Client,
    origin: String,
    cache: Cache,
    flight: Flight,
    baseline: BTreeMap<String, Sample>,
    thin_bytes: usize,
}

pub struct Settings {
    pub origin: String,
    pub cache_ttl: Duration,
    pub baseline: BTreeMap<String, Sample>,
    pub thin_bytes: usize,
}

fn cache_key(url: &str, headers: Option<&HeaderMap>) -> CacheKey {
    let accept = headers
        .and_then(|map| map.get(header::ACCEPT))
        .and_then(|value| value.to_str().ok());
    let accept_language = headers
        .and_then(|map| map.get(header::ACCEPT_LANGUAGE))
        .and_then(|value| value.to_str().ok());
    CacheKey::new(url, accept, accept_language)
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
        secondary_l3: Option<Browser>,
        fallback_l4: Option<Browser>,
        fixtures: Arc<Fixtures>,
        targets: Targets,
        client: Client,
        l2: Option<Arc<L2Stage>>,
        settings: Settings,
    ) -> Self {
        Self {
            stats: Stats::default(),
            browser,
            fixtures,
            targets,
            secondary_l3,
            fallback_l4,
            js: Stage::new(),
            l2,
            client,
            origin: settings.origin,
            cache: Cache::new(settings.cache_ttl),
            flight: Flight::new(),
            baseline: settings.baseline,
            thin_bytes: settings.thin_bytes,
        }
    }

    pub async fn render(&self, fixture: &str) -> Reply {
        self.render_with(fixture, None).await
    }

    pub async fn render_with(&self, fixture: &str, headers: Option<&HeaderMap>) -> Reply {
        let budget = if self.fallback_l4.is_some() { 50 } else { 25 };
        self.tracked(self.resolve(fixture, headers), budget).await
    }

    pub fn l3(&self) -> &Browser {
        self.secondary_l3.as_ref().unwrap_or(&self.browser)
    }

    fn l4(&self) -> Option<&Browser> {
        self.fallback_l4
            .as_ref()
            .or_else(|| self.browser.camoufox().then_some(&self.browser))
    }

    pub fn sample_memory(&self) {
        if let Some(l4) = self.l4() {
            let worker = l4.worker_pid();
            self.stats.sample_memory(*worker);
        } else {
            self.stats.sample_memory(None);
        }
    }

    pub async fn shutdown(&self) {
        self.browser.shutdown().await;
        if let Some(l3) = &self.secondary_l3 {
            l3.shutdown().await;
        }
        if let Some(l4) = &self.fallback_l4 {
            l4.shutdown().await;
        }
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

    async fn render_target(&self, target: &Target, headers: Option<&HeaderMap>) -> Reply {
        let key = cache_key(target.url.as_str(), headers);
        if let Some(output) = self.cache.fresh(&key).await {
            self.stats.count(Event::Cache);
            return (StatusCode::OK, output);
        }
        let _flight = self.flight.acquire(key.clone()).await;
        if let Some(output) = self.cache.fresh(&key).await {
            self.stats.count(Event::Cache);
            return (StatusCode::OK, output);
        }
        let host = target.url.host_str().unwrap_or_default().to_owned();
        let mut options = self
            .l2
            .as_ref()
            .and_then(|stage| stage.cached_clearance(&host))
            .map(|clearance| RequestOptions::clearance(clearance.cookie, clearance.user_agent));
        let mut l2_used = options.is_some();
        let mut l2_tried = false;
        let mut injected_token: Option<String> = None;
        let mut reply =
            match fetch_with(&self.client, target.url.as_str(), None, options.as_ref()).await {
                Ok(reply) => reply,
                Err(error) => return fetch_error(error),
            };
        let challenge =
            reply.blocked() && (reply.cloudflare_challenge() || reply.captcha_challenge());
        if challenge {
            if let Some(stage) = &self.l2 {
                l2_tried = true;
                self.stats.count(Event::L2Attempt);
                match stage.solve(target.url.as_str()).await {
                    Outcome::Clearance(clearance) => {
                        options = Some(RequestOptions::clearance(
                            clearance.cookie,
                            clearance.user_agent,
                        ));
                        reply = match fetch_with(
                            &self.client,
                            target.url.as_str(),
                            None,
                            options.as_ref(),
                        )
                        .await
                        {
                            Ok(retry) => retry,
                            Err(error) => return fetch_error(error),
                        };
                        l2_used = true;
                    }
                    Outcome::Token(token) => {
                        if let Ok(retry) = fetch_with(
                            &self.client,
                            target.url.as_str(),
                            None,
                            Some(&RequestOptions::token(token.clone())),
                        )
                        .await
                        {
                            reply = retry;
                        }
                        if reply.blocked() {
                            // The page still needs a browser to accept the
                            // token, e.g. a cross-origin Turnstile widget.
                            injected_token = Some(token);
                        }
                        l2_used = true;
                    }
                    Outcome::Unsolved | Outcome::TimedOut | Outcome::Unavailable => {
                        self.stats.count(Event::L2Unsolved);
                    }
                }
            }
        }
        if reply.blocked() {
            if injected_token.is_none() {
                if l2_used {
                    self.stats.count(Event::L2Unsolved);
                }
                if !(challenge && self.l2.is_some()) {
                    return (
                        StatusCode::UNPROCESSABLE_ENTITY,
                        json!({"error": "The origin denied access"}),
                    );
                }
            }
        } else {
            if l2_used {
                self.stats.count(Event::L2);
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
                if digest(&reply.body) == sample.sha256 {
                    if !l2_used {
                        self.stats.count(Event::Http);
                    }
                    self.cache
                        .insert(key, Entry::new(sample.output.clone(), reply.validators))
                        .await;
                    return (StatusCode::OK, sample.output.clone());
                }
                if let (Some(source), Some(approved_main)) =
                    (&target.transform, &sample.main_sha256)
                {
                    if main_digest(&reply.body, &target.main_selector).as_ref()
                        == Some(approved_main)
                    {
                        let candidate = self.transform(source, &reply.body).await;
                        if let Some(output) = candidate.filter(|output| sample.matches(output)) {
                            self.stats.count(Event::Js);
                            self.cache
                                .insert(key, Entry::new(output.clone(), reply.validators))
                                .await;
                            return (StatusCode::OK, output);
                        }
                    }
                }
            }
        }

        self.stats.count(Event::BrowserRequest);
        self.stats.count(Event::L3);
        if injected_token.is_some() {
            self.stats.count(Event::L2);
        }
        let mut browser_token = injected_token;
        let mut result = match browser_token.clone() {
            Some(token) => self.l3().render_target_with_token(target, Some(token)).await,
            None => self.l3().render_target(target).await,
        };
        if result.0 == StatusCode::UNPROCESSABLE_ENTITY && browser_token.is_none() && !l2_tried {
            if let Some(stage) = &self.l2 {
                self.stats.count(Event::L2Attempt);
                match stage.solve(target.url.as_str()).await {
                    Outcome::Token(token) => {
                        self.stats.count(Event::L2);
                        browser_token = Some(token.clone());
                        result = self.l3().render_target_with_token(target, Some(token)).await;
                    }
                    Outcome::Clearance(_)
                    | Outcome::Unsolved
                    | Outcome::TimedOut
                    | Outcome::Unavailable => {
                        self.stats.count(Event::L2Unsolved);
                    }
                }
            }
        }
        if render_failed(result.0) {
            if let Some(l4) = self.l4() {
                self.stats.count(Event::L4);
                result = match browser_token {
                    Some(token) => l4.render_target_with_token(target, Some(token)).await,
                    None => l4.render_target(target).await,
                };
            }
        }
        if result.0 == StatusCode::OK {
            self.stats.count(Event::BrowserHit);
            if let Some(fields) = result.1.as_object_mut() {
                fields.remove("main_sha256");
            }
        }
        result
    }

    pub async fn transform(&self, source: &str, html: &[u8]) -> Option<Value> {
        self.js.transform(source, html).await
    }

    async fn resolve(&self, fixture: &str, headers: Option<&HeaderMap>) -> Reply {
        if fixture == "static" {
            let url = format!("{}/{}", self.origin, fixture);
            let key = cache_key(&url, headers);
            if let Some(output) = self.cache.fresh(&key).await {
                self.stats.count(Event::Cache);
                return (StatusCode::OK, output);
            }
            let _flight = self.flight.acquire(key.clone()).await;
            if let Some(output) = self.cache.fresh(&key).await {
                self.stats.count(Event::Cache);
                return (StatusCode::OK, output);
            }
            let validators = self.cache.validators(&key).await;
            match self.http(fixture, validators.as_ref()).await {
                HttpResult::Output(output, validators) => {
                    self.stats.count(Event::Http);
                    self.cache
                        .insert(key, Entry::new(output.clone(), validators))
                        .await;
                    return (StatusCode::OK, output);
                }
                HttpResult::NotModified(validators) => {
                    if let Some(output) = self.cache.revalidate(&key, validators).await {
                        self.stats.count(Event::Revalidated);
                        return (StatusCode::OK, output);
                    }
                    return (StatusCode::BAD_GATEWAY, json!({"error": "ValueError"}));
                }
                HttpResult::Error(error) => {
                    self.cache.remove(&key).await;
                    return error;
                }
                HttpResult::Fallback => self.cache.remove(&key).await,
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
        } else if self.browser.obscura() {
            Event::L3
        } else {
            Event::Legacy
        });
        let mut result = self.browser.render(fixture).await;
        if render_failed(result.0) {
            if let Some(l4) = &self.fallback_l4 {
                self.stats.count(Event::L4);
                result = l4.render(fixture).await;
            }
        }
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

fn render_failed(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::BAD_GATEWAY | StatusCode::GATEWAY_TIMEOUT
    )
}

fn fetch_error(error: FetchError) -> Reply {
    let name = match error {
        FetchError::Transport => "URLError",
        FetchError::TooLarge => "ValueError",
    };
    (StatusCode::BAD_GATEWAY, json!({"error": name}))
}

pub async fn serve(
    State(service): State<Arc<Service>>,
    uri: Uri,
    method: Method,
    headers: HeaderMap,
) -> Response {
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
                service.secondary_l3.as_ref().map(Browser::stats),
                service.fallback_l4.as_ref().map(Browser::stats),
                service.browser.camoufox(),
                service.l2.as_ref().map(|stage| stage.report()),
            ),
        ),
        _ => match path.strip_prefix("/render/") {
            Some(fixture) if service.fixtures.contains_key(fixture) => {
                service.render_with(fixture, Some(&headers)).await
            }
            _ => match path
                .strip_prefix("/render/")
                .and_then(|name| service.targets.get(name))
            {
                Some(target) => service.tracked(service.render_target(target, Some(&headers)), 50).await,
                None => (
                    StatusCode::NOT_FOUND,
                    json!({"error": "Unknown fixture or endpoint"}),
                ),
            },
        },
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}
