//! Browser lifecycle, slot limiting, idle/RSS recycling and the render flows.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;

use super::aria_js;
use super::bidi::Bidi;
use super::cdp::Cdp;
use super::engine::{self, Kind, Launched};
use super::error::WorkerError;
use super::firefox::{BidiPage, Firefox};
use super::guard::{self, Counters, Guard, Origin};
use super::js;
use super::page::{header, NavResponse, Page, PageContext};

const PAGE_RENDERS: u32 = 4;
const RENDER_TIMEOUT: Duration = Duration::from_secs(50);

pub struct Settings {
    pub fixture_port: u16,
    pub contexts: usize,
    pub idle_seconds: u64,
    pub rss_mib: u64,
    pub restart_contexts: usize,
    pub restart_seconds: u64,
    pub obscura_executable: Option<PathBuf>,
    pub camoufox_executable: Option<PathBuf>,
    pub chromium_executable: Option<PathBuf>,
    pub obscura_stealth: bool,
    pub spoof: Option<String>,
    pub mode: Option<String>,
}

pub struct Instance {
    pub pid: u32,
    pub kind: Kind,
    pub context_limit: Option<usize>,
    cdp: Option<Vec<Cdp>>,
    cdp_free: Mutex<Vec<usize>>,
    bidi: Option<Arc<Bidi>>,
    cdp_launched: Mutex<Option<Launched>>,
    firefox_launched: Mutex<Option<Firefox>>,
}

impl Instance {
    fn cdp_at(&self, slot: usize) -> Cdp {
        let cdps = self.cdp.as_ref().expect("cdp instance");
        cdps.get(slot)
            .or_else(|| cdps.first())
            .expect("cdp connection")
            .clone()
    }

    async fn borrow_cdp(&self) -> usize {
        self.cdp_free.lock().await.pop().unwrap_or(0)
    }

    async fn return_cdp(&self, slot: usize) {
        let mut free = self.cdp_free.lock().await;
        if !free.contains(&slot) {
            free.push(slot);
        }
    }

    fn rss(&self) -> u64 {
        crate::platform::process_tree_rss(Some(self.pid)).1
    }

    async fn close(&self) {
        if let Some(launched) = self.cdp_launched.lock().await.take() {
            launched.close().await;
        }
        if let Some(firefox) = self.firefox_launched.lock().await.take() {
            firefox.close().await;
        }
    }

    async fn alive(&self) -> bool {
        if let Some(launched) = self.cdp_launched.lock().await.as_mut() {
            return launched.alive();
        }
        if let Some(firefox) = self.firefox_launched.lock().await.as_mut() {
            return firefox.alive();
        }
        false
    }
}

struct PoolState {
    instance_pid: Option<u32>,
    context: Option<PageContext>,
    idle: Vec<(Page, u32, Option<Guard>)>,
}

impl Default for PoolState {
    fn default() -> Self {
        PoolState {
            instance_pid: None,
            context: None,
            idle: Vec::new(),
        }
    }
}

struct Inner {
    instance: Option<Arc<Instance>>,
    active: usize,
    recycling: bool,
    closing: bool,
    last_idle: Instant,
    launched_at: Option<Instant>,
    contexts_closed: u64,
    launches: u64,
    idle_closures: u64,
    rss_closures: u64,
    restart_closures: u64,
    last_rss: Option<u64>,
    peak_rss: u64,
    pools: Vec<PoolState>,
}

pub struct Runtime {
    pub settings: Settings,
    pub kind: Kind,
    executable: PathBuf,
    inner: Mutex<Inner>,
    pub counters: Arc<Counters>,
}

impl Runtime {
    pub fn new(settings: Settings) -> Result<Arc<Runtime>, String> {
        let (kind, executable) = if let Some(executable) = &settings.obscura_executable {
            (Kind::Obscura, executable.clone())
        } else if let Some(executable) = &settings.camoufox_executable {
            (Kind::Camoufox, executable.clone())
        } else if let Some(executable) = &settings.chromium_executable {
            (Kind::Chromium, executable.clone())
        } else if let Some(executable) = engine::find_chromium() {
            (Kind::Chromium, executable)
        } else {
            return Err("No obscura, camoufox or chromium executable configured".into());
        };
        Ok(Arc::new(Runtime {
            settings,
            kind,
            executable,
            inner: Mutex::new(Inner {
                instance: None,
                active: 0,
                recycling: false,
                closing: false,
                last_idle: Instant::now(),
                launched_at: None,
                contexts_closed: 0,
                launches: 0,
                idle_closures: 0,
                rss_closures: 0,
                restart_closures: 0,
                last_rss: None,
                peak_rss: 0,
                pools: Vec::new(),
            }),
            counters: Arc::new(Counters::default()),
        }))
    }

    async fn apply_spoof(&self, page: &Page) {
        let session_identity = std::env::var_os("FASTINK_IDENTITY").is_some();
        if self.settings.spoof.as_deref() != Some("camoufox") && !session_identity {
            return;
        }
        if let Err(error) = super::spoof::install(page).await {
            eprintln!("Fingerprint spoof install failed: {error}");
        }
    }

    async fn spawn_instance(&self) -> Result<Arc<Instance>, WorkerError> {
        let failure = |error: String| {
            eprintln!("Browser worker failed to launch: {error}");
            WorkerError::Failure("RuntimeError".into())
        };
        if self.kind == Kind::Camoufox {
            let firefox = Firefox::launch(&self.executable).await.map_err(failure)?;
            let pid = firefox.pid;
            let bidi = Bidi::connect(firefox.port).await.map_err(failure)?;
            return Ok(Arc::new(Instance {
                pid,
                kind: self.kind,
                context_limit: Some(self.settings.contexts.max(1)),
                cdp: None,
                cdp_free: Mutex::new(Vec::new()),
                bidi: Some(Arc::new(bidi)),
                cdp_launched: Mutex::new(None),
                firefox_launched: Mutex::new(Some(firefox)),
            }));
        }
        let connections = self.settings.contexts.max(1);
        let launched = match self.kind {
            Kind::Obscura => {
                Launched::launch_obscura(&self.executable, connections, self.settings.obscura_stealth)
                    .await
            }
            _ => Launched::launch_chromium(&self.executable).await,
        }
        .map_err(failure)?;
        let free: Vec<usize> = (0..launched.cdps.len()).collect();
        let instance = Instance {
            pid: launched.pid,
            kind: self.kind,
            cdp: Some(launched.cdps.clone()),
            cdp_free: Mutex::new(free),
            bidi: None,
            context_limit: None,
            cdp_launched: Mutex::new(Some(launched)),
            firefox_launched: Mutex::new(None),
        };
        Ok(Arc::new(instance))
    }

    fn sample(&self, inner: &mut Inner) {
        let Some(instance) = inner.instance.as_ref() else {
            inner.last_rss = None;
            return;
        };
        let rss = instance.rss();
        if rss == 0 {
            return;
        }
        inner.last_rss = Some(rss);
        if rss > inner.peak_rss {
            inner.peak_rss = rss;
        }
        if rss >= self.settings.rss_mib * 1024 * 1024 {
            inner.recycling = true;
        }
    }

    fn should_restart(settings: &Settings, inner: &Inner, now: Instant) -> bool {
        if inner.instance.is_none() {
            return false;
        }
        if settings.restart_contexts > 0 && inner.contexts_closed >= settings.restart_contexts as u64
        {
            return true;
        }
        settings.restart_seconds > 0
            && inner
                .launched_at
                .is_some_and(|launched| now.duration_since(launched).as_secs() >= settings.restart_seconds)
    }

    async fn stop(&self, inner: &mut Inner) {
        let instance = inner.instance.take();
        inner.pools = Vec::new();
        inner.recycling = false;
        inner.last_rss = None;
        inner.launched_at = None;
        inner.contexts_closed = 0;
        if let Some(instance) = instance {
            instance.close().await;
        }
    }

    pub async fn acquire(self: &Arc<Self>) -> Result<Arc<Instance>, WorkerError> {
        loop {
            {
                let mut inner = self.inner.lock().await;
                if inner.closing {
                    return Err(WorkerError::Failure("RuntimeError".into()));
                }
                if !inner.recycling {
                    let limit = match inner.instance.as_ref().and_then(|instance| instance.context_limit) {
                        Some(limit) => limit.min(self.settings.contexts),
                        None => self.settings.contexts,
                    };
                    if inner.active < limit {
                        if let Some(instance) = inner.instance.clone() {
                            if !instance.alive().await {
                                if inner.active > 0 {
                                    return Err(WorkerError::Failure("RuntimeError".into()));
                                }
                                self.stop(&mut inner).await;
                            }
                        }
                        if inner.instance.is_none() {
                            let instance = self.spawn_instance().await?;
                            inner.instance = Some(instance);
                            inner.launches += 1;
                            inner.contexts_closed = 0;
                            inner.launched_at = Some(Instant::now());
                            inner.pools = Vec::new();
                            self.sample(&mut inner);
                        }
                        inner.active += 1;
                        return Ok(Arc::clone(inner.instance.as_ref().expect("instance launched")));
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(15)).await;
        }
    }

    pub async fn release(&self) {
        let mut inner = self.inner.lock().await;
        inner.active = inner.active.saturating_sub(1);
        self.sample(&mut inner);
        if inner.active == 0 {
            inner.last_idle = Instant::now();
            if inner.recycling {
                inner.rss_closures += 1;
                self.stop(&mut inner).await;
            } else if Self::should_restart(&self.settings, &inner, Instant::now()) {
                inner.restart_closures += 1;
                self.stop(&mut inner).await;
            }
        }
    }

    pub async fn monitor(self: Arc<Self>) {
        loop {
            tokio::time::sleep(Duration::from_millis(250)).await;
            let mut inner = self.inner.lock().await;
            if inner.instance.is_none() {
                continue;
            }
            self.sample(&mut inner);
            if inner.active > 0 {
                continue;
            }
            if inner.recycling {
                inner.rss_closures += 1;
                self.stop(&mut inner).await;
            } else if Self::should_restart(&self.settings, &inner, Instant::now()) {
                inner.restart_closures += 1;
                self.stop(&mut inner).await;
            } else if inner.last_idle.elapsed().as_secs_f64() >= self.settings.idle_seconds as f64 {
                inner.idle_closures += 1;
                self.stop(&mut inner).await;
            }
        }
    }

    pub async fn stats(&self) -> Value {
        let inner = self.inner.lock().await;
        let mut map = Map::new();
        map.insert("launches".into(), json!(inner.launches));
        map.insert("running".into(), json!(inner.instance.is_some()));
        map.insert("active_contexts".into(), json!(inner.active));
        map.insert(
            "process_tree_rss_bytes".into(),
            inner.last_rss.map_or(Value::Null, |rss| json!(rss)),
        );
        map.insert("peak_rss_bytes".into(), json!(inner.peak_rss));
        map.insert("idle_closures".into(), json!(inner.idle_closures));
        map.insert("rss_closures".into(), json!(inner.rss_closures));
        map.insert("restart_closures".into(), json!(inner.restart_closures));
        self.counters.merge_into(&mut map);
        Value::Object(map)
    }

    pub async fn warmup(self: &Arc<Self>) -> Result<(), WorkerError> {
        let _instance = self.acquire().await?;
        self.release().await;
        Ok(())
    }

    pub async fn shutdown(self: &Arc<Self>) {
        let mut inner = self.inner.lock().await;
        inner.closing = true;
        while inner.active > 0 {
            drop(inner);
            tokio::time::sleep(Duration::from_millis(20)).await;
            inner = self.inner.lock().await;
        }
        self.stop(&mut inner).await;
    }

    async fn note_closed_context(&self) {
        let mut inner = self.inner.lock().await;
        inner.contexts_closed += 1;
    }

    pub async fn render_fixture(self: &Arc<Self>, fixture: &str) -> Result<Value, WorkerError> {
        let origin_url = format!("http://127.0.0.1:{}", self.settings.fixture_port);
        let url = format!("{origin_url}/{fixture}");
        let origin = Origin::parse(&origin_url).map_err(|_| WorkerError::Failure("ValueError".into()))?;
        let instance = self.acquire().await?;
        let slot = instance.borrow_cdp().await;
        let outcome = tokio::time::timeout(RENDER_TIMEOUT, async {
            match self.kind {
                Kind::Chromium => self.fixture_pool_render(&instance, slot, &url, &origin).await,
                Kind::Obscura => self.fixture_pool_render(&instance, slot, &url, &origin).await,
                Kind::Camoufox => self.fixture_bidi_render(&instance, &url).await,
            }
        })
        .await;
        instance.return_cdp(slot).await;
        self.note_closed_context().await;
        self.release().await;
        match outcome {
            Ok(result) => result,
            Err(_) => Err(WorkerError::Timeout),
        }
    }

    async fn fixture_pool_render(
        self: &Arc<Self>,
        instance: &Arc<Instance>,
        slot: usize,
        url: &str,
        origin: &Origin,
    ) -> Result<Value, WorkerError> {
        let cdp = instance.cdp_at(slot);
        let mut borrowed = None;
        {
            let mut inner = self.inner.lock().await;
            while inner.pools.len() <= slot {
                inner.pools.push(PoolState::default());
            }
            let pool = &mut inner.pools[slot];
            if pool.instance_pid != Some(instance.pid) {
                *pool = PoolState {
                    instance_pid: Some(instance.pid),
                    context: None,
                    idle: Vec::new(),
                };
            }
            if let Some(entry) = pool.idle.pop() {
                borrowed = Some(entry);
            }
            if borrowed.is_none() && pool.context.is_none() {
                let context = PageContext::new(&cdp).await?;
                pool.context = Some(context);
            }
        }
        let (page, uses, guard) = match borrowed {
            Some(entry) => entry,
            None => {
                let page = {
                    let mut inner = self.inner.lock().await;
                    while inner.pools.len() <= slot {
                        inner.pools.push(PoolState::default());
                    }
                    inner.pools[slot]
                        .context
                        .as_ref()
                        .expect("fixture context")
                        .new_page()
                        .await?
                };
                self.apply_spoof(&page).await;
                let guard = guard::install(&page, origin, false, false, Arc::clone(&self.counters))
                    .await
                    .ok();
                (page, 0, guard)
            }
        };
        match fixture_snapshot(&TargetPage::Cdp(page.clone()), url).await {
            Ok(value) => {
                let uses = uses + 1;
                if uses >= PAGE_RENDERS {
                    if let Some(guard) = guard {
                        guard.stop(&page).await;
                    }
                    page.close().await;
                } else {
                    let mut inner = self.inner.lock().await;
                    while inner.pools.len() <= slot {
                        inner.pools.push(PoolState::default());
                    }
                    inner.pools[slot].idle.push((page, uses, guard));
                }
                Ok(value)
            }
            Err(error) => {
                if let Some(guard) = guard {
                    guard.stop(&page).await;
                }
                page.close().await;
                Err(error)
            }
        }
    }

    async fn fixture_oneshot_render(
        self: &Arc<Self>,
        instance: &Arc<Instance>,
        slot: usize,
        url: &str,
        origin: &Origin,
    ) -> Result<Value, WorkerError> {
        let cdp = instance.cdp_at(slot);
        let context = PageContext::new(&cdp).await?;
        let outcome = async {
            let page = context.new_page().await?;
            self.apply_spoof(&page).await;
            let guard = guard::install(&page, origin, false, false, Arc::clone(&self.counters))
                .await
                .ok();
            let outcome = fixture_snapshot(&TargetPage::Cdp(page.clone()), url).await;
            if let Some(guard) = guard {
                guard.stop(&page).await;
            }
            page.close().await;
            outcome
        }
        .await;
        context.close().await;
        outcome
    }

    async fn fixture_bidi_render(
        self: &Arc<Self>,
        instance: &Arc<Instance>,
        url: &str,
    ) -> Result<Value, WorkerError> {
        let bidi = Arc::clone(instance.bidi.as_ref().expect("bidi instance"));
        let page = BidiPage::open(bidi)
            .await
            .map_err(|error| {
                eprintln!("camoufox page open failed: {error}");
                WorkerError::Failure("Error".into())
            })?;
        let handle = TargetPage::Bidi(page.clone());
        let outcome = fixture_snapshot(&handle, url).await;
        handle.close().await;
        outcome
    }

    pub async fn render_target(self: &Arc<Self>, request: &TargetRequest) -> Result<Value, WorkerError> {
        let origin = Origin::parse(&request.url).map_err(|_| WorkerError::Failure("ValueError".into()))?;
        let instance = self.acquire().await?;
        let outcome = tokio::time::timeout(RENDER_TIMEOUT, async {
            if self.kind == Kind::Camoufox {
                let bidi = Arc::clone(instance.bidi.as_ref().expect("bidi instance"));
                let page = BidiPage::open(bidi).await.map_err(|error| {
                    eprintln!("camoufox page open failed: {error}");
                    WorkerError::Failure("Error".into())
                })?;
                let handle = TargetPage::Bidi(page.clone());
                let outcome = target_render(&handle, request, false, &self.counters).await;
                handle.close().await;
                return outcome;
            }
            let slot = instance.borrow_cdp().await;
            let cdp = instance.cdp_at(slot);
            let context = PageContext::new(&cdp).await?;
            let outcome = async {
                let page = context.new_page().await?;
                self.apply_spoof(&page).await;
                let guard = guard::install(
                    &page,
                    &origin,
                    true,
                    request.allow_images,
                    Arc::clone(&self.counters),
                )
                .await
                .ok();
                let handle = TargetPage::Cdp(page.clone());
                let outcome =
                    target_render(&handle, request, self.kind == Kind::Obscura, &self.counters).await;
                if let Some(guard) = guard {
                    guard.stop(&page).await;
                }
                page.close().await;
                outcome
            }
            .await;
            context.close().await;
            instance.return_cdp(slot).await;
            outcome
        })
        .await;
        self.note_closed_context().await;
        self.release().await;
        match outcome {
            Ok(result) => result,
            Err(_) => Err(WorkerError::Timeout),
        }
    }
}

pub struct TargetRequest {
    pub url: String,
    pub main_selector: String,
    pub token: Option<String>,
    pub actions: Option<Vec<crate::targets::Action>>,
    pub allow_images: bool,
    pub trace: bool,
}

/// A renderable page backed either by a CDP session or a WebDriver BiDi context.
#[derive(Clone)]
pub enum TargetPage {
    Cdp(Page),
    Bidi(BidiPage),
}

impl TargetPage {
    pub async fn evaluate(&self, expression: &str) -> Result<Value, String> {
        match self {
            TargetPage::Cdp(page) => page.evaluate(expression).await,
            TargetPage::Bidi(page) => page.bidi.evaluate(&page.context, expression).await,
        }
    }

    pub async fn trace_snapshot(&self) -> Value {
        match self {
            TargetPage::Cdp(page) => {
                let targets = page
                    .targets()
                    .await
                    .into_iter()
                    .map(|target| {
                        json!({
                            "target_id": target.target_id,
                            "type": target.target_type,
                            "url": target.target_url,
                        })
                    })
                    .collect::<Vec<_>>();
                let requests = page
                    .attributed_requests()
                    .await
                    .into_iter()
                    .map(|request| {
                        json!({
                            "url": request.url,
                            "method": request.method,
                            "resource_type": request.resource_type,
                            "frame_id": request.frame_id,
                            "target": {
                                "id": request.target_id,
                                "type": request.target_type,
                                "url": request.target_url,
                            },
                            "script_url": request.script_url,
                            "initiator": request.initiator,
                        })
                    })
                    .collect::<Vec<_>>();
                json!({"targets": targets, "requests": requests})
            }
            TargetPage::Bidi(_) => json!({"targets": [], "requests": []}),
        }
    }

    pub async fn goto(&self, url: &str, timeout: Duration) -> Result<NavResponse, WorkerError> {
        match self {
            TargetPage::Cdp(page) => page.goto(url, timeout).await,
            TargetPage::Bidi(page) => {
                let result = tokio::time::timeout(
                    timeout,
                    page.bidi.call_timeout(
                        "browsingContext.navigate",
                        json!({"context": page.context, "url": url, "wait": "complete"}),
                        timeout,
                    ),
                )
                .await;
                match result {
                    Err(_) => return Err(WorkerError::Failure("TimeoutError".into())),
                    Ok(Err(error)) => {
                        if error.to_lowercase().contains("timed out") {
                            return Err(WorkerError::Failure("TimeoutError".into()));
                        }
                        return Err(WorkerError::Failure("Error".into()));
                    }
                    Ok(Ok(_)) => {}
                }
                let status = self
                    .evaluate(js::NAVIGATION_STATUS)
                    .await
                    .ok()
                    .and_then(|value| value.as_u64())
                    .filter(|code| *code > 0)
                    .unwrap_or(200) as u16;
                let content_type = self
                    .evaluate("document.contentType || ''")
                    .await
                    .ok()
                    .and_then(|value| value.as_str().map(String::from))
                    .unwrap_or_default();
                let body = self
                    .evaluate(js::DOCUMENT_HTML)
                    .await
                    .ok()
                    .and_then(|value| value.as_str().map(|text| text.as_bytes().to_vec()));
                let mut headers = std::collections::HashMap::new();
                if !content_type.is_empty() {
                    headers.insert("content-type".to_string(), content_type);
                }
                Ok(NavResponse {
                    status,
                    headers,
                    body,
                    url: url.to_string(),
                })
            }
        }
    }

    pub async fn aria_snapshot(&self) -> Result<String, WorkerError> {
        match self {
            TargetPage::Cdp(page) => page.aria_snapshot().await,
            TargetPage::Bidi(page) => page
                .bidi
                .evaluate(&page.context, aria_js::ARIA_SNAPSHOT)
                .await
                .map(|value| value.as_str().unwrap_or("").to_string())
                .map_err(|_| WorkerError::Failure("Error".into())),
        }
    }

    pub async fn refs(&self) -> Result<Value, WorkerError> {
        match self {
            TargetPage::Cdp(page) => page.refs().await,
            TargetPage::Bidi(page) => {
                let entries = page
                    .bidi
                    .evaluate(&page.context, js::REFS)
                    .await
                    .map_err(|_| WorkerError::Failure("Error".into()))?;
                let mut map = Map::new();
                for (index, entry) in entries.as_array().into_iter().flatten().enumerate() {
                    map.insert(
                        format!("e{}", index + 1),
                        json!({
                            "role": entry.get("role").cloned().unwrap_or(Value::Null),
                            "name": entry.get("name").cloned().unwrap_or(Value::Null),
                        }),
                    );
                }
                Ok(Value::Object(map))
            }
        }
    }

    pub async fn click_challenge_frame(&self) -> bool {
        let page = match self {
            TargetPage::Cdp(page) => return page.click_challenge_frame().await,
            TargetPage::Bidi(page) => page,
        };
        let Ok(tree) = page
            .bidi
            .call(
                "browsingContext.getTree",
                json!({"root": page.context, "maxDepth": 1}),
            )
            .await
        else {
            return false;
        };
        let Some(children) = tree
            .pointer("/contexts/0/children")
            .and_then(Value::as_array)
        else {
            return false;
        };
        for child in children {
            let url = child.get("url").and_then(Value::as_str).unwrap_or("");
            if url.contains("challenges.cloudflare.com") {
                if let Some(context) = child.get("context").and_then(Value::as_str) {
                    let _ = page
                        .bidi
                        .evaluate(
                            context,
                            &js::click_any(
                                "input[type=\"checkbox\"], [role=\"checkbox\"], button, label",
                            ),
                        )
                        .await;
                    return true;
                }
            }
        }
        false
    }

    pub async fn close(&self) {
        match self {
            TargetPage::Cdp(page) => page.close().await,
            TargetPage::Bidi(page) => page.close().await,
        }
    }
}

async fn fixture_snapshot(page: &TargetPage, url: &str) -> Result<Value, WorkerError> {
    let response = page.goto(url, Duration::from_secs(15)).await?;
    let body = response.body.clone().unwrap_or_default();
    if fixture_blocked(response.status, &body) {
        return Err(WorkerError::Access(
            "The fixture denied access during navigation".into(),
        ));
    }
    if response.status != 200 {
        return Err(WorkerError::Failure("ValueError".into()));
    }
    let snapshot = page.aria_snapshot().await?;
    let refs = page.refs().await?;
    Ok(json!({"snapshot": snapshot, "refs": refs}))
}

fn fixture_blocked(status: u16, body: &[u8]) -> bool {
    if matches!(status, 401 | 403 | 407 | 429 | 451) {
        return true;
    }
    let lowered = String::from_utf8_lossy(body).to_lowercase();
    ["cf-browser-verification", "just a moment", "turnstile", "captcha"]
        .iter()
        .any(|marker| lowered.contains(marker))
}

async fn target_render(
    page: &TargetPage,
    request: &TargetRequest,
    obscura: bool,
    counters: &Arc<Counters>,
) -> Result<Value, WorkerError> {
    let response = page.goto(&request.url, Duration::from_secs(15)).await?;
    if request.token.is_none()
        && header(&response.headers, "cf-mitigated")
            .is_some_and(|value| value.eq_ignore_ascii_case("challenge"))
    {
        return Err(WorkerError::Access("The origin denied access".into()));
    }
    let content_type = header(&response.headers, "content-type").unwrap_or("");
    let media = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    if media != "text/html" {
        return Err(WorkerError::Failure("ValueError".into()));
    }
    if response.status != 200 {
        return Err(WorkerError::Failure("ValueError".into()));
    }
    if let Some(token) = &request.token {
        inject_token(page, token).await?;
    } else {
        super::turnstile::solve(page, if obscura { 1.0 } else { 40.0 }).await;
        if super::turnstile::challenge_remaining(page).await? {
            if super::turnstile::challenge_remaining(page).await? {
                if obscura {
                    return Err(WorkerError::Timeout);
                }
                return Err(WorkerError::Access("The origin denied access".into()));
            }
        }
    }
    if let Some(actions) = &request.actions {
        run_actions(page, actions).await?;
    }
    let snapshot = page.aria_snapshot().await?;
    if snapshot.trim().is_empty() {
        return Err(WorkerError::Failure("ValueError".into()));
    }
    let refs = page.refs().await?;
    if let Ok(Value::Number(blocked)) = page.evaluate("window.__fastink_ws_blocked || 0").await {
        if let Some(count) = blocked.as_u64() {
            counters
                .blocked_websockets
                .fetch_add(count, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let main_sha256 = match page.evaluate(&js::main_text(&request.main_selector)).await {
        Ok(Value::String(text)) => {
            let normalized = normalize(&text);
            if normalized.is_empty() {
                None
            } else {
                let digest = Sha256::digest(normalized.as_bytes());
                Some(
                    digest
                        .iter()
                        .map(|byte| format!("{byte:02x}"))
                        .collect::<String>(),
                )
            }
        }
        _ => None,
    };
    let mut body = json!({"snapshot": snapshot, "refs": refs, "main_sha256": main_sha256});
    if request.trace {
        body["trace"] = page.trace_snapshot().await;
    }
    Ok(body)
}

fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_space = false;
    for ch in text.chars() {
        if matches!(ch, ' ' | '\t' | '\n' | '\r' | '\u{c}') {
            pending_space = true;
        } else {
            if pending_space && !out.is_empty() {
                out.push(' ');
            }
            pending_space = false;
            out.push(ch);
        }
    }
    out
}

async fn inject_token(page: &TargetPage, token: &str) -> Result<(), WorkerError> {
    let prepared = page
        .evaluate(&js::prepare_token(token))
        .await
        .map_err(|_| WorkerError::Failure("Error".into()))?;
    let fields = prepared.get("fields").and_then(Value::as_u64).unwrap_or(0);
    if fields == 0 {
        return Err(WorkerError::Access(
            "The challenge has no token field to inject".into(),
        ));
    }
    let has_form = prepared.get("form").and_then(Value::as_bool).unwrap_or(false);
    if has_form {
        let _ = page
            .evaluate(&format!("window.__fastink_nav = 1; {}", js::submit_token()))
            .await;
        wait_navigation(page, Duration::from_secs(8)).await;
    } else {
        let submitted = page
            .evaluate(&format!("window.__fastink_nav = 1; {}", js::submit_token()))
            .await
            .map_err(|_| WorkerError::Failure("Error".into()))?
            .as_str()
            .unwrap_or("none")
            .to_string();
        if submitted != "none" {
            wait_navigation(page, Duration::from_secs(3)).await;
        }
    }
    if super::turnstile::challenge_remaining(page).await? {
        return Err(WorkerError::Access("The origin denied access".into()));
    }
    Ok(())
}

async fn wait_navigation(page: &TargetPage, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    loop {
        if page
            .evaluate("window.__fastink_nav === undefined && document.readyState === 'complete'")
            .await
            .map(|value| value == Value::Bool(true))
            .unwrap_or(false)
        {
            return;
        }
        if Instant::now() >= deadline {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

async fn wait_selector(
    page: &TargetPage,
    selector: &str,
    timeout: Duration,
) -> Result<(), WorkerError> {
    let deadline = Instant::now() + timeout;
    loop {
        if page
            .evaluate(&js::exists(selector))
            .await
            .map(|value| value == Value::Bool(true))
            .unwrap_or(false)
        {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(WorkerError::Failure("TimeoutError".into()));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

async fn run_actions(
    page: &TargetPage,
    actions: &[crate::targets::Action],
) -> Result<(), WorkerError> {
    for action in actions {
        let timeout = Duration::from_millis(action.timeout_ms.unwrap_or(5_000));
        if let Some(selector) = &action.fill {
            let value = match (&action.value, &action.value_env) {
                (Some(value), _) => value.clone(),
                (None, Some(env)) => std::env::var(env).map_err(|_| {
                    WorkerError::Access(format!("Missing environment variable {env}"))
                })?,
                (None, None) => String::new(),
            };
            wait_selector(page, selector, timeout).await?;
            let filled = page
                .evaluate(&js::fill(selector, &value))
                .await
                .map_err(|_| WorkerError::Failure("Error".into()))?;
            if filled != Value::Bool(true) {
                return Err(WorkerError::Failure("Error".into()));
            }
        } else if let Some(selector) = &action.click {
            wait_selector(page, selector, timeout).await?;
            let clicked = page
                .evaluate(&js::click(selector))
                .await
                .map_err(|_| WorkerError::Failure("Error".into()))?;
            if clicked != Value::Bool(true) {
                return Err(WorkerError::Failure("Error".into()));
            }
        } else if let Some(selector) = &action.wait_selector {
            wait_selector(page, selector, timeout).await?;
        } else if let Some(ms) = action.wait_ms {
            tokio::time::sleep(Duration::from_millis(ms)).await;
        }
    }
    Ok(())
}
