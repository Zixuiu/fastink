use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::time::timeout;

use crate::browser::Reply;
use crate::control::wait::{DEFAULT_WAIT_TIMEOUT_MS, MAX_WAIT_TIMEOUT_MS};
use crate::control::{
    decode_reply, ActionResult, BrowserPage, CookieRequest, ErrorKind, Locator, PageRequest,
    RecoverOptions, ScrollOptions, StateAction, WaitCondition,
};
use crate::dispatch::{
    after_fetch, is_blocked_challenge, is_challenge_detected, HttpStep, BLOCKED_CHALLENGE,
};
use crate::extract::{valid_output, StaticExtractor};
use crate::fixtures::Fixtures;
use crate::l0_cache::{Cache, Entry, Flight, Key as CacheKey};
use crate::l1_http::{
    digest, fetch, fetch_with, main_digest, Client, FetchError, RequestOptions, Validators,
};
use crate::l2_cfsolve::{Outcome, Solver};
use crate::pool::{PoolConfig, PoolError, WorkerPool};
use crate::resilience::BlockClass;
use crate::scheduler::{Priority, Scheduler, SchedulerConfig, TaskError, TaskMeta};
use crate::session::{Backend, Policy, Session, SessionManager};
use crate::stats::{Event, Stats};
use crate::targets::{Action, Target, Targets};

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
    sessions: SessionManager,
    pub fixtures: Arc<Fixtures>,
    pub targets: Targets,
    extractor: StaticExtractor,
    l2: Option<Arc<dyn Solver>>,
    pub client: Client,
    origin: String,
    cache: Cache,
    flight: Flight,
    baseline: BTreeMap<String, Sample>,
    thin_bytes: usize,
    /// Page sessions the parent has seen: last URL, crash flag. The worker is
    /// the owner of the live page; this is the recovery ledger.
    pages: StdMutex<HashMap<String, PageTrack>>,
    pool: Arc<WorkerPool>,
    scheduler: Scheduler,
}

#[derive(Clone, Debug, Default)]
struct PageTrack {
    last_url: Option<String>,
    crashed: bool,
}

/// Default retry count for retryable page failures; `FASTINK_PAGE_MAX_RETRIES`
/// overrides it and a request body may override it per call.
fn page_max_retries() -> u32 {
    std::env::var("FASTINK_PAGE_MAX_RETRIES")
        .ok()
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(1)
        .min(5)
}

pub struct Settings {
    pub origin: String,
    pub cache_ttl: Duration,
    pub cache_max_bytes: usize,
    pub baseline: BTreeMap<String, Sample>,
    pub thin_bytes: usize,
    /// Worker slot ceiling (memory-budget derived: see `slot_limit`).
    pub worker_slots: usize,
    /// Requests allowed to wait for a slot before backpressure rejects them.
    pub queue_capacity: usize,
}

/// The session key a request is bound to: `x-fastink-session` or the
/// process-wide `default` session.
fn session_key(headers: Option<&HeaderMap>) -> String {
    headers
        .and_then(|map| map.get("x-fastink-session"))
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("default")
        .to_owned()
}

/// Request priority: `x-fastink-priority` = high | normal | low.
fn request_priority(headers: Option<&HeaderMap>) -> Priority {
    headers
        .and_then(|map| map.get("x-fastink-priority"))
        .and_then(|value| value.to_str().ok())
        .map(Priority::from_str)
        .unwrap_or(Priority::Normal)
}

fn cache_key(url: &str, headers: Option<&HeaderMap>, policy: Policy) -> CacheKey {
    let accept = headers
        .and_then(|map| map.get(header::ACCEPT))
        .and_then(|value| value.to_str().ok());
    let accept_language = headers
        .and_then(|map| map.get(header::ACCEPT_LANGUAGE))
        .and_then(|value| value.to_str().ok());
    CacheKey::new(url, accept, accept_language, policy.as_str())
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
    /// The HTTP probe produced the final reply.
    Reply(Reply),
    /// Content needs the renderer; a token from the challenge solver may ride along.
    Renderer { token: Option<String> },
}

impl Service {
    pub fn new(
        sessions: SessionManager,
        fixtures: Arc<Fixtures>,
        targets: Targets,
        client: Client,
        l2: Option<Arc<dyn Solver>>,
        settings: Settings,
    ) -> Self {
        Self {
            stats: Stats::default(),
            sessions,
            fixtures,
            targets,
            extractor: StaticExtractor::new(),
            l2,
            client,
            origin: settings.origin,
            cache: Cache::with_max_bytes(settings.cache_ttl, settings.cache_max_bytes),
            flight: Flight::new(),
            baseline: settings.baseline,
            thin_bytes: settings.thin_bytes,
            pages: StdMutex::new(HashMap::new()),
            pool: WorkerPool::new(
                PoolConfig::new(settings.worker_slots).with_queue_capacity(settings.queue_capacity),
            ),
            scheduler: Scheduler::new(
                SchedulerConfig::new(settings.worker_slots)
                    .with_queue_capacity(settings.queue_capacity),
            ),
        }
    }

    pub fn policy(&self) -> Policy {
        self.sessions.policy()
    }

    pub fn backend(&self) -> Backend {
        self.sessions.backend()
    }

    pub async fn render(&self, fixture: &str) -> Reply {
        self.render_with(fixture, None).await
    }

    pub async fn render_with(&self, fixture: &str, headers: Option<&HeaderMap>) -> Reply {
        self.tracked(self.resolve(fixture, headers), 25).await
    }

    /// Render a configured target with its recorded options.
    pub async fn render_target_raw(&self, target: &Target) -> Reply {
        self.tracked(self.render_target(target, None), 70).await
    }

    pub async fn warmup(&self) {
        if let Ok(session) = self.sessions.acquire().await {
            session.engine.warmup().await;
        }
    }

    pub fn sample_memory(&self) {
        self.stats.sample_memory(self.sessions.worker_pid());
    }

    /// Periodic maintenance: memory/PSS sample plus idle-session reclamation
    /// once the worker pool has been fully idle for its idle window.
    pub async fn tick(&self) {
        self.sample_memory();
        if self.pool.idle_expired() {
            let retired = self.sessions.reap_idle().await;
            if retired > 0 {
                crate::metrics::log_event(
                    "info",
                    "idle_reclaim",
                    json!({"retired_sessions": retired}),
                );
            }
        }
    }

    /// One live browser session for DOM queries that need a rendered page.
    pub async fn acquire_session(&self) -> Result<Arc<Session>, String> {
        self.sessions.acquire().await
    }

    pub async fn shutdown(&self) {
        self.sessions.shutdown().await;
    }

    /// One request end to end: one pool slot, one latency sample, and the
    /// timeout that bounds the render.
    async fn tracked(
        &self,
        operation: impl std::future::Future<Output = Reply>,
        seconds: u64,
    ) -> Reply {
        self.stats.count(Event::Request);
        let started = Instant::now();
        let lease = match self.pool.acquire().await {
            Ok(lease) => lease,
            Err(error) => {
                self.stats.count(Event::Overloaded);
                return pool_reply(error);
            }
        };
        let (status, body) = timeout(Duration::from_secs(seconds), operation)
            .await
            .unwrap_or_else(|_| {
                (
                    StatusCode::GATEWAY_TIMEOUT,
                    json!({"error": "Render timed out"}),
                )
            });
        drop(lease);
        self.stats.record_latency(started.elapsed());
        if status == StatusCode::UNPROCESSABLE_ENTITY || status == StatusCode::CONFLICT {
            self.stats.count(Event::Blocked);
        } else if status.is_server_error() {
            self.stats.count(Event::Failed);
        }
        (status, body)
    }

    async fn session(&self, key: &str) -> Result<Arc<Session>, Reply> {
        self.sessions.acquire_named(key).await.map_err(|error| {
            eprintln!("Session launch failed: {error}");
            (StatusCode::BAD_GATEWAY, json!({"error": "RuntimeError"}))
        })
    }

    /// Attach the contract fields, keeping values the renderer already
    /// reported (for example a worker-side BLOCKED_CHALLENGE reply).
    fn stamp(&self, body: &mut Value, session: &Session, challenge_detected: bool) {
        if let Some(fields) = body.as_object_mut() {
            fields
                .entry("backend_used".to_owned())
                .or_insert_with(|| json!(session.backend.as_str()));
            fields
                .entry("policy".to_owned())
                .or_insert_with(|| json!(self.policy().as_str()));
            fields
                .entry("session_id".to_owned())
                .or_insert_with(|| json!(session.id));
            fields
                .entry("identity_hash".to_owned())
                .or_insert_with(|| json!(session.identity_hash));
            fields
                .entry("challenge_detected".to_owned())
                .or_insert_with(|| json!(challenge_detected));
        }
    }

    fn log_render(
        &self,
        kind: &str,
        resource: &str,
        session: &Session,
        status: StatusCode,
        challenge_detected: bool,
    ) {
        let resource = sanitize_resource(resource);
        println!(
            "render kind={kind} resource={resource} policy={} backend_used={} session_id={} identity_hash={} challenge_detected={} status={}",
            self.policy().as_str(),
            session.backend.as_str(),
            session.id,
            session.identity_hash,
            challenge_detected,
            status.as_u16(),
        );
    }

    async fn render_target(&self, target: &Target, headers: Option<&HeaderMap>) -> Reply {
        let key = cache_key(target.url.as_str(), headers, self.policy());
        let refresh = bypass_cache(headers);
        if !refresh {
            if let Some(output) = self.cache.fresh(&key).await {
                self.stats.count(Event::Cache);
                return (StatusCode::OK, output);
            }
        }
        // Single-flight deduplicates concurrent misses for one key; it is not a
        // concurrency limit (worker slots bound concurrency).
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
            Probe::Renderer { token } => {
                let reply = self
                    .render_in_session(target, token, &session_key(headers))
                    .await;
                if reply.0 == StatusCode::OK {
                    let entry = entry_for(target, reply.1.clone(), Validators::default());
                    self.cache.insert(key, entry).await;
                } else if refresh {
                    self.cache.remove(&key).await;
                }
                reply
            }
        }
    }

    /// HTTP probe before the renderer: fetch the target, let the challenge
    /// solver answer a challenge if one is configured, then classify. Approved
    /// fingerprints short-circuit; everything else goes to the renderer.
    async fn probe_http(&self, target: &Target, key: &CacheKey) -> Probe {
        let solver = self.l2.is_some();
        let host = target.url.host_str().unwrap_or_default().to_owned();
        let mut solved = false;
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
                    solved = cached.is_some();
                    let options = cached.map(|clearance| {
                        RequestOptions::clearance(clearance.cookie, clearance.user_agent)
                    });
                    let fetched =
                        match fetch_with(&self.client, target.url.as_str(), None, options.as_ref())
                            .await
                        {
                            Ok(reply) => reply,
                            Err(error) => {
                                if matches!(error, FetchError::Blocked) {
                                    return Probe::Reply(fetch_error(error));
                                }
                                step = HttpStep::Done;
                                continue;
                            }
                        };
                    challenge = fetched.cloudflare_challenge() || fetched.captcha_challenge();
                    step = after_fetch(fetched.blocked_page(), challenge, solver);
                    reply = Some(fetched);
                }
                HttpStep::Solve => {
                    let Some(stage) = &self.l2 else {
                        step = HttpStep::Classify;
                        continue;
                    };
                    self.stats.count(Event::L2Attempt);
                    match stage.solve(target.url.as_str()).await {
                        Outcome::Clearance(clearance) => {
                            let options =
                                RequestOptions::clearance(clearance.cookie, clearance.user_agent);
                            match fetch_with(
                                &self.client,
                                target.url.as_str(),
                                None,
                                Some(&options),
                            )
                            .await
                            {
                                Ok(retry) => reply = Some(retry),
                                Err(_) => {
                                    step = HttpStep::Done;
                                    continue;
                                }
                            }
                            solved = true;
                        }
                        Outcome::Token(value) => {
                            let retry = RequestOptions::token(value.clone());
                            if let Ok(retry) =
                                fetch_with(&self.client, target.url.as_str(), None, Some(&retry))
                                    .await
                            {
                                reply = Some(retry);
                            }
                            if reply.as_ref().is_some_and(|reply| reply.blocked()) {
                                // The page still needs the browser to accept the
                                // token, e.g. a cross-origin Turnstile widget.
                                token = Some(value);
                            }
                            solved = true;
                        }
                        Outcome::Unsolved | Outcome::TimedOut | Outcome::Unavailable => {
                            self.stats.count(Event::L2Unsolved);
                        }
                    }
                    step = HttpStep::Classify;
                }
                HttpStep::Classify => {
                    let reply = reply.as_ref().expect("fetched before classification");
                    if reply.blocked_page() {
                        if token.is_none() {
                            if solved {
                                self.stats.count(Event::L2Unsolved);
                            }
                            // A challenge that the solver could not answer goes
                            // to the renderer; a challenge page is reported as a
                            // clean 409, other denials stay 422.
                            if !(challenge && solver) {
                                if reply.challenge_page() || reply.denied_challenge() || challenge {
                                    return Probe::Reply((
                                        StatusCode::CONFLICT,
                                        json!({
                                            "error": crate::challenge::CHALLENGE_DETECTED,
                                            "challenge_detected": true,
                                        }),
                                    ));
                                }
                                return Probe::Reply((
                                    StatusCode::UNPROCESSABLE_ENTITY,
                                    json!({"error": "The origin denied access"}),
                                ));
                            }
                        }
                    } else {
                        if solved {
                            self.stats.count(Event::L2);
                        }
                        if reply.body.len() < self.thin_bytes {
                            self.stats.count(Event::Thin);
                        }
                        if reply.status == StatusCode::OK && reply.is_html() {
                            if let Some(sample) = &target.approved {
                                if digest(&reply.body) == sample.sha256 {
                                    if !solved {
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
                                        let candidate = self
                                            .extractor
                                            .extract_static(source, &reply.body)
                                            .await;
                                        if let Some(output) =
                                            candidate.filter(|output| sample.matches(output))
                                        {
                                            self.stats.count(Event::Extract);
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
                    }
                    step = HttpStep::Done;
                }
                HttpStep::Done => break,
            }
        }
        Probe::Renderer { token }
    }

    /// The renderer calls the one backend fixed for this process and reports
    /// failures as they are. A challenge / 403 / captcha burns the session so
    /// the next request starts on a fresh identity of the same backend.
    async fn render_in_session(&self, target: &Target, token: Option<String>, key: &str) -> Reply {
        for attempt in 0..3 {
            let session = match self.session(key).await {
                Ok(session) => session,
                Err(reply) => return reply,
            };
            if session.engine.is_retiring() {
                if attempt < 2 {
                    continue;
                }
                break;
            }
            self.stats.count(Event::BrowserRequest);
            self.stats.count_backend(session.backend);
            session.count_render();
            if token.is_some() {
                self.stats.count(Event::L2);
            }
            let mut result = session.engine.render_target(target, token.clone()).await;
            if is_session_retired(&result) {
                if attempt < 2 {
                    continue;
                }
                break;
            }
            let block = BlockClass::from_response(result.0, &result.1);
            let challenge_detected = block.is_some_and(BlockClass::burns_identity);
            let worker_blocked = is_blocked_challenge(result.0, &result.1)
                || is_challenge_detected(result.0, &result.1);
            match block {
                Some(class) if class.burns_identity() => {
                    let streak = self.sessions.burn_class(&session, class).await;
                    if streak >= BLOCKED_CHALLENGE_STREAK && !worker_blocked {
                        result = blocked_challenge();
                    }
                }
                Some(class) => {
                    self.sessions.backoff(&session, class).await;
                    self.stats.count(Event::Backoff);
                }
                None => {
                    if result.0 == StatusCode::OK {
                        self.sessions.note_success_in(&session);
                        self.stats.count(Event::BrowserHit);
                        if let Some(fields) = result.1.as_object_mut() {
                            fields.remove("main_sha256");
                        }
                    }
                }
            }
            self.stamp(&mut result.1, &session, challenge_detected);
            self.log_render(
                "target",
                target.url.as_str(),
                &session,
                result.0,
                challenge_detected,
            );
            return result;
        }
        (
            StatusCode::SERVICE_UNAVAILABLE,
            json!({"error": "RuntimeError"}),
        )
    }

    pub async fn extract(&self, source: &str, html: &[u8]) -> Option<Value> {
        self.extractor.extract_static(source, html).await
    }

    async fn resolve(&self, fixture: &str, headers: Option<&HeaderMap>) -> Reply {
        let url = format!("{}/{}", self.origin, fixture);
        let key = cache_key(&url, headers, self.policy());
        let refresh = bypass_cache(headers);
        if !refresh {
            if let Some(output) = self.cache.fresh(&key).await {
                self.stats.count(Event::Cache);
                return (StatusCode::OK, output);
            }
        }
        // Single-flight deduplicates concurrent misses for one key; it is not a
        // concurrency limit (worker slots bound concurrency).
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
            HttpResult::NeedsRenderer => {
                if fixture == "static" {
                    self.cache.remove(&key).await;
                }
            }
        }

        for attempt in 0..3 {
            let session = match self.session(&session_key(headers)).await {
                Ok(session) => session,
                Err(reply) => return reply,
            };
            if session.engine.is_retiring() {
                if attempt < 2 {
                    continue;
                }
                break;
            }
            self.stats.count(Event::BrowserRequest);
            self.stats.count_backend(session.backend);
            session.count_render();
            let mut result = session.engine.render(fixture).await;
            if is_session_retired(&result) {
                if attempt < 2 {
                    continue;
                }
                break;
            }
            let block = BlockClass::from_response(result.0, &result.1);
            let challenge_detected = block.is_some_and(BlockClass::burns_identity);
            let worker_blocked = is_blocked_challenge(result.0, &result.1)
                || is_challenge_detected(result.0, &result.1);
            match block {
                Some(class) if class.burns_identity() => {
                    let streak = self.sessions.burn_class(&session, class).await;
                    if streak >= BLOCKED_CHALLENGE_STREAK && !worker_blocked {
                        result = blocked_challenge();
                    }
                }
                Some(class) => {
                    self.sessions.backoff(&session, class).await;
                    self.stats.count(Event::Backoff);
                }
                None => {
                    if result.0 == StatusCode::OK {
                        self.sessions.note_success_in(&session);
                        self.stats.count(Event::BrowserHit);
                    }
                }
            }
            self.stamp(&mut result.1, &session, challenge_detected);
            self.log_render("fixture", fixture, &session, result.0, challenge_detected);
            if result.0 == StatusCode::OK {
                self.cache
                    .insert(
                        key.clone(),
                        Entry::new(result.1.clone(), Validators::default()),
                    )
                    .await;
            } else if refresh {
                self.cache.remove(&key).await;
            }
            return result;
        }
        (
            StatusCode::SERVICE_UNAVAILABLE,
            json!({"error": "RuntimeError"}),
        )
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
            // A challenge page is reported the same way as on the target path:
            // a clean 409 CHALLENGE_DETECTED. A plain denial stays 422.
            if reply.challenge_page() || reply.denied_challenge() || reply.cloudflare_challenge() {
                return HttpResult::Error((
                    StatusCode::CONFLICT,
                    json!({
                        "error": crate::challenge::CHALLENGE_DETECTED,
                        "challenge_detected": true,
                    }),
                ));
            }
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
        // for the 153-byte static sample; a long shell goes to the renderer.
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
        HttpResult::NeedsRenderer
    }
}

enum HttpResult {
    Output(Value, Validators),
    NotModified(Validators),
    NeedsRenderer,
    Error(Reply),
}

/// Consecutive burned renders before the service stops retrying and tells the
/// caller to pick another policy itself. The service never switches backends.
const BLOCKED_CHALLENGE_STREAK: u64 = 3;

fn blocked_challenge() -> Reply {
    (StatusCode::CONFLICT, json!({"error": BLOCKED_CHALLENGE}))
}

fn is_session_retired(reply: &Reply) -> bool {
    reply.0 == StatusCode::SERVICE_UNAVAILABLE
        && reply.1.get("error").and_then(Value::as_str) == Some("SessionRetired")
}

fn fetch_error(error: FetchError) -> Reply {
    match error {
        FetchError::Transport => (StatusCode::BAD_GATEWAY, json!({"error": "URLError"})),
        FetchError::Blocked => (StatusCode::FORBIDDEN, json!({"error": "BlockedBySSRF"})),
    }
}

/// Keep only scheme, host, port and path in a render log line: userinfo is
/// dropped and any query string is masked so tokens never reach stdout.
fn sanitize_resource(raw: &str) -> String {
    match reqwest::Url::parse(raw) {
        Ok(url) => {
            let mut safe = format!("{}://", url.scheme());
            if let Some(host) = url.host_str() {
                safe.push_str(host);
            }
            if let Some(port) = url.port() {
                safe.push(':');
                safe.push_str(&port.to_string());
            }
            safe.push_str(url.path());
            if url.query().is_some() {
                safe.push_str("?<redacted>");
            }
            safe
        }
        Err(_) => raw.split(['?', '#']).next().unwrap_or_default().to_string(),
    }
}

fn query_param(query: &str, name: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == name).then(|| percent_decode(value))
    })
}

fn pool_reply(error: PoolError) -> Reply {
    let (status, retry) = match error {
        PoolError::Busy => (StatusCode::SERVICE_UNAVAILABLE, Some(1)),
        PoolError::Timeout => (StatusCode::SERVICE_UNAVAILABLE, Some(1)),
        PoolError::Closed => (StatusCode::SERVICE_UNAVAILABLE, None),
    };
    let mut body = json!({"error": error.code()});
    if let Some(retry) = retry {
        body["retry_after_seconds"] = json!(retry);
    }
    (status, body)
}

fn scheduler_reply(error: TaskError) -> Response {
    let (status, code) = match error {
        TaskError::Overloaded => (StatusCode::SERVICE_UNAVAILABLE, "scheduler_overloaded"),
        TaskError::Timeout => (StatusCode::GATEWAY_TIMEOUT, "scheduler_timeout"),
        TaskError::Cancelled => (StatusCode::SERVICE_UNAVAILABLE, "scheduler_cancelled"),
        TaskError::Failed(_) => (StatusCode::BAD_GATEWAY, "scheduler_failed"),
    };
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({"error": code})),
    )
        .into_response()
}

/// Queue one `/render` through the scheduler: priority (high/normal/low) and
/// per-session round-robin fairness bound by the worker slots. Dropping the
/// request (client gone) drops the task handle, which cancels the task.
async fn render_scheduled(service: Arc<Service>, uri: &Uri, headers: &HeaderMap) -> Response {
    let query = uri.query().unwrap_or_default().to_owned();
    let mut headers = headers.clone();
    if let Some(key) = query_param(&query, "session") {
        if let Ok(value) = HeaderValue::from_str(&key) {
            headers.insert("x-fastink-session", value);
        }
    }
    if let Some(priority) = query_param(&query, "priority") {
        if let Ok(value) = HeaderValue::from_str(&priority) {
            headers.insert("x-fastink-priority", value);
        }
    }
    let tenant = session_key(Some(&headers));
    let priority = request_priority(Some(&headers));
    let meta = TaskMeta::new(tenant, priority, Duration::from_secs(78));
    let inner = Arc::clone(&service);
    let handle = service.scheduler.submit(meta, move || async move {
        Ok::<Response, TaskError>(render_request(&inner, &query, &headers).await)
    });
    match handle.wait().await {
        Ok(response) => response,
        Err(error) => {
            service.stats.count(Event::Overloaded);
            scheduler_reply(error)
        }
    }
}

async fn render_request(service: &Service, query: &str, headers: &HeaderMap) -> Response {
    if let Some(requested) = query_param(query, "policy") {
        if requested != service.policy().as_str() {
            return (
                StatusCode::BAD_REQUEST,
                [(header::CACHE_CONTROL, "no-store")],
                Json(json!({
                    "error": "policy is fixed for this process and session",
                    "policy": service.policy().as_str(),
                })),
            )
                .into_response();
        }
    }
    let Some(target) = query_param(query, "url")
        .or_else(|| query_param(query, "target"))
        .or_else(|| query_param(query, "name"))
    else {
        return (
            StatusCode::BAD_REQUEST,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({"error": "Missing url parameter"})),
        )
            .into_response();
    };
    let name = target.trim_matches('/');
    let reply = if service.fixtures.contains_key(name) {
        service.render_with(name, Some(headers)).await
    } else if let Some(configured) = service.targets.get(name) {
        service
            .tracked(service.render_target(configured, Some(headers)), 70)
            .await
    } else if let Ok(url) = reqwest::Url::parse(&target) {
        if url.scheme() != "http" && url.scheme() != "https" {
            return (
                StatusCode::BAD_REQUEST,
                [(header::CACHE_CONTROL, "no-store")],
                Json(json!({"error": "url must be http or https"})),
            )
                .into_response();
        }
        if !url.username().is_empty() || url.password().is_some() {
            return (
                StatusCode::BAD_REQUEST,
                [(header::CACHE_CONTROL, "no-store")],
                Json(json!({"error": "url must not include userinfo"})),
            )
                .into_response();
        }
        if let Err(blocked) = crate::ssrf::check_url_async(&url).await {
            return (
                StatusCode::FORBIDDEN,
                [(header::CACHE_CONTROL, "no-store")],
                Json(json!({"error": "BlockedBySSRF", "reason": blocked.to_string()})),
            )
                .into_response();
        }
        let settle = query_param(query, "settle_ms")
            .and_then(|value| value.parse::<u64>().ok())
            .map(|ms| ms.min(30_000))
            .filter(|ms| *ms > 0);
        let target = Target {
            url,
            main_selector: "main".to_owned(),
            approved: None,
            transform: None,
            actions: settle.map(|ms| {
                vec![Action {
                    fill: None,
                    value: None,
                    value_env: None,
                    click: None,
                    wait_ms: Some(ms),
                    wait_selector: None,
                    timeout_ms: None,
                    type_text: None,
                    scroll: None,
                    humanize: None,
                    humanize_seed: None,
                }]
            }),
            allow_images: false,
            ttl_seconds: None,
        };
        service
            .tracked(service.render_target(&target, Some(headers)), 70)
            .await
    } else {
        (
            StatusCode::NOT_FOUND,
            json!({"error": "Unknown fixture, target or endpoint"}),
        )
    };
    let (status, body) = reply;
    let response = (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response();
    // A render churns through the JSON/Cdp buffers and leaves glibc arenas
    // holding several MiB of free pages; hand them back so the steady PSS of
    // the service drops right after the response is built.
    unsafe {
        libc::malloc_trim(0);
    }
    response
}

pub async fn serve(
    State(service): State<Arc<Service>>,
    uri: Uri,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if method == Method::POST && (uri.path() == "/page" || uri.path().starts_with("/page/")) {
        return page_http(&service, uri.path(), &body).await;
    }
    if method == Method::POST && uri.path() == "/cache/invalidate" {
        let target = uri.query().and_then(|query| query_param(query, "url"));
        let invalidated = service.cache.invalidate(target.as_deref()).await;
        return (
            StatusCode::OK,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({"invalidated": invalidated})),
        )
            .into_response();
    }
    if method == Method::POST && uri.path() == "/dom/query" {
        return crate::dom_query::handle(&service, &body).await;
    }
    if method != Method::GET {
        return StatusCode::NOT_IMPLEMENTED.into_response();
    }
    match uri.path() {
        "/api/health" => (
            StatusCode::OK,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({"ok": true})),
        )
            .into_response(),
        "/stats" => {
            let mut report = service.stats.report(
                service.sessions.browser_stats().await,
                service.backend(),
                service.sessions.report().await,
                service.l2.as_ref().map(|stage| stage.report()),
            );
            if let Some(fields) = report.as_object_mut() {
                fields.insert("cache".to_owned(), service.cache.report().await);
                fields.insert("pool".to_owned(), service.pool.report());
                fields.insert("scheduler".to_owned(), service.scheduler.report());
            }
            (
                StatusCode::OK,
                [(header::CACHE_CONTROL, "no-store")],
                Json(report),
            )
                .into_response()
        }
        "/render" => render_scheduled(Arc::clone(&service), &uri, &headers).await,
        _ => (
            StatusCode::NOT_FOUND,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({"error": "Unknown fixture or endpoint"})),
        )
            .into_response(),
    }
}

impl Service {
    async fn run_page_request(
        &self,
        session: Option<String>,
        request: PageRequest,
    ) -> ActionResult {
        let action = request.action_name();
        if let Some(id) = session.as_deref() {
            if !matches!(action, "open" | "close" | "recover") {
                let crashed = self
                    .pages
                    .lock()
                    .unwrap()
                    .get(id)
                    .is_some_and(|track| track.crashed);
                if crashed {
                    return ActionResult::failure(
                        action,
                        format!("session `{id}` crashed; call /page/recover to rebuild it"),
                    )
                    .with_session(id);
                }
            }
        }
        let active = match self.sessions.acquire().await {
            Ok(active) => active,
            Err(error) => {
                return ActionResult::failure(action, format!("session unavailable: {error}"))
            }
        };
        let (status, body) = active.engine.page(session.clone(), request).await;
        let mut result = decode_reply(action, status.as_u16(), body);
        self.note_page_result(session.as_deref(), action, &mut result);
        result
    }

    /// Keep the recovery ledger in step with the worker: remember the last
    /// URL, flag a session whose worker lost it as crashed, and clear the flag
    /// once it is rebuilt.
    fn note_page_result(&self, session: Option<&str>, action: &str, result: &mut ActionResult) {
        let mut pages = self.pages.lock().unwrap();
        if !result.ok {
            let Some(id) = session else { return };
            if action == "close" {
                pages.remove(id);
                return;
            }
            let Some(track) = pages.get_mut(id) else {
                return;
            };
            let lost = result
                .reason
                .as_deref()
                .is_some_and(|reason| reason.contains("not found"));
            if result.error_kind == Some(ErrorKind::Crashed) || lost {
                result.error_kind = Some(ErrorKind::Crashed);
                track.crashed = true;
            }
            return;
        }
        match action {
            "open" => {
                if let Some(id) = result.session_id.clone() {
                    let last_url = result
                        .data
                        .get("url")
                        .and_then(Value::as_str)
                        .filter(|url| !url.is_empty() && *url != "about:blank")
                        .map(str::to_string);
                    pages.insert(
                        id,
                        PageTrack {
                            last_url,
                            crashed: false,
                        },
                    );
                }
            }
            "close" => {
                if let Some(id) = session {
                    pages.remove(id);
                }
            }
            "recover" => {
                if let Some(id) = session {
                    let track = pages.entry(id.to_string()).or_default();
                    track.crashed = false;
                    if let Some(url) = result
                        .data
                        .get("url")
                        .and_then(Value::as_str)
                        .filter(|url| !url.is_empty())
                    {
                        track.last_url = Some(url.to_string());
                    }
                }
            }
            _ => {
                if let Some(id) = session {
                    let url = result
                        .state_change
                        .as_ref()
                        .and_then(|change| change.after.as_ref())
                        .map(|digest| digest.url.clone())
                        .filter(|url| !url.is_empty() && url != "about:blank")
                        .or_else(|| {
                            result
                                .data
                                .get("url")
                                .and_then(Value::as_str)
                                .filter(|url| !url.is_empty() && *url != "about:blank")
                                .map(str::to_string)
                        });
                    if let Some(track) = pages.get_mut(id) {
                        track.crashed = false;
                        if let Some(url) = url {
                            track.last_url = Some(url);
                        }
                    }
                }
            }
        }
    }

    /// Rebuild a page/context under the session id a crashed worker lost and
    /// reopen its last URL (optionally restoring cookie/localStorage state).
    async fn recover_page(&self, session: &str, options: RecoverOptions) -> ActionResult {
        let action = "recover";
        if session.is_empty() {
            return ActionResult::failure(action, "session_id is required");
        }
        let tracked = self.pages.lock().unwrap().get(session).cloned();
        let Some(track) = tracked else {
            return ActionResult::failure(
                action,
                format!("session `{session}` is unknown; open a new session first"),
            )
            .with_session(session);
        };
        let target = options
            .url
            .clone()
            .filter(|url| !url.is_empty())
            .or_else(|| track.last_url.clone());
        if let Some(url) = &target {
            if let Ok(parsed) = url::Url::parse(url) {
                if matches!(parsed.scheme(), "http" | "https") {
                    if let Err(blocked) = crate::ssrf::check_url_async(&parsed).await {
                        return ActionResult::failure(action, format!("BlockedBySSRF: {blocked}"))
                            .with_session(session);
                    }
                }
            }
        }
        let reopen = if options.reopen { target } else { None };
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::Recover {
                url: reopen,
                restore: options.restore,
            },
        )
        .await
    }

    async fn navigate_with(
        &self,
        session: &str,
        url: &str,
        timeout_ms: Option<u64>,
    ) -> ActionResult {
        if url.trim().is_empty() {
            return ActionResult::failure("navigate", "navigate needs a non-empty url")
                .with_session(session);
        }
        if let Ok(parsed) = url::Url::parse(url) {
            if matches!(parsed.scheme(), "http" | "https") {
                if let Err(blocked) = crate::ssrf::check_url_async(&parsed).await {
                    return ActionResult::failure("navigate", format!("BlockedBySSRF: {blocked}"))
                        .with_session(session);
                }
            }
        }
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::Navigate {
                url: url.to_string(),
                timeout_ms,
            },
        )
        .await
    }
}

fn service_locator(action: &str, session: &str, payload: &Value) -> Result<Locator, ActionResult> {
    let value = if let Some(value) = payload.get("locator") {
        value.clone()
    } else if Locator::has_flat_fields(payload, action != "fill") {
        let include_text = action != "fill";
        let mut map = serde_json::Map::new();
        for key in [
            "selector",
            "css",
            "ref",
            "element_ref",
            "role",
            "name",
            "exact",
            "tag",
            "xpath",
            "x",
            "y",
            "ambiguity",
            "timeout_ms",
        ] {
            if let Some(value) = payload.get(key) {
                map.insert(key.to_string(), value.clone());
            }
        }
        if include_text {
            if let Some(value) = payload.get("text") {
                map.insert("text".into(), value.clone());
            }
        }
        Value::Object(map)
    } else {
        return Err(ActionResult::failure(
            action,
            "action needs a `locator` object with selector, ref, role, text, xpath or x/y",
        ));
    };
    let locator = serde_json::from_value::<Locator>(value)
        .map_err(|error| ActionResult::failure(action, format!("invalid locator: {error}")))?;
    locator
        .validate()
        .map_err(|reason| ActionResult::failure(action, reason))?;
    if session.is_empty() {
        return Err(ActionResult::failure(action, "session_id is required"));
    }
    Ok(locator)
}

fn action_text(
    action: &str,
    session: &str,
    payload: &Value,
    field: &str,
) -> Result<String, ActionResult> {
    if session.is_empty() {
        return Err(ActionResult::failure(action, "session_id is required"));
    }
    payload
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| ActionResult::failure(action, format!("{action} needs a `{field}` string")))
}

impl BrowserPage for Service {
    async fn open(&self) -> ActionResult {
        self.run_page_request(None, PageRequest::Open).await
    }

    async fn navigate(&self, session: &str, url: &str) -> ActionResult {
        self.navigate_with(session, url, None).await
    }

    async fn snapshot(&self, session: &str) -> ActionResult {
        self.run_page_request(Some(session.to_string()), PageRequest::Snapshot)
            .await
    }

    async fn click(&self, session: &str, locator: &Locator) -> ActionResult {
        if let Err(reason) = locator.validate() {
            return ActionResult::failure("click", reason).with_session(session);
        }
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::Click {
                locator: locator.clone(),
            },
        )
        .await
    }

    async fn fill(&self, session: &str, locator: &Locator, text: &str) -> ActionResult {
        if let Err(reason) = locator.validate() {
            return ActionResult::failure("fill", reason).with_session(session);
        }
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::Fill {
                locator: locator.clone(),
                text: text.to_string(),
            },
        )
        .await
    }

    async fn type_text(&self, session: &str, text: &str) -> ActionResult {
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::TypeText {
                text: text.to_string(),
            },
        )
        .await
    }

    async fn press_key(&self, session: &str, key: &str) -> ActionResult {
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::PressKey {
                key: key.to_string(),
            },
        )
        .await
    }

    async fn scroll(&self, session: &str, delta_px: i64) -> ActionResult {
        self.scroll_with(session, &ScrollOptions::wheel(delta_px))
            .await
    }

    async fn scroll_with(&self, session: &str, options: &ScrollOptions) -> ActionResult {
        if session.is_empty() {
            return ActionResult::failure("scroll", "session_id is required");
        }
        if let Err(reason) = options.mode() {
            return ActionResult::failure("scroll", reason).with_session(session);
        }
        if let Some(block) = options.block.as_deref() {
            if let Err(reason) = crate::worker::page_ops::scroll_block(Some(block)) {
                return ActionResult::failure("scroll", reason).with_session(session);
            }
        }
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::Scroll {
                delta_px: options.delta_px,
                locator: options.locator.clone(),
                to_bottom: options.to_bottom,
                max_steps: options.max_steps,
                timeout_ms: options.timeout_ms,
                block: options.block.clone(),
            },
        )
        .await
    }

    async fn wait(
        &self,
        session: &str,
        condition: &WaitCondition,
        timeout_ms: u64,
    ) -> ActionResult {
        if session.is_empty() {
            return ActionResult::failure("wait", "session_id is required");
        }
        if let Err(reason) = condition.validate() {
            return ActionResult::failure("wait", format!("invalid wait_for: {reason}"))
                .with_session(session);
        }
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::Wait {
                condition: condition.clone(),
                timeout_ms: Some(timeout_ms.clamp(1, MAX_WAIT_TIMEOUT_MS)),
            },
        )
        .await
    }

    async fn screenshot(&self, session: &str, full_page: bool) -> ActionResult {
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::Screenshot { full_page },
        )
        .await
    }

    async fn cookies(&self, session: &str, request: &CookieRequest) -> ActionResult {
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::Cookies {
                request: request.clone(),
            },
        )
        .await
    }

    async fn state(&self, session: &str, action: &StateAction) -> ActionResult {
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::State {
                action: action.clone(),
            },
        )
        .await
    }

    async fn upload(&self, session: &str, locator: &Locator, files: &[String]) -> ActionResult {
        if let Err(reason) = locator.target_query() {
            return ActionResult::failure("upload", reason).with_session(session);
        }
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::Upload {
                locator: locator.clone(),
                files: files.to_vec(),
            },
        )
        .await
    }

    async fn download(
        &self,
        session: &str,
        locator: &Locator,
        save_dir: Option<&str>,
    ) -> ActionResult {
        if let Err(reason) = locator.target_query() {
            return ActionResult::failure("download", reason).with_session(session);
        }
        self.run_page_request(
            Some(session.to_string()),
            PageRequest::Download {
                locator: locator.clone(),
                save_dir: save_dir.map(str::to_string),
            },
        )
        .await
    }

    async fn close(&self, session: &str) -> ActionResult {
        self.run_page_request(Some(session.to_string()), PageRequest::Close)
            .await
    }

    async fn recover(&self, session: &str, options: RecoverOptions) -> ActionResult {
        self.recover_page(session, options).await
    }
}

async fn page_http(service: &Service, path: &str, body: &axum::body::Bytes) -> Response {
    let payload: Value = if body.is_empty() {
        json!({})
    } else {
        match serde_json::from_slice::<Value>(body) {
            Ok(value @ Value::Object(_)) => value,
            Ok(_) => {
                return page_reply(ActionResult::failure(
                    "page",
                    "request body must be a JSON object",
                ))
            }
            Err(error) => {
                return page_reply(ActionResult::failure(
                    "page",
                    format!("invalid JSON body: {error}"),
                ))
            }
        }
    };
    let op = if path == "/page" {
        payload
            .get("op")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    } else {
        path.trim_start_matches("/page/")
            .trim_matches('/')
            .to_string()
    };
    let session = payload
        .get("session_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let max_retries = payload
        .get("max_retries")
        .and_then(Value::as_u64)
        .map(|value| value.min(5) as u32)
        .unwrap_or_else(page_max_retries);
    let mut attempts = 0u32;
    let result = loop {
        attempts += 1;
        let result = match dispatch_page(service, &op, &session, &payload).await {
            PageDispatch::Action(result) => result,
            PageDispatch::Unknown(other) => {
                return (
                    StatusCode::NOT_FOUND,
                    [(header::CACHE_CONTROL, "no-store")],
                    Json(json!({"error": format!("unknown page endpoint /page/{other}")})),
                )
                    .into_response()
            }
        };
        let result = result.with_attempts(attempts);
        let retryable = !result.ok && result.error_kind.is_some_and(|kind| kind.retryable());
        if !retryable || attempts > max_retries {
            break result;
        }
    };
    page_reply(result)
}

enum PageDispatch {
    Action(ActionResult),
    Unknown(String),
}

async fn dispatch_page(
    service: &Service,
    op: &str,
    session: &str,
    payload: &Value,
) -> PageDispatch {
    let missing_session = |action: &str| ActionResult::failure(action, "session_id is required");
    let result = match op {
        "open" => service.open().await,
        "navigate" => match action_text("navigate", session, payload, "url") {
            Ok(url) => {
                let timeout_ms = payload.get("timeout_ms").and_then(Value::as_u64);
                service.navigate_with(session, &url, timeout_ms).await
            }
            Err(failure) => failure,
        },
        "snapshot" => {
            if session.is_empty() {
                missing_session("snapshot")
            } else {
                service.snapshot(session).await
            }
        }
        "click" => match service_locator("click", session, payload) {
            Ok(locator) => service.click(session, &locator).await,
            Err(failure) => failure,
        },
        "fill" => match (
            service_locator("fill", session, payload),
            action_text("fill", session, payload, "text"),
        ) {
            (Ok(locator), Ok(text)) => service.fill(session, &locator, &text).await,
            (Err(failure), _) | (_, Err(failure)) => failure,
        },
        "type_text" => match action_text("type_text", session, payload, "text") {
            Ok(text) => service.type_text(session, &text).await,
            Err(failure) => failure,
        },
        "press_key" => match action_text("press_key", session, payload, "key") {
            Ok(key) => service.press_key(session, &key).await,
            Err(failure) => failure,
        },
        "scroll" => {
            if session.is_empty() {
                missing_session("scroll")
            } else {
                match serde_json::from_value::<ScrollOptions>(payload.clone()) {
                    Ok(options) => service.scroll_with(session, &options).await,
                    Err(error) => {
                        ActionResult::failure("scroll", format!("invalid scroll options: {error}"))
                    }
                }
            }
        }
        "wait" => {
            if session.is_empty() {
                missing_session("wait")
            } else {
                match parse_wait_for(payload) {
                    Ok(Some((condition, timeout_ms))) => {
                        service.wait(session, &condition, timeout_ms).await
                    }
                    Ok(None) => ActionResult::failure("wait", "wait needs a `wait_for` condition"),
                    Err(failure) => failure,
                }
            }
        }
        "screenshot" => {
            if session.is_empty() {
                missing_session("screenshot")
            } else {
                let full_page = payload
                    .get("full_page")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                service.screenshot(session, full_page).await
            }
        }
        "cookies" => {
            if session.is_empty() {
                missing_session("cookies")
            } else {
                match serde_json::from_value::<CookieRequest>(payload.clone()) {
                    Ok(request) => service.cookies(&session, &request).await,
                    Err(error) => {
                        ActionResult::failure("cookies", format!("invalid cookie request: {error}"))
                    }
                }
            }
        }
        "state" => {
            if session.is_empty() {
                missing_session("state")
            } else {
                match serde_json::from_value::<StateAction>(payload.clone()) {
                    Ok(action) => service.state(&session, &action).await,
                    Err(error) => {
                        ActionResult::failure("state", format!("invalid state request: {error}"))
                    }
                }
            }
        }
        "upload" => match service_locator("upload", session, payload) {
            Ok(locator) => {
                let files: Vec<String> = match payload.get("files") {
                    Some(Value::Array(items)) => items
                        .iter()
                        .map(|item| item.as_str().map(str::to_string))
                        .collect::<Option<Vec<_>>>()
                        .unwrap_or_default(),
                    _ => Vec::new(),
                };
                if files.is_empty() {
                    ActionResult::failure("upload", "upload needs a `files` array of paths")
                } else {
                    service.upload(session, &locator, &files).await
                }
            }
            Err(failure) => failure,
        },
        "download" => match service_locator("download", session, payload) {
            Ok(locator) => {
                let save_dir = payload.get("save_dir").and_then(Value::as_str);
                service.download(session, &locator, save_dir).await
            }
            Err(failure) => failure,
        },
        "close" => {
            if session.is_empty() {
                missing_session("close")
            } else {
                service.close(session).await
            }
        }
        "recover" => {
            if session.is_empty() {
                missing_session("recover")
            } else {
                let reopen = payload
                    .get("reopen")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                let url = payload
                    .get("url")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                let restore = match payload.get("restore") {
                    None | Some(Value::Null) => Ok(None),
                    Some(value) => {
                        serde_json::from_value::<crate::control::PageRestore>(value.clone())
                            .map(Some)
                            .map_err(|error| {
                                ActionResult::failure(
                                    "recover",
                                    format!("invalid restore: {error}"),
                                )
                            })
                    }
                };
                match restore {
                    Ok(restore) => {
                        service
                            .recover(
                                session,
                                RecoverOptions {
                                    url,
                                    reopen,
                                    restore,
                                },
                            )
                            .await
                    }
                    Err(failure) => failure,
                }
            }
        }
        "task" => match crate::control::task::TaskRequest::from_payload(&payload) {
            Ok(request) => crate::control::task::execute(service, request).await,
            Err(reason) => ActionResult::failure("task", reason),
        },
        other => return PageDispatch::Unknown(other.to_string()),
    };
    // Any successful action can carry a `wait_for` condition that must be met
    // before the action is reported as done (e.g. `navigate ... --wait-for`).
    if result.ok
        && op != "wait"
        && payload
            .get("wait_for")
            .is_some_and(|value| !value.is_null())
    {
        if session.is_empty() {
            return PageDispatch::Action(ActionResult::failure(op, "wait_for needs a session_id"));
        }
        let merged = match parse_wait_for(payload) {
            Ok(Some((condition, timeout_ms))) => {
                let waited = service.wait(session, &condition, timeout_ms).await;
                if waited.ok {
                    let mut merged = result;
                    if let (Some(map), Some(extra)) =
                        (merged.data.as_object_mut(), waited.data.as_object())
                    {
                        map.insert("wait_for".into(), Value::Object(extra.clone()));
                    }
                    merged
                } else {
                    let mut failure = ActionResult::failure(op, waited.reason.unwrap_or_default());
                    if let Some(change) = waited.state_change {
                        failure = failure.with_state(change);
                    }
                    failure.with_session(session).with_data(waited.data)
                }
            }
            Ok(None) => result,
            Err(failure) => failure,
        };
        return PageDispatch::Action(merged);
    }
    PageDispatch::Action(result)
}

/// Parse `wait_for` + `timeout_ms` from a page request payload. `wait_for`
/// accepts a JSON condition object or the CLI shorthand string.
fn parse_wait_for(payload: &Value) -> Result<Option<(WaitCondition, u64)>, ActionResult> {
    let Some(raw) = payload.get("wait_for").filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let condition = if let Some(text) = raw.as_str() {
        WaitCondition::parse_shorthand(text).map_err(|reason| {
            ActionResult::failure("wait", format!("invalid wait_for: {reason}"))
        })?
    } else {
        serde_json::from_value::<WaitCondition>(raw.clone())
            .map_err(|error| ActionResult::failure("wait", format!("invalid wait_for: {error}")))?
    };
    condition
        .validate()
        .map_err(|reason| ActionResult::failure("wait", format!("invalid wait_for: {reason}")))?;
    let timeout_ms = payload
        .get("timeout_ms")
        .and_then(Value::as_u64)
        .unwrap_or(DEFAULT_WAIT_TIMEOUT_MS);
    Ok(Some((condition, timeout_ms.clamp(1, MAX_WAIT_TIMEOUT_MS))))
}

fn page_reply(result: ActionResult) -> Response {
    let status = if result.ok {
        StatusCode::OK
    } else {
        StatusCode::UNPROCESSABLE_ENTITY
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(result)).into_response()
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
    use crate::browser::{BoxFuture, BrowserStats, Engine};
    use crate::l1_http::CONTENT_TYPE;
    use crate::l2_cfsolve::Clearance;

    const APPROVED_HTML: &str = "<html><main><h1>Approved</h1></main></html>";

    struct MockEngine {
        identity: Option<crate::session::Identity>,
        proxy: Option<String>,
        calls: StdMutex<Vec<(String, Option<String>)>>,
        replies: StdMutex<VecDeque<Reply>>,
        warmups: StdMutex<u32>,
        shutdowns: StdMutex<u32>,
    }

    impl MockEngine {
        fn new(identity: Option<crate::session::Identity>, proxy: Option<String>) -> Arc<Self> {
            Arc::new(Self {
                identity,
                proxy,
                calls: StdMutex::new(Vec::new()),
                replies: StdMutex::new(VecDeque::new()),
                warmups: StdMutex::new(0),
                shutdowns: StdMutex::new(0),
            })
        }

        fn reply(&self, status: StatusCode, body: Value) {
            self.replies.lock().unwrap().push_back((status, body));
        }

        fn calls(&self) -> Vec<(String, Option<String>)> {
            self.calls.lock().unwrap().clone()
        }

        fn next(&self) -> Reply {
            self.replies
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or((StatusCode::OK, json!({"snapshot": "default", "refs": {}})))
        }
    }

    impl Engine for MockEngine {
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
            Box::pin(async move {
                *self.shutdowns.lock().unwrap() += 1;
            })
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

    fn shared_service(
        origin: &str,
        engine: &Arc<MockEngine>,
        policy: Policy,
        ttl: Duration,
        l2: Option<&Arc<MockSolver>>,
    ) -> Service {
        // The test servers listen on loopback; the SSRF policy blocks private
        // destinations unless they are listed in the allowlist.
        if std::env::var_os(crate::ssrf::ALLOWLIST_ENV).is_none() {
            std::env::set_var(crate::ssrf::ALLOWLIST_ENV, "127.0.0.1,::1");
        }
        let engine = Arc::clone(engine);
        let sessions = SessionManager::new(
            policy,
            ttl,
            Vec::new(),
            Vec::new(),
            Box::new(move |_seed| Ok(Arc::clone(&engine) as Arc<dyn crate::browser::Engine>)),
        );
        let solver: Option<Arc<dyn Solver>> =
            l2.map(|solver| Arc::clone(solver) as Arc<dyn Solver>);
        Service::new(
            sessions,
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
                worker_slots: 4,
                queue_capacity: 64,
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
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, CONTENT_TYPE)],
            APPROVED_HTML,
        )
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
            service.backend(),
            service.sessions.report().await,
            l2.map(|solver| solver.report()),
        );
        if let Some(fields) = report.as_object_mut() {
            fields.insert("cache".to_owned(), service.cache.report().await);
        }
        report
    }

    #[tokio::test]
    async fn warmup_prepares_the_session_backend() {
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            "http://127.0.0.1:1",
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        service.warmup().await;
        assert_eq!(*engine.warmups.lock().unwrap(), 1);
    }

    #[tokio::test]
    async fn fixture_challenge_is_a_clean_409_and_denied_stays_422() {
        let fixtures = Arc::new(crate::fixtures::load().unwrap());
        let origin = spawn(
            Router::new()
                .fallback(crate::fixtures::serve)
                .with_state(Arc::clone(&fixtures)),
        )
        .await;
        let engine = MockEngine::new(None, None);
        let mut service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        service.fixtures = fixtures;
        let reply = service.render("challenge").await;
        assert_eq!(reply.0, StatusCode::CONFLICT);
        assert_eq!(reply.1["error"], "CHALLENGE_DETECTED");
        assert_eq!(reply.1["challenge_detected"], true);
        assert!(reply.1.get("snapshot").is_none());
        let reply = service.render("denied").await;
        assert_eq!(reply.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(engine.calls().is_empty());
    }

    #[tokio::test]
    async fn denied_http_returns_422_without_renderer() {
        let origin = spawn(Router::new().route("/denied", get(denied_page))).await;
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/denied")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(engine.calls().is_empty());
        assert_eq!(report(&service, None).await["blocked"], 1);
    }

    #[tokio::test]
    async fn redirects_are_followed_before_classification() {
        let origin = spawn(
            Router::new()
                .route(
                    "/moved",
                    get(|| async { (StatusCode::FOUND, [(header::LOCATION, "/final")], "") }),
                )
                .route("/final", get(html_page)),
        )
        .await;
        let engine = MockEngine::new(None, None);
        engine.reply(
            StatusCode::OK,
            json!({"snapshot": "redirected page", "refs": {}}),
        );
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/moved")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(engine.calls().len(), 1);
    }

    #[tokio::test]
    async fn non_200_pages_reach_the_renderer_instead_of_502() {
        let origin = spawn(Router::new().route(
            "/accepted",
            get(|| async {
                (
                    StatusCode::ACCEPTED,
                    [(header::CONTENT_TYPE, CONTENT_TYPE)],
                    "<html><body>Accepted</body></html>",
                )
            }),
        ))
        .await;
        let engine = MockEngine::new(None, None);
        engine.reply(StatusCode::OK, json!({"snapshot": "rendered", "refs": {}}));
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/accepted")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(engine.calls().len(), 1);
    }

    #[tokio::test]
    async fn oversized_pages_are_truncated_not_fatal() {
        let origin = spawn(Router::new().route(
            "/big",
            get(|| async {
                (
                    StatusCode::OK,
                    [(header::CONTENT_TYPE, CONTENT_TYPE)],
                    format!("<html><body>{}</body></html>", "x".repeat(1_500_000)),
                )
            }),
        ))
        .await;
        let engine = MockEngine::new(None, None);
        engine.reply(StatusCode::OK, json!({"snapshot": "rendered", "refs": {}}));
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/big")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(engine.calls().len(), 1);
    }

    async fn datadome_page() -> impl IntoResponse {
        (
            StatusCode::FORBIDDEN,
            [(header::CONTENT_TYPE, CONTENT_TYPE)],
            "<script src=\"https://ct.captcha-delivery.com/c.js\"></script><p>Please enable JS</p>",
        )
    }

    #[tokio::test]
    async fn datadome_denied_page_is_a_clean_409_not_a_422() {
        let origin = spawn(Router::new().route("/dd", get(datadome_page))).await;
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            &origin,
            &engine,
            Policy::Stealth,
            Duration::from_secs(2400),
            None,
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/dd")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::CONFLICT);
        assert_eq!(reply.1["error"], "CHALLENGE_DETECTED");
        assert_eq!(reply.1["challenge_detected"], true);
        assert!(engine.calls().is_empty());
    }

    async fn kasada_checkpoint_page() -> impl IntoResponse {
        use flate2::write::GzEncoder;
        use flate2::Compression;
        use std::io::Write;

        let html = "<!DOCTYPE html><html><head><title>Vercel Security Checkpoint</title></head><body><div class=\"spinner\"></div></body></html>";
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(html.as_bytes()).unwrap();
        (
            StatusCode::FORBIDDEN,
            [
                (header::CONTENT_TYPE, CONTENT_TYPE),
                (header::CONTENT_ENCODING, "gzip"),
            ],
            encoder.finish().unwrap(),
        )
    }

    async fn kasada_kpsdk_page() -> impl IntoResponse {
        (
            StatusCode::FORBIDDEN,
            [(header::CONTENT_TYPE, CONTENT_TYPE)],
            "<script src=\"/kpsdk/v1/init.js\"></script>",
        )
    }

    #[tokio::test]
    async fn kasada_denials_are_a_clean_409_not_a_422() {
        for path in ["/kasada-checkpoint", "/kasada-kpsdk"] {
            let router = Router::new()
                .route("/kasada-checkpoint", get(kasada_checkpoint_page))
                .route("/kasada-kpsdk", get(kasada_kpsdk_page));
            let origin = spawn(router).await;
            let engine = MockEngine::new(None, None);
            let service = shared_service(
                &origin,
                &engine,
                Policy::Economy,
                Duration::from_secs(2400),
                None,
            );
            let reply = service
                .tracked(
                    service.render_target(&target(&format!("{origin}{path}")), None),
                    5,
                )
                .await;
            assert_eq!(reply.0, StatusCode::CONFLICT, "{path}");
            assert_eq!(reply.1["error"], "CHALLENGE_DETECTED", "{path}");
            assert_eq!(reply.1["challenge_detected"], true, "{path}");
            assert!(engine.calls().is_empty(), "{path}");
        }
    }

    #[tokio::test]
    async fn challenge_without_solver_returns_409_without_fake_html() {
        let origin = spawn(Router::new().route("/challenge", get(challenge_page))).await;
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/challenge")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::CONFLICT);
        assert_eq!(reply.1["error"], "CHALLENGE_DETECTED");
        assert_eq!(reply.1["challenge_detected"], true);
        assert!(reply.1.get("snapshot").is_none());
        assert!(engine.calls().is_empty());
    }

    #[tokio::test]
    async fn page_with_embedded_turnstile_widget_reaches_the_renderer() {
        let origin = spawn(Router::new().route(
            "/widget",
            get(|| async {
                (
                    StatusCode::OK,
                    [(header::CONTENT_TYPE, CONTENT_TYPE)],
                    "<html><head><script src=\"https://challenges.cloudflare.com/turnstile/v0/api.js\"></script></head><body><div class=\"cf-turnstile\"></div></body></html>",
                )
            }),
        ))
        .await;
        let engine = MockEngine::new(None, None);
        engine.reply(
            StatusCode::OK,
            json!({"snapshot": "solved widget", "refs": {}}),
        );
        engine.reply(
            StatusCode::CONFLICT,
            json!({"error": "CHALLENGE_DETECTED", "challenge_detected": true}),
        );
        let service = shared_service(
            &origin,
            &engine,
            Policy::Stealth,
            Duration::from_secs(2400),
            None,
        );
        let mut bypass = HeaderMap::new();
        bypass.insert(header::CACHE_CONTROL, "no-cache".parse().unwrap());
        let passed = service
            .tracked(
                service.render_target(&target(&format!("{origin}/widget")), Some(&bypass)),
                5,
            )
            .await;
        assert_eq!(passed.0, StatusCode::OK);
        assert_eq!(passed.1["snapshot"], "solved widget");
        let challenged = service
            .tracked(
                service.render_target(&target(&format!("{origin}/widget")), Some(&bypass)),
                5,
            )
            .await;
        assert_eq!(challenged.0, StatusCode::CONFLICT);
        assert_eq!(challenged.1["error"], "CHALLENGE_DETECTED");
        assert_eq!(challenged.1["challenge_detected"], true);
        assert_eq!(engine.calls().len(), 2);
    }

    #[tokio::test]
    async fn approved_http_response_short_circuits_renderer() {
        let origin = spawn(Router::new().route("/approved", get(approved_page))).await;
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let mut target = target(&format!("{origin}/approved"));
        target.approved = Some(approved_sample());
        let reply = service
            .tracked(service.render_target(&target, None), 5)
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["snapshot"], "approved");
        assert!(engine.calls().is_empty());
        assert_eq!(report(&service, None).await["l1_http"], 1);
    }

    #[tokio::test]
    async fn dynamic_fixture_result_is_cached() {
        let origin = spawn(Router::new().route("/dynamic", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let first = service.render_with("dynamic", None).await;
        let second = service.render_with("dynamic", None).await;
        assert_eq!(first.0, StatusCode::OK);
        assert_eq!(first.1, second.1);
        assert_eq!(engine.calls().len(), 1);
        let report = report(&service, None).await;
        assert_eq!(report["l0_cache"], 1);
        assert_eq!(report["cache"]["entries"], 1);
        assert!(report["cache"]["approx_bytes"].as_u64().unwrap() > 0);
    }

    #[tokio::test]
    async fn cache_control_no_cache_refreshes_cached_result() {
        let origin = spawn(Router::new().route("/dynamic", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        engine.reply(StatusCode::OK, json!({"snapshot": "one", "refs": {}}));
        engine.reply(StatusCode::OK, json!({"snapshot": "two", "refs": {}}));
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let first = service.render_with("dynamic", None).await;
        assert_eq!(first.1["snapshot"], "one");
        let mut headers = HeaderMap::new();
        headers.insert(header::CACHE_CONTROL, "no-cache".parse().unwrap());
        let refreshed = service.render_with("dynamic", Some(&headers)).await;
        assert_eq!(refreshed.1["snapshot"], "two");
        assert_eq!(engine.calls().len(), 2);
        let cached = service.render_with("dynamic", None).await;
        assert_eq!(cached.1["snapshot"], "two");
        assert_eq!(engine.calls().len(), 2);
    }

    #[tokio::test]
    async fn target_ttl_zero_disables_caching() {
        let origin = spawn(Router::new().route("/dynamic", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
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
        assert_eq!(engine.calls().len(), 2);
        assert_eq!(report(&service, None).await["cache"]["entries"], 0);
    }

    #[tokio::test]
    async fn invalidate_endpoint_drops_cached_entries() {
        let origin = spawn(Router::new().route("/dynamic", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        let service = Arc::new(shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        ));
        let api = spawn(
            Router::new()
                .fallback(serve)
                .with_state(Arc::clone(&service)),
        )
        .await;
        assert_eq!(service.render_with("dynamic", None).await.0, StatusCode::OK);
        assert_eq!(engine.calls().len(), 1);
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
        assert_eq!(engine.calls().len(), 2);
        let clear = client
            .post(format!("{api}/cache/invalidate"))
            .send()
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&clear.bytes().await.unwrap()).unwrap();
        assert_eq!(body["invalidated"], 1);
    }

    #[tokio::test]
    async fn failed_render_is_reported_without_switching_backend() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        engine.reply(StatusCode::BAD_GATEWAY, json!({"error": "RuntimeError"}));
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::BAD_GATEWAY);
        assert_eq!(reply.1["backend_used"], "fastink-engine");
        let stats = report(&service, None).await;
        assert_eq!(stats["backend"], "fastink-engine");
        assert_eq!(stats["engine_renders"], 1);
    }

    #[tokio::test]
    async fn stealth_policy_reports_the_same_engine() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            &origin,
            &engine,
            Policy::Stealth,
            Duration::from_secs(2400),
            None,
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["backend_used"], "fastink-engine");
        assert!(reply.1["session_id"].as_str().is_some());
        assert_eq!(reply.1["identity_hash"].as_str().unwrap().len(), 64);
        assert!(reply.1.get("main_sha256").is_none());
    }

    #[tokio::test]
    async fn ten_requests_share_session_and_identity() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            &origin,
            &engine,
            Policy::Stealth,
            Duration::from_secs(2400),
            None,
        );
        let mut ids = Vec::new();
        let mut hashes = Vec::new();
        for _ in 0..10 {
            let mut headers = HeaderMap::new();
            headers.insert(header::CACHE_CONTROL, "no-cache".parse().unwrap());
            let reply = service
                .tracked(
                    service.render_target(&target(&format!("{origin}/page")), Some(&headers)),
                    5,
                )
                .await;
            assert_eq!(reply.0, StatusCode::OK);
            ids.push(reply.1["session_id"].as_str().unwrap().to_owned());
            hashes.push(reply.1["identity_hash"].as_str().unwrap().to_owned());
        }
        assert!(ids.windows(2).all(|pair| pair[0] == pair[1]));
        assert!(hashes.windows(2).all(|pair| pair[0] == pair[1]));
        assert_eq!(engine.calls().len(), 10);
    }

    #[tokio::test]
    async fn challenge_burns_session_and_rebuilds_same_backend() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        engine.reply(StatusCode::OK, json!({"snapshot": "first", "refs": {}}));
        engine.reply(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"error": "The page denied access"}),
        );
        engine.reply(StatusCode::OK, json!({"snapshot": "rebuilt", "refs": {}}));
        let service = shared_service(
            &origin,
            &engine,
            Policy::Stealth,
            Duration::from_secs(2400),
            None,
        );
        let mut bypass = HeaderMap::new();
        bypass.insert(header::CACHE_CONTROL, "no-cache".parse().unwrap());
        let first = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), Some(&bypass)),
                5,
            )
            .await;
        let first_session = first.1["session_id"].as_str().unwrap().to_owned();
        let second = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), Some(&bypass)),
                5,
            )
            .await;
        assert_eq!(second.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(second.1["backend_used"], "fastink-engine");
        let second_session = second.1["session_id"].as_str().unwrap().to_owned();
        assert_eq!(second_session, first_session);
        let third = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), Some(&bypass)),
                5,
            )
            .await;
        assert_eq!(third.0, StatusCode::OK);
        assert_ne!(third.1["session_id"].as_str().unwrap(), first_session);
        assert_eq!(third.1["backend_used"], "fastink-engine");
        assert_ne!(
            third.1["identity_hash"].as_str().unwrap(),
            first.1["identity_hash"].as_str().unwrap()
        );
    }

    #[tokio::test]
    async fn solver_token_is_passed_to_the_single_backend() {
        let origin = spawn(Router::new().route("/page", get(challenge_page))).await;
        let engine = MockEngine::new(None, None);
        let solver = MockSolver::new();
        solver.queue(Outcome::Token("turnstile-token".into()));
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            Some(&solver),
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        let calls = engine.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].1.as_deref(), Some("turnstile-token"));
        let stats = report(&service, Some(&solver)).await;
        assert_eq!(stats["l2_cfsolve"], 1);
        assert_eq!(stats["l2"]["attempts"], 1);
    }

    #[tokio::test]
    async fn solver_clearance_solves_http_challenge() {
        let origin = spawn(Router::new().route("/gated", get(gated_page))).await;
        let engine = MockEngine::new(None, None);
        let solver = MockSolver::new();
        solver.queue(Outcome::Clearance(Clearance {
            cookie: "cf_clearance=good".into(),
            user_agent: Some("UA/1".into()),
        }));
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            Some(&solver),
        );
        let mut target = target(&format!("{origin}/gated"));
        target.approved = Some(approved_sample());
        let reply = service
            .tracked(service.render_target(&target, None), 5)
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["snapshot"], "approved");
        assert!(engine.calls().is_empty());
        let stats = report(&service, Some(&solver)).await;
        assert_eq!(stats["l2_cfsolve"], 1);
        assert_eq!(stats["l2"]["attempts"], 1);
        assert_eq!(stats["l1_http"], 0);
    }

    #[tokio::test]
    async fn unsolved_solver_challenge_goes_to_renderer() {
        let origin = spawn(Router::new().route("/challenge", get(challenge_page))).await;
        let engine = MockEngine::new(None, None);
        engine.reply(StatusCode::OK, json!({"snapshot": "rendered", "refs": {}}));
        let solver = MockSolver::new();
        solver.queue(Outcome::Unsolved);
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            Some(&solver),
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/challenge")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::OK);
        assert_eq!(reply.1["snapshot"], "rendered");
        assert_eq!(engine.calls().len(), 1);
        let stats = report(&service, Some(&solver)).await;
        assert_eq!(stats["l2"]["attempts"], 1);
        assert_eq!(stats["l2"]["unsolved"], 1);
    }

    #[tokio::test]
    async fn render_endpoint_takes_url_and_rejects_mode_changes() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        let service = Arc::new(shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        ));
        let api = spawn(
            Router::new()
                .fallback(serve)
                .with_state(Arc::clone(&service)),
        )
        .await;
        let client = reqwest::Client::new();
        let url = reqwest::Url::parse_with_params(
            &format!("{api}/render"),
            &[
                ("url", format!("{origin}/page")),
                ("policy", "economy".into()),
            ],
        )
        .unwrap();
        let response = client.get(url).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.bytes().await.unwrap()).unwrap();
        assert_eq!(body["backend_used"], "fastink-engine");
        assert!(body["session_id"].as_str().is_some());

        let url = reqwest::Url::parse_with_params(
            &format!("{api}/render"),
            &[
                ("url", format!("{origin}/page")),
                ("policy", "stealth".into()),
            ],
        )
        .unwrap();
        let response = client.get(url).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn sessions_expire_and_rebuild_with_a_new_identity() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            &origin,
            &engine,
            Policy::Stealth,
            Duration::from_millis(40),
            None,
        );
        let mut bypass = HeaderMap::new();
        bypass.insert(header::CACHE_CONTROL, "no-cache".parse().unwrap());
        let first = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), Some(&bypass)),
                5,
            )
            .await;
        tokio::time::sleep(Duration::from_millis(60)).await;
        let second = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), Some(&bypass)),
                5,
            )
            .await;
        assert_ne!(first.1["session_id"], second.1["session_id"]);
        assert_ne!(first.1["identity_hash"], second.1["identity_hash"]);
        assert_eq!(first.1["backend_used"], second.1["backend_used"]);
    }

    #[tokio::test]
    async fn three_consecutive_challenges_return_blocked_challenge() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        for _ in 0..3 {
            engine.reply(
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": "The page denied access"}),
            );
        }
        engine.reply(StatusCode::OK, json!({"snapshot": "clean", "refs": {}}));
        let service = shared_service(
            &origin,
            &engine,
            Policy::Stealth,
            Duration::from_secs(2400),
            None,
        );
        for _ in 0..2 {
            let reply = service
                .tracked(
                    service.render_target(&target(&format!("{origin}/page")), None),
                    5,
                )
                .await;
            assert_eq!(reply.0, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(reply.1["challenge_detected"], true);
            assert_eq!(reply.1["backend_used"], "fastink-engine");
        }
        let blocked = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(blocked.0, StatusCode::CONFLICT);
        assert_eq!(blocked.1["error"], "BLOCKED_CHALLENGE");
        assert_eq!(blocked.1["challenge_detected"], true);
        assert_eq!(blocked.1["backend_used"], "fastink-engine");
        assert_eq!(service.sessions.consecutive_burns(), 3);
        let clean = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(clean.0, StatusCode::OK);
        assert_eq!(clean.1["challenge_detected"], false);
        assert_eq!(service.sessions.consecutive_burns(), 0);
    }

    #[tokio::test]
    async fn worker_challenge_detected_returns_409_without_fake_html() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        engine.reply(
            StatusCode::CONFLICT,
            json!({"error": "CHALLENGE_DETECTED", "challenge_detected": true}),
        );
        let service = shared_service(
            &origin,
            &engine,
            Policy::Stealth,
            Duration::from_secs(2400),
            None,
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::CONFLICT);
        assert_eq!(reply.1["error"], "CHALLENGE_DETECTED");
        assert_eq!(reply.1["challenge_detected"], true);
        assert_eq!(reply.1["backend_used"], "fastink-engine");
        assert!(reply.1.get("snapshot").is_none());
        assert_eq!(service.sessions.consecutive_burns(), 1);
    }

    #[tokio::test]
    async fn worker_blocked_challenge_is_passed_through() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        engine.reply(
            StatusCode::CONFLICT,
            json!({
                "error": "BLOCKED_CHALLENGE",
                "backend_used": "fastink-engine",
                "session_id": "worker-session",
                "identity_hash": "worker-hash",
                "challenge_detected": true,
            }),
        );
        let service = shared_service(
            &origin,
            &engine,
            Policy::Stealth,
            Duration::from_secs(2400),
            None,
        );
        let reply = service
            .tracked(
                service.render_target(&target(&format!("{origin}/page")), None),
                5,
            )
            .await;
        assert_eq!(reply.0, StatusCode::CONFLICT);
        assert_eq!(reply.1["error"], "BLOCKED_CHALLENGE");
        assert_eq!(reply.1["session_id"], "worker-session");
        assert_eq!(reply.1["identity_hash"], "worker-hash");
        assert_eq!(reply.1["challenge_detected"], true);
        assert_eq!(reply.1["backend_used"], "fastink-engine");
    }

    async fn page_body(response: Response) -> (StatusCode, Value) {
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn page_endpoints_reject_bad_requests_without_pretending_success() {
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            "http://127.0.0.1:1",
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );

        let (status, body) = page_body(
            page_http(
                &service,
                "/page/click",
                &axum::body::Bytes::from_static(b"{}"),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["ok"], false);
        assert_eq!(body["action"], "click");
        assert!(body["reason"].as_str().unwrap().contains("locator"));

        let (status, body) = page_body(
            page_http(
                &service,
                "/page/click",
                &axum::body::Bytes::from_static(
                    br##"{"session_id":"p-1","locator":{"selector":"#a","ref":"e1"}}"##,
                ),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["ok"], false);
        assert!(body["reason"].as_str().unwrap().contains("exactly one"));

        let (status, body) = page_body(
            page_http(
                &service,
                "/page/scroll",
                &axum::body::Bytes::from_static(br#"{"session_id":"p-1"}"#),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["ok"], false);
        assert!(body["reason"].as_str().unwrap().contains("delta_px"));

        let (status, body) = page_body(
            page_http(
                &service,
                "/page/cookies",
                &axum::body::Bytes::from_static(br#"{"action":"get"}"#),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["ok"], false);
        assert_eq!(body["action"], "cookies");
        assert!(body["reason"]
            .as_str()
            .unwrap()
            .contains("session_id is required"));

        let (status, body) = page_body(
            page_http(
                &service,
                "/page/cookies",
                &axum::body::Bytes::from_static(br#"{"session_id":"p-1","action":"leak"}"#),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["ok"], false);
        assert!(body["reason"]
            .as_str()
            .unwrap()
            .contains("invalid cookie request"));

        let (status, body) = page_body(
            page_http(
                &service,
                "/page/state",
                &axum::body::Bytes::from_static(br#"{"action":"save","name":"alice"}"#),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["action"], "state");
        assert!(body["reason"]
            .as_str()
            .unwrap()
            .contains("session_id is required"));

        let (status, body) = page_body(
            page_http(
                &service,
                "/page/state",
                &axum::body::Bytes::from_static(br#"{"session_id":"p-1","action":"explode"}"#),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["ok"], false);
        assert!(body["reason"]
            .as_str()
            .unwrap()
            .contains("invalid state request"));

        let (status, _) = page_body(
            page_http(
                &service,
                "/page/teleport",
                &axum::body::Bytes::from_static(b"{}"),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        let (status, body) = page_body(
            page_http(
                &service,
                "/page/open",
                &axum::body::Bytes::from_static(b"{not json"),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["ok"], false);
    }

    #[tokio::test]
    async fn page_open_reports_engine_refusal_as_failure() {
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            "http://127.0.0.1:1",
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let result = service.open().await;
        assert!(!result.ok);
        assert_eq!(result.action, "open");
        assert!(result.reason.unwrap().contains("unsupported"));
    }

    #[tokio::test]
    async fn render_route_blocks_private_and_metadata_urls() {
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            "http://127.0.0.1:1",
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let headers = HeaderMap::new();
        for blocked in [
            "url=http%3A%2F%2F169.254.169.254%2Flatest%2Fmeta-data%2F",
            "url=http%3A%2F%2F10.1.2.3%2F",
            "url=http%3A%2F%2F192.168.1.1%2F",
        ] {
            let response = render_request(&service, blocked, &headers).await;
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
            let body = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            let text = String::from_utf8_lossy(&body).to_string();
            assert!(text.contains("BlockedBySSRF"), "{text}");
        }
        assert_eq!(engine.calls().len(), 0);
    }

    #[tokio::test]
    async fn render_route_still_renders_allowlisted_local_urls() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let encoded = format!("url={}", origin.replace(':', "%3A").replace('/', "%2F"));
        let query = format!("{encoded}%2Fpage");
        let response = render_request(&service, &query, &HeaderMap::new()).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(engine.calls().len(), 1);
    }

    #[tokio::test]
    async fn page_navigate_applies_the_ssrf_guard() {
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            "http://127.0.0.1:1",
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let result = service
            .navigate("p-1", "http://169.254.169.254/latest/meta-data/")
            .await;
        assert!(!result.ok);
        assert!(
            result.reason.unwrap().contains("BlockedBySSRF"),
            "metadata address must be refused before reaching the worker"
        );
        assert!(engine.calls().is_empty());
    }

    #[tokio::test]
    async fn render_endpoint_isolates_named_sessions_and_reports_scheduler() {
        let origin = spawn(Router::new().route("/page", get(html_page))).await;
        let engine = MockEngine::new(None, None);
        let service = Arc::new(shared_service(
            &origin,
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        ));
        let api = spawn(
            Router::new()
                .fallback(serve)
                .with_state(Arc::clone(&service)),
        )
        .await;
        let client = reqwest::Client::new();
        let mut ids = Vec::new();
        for key in ["alpha", "alpha", "beta"] {
            let url = reqwest::Url::parse_with_params(
                &format!("{api}/render"),
                &[
                    ("url", format!("{origin}/page")),
                    ("session", key.to_owned()),
                    ("priority", "high".to_owned()),
                ],
            )
            .unwrap();
            let response = client
                .get(url)
                .header("cache-control", "no-cache")
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body: Value = response.json().await.unwrap();
            ids.push(body["session_id"].as_str().unwrap().to_owned());
        }
        assert_eq!(ids[0], ids[1], "same session key reuses one identity");
        assert_ne!(ids[0], ids[2], "different session keys are isolated");
        service.sample_memory();
        let stats: Value = client
            .get(format!("{api}/stats"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(stats["pool"]["capacity"], 4);
        assert_eq!(stats["pool"]["acquired"], 3);
        assert_eq!(stats["pool"]["in_use"], 0);
        assert_eq!(stats["pool"]["peak_in_use"], 1);
        assert_eq!(stats["scheduler"]["completed"], 3);
        assert_eq!(stats["scheduler"]["succeeded"], 3);
        assert_eq!(stats["scheduler"]["concurrency"], 4);
        assert_eq!(stats["session"]["named_sessions"], 2);
        assert_eq!(stats["session"]["named_reuses"], 1);
        assert_eq!(stats["session"]["named_created"], 2);
        assert!(stats["latency_ms"]["count"].as_u64().unwrap() >= 3);
        assert!(stats["avg_pss_mb"].as_f64().unwrap() > 0.0);
        assert!(stats["backoffs"].is_number());
    }

    #[tokio::test]
    async fn render_route_rejects_userinfo_and_sanitizes_logged_resources() {
        let engine = MockEngine::new(None, None);
        let service = shared_service(
            "http://127.0.0.1:1",
            &engine,
            Policy::Economy,
            Duration::from_secs(2400),
            None,
        );
        let response = render_request(
            &service,
            "url=https%3A%2F%2Fuser%3Apass%40example.com%2Fpage%3Faccess_token%3DSECRET",
            &HeaderMap::new(),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(engine.calls().len(), 0);
        assert_eq!(
            sanitize_resource("https://user:pass@example.com/path?access_token=SECRET#frag"),
            "https://example.com/path?<redacted>"
        );
        assert_eq!(
            sanitize_resource("https://example.com/clean"),
            "https://example.com/clean"
        );
        assert_eq!(sanitize_resource("fixture-name"), "fixture-name");
    }
}
