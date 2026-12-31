use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::http::{header, HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::time::timeout;

use crate::browser::{Engine, Reply};
use crate::fallback::{after_browser, after_fetch, after_token, BrowserStep, HttpStep, Terms};
use crate::fixtures::Fixtures;
use crate::l0_cache::{Cache, Entry, Flight, Key as CacheKey};
use crate::l1_5_js::{valid_output, Stage};
use crate::l1_http::{
    digest, fetch, fetch_with, main_digest, Client, FetchError, RequestOptions, Validators,
};
use crate::l2_cfsolve::{Outcome, Solver};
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
    browser: Arc<dyn Engine>,
    pub fixtures: Arc<Fixtures>,
    secondary_l3: Option<Arc<dyn Engine>>,
    fallback_l4: Option<Arc<dyn Engine>>,
    pub targets: Targets,
    js: Stage,
    l2: Option<Arc<dyn Solver>>,
    pub client: Client,
    origin: String,
    cache: Cache,
    flight: Flight,
    baseline: BTreeMap<String, Sample>,
    thin_bytes: usize,
    skip_primary: Mutex<HashMap<String, Instant>>,
}

pub struct Settings {
    pub origin: String,
    pub cache_ttl: Duration,
    pub cache_max_bytes: usize,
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

fn bypass_cache(headers: Option<&HeaderMap>) -> bool {
    let Some(headers) = headers else {
        return false;
    };
    let no_cache = headers
        .get(header::CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            value.split(',').any(|token| {
                token.trim().eq_ignore_ascii_case("no-cache")
                    || token.trim().eq_ignore_ascii_case("no-store")
            })
        });
    let pragma = headers
        .get(header::PRAGMA)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.eq_ignore_ascii_case("no-cache"));
    no_cache || pragma
}

fn entry_for(target: &Target, output: Value, validators: Validators) -> Entry {
    match target.ttl_seconds {
        Some(ttl) => Entry::with_ttl(output, validators, Duration::from_secs(ttl)),
        None => Entry::new(output, validators),
    }
}

enum Probe {
    /// The HTTP tiers produced the final reply.
    Reply(Reply),
    /// Content needs a browser; a token from L2 may ride along, and `l2_tried`
    /// records whether the HTTP tier already consulted L2.
    Browser {
        token: Option<String>,
        l2_tried: bool,
    },
}

impl Service {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        browser: Arc<dyn Engine>,
        secondary_l3: Option<Arc<dyn Engine>>,
        fallback_l4: Option<Arc<dyn Engine>>,
        fixtures: Arc<Fixtures>,
        targets: Targets,
        client: Client,
        l2: Option<Arc<dyn Solver>>,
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
            cache: Cache::with_max_bytes(settings.cache_ttl, settings.cache_max_bytes),
            flight: Flight::new(),
            baseline: settings.baseline,
            thin_bytes: settings.thin_bytes,
            skip_primary: Mutex::new(HashMap::new()),
        }
    }

    pub async fn render(&self, fixture: &str) -> Reply {
        self.render_with(fixture, None).await
    }

    pub async fn render_with(&self, fixture: &str, headers: Option<&HeaderMap>) -> Reply {
        let budget = if self.fallback_l4.is_some() { 50 } else { 25 };
        self.tracked(self.resolve(fixture, headers), budget).await
    }

    pub async fn warmup(&self) {
        let mut engines: Vec<&dyn Engine> = vec![self.browser.as_ref()];
        if let Some(l3) = self.secondary_l3.as_deref() {
            engines.push(l3);
        }
        if let Some(l4) = self.fallback_l4.as_deref() {
            engines.push(l4);
        }
        futures_util::future::join_all(engines.into_iter().map(|engine| engine.warmup())).await;
    }

    pub fn l3(&self) -> &dyn Engine {
        self.secondary_l3
            .as_deref()
            .unwrap_or(self.browser.as_ref())
    }

    fn l4(&self) -> Option<&dyn Engine> {
        match &self.fallback_l4 {
            Some(l4) => Some(l4.as_ref()),
            None if self.browser.camoufox() => Some(self.browser.as_ref()),
            None => None,
        }
    }

    pub fn sample_memory(&self) {
        let pid = self.l4().and_then(|engine| engine.worker_pid());
        self.stats.sample_memory(pid);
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
        let refresh = bypass_cache(headers);
        if !refresh {
            if let Some(output) = self.cache.fresh(&key).await {
                self.stats.count(Event::Cache);
                return (StatusCode::OK, output);
            }
        }
        let _flight = self.flight.acquire(key.clone()).await;
        if !refresh {
            if let Some(output) = self.cache.fresh(&key).await {
                self.stats.count(Event::Cache);
                return (StatusCode::OK, output);
            }
        }
        match self.probe_http(target, &key).await {
            Probe::Reply(reply) => {
                if refresh && reply.0 != StatusCode::OK {
                    self.cache.remove(&key).await;
                }
                reply
            }
            Probe::Browser { token, l2_tried } => {
                let reply = self.render_browser(target, token, l2_tried).await;
                if reply.0 == StatusCode::OK {
                    let entry =
                        entry_for(target, reply.1.clone(), Validators::default());
                    self.cache.insert(key, entry).await;
                } else if refresh {
                    self.cache.remove(&key).await;
                }
                reply
            }
        }
    }

    /// HTTP tiers: fetch the target, solve a challenge through L2 if present,
    /// then classify the reply. Approved fingerprints short-circuit; everything
    /// else (including a challenge with an injected token) moves to a browser.
    async fn probe_http(&self, target: &Target, key: &CacheKey) -> Probe {
        let terms = Terms {
            l2: self.l2.is_some(),
            l4: self.l4().is_some(),
        };
        let host = target.url.host_str().unwrap_or_default().to_owned();
        let mut l2_used = false;
        let mut l2_tried = false;
        let mut challenge = false;
        let mut token: Option<String> = None;
        let mut reply = None;
        let mut step = HttpStep::Fetch;
        loop {
            match step {
                HttpStep::Fetch => {
                    let cached = self
                        .l2
                        .as_ref()
                        .and_then(|stage| stage.cached_clearance(&host));
                    l2_used = cached.is_some();
                    let options = cached.map(|clearance| {
                        RequestOptions::clearance(clearance.cookie, clearance.user_agent)
                    });
                    let fetched =
                        match fetch_with(&self.client, target.url.as_str(), None, options.as_ref())
                            .await
                        {
                            Ok(reply) => reply,
                            Err(error) => return Probe::Reply(fetch_error(error)),
                        };
                    challenge = fetched.cloudflare_challenge() || fetched.captcha_challenge();
                    step = after_fetch(fetched.blocked(), challenge, terms);
                    reply = Some(fetched);
                }
                HttpStep::Solve => {
                    let Some(stage) = &self.l2 else {
                        step = HttpStep::Classify;
                        continue;
                    };
                    l2_tried = true;
                    self.stats.count(Event::L2Attempt);
                    match stage.solve(target.url.as_str()).await {
                        Outcome::Clearance(clearance) => {
                            let options = RequestOptions::clearance(
                                clearance.cookie,
                                clearance.user_agent,
                            );
                            match fetch_with(
                                &self.client,
                                target.url.as_str(),
                                None,
                                Some(&options),
                            )
                            .await
                            {
                                Ok(retry) => reply = Some(retry),
                                Err(error) => return Probe::Reply(fetch_error(error)),
                            }
                            l2_used = true;
                        }
                        Outcome::Token(value) => {
                            let retry = RequestOptions::token(value.clone());
                            if let Ok(retry) = fetch_with(
                                &self.client,
                                target.url.as_str(),
                                None,
                                Some(&retry),
                            )
                            .await
                            {
                                reply = Some(retry);
                            }
                            if reply.as_ref().is_some_and(|reply| reply.blocked()) {
                                // The page still needs a browser to accept the
                                // token, e.g. a cross-origin Turnstile widget.
                                token = Some(value);
                            }
                            l2_used = true;
                        }
                        Outcome::Unsolved | Outcome::TimedOut | Outcome::Unavailable => {
                            self.stats.count(Event::L2Unsolved);
                        }
                    }
                    step = HttpStep::Classify;
                }
                HttpStep::Classify => {
                    let reply = reply.as_ref().expect("fetched before classification");
                    if reply.blocked() {
                        if token.is_none() {
                            if l2_used {
                                self.stats.count(Event::L2Unsolved);
                            }
                            // A challenge that L2 could not solve degrades to
                            // the browser tiers; other denials are terminal.
                            if !(challenge && terms.l2) {
                                return Probe::Reply((
                                    StatusCode::UNPROCESSABLE_ENTITY,
                                    json!({"error": "The origin denied access"}),
                                ));
                            }
                        }
                    } else {
                        if l2_used {
                            self.stats.count(Event::L2);
                        }
                        if reply.status != StatusCode::OK || !reply.is_html() {
                            return Probe::Reply((
                                StatusCode::BAD_GATEWAY,
                                json!({"error": "Expected a 200 HTML response"}),
                            ));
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
                                    .insert(
                                        key.clone(),
                                        entry_for(
                                            target,
                                            sample.output.clone(),
                                            reply.validators.clone(),
                                        ),
                                    )
                                    .await;
                                return Probe::Reply((StatusCode::OK, sample.output.clone()));
                            }
                            if let (Some(source), Some(approved_main)) =
                                (&target.transform, &sample.main_sha256)
                            {
                                if main_digest(&reply.body, &target.main_selector).as_ref()
                                    == Some(approved_main)
                                {
                                    let candidate = self.transform(source, &reply.body).await;
                                    if let Some(output) =
                                        candidate.filter(|output| sample.matches(output))
                                    {
                                        self.stats.count(Event::Js);
                                        self.cache
                                            .insert(
                                                key.clone(),
                                                entry_for(
                                                    target,
                                                    output.clone(),
                                                    reply.validators.clone(),
                                                ),
                                            )
                                            .await;
                                        return Probe::Reply((StatusCode::OK, output));
                                    }
                                }
                            }
                        }
                    }
                    step = HttpStep::Done;
                }
                HttpStep::Done => break,
            }
        }
        Probe::Browser { token, l2_tried }
    }

    /// Browser tiers: L3 with an optional token, one L2 token retry on 422,
    /// then L4 on a 502/504 gateway failure.
    async fn render_browser(
        &self,
        target: &Target,
        initial_token: Option<String>,
        l2_tried: bool,
    ) -> Reply {
        let terms = Terms {
            l2: self.l2.is_some(),
            l4: self.l4().is_some(),
        };
        let mut token = initial_token;
        let skip_primary = token.is_none()
            && terms.l4
            && (target.actions.is_some()
                || self
                    .skip_primary
                    .lock()
                    .unwrap()
                    .get(target.url.as_str())
                    .is_some_and(|since| since.elapsed() < Duration::from_secs(600)));
        let mut step = if skip_primary {
            BrowserStep::Escalate
        } else {
            BrowserStep::Primary
        };
        let mut reply: Option<Reply> = None;
        loop {
            match step {
                BrowserStep::Primary => {
                    self.stats.count(Event::BrowserRequest);
                    self.stats.count(Event::L3);
                    if token.is_some() {
                        self.stats.count(Event::L2);
                    }
                    let result = self.l3().render_target(target, token.clone()).await;
                    if result.0 == StatusCode::GATEWAY_TIMEOUT && terms.l4 {
                        self.skip_primary
                            .lock()
                            .unwrap()
                            .insert(target.url.to_string(), Instant::now());
                    }
                    step = after_browser(
                        BrowserStep::Primary,
                        result.0,
                        token.is_some(),
                        terms,
                        l2_tried,
                    );
                    reply = Some(result);
                }
                BrowserStep::SolveToken => {
                    self.stats.count(Event::L2Attempt);
                    let found = match &self.l2 {
                        Some(stage) => match stage.solve(target.url.as_str()).await {
                            Outcome::Token(value) => {
                                self.stats.count(Event::L2);
                                token = Some(value.clone());
                                Some(value)
                            }
                            Outcome::Clearance(_)
                            | Outcome::Unsolved
                            | Outcome::TimedOut
                            | Outcome::Unavailable => {
                                self.stats.count(Event::L2Unsolved);
                                None
                            }
                        },
                        None => None,
                    };
                    step = after_token(found);
                }
                BrowserStep::RetryPrimary => {
                    let result = self.l3().render_target(target, token.clone()).await;
                    step = after_browser(
                        BrowserStep::RetryPrimary,
                        result.0,
                        token.is_some(),
                        terms,
                        l2_tried,
                    );
                    reply = Some(result);
                }
                BrowserStep::Escalate => {
                    if let Some(l4) = self.l4() {
                        self.stats.count(Event::L4);
                        reply = Some(l4.render_target(target, token.clone()).await);
                    }
                    step = BrowserStep::Done;
                }
                BrowserStep::Done => break,
            }
        }
        let (status, mut body) = reply.expect("browser tier records a reply before finishing");
        if status == StatusCode::OK {
            self.stats.count(Event::BrowserHit);
            if let Some(fields) = body.as_object_mut() {
                fields.remove("main_sha256");
            }
        }
        (status, body)
    }

    pub async fn transform(&self, source: &str, html: &[u8]) -> Option<Value> {
        self.js.transform(source, html).await
    }

    async fn resolve(&self, fixture: &str, headers: Option<&HeaderMap>) -> Reply {
        let url = format!("{}/{}", self.origin, fixture);
        let key = cache_key(&url, headers);
        let refresh = bypass_cache(headers);
        if !refresh {
            if let Some(output) = self.cache.fresh(&key).await {
                self.stats.count(Event::Cache);
                return (StatusCode::OK, output);
            }
        }
        let _flight = self.flight.acquire(key.clone()).await;
        if !refresh {
            if let Some(output) = self.cache.fresh(&key).await {
                self.stats.count(Event::Cache);
                return (StatusCode::OK, output);
            }
        }
        let validators = if fixture == "static" {
            self.cache.validators(&key).await
        } else {
            None
        };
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
            HttpResult::Fallback => {
                if fixture == "static" {
                    self.cache.remove(&key).await;
                }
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
        if crate::fallback::render_failed(result.0) {
            if let Some(l4) = &self.fallback_l4 {
                self.stats.count(Event::L4);
                result = l4.render(fixture).await;
            }
        }
        if result.0 == StatusCode::OK {
            self.stats.count(Event::BrowserHit);
            self.cache
                .insert(
                    key,
                    Entry::new(result.1.clone(), Validators::default()),
                )
                .await;
        } else if refresh {
            self.cache.remove(&key).await;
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

enum HttpResult {
    Output(Value, Validators),
    NotModified(Validators),
    Fallback,
    Error(Reply),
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
    if method == Method::POST && uri.path() == "/cache/invalidate" {
        let target = uri.query().and_then(|query| {
            query.split('&').find_map(|pair| {
                let (name, value) = pair.split_once('=')?;
                (name == "url").then(|| percent_decode(value))
            })
        });
        let invalidated = service.cache.invalidate(target.as_deref()).await;
        return (
            StatusCode::OK,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({"invalidated": invalidated})),
        )
            .into_response();
    }
    if method != Method::GET {
        return StatusCode::NOT_IMPLEMENTED.into_response();
    }
    let path = uri
        .path_and_query()
        .map_or(uri.path(), |value| value.as_str());
    let (status, body) = match path {
        "/api/health" => (StatusCode::OK, json!({"ok": true})),
        "/stats" => {
            let mut report = service.stats.report(
                service.browser.stats(),
                service.secondary_l3.as_deref().map(|engine| engine.stats()),
                service.fallback_l4.as_deref().map(|engine| engine.stats()),
                service.browser.camoufox(),
                service.l2.as_ref().map(|stage| stage.report()),
            );
            if let Some(fields) = report.as_object_mut() {
                fields.insert("cache".to_owned(), service.cache.report().await);
            }
            (StatusCode::OK, report)
        }
        _ => match path.strip_prefix("/render/") {
            Some(fixture) if service.fixtures.contains_key(fixture) => {
                service.render_with(fixture, Some(&headers)).await
            }
            _ => match path
                .strip_prefix("/render/")
                .and_then(|name| service.targets.get(name))
            {
                Some(target) => {
                    service
                        .tracked(service.render_target(target, Some(&headers)), 70)
                        .await
                }
                None => (
                    StatusCode::NOT_FOUND,
                    json!({"error": "Unknown fixture or endpoint"}),
                ),
            },
        },
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).ok();
                if let Some(byte) = hex.and_then(|value| u8::from_str_radix(value, 16).ok()) {
                    output.push(byte);
                    index += 3;
                    continue;
                }
                output.push(b'%');
                index += 1;
            }
            b'+' => {
                output.push(b' ');
                index += 1;
            }
            byte => {
                output.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&output).into_owned()
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::Mutex as StdMutex;

    use axum::http::header;
    use axum::response::IntoResponse;
    use axum::routing::get;
    use axum::Router;
    use tokio::net::TcpListener;

    use super::*;
    use crate::browser::{BoxFuture, BrowserStats};
    use crate::l1_http::CONTENT_TYPE;
    use crate::l2_cfsolve::Clearance;

    const APPROVED_HTML: &str = "<html><main><h1>Approved</h1></main></html>";

    struct MockEngine {
        camoufox: bool,
        calls: StdMutex<Vec<(String, Option<String>)>>,
        replies: StdMutex<VecDeque<Reply>>,
        warmups: StdMutex<u32>,
    }

    impl MockEngine {
        fn new(camoufox: bool) -> Arc<Self> {
            Arc::new(Self {
                camoufox,
                calls: StdMutex::new(Vec::new()),
                replies: StdMutex::new(VecDeque::new()),
                warmups: StdMutex::new(0),
            })
        }

        fn reply(&self, status: StatusCode, body: Value) {
            self.replies.lock().unwrap().push_back((status, body));
        }

        fn calls(&self) -> Vec<(String, Option<String>)> {
            self.calls.lock().unwrap().clone()
        }

        fn next(&self) -> Reply {
            self.replies.lock().unwrap().pop_front().unwrap_or((
                StatusCode::OK,
                json!({"snapshot": "default", "refs": {}}),
            ))
        }
    }

    impl Engine for MockEngine {
        fn camoufox(&self) -> bool {
            self.camoufox
        }

        fn obscura(&self) -> bool {
            false
        }

        fn stats(&self) -> BrowserStats {
            BrowserStats::default()
        }

        fn worker_pid(&self) -> Option<u32> {
            None
        }

        fn render<'a>(&'a self, fixture: &'a str) -> BoxFuture<'a, Reply> {
            Box::pin(async move {
                self.calls.lock().unwrap().push((fixture.to_owned(), None));
                self.next()
            })
        }

        fn render_target<'a>(
            &'a self,
            target: &'a Target,
            token: Option<String>,
        ) -> BoxFuture<'a, Reply> {
            Box::pin(async move {
                self.calls
                    .lock()
                    .unwrap()
                    .push((target.url.to_string(), token));
                self.next()
            })
        }

        fn warmup<'a>(&'a self) -> BoxFuture<'a, ()> {
            Box::pin(async move {
                *self.warmups.lock().unwrap() += 1;
            })
        }

        fn shutdown<'a>(&'a self) -> BoxFuture<'a, ()> {
            Box::pin(async {})
        }
    }

    struct MockSolver {
        clearance: StdMutex<Option<Clearance>>,
        outcomes: StdMutex<VecDeque<Outcome>>,
        solves: StdMutex<usize>,
    }

    impl MockSolver {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                clearance: StdMutex::new(None),
                outcomes: StdMutex::new(VecDeque::new()),
                solves: StdMutex::new(0),
            })
        }

        fn queue(&self, outcome: Outcome) {
            self.outcomes.lock().unwrap().push_back(outcome);
        }
    }

    impl Solver for MockSolver {
        fn cached_clearance(&self, _host: &str) -> Option<Clearance> {
            self.clearance.lock().unwrap().clone()
        }

        fn solve<'a>(&'a self, _url: &'a str) -> BoxFuture<'a, Outcome> {
            Box::pin(async move {
                *self.solves.lock().unwrap() += 1;
                self.outcomes
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(Outcome::Unsolved)
            })
        }

        fn report(&self) -> Value {
            json!({"attempts": *self.solves.lock().unwrap()})
        }
    }

    fn service(
        origin: &str,
        l3: &Arc<MockEngine>,
        l4: Option<&Arc<MockEngine>>,
        l2: Option<&Arc<MockSolver>>,
    ) -> Service {
        let engine: Arc<dyn Engine> = Arc::clone(l3) as Arc<dyn Engine>;
        let fallback: Option<Arc<dyn Engine>> =
            l4.map(|engine| Arc::clone(engine) as Arc<dyn Engine>);
        let solver: Option<Arc<dyn Solver>> =
            l2.map(|solver| Arc::clone(solver) as Arc<dyn Solver>);
        Service::new(
            engine,
            None,
            fallback,
            Arc::new(BTreeMap::new()),
            BTreeMap::new(),
            crate::l1_http::client().unwrap(),
            solver,
            Settings {
                origin: origin.to_owned(),
                cache_ttl: Duration::from_secs(30),
                cache_max_bytes: 16 * 1024 * 1024,
                baseline: BTreeMap::new(),
                thin_bytes: 10,
            },
        )
    }

    fn target(url: &str) -> Target {
        Target {
            url: reqwest::Url::parse(url).unwrap(),
            main_selector: "main".into(),
            approved: None,
            transform: None,
            actions: None,
            allow_images: false,
            ttl_seconds: None,
        }
    }

    fn approved_sample() -> Sample {
        Sample {
            sha256: digest(APPROVED_HTML.as_bytes()),
            main_sha256: None,
            output: json!({"snapshot": "approved", "refs": {}}),
        }
    }

    async fn spawn(router: Router) -> String {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });
        format!("http://127.0.0.1:{port}")
    }

    async fn html_page() -> impl IntoResponse {
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, CONTENT_TYPE)],
            "<html><main><h1>Plain</h1></main></html>",
        )
    }

    async fn approved_page() -> impl IntoResponse {
        (StatusCode::OK, [(header::CONTENT_TYPE, CONTENT_TYPE)], APPROVED_HTML)
    }

    async fn denied_page() -> impl IntoResponse {
        (
            StatusCode::FORBIDDEN,
            [(header::CONTENT_TYPE, CONTENT_TYPE)],
            "<h1>Access denied</h1>",
        )
    }

    async fn challenge_page() -> impl IntoResponse {
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, CONTENT_TYPE)],
            "<title>Just a moment</title>",
        )
    }

    async fn gated_page(headers: HeaderMap) -> Response {
        let cleared = headers
            .get(header::COOKIE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.contains("cf_clearance=good"));
        let body = if cleared {
            APPROVED_HTML
        } else {
            "<title>Just a moment</title>"
        };
        (StatusCode::OK, [(header::CONTENT_TYPE, CONTENT_TYPE)], body).into_response()
    }

    async fn report(service: &Service, l2: Option<&Arc<MockSolver>>) -> Value {
        let mut report = service.stats.report(
            BrowserStats::default(),
            None,
            None,
            false,
            l2.map(|solver| solver.report()),
        );
        if let Some(fields) = report.as_object_mut() {
            fields.insert("cache".to_owned(), service.cache.report().await);
        }
        report
    }

    #[tokio::test]
    async fn warmup_prepares_every_configured_engine() {
        let l3 = MockEngine::new(false);
        let l4 = MockEngine::new(true);
        let service = service("http://127.0.0.1:1", &l3, Some(&l4), None);
        service.warmup().await;
        assert_eq!(*l3.warmups.lock().unwrap(), 1);
        assert_eq!(*l4.warmups.lock().unwrap(), 1);
    }

    #[tokio::test]
    async fn denied_http_returns_422_without_browser() {
        let origin = spawn(Router::new().route("/denied", get(denied_page))).await;
        let l3 = MockEngine::new(false);
        let service = service(&origin, &l3, None, None);
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/denied")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(l3.calls().is_empty());
        assert_eq!(report(&service, None).await["blocked"], 1);
    }

    #[tokio::test]
    async fn challenge_without_l2_is_denied() {
        let origin = spawn(Router::new().route("/challenge", get(challenge_page))).await;
        let l3 = MockEngine::new(false);
        let service = service(&origin, &l3, None, None);
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/challenge")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(l3.calls().is_empty());
    }

    #[tokio::test]
    async fn approved_http_response_short_circuits_browser() {
        let origin = spawn(Router::new().route("/approved", get(approved_page))).await;
        let l3 = MockEngine::new(false);
        let service = service(&origin, &l3, None, None);
        let mut target = target(&format!("{origin}/approved"));
        target.approved = Some(approved_sample());
        let reply = service
            .tracked(service.render_target(&target, None), 5)
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["snapshot"], "approved");
        assert!(l3.calls().is_empty());
        assert_eq!(report(&service, None).await["l1_http"], 1);
    }

    #[tokio::test]
    async fn dynamic_fixture_result_is_cached() {
        let origin = spawn(Router::new().route("/dynamic", get(html_page))).await;
        let l3 = MockEngine::new(false);
        let service = service(&origin, &l3, None, None);
        let first = service.render_with("dynamic", None).await;
        let second = service.render_with("dynamic", None).await;
        assert_eq!(first.0, StatusCode::OK);
        assert_eq!(first.1, second.1);
        assert_eq!(l3.calls().len(), 1);
        let report = report(&service, None).await;
        assert_eq!(report["l0_cache"], 1);
        assert_eq!(report["cache"]["entries"], 1);
        assert!(report["cache"]["approx_bytes"].as_u64().unwrap() > 0);
    }

    #[tokio::test]
    async fn cache_control_no_cache_refreshes_cached_result() {
        let origin = spawn(Router::new().route("/dynamic", get(html_page))).await;
        let l3 = MockEngine::new(false);
        l3.reply(StatusCode::OK, json!({"snapshot": "one", "refs": {}}));
        l3.reply(StatusCode::OK, json!({"snapshot": "two", "refs": {}}));
        let service = service(&origin, &l3, None, None);
        let first = service.render_with("dynamic", None).await;
        assert_eq!(first.1["snapshot"], "one");
        let mut headers = HeaderMap::new();
        headers.insert(header::CACHE_CONTROL, "no-cache".parse().unwrap());
        let refreshed = service.render_with("dynamic", Some(&headers)).await;
        assert_eq!(refreshed.1["snapshot"], "two");
        assert_eq!(l3.calls().len(), 2);
        let cached = service.render_with("dynamic", None).await;
        assert_eq!(cached.1["snapshot"], "two");
        assert_eq!(l3.calls().len(), 2);
    }

    #[tokio::test]
    async fn target_ttl_zero_disables_caching() {
        let origin = spawn(Router::new().route("/dynamic", get(html_page))).await;
        let l3 = MockEngine::new(false);
        let service = service(&origin, &l3, None, None);
        let mut target = target(&format!("{origin}/dynamic"));
        target.ttl_seconds = Some(0);
        assert_eq!(
            service
                .tracked(service.render_target(&target, None), 5)
                .await
                .0,
            StatusCode::OK
        );
        assert_eq!(
            service
                .tracked(service.render_target(&target, None), 5)
                .await
                .0,
            StatusCode::OK
        );
        assert_eq!(l3.calls().len(), 2);
        assert_eq!(report(&service, None).await["cache"]["entries"], 0);
    }

    #[tokio::test]
    async fn invalidate_endpoint_drops_cached_entries() {
        let origin = spawn(Router::new().route("/dynamic", get(html_page))).await;
        let l3 = MockEngine::new(false);
        let service = Arc::new(service(&origin, &l3, None, None));
        let api = spawn(Router::new().fallback(serve).with_state(Arc::clone(&service))).await;
        assert_eq!(service.render_with("dynamic", None).await.0, StatusCode::OK);
        assert_eq!(l3.calls().len(), 1);
        let client = reqwest::Client::new();
        let url = reqwest::Url::parse_with_params(
            &format!("{api}/cache/invalidate"),
            &[("url", format!("{origin}/dynamic"))],
        )
        .unwrap();
        let response = client.post(url).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.bytes().await.unwrap()).unwrap();
        assert_eq!(body["invalidated"], 1);
        assert_eq!(service.render_with("dynamic", None).await.0, StatusCode::OK);
        assert_eq!(l3.calls().len(), 2);
        let clear = client
            .post(format!("{api}/cache/invalidate"))
            .send()
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&clear.bytes().await.unwrap()).unwrap();
        assert_eq!(body["invalidated"], 1);
    }

    #[tokio::test]
    async fn primary_failure_escalates_to_l4() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let l3 = MockEngine::new(false);
        l3.reply(StatusCode::BAD_GATEWAY, json!({"error": "RuntimeError"}));
        let l4 = MockEngine::new(true);
        l4.reply(
            StatusCode::OK,
            json!({"snapshot": "from-l4", "refs": {}, "main_sha256": "abc"}),
        );
        let service = service(&origin, &l3, Some(&l4), None);
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["snapshot"], "from-l4");
        assert!(reply.1.get("main_sha256").is_none());
        assert_eq!(l3.calls().len(), 1);
        assert_eq!(l4.calls().len(), 1);
        let stats = report(&service, None).await;
        assert_eq!(stats["l3_engine"], 1);
        assert_eq!(stats["l4_camoufox"], 1);
        assert_eq!(stats["browser_hits"], 1);
    }

    #[tokio::test]
    async fn primary_success_does_not_touch_l4() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let l3 = MockEngine::new(false);
        l3.reply(
            StatusCode::OK,
            json!({"snapshot": "from-l3", "refs": {}, "main_sha256": "abc"}),
        );
        let l4 = MockEngine::new(true);
        let service = service(&origin, &l3, Some(&l4), None);
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["snapshot"], "from-l3");
        assert!(reply.1.get("main_sha256").is_none());
        assert!(l4.calls().is_empty());
    }

    #[tokio::test]
    async fn primary_422_without_l2_does_not_escalate() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let l3 = MockEngine::new(false);
        l3.reply(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "The page denied access"}),
        );
        let l4 = MockEngine::new(true);
        let service = service(&origin, &l3, Some(&l4), None);
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(l4.calls().is_empty());
    }

    #[tokio::test]
    async fn l3_422_retries_with_l2_token() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let l3 = MockEngine::new(false);
        l3.reply(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "The page denied access"}),
        );
        l3.reply(StatusCode::OK, json!({"snapshot": "retried", "refs": {}}));
        let l2 = MockSolver::new();
        l2.queue(Outcome::Token("turnstile-token".into()));
        let service = service(&origin, &l3, None, Some(&l2));
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["snapshot"], "retried");
        let calls = l3.calls();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].1, None);
        assert_eq!(calls[1].1.as_deref(), Some("turnstile-token"));
        let stats = report(&service, Some(&l2)).await;
        assert_eq!(stats["l2_cfsolve"], 1);
        assert_eq!(stats["l2"]["attempts"], 1);
    }

    #[tokio::test]
    async fn l4_receives_token_after_retry_failure() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let l3 = MockEngine::new(false);
        l3.reply(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "The page denied access"}),
        );
        l3.reply(StatusCode::BAD_GATEWAY, json!({"error": "RuntimeError"}));
        let l2 = MockSolver::new();
        l2.queue(Outcome::Token("turnstile-token".into()));
        let l4 = MockEngine::new(true);
        l4.reply(StatusCode::OK, json!({"snapshot": "from-l4", "refs": {}}));
        let service = service(&origin, &l3, Some(&l4), Some(&l2));
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["snapshot"], "from-l4");
        let calls = l4.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].1.as_deref(), Some("turnstile-token"));
    }

    #[tokio::test]
    async fn l2_clearance_solves_http_challenge() {
        let origin = spawn(Router::new().route("/gated", get(gated_page))).await;
        let l3 = MockEngine::new(false);
        let l2 = MockSolver::new();
        l2.queue(Outcome::Clearance(Clearance {
            cookie: "cf_clearance=good".into(),
            user_agent: Some("UA/1".into()),
        }));
        let service = service(&origin, &l3, None, Some(&l2));
        let mut target = target(&format!("{origin}/gated"));
        target.approved = Some(approved_sample());
        let reply = service
            .tracked(service.render_target(&target, None), 5)
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["snapshot"], "approved");
        assert!(l3.calls().is_empty());
        let stats = report(&service, Some(&l2)).await;
        assert_eq!(stats["l2_cfsolve"], 1);
        assert_eq!(stats["l2"]["attempts"], 1);
        assert_eq!(stats["l1_http"], 0);
    }

    #[tokio::test]
    async fn fixture_failure_escalates_to_l4() {
        let origin = spawn(Router::new().route("/dynamic", get(html_page))).await;
        let l3 = MockEngine::new(false);
        l3.reply(StatusCode::BAD_GATEWAY, json!({"error": "RuntimeError"}));
        let l4 = MockEngine::new(true);
        l4.reply(StatusCode::OK, json!({"snapshot": "fixture-l4", "refs": {}}));
        let service = service(&origin, &l3, Some(&l4), None);
        let reply = service.tracked(service.render("dynamic"), 5).await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["snapshot"], "fixture-l4");
        assert_eq!(l4.calls().len(), 1);
    }

    #[tokio::test]
    async fn unsolved_l2_challenge_degrades_to_l3() {
        let origin = spawn(Router::new().route("/challenge", get(challenge_page))).await;
        let l3 = MockEngine::new(false);
        l3.reply(StatusCode::OK, json!({"snapshot": "degraded", "refs": {}}));
        let l2 = MockSolver::new();
        l2.queue(Outcome::Unsolved);
        let service = service(&origin, &l3, None, Some(&l2));
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/challenge")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["snapshot"], "degraded");
        assert_eq!(l3.calls().len(), 1);
        let stats = report(&service, Some(&l2)).await;
        assert_eq!(stats["l2"]["attempts"], 1);
        assert_eq!(stats["l2"]["unsolved"], 1);
    }

    #[tokio::test]
    async fn l2_is_not_asked_twice_after_http_challenge() {
        let origin = spawn(Router::new().route("/challenge", get(challenge_page))).await;
        let l3 = MockEngine::new(false);
        l3.reply(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "The page denied access"}),
        );
        let l2 = MockSolver::new();
        l2.queue(Outcome::Unsolved);
        let service = service(&origin, &l3, None, Some(&l2));
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/challenge")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(l3.calls().len(), 1);
        let stats = report(&service, Some(&l2)).await;
        assert_eq!(stats["l2"]["attempts"], 1);
        assert_eq!(stats["l2"]["solver"]["attempts"], 1);
    }
}
