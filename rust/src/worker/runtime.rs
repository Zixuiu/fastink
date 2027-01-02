//! Browser lifecycle, slot limiting, idle/RSS recycling and the render flows.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;

use super::cdp::Cdp;
use super::engine::{self, Kind, Launched};
use super::error::WorkerError;
use super::guard::{self, Counters, Guard, Origin};
use super::js;
use super::page::{header, NavResponse, Page, PageContext};
use super::page_ops;
use crate::control::{ActionResult, ErrorKind, PageRequest, PageRestore};

const PAGE_RENDERS: u32 = 4;
const RENDER_TIMEOUT: Duration = Duration::from_secs(50);

/// Per-render deadline; `FASTINK_RENDER_TIMEOUT_MS` overrides the default.
fn render_timeout() -> Duration {
    std::env::var("FASTINK_RENDER_TIMEOUT_MS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|ms| *ms > 0)
        .map(Duration::from_millis)
        .unwrap_or(RENDER_TIMEOUT)
}

pub struct Settings {
    pub fixture_port: u16,
    pub contexts: usize,
    pub idle_seconds: u64,
    pub rss_mib: u64,
    pub restart_contexts: usize,
    pub restart_seconds: u64,
    pub engine_executable: Option<PathBuf>,
    /// Benchmark/recording reference only.
    pub chromium_executable: Option<PathBuf>,
    pub engine_stealth: bool,
    pub spoof: Option<String>,
    /// Profile difficulty tier; the lightweight Turnstile self-solve runs
    /// only on the stealth tier.
    pub policy: crate::session::Policy,
    /// Persistent per-session engine storage directory. `None` keeps the
    /// private per-launch temporary store.
    pub storage_dir: Option<PathBuf>,
}

pub struct Instance {
    pub pid: u32,
    pub kind: Kind,
    cdp: Cdp,
    cdp_launched: Mutex<Option<Launched>>,
}

impl Instance {
    fn cdp(&self) -> Cdp {
        self.cdp.clone()
    }

    fn rss(&self) -> u64 {
        crate::platform::process_tree_rss(Some(self.pid)).1
    }

    async fn close(&self) {
        if let Some(launched) = self.cdp_launched.lock().await.take() {
            launched.close().await;
        }
    }

    async fn alive(&self) -> bool {
        if let Some(launched) = self.cdp_launched.lock().await.as_mut() {
            return launched.alive();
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

/// One worker slot owns one engine process: a single V8 isolate, capped by
/// the per-slot memory budget instead of sharing a process across isolates.
struct Slot {
    instance: Option<Arc<Instance>>,
    busy: bool,
    last_idle: Instant,
    launched_at: Option<Instant>,
    contexts_closed: u64,
}

impl Slot {
    fn new() -> Self {
        Self {
            instance: None,
            busy: false,
            last_idle: Instant::now(),
            launched_at: None,
            contexts_closed: 0,
        }
    }
}

struct Inner {
    slots: Vec<Slot>,
    active: usize,
    recycling: bool,
    closing: bool,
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
    pages: Mutex<HashMap<String, Arc<PageSession>>>,
    page_serial: AtomicU64,
}

/// One open interactive page session: it holds its worker slot until closed
/// so the engine capacity contract matches the render path.
struct PageSession {
    slot: usize,
    instance: Arc<Instance>,
    context: PageContext,
    page: Page,
    seed: page_ops::Seed,
    lock: Mutex<()>,
    refs: Mutex<page_ops::PageRefs>,
}

impl Runtime {
    pub fn new(settings: Settings) -> Result<Arc<Runtime>, String> {
        let (kind, executable) = if let Some(executable) = &settings.engine_executable {
            (Kind::Obscura, executable.clone())
        } else if let Some(executable) = &settings.chromium_executable {
            // Benchmark/recording reference only.
            (Kind::Chromium, executable.clone())
        } else if let Some(executable) = engine::find_chromium() {
            (Kind::Chromium, executable)
        } else {
            return Err("No fastink-engine (obscura) executable configured".into());
        };
        let slots = (0..settings.contexts.max(1)).map(|_| Slot::new()).collect();
        Ok(Arc::new(Runtime {
            settings,
            kind,
            executable,
            inner: Mutex::new(Inner {
                slots,
                active: 0,
                recycling: false,
                closing: false,
                launches: 0,
                idle_closures: 0,
                rss_closures: 0,
                restart_closures: 0,
                last_rss: None,
                peak_rss: 0,
                pools: Vec::new(),
            }),
            counters: Arc::new(Counters::default()),
            pages: Mutex::new(HashMap::new()),
            page_serial: AtomicU64::new(0),
        }))
    }

    async fn spawn_instance(&self) -> Result<Arc<Instance>, WorkerError> {
        let failure = |error: String| {
            eprintln!("Browser worker failed to launch: {error}");
            WorkerError::Failure("RuntimeError".into())
        };
        let launched = match self.kind {
            Kind::Obscura => {
                Launched::launch_obscura_in(
                    &self.executable,
                    1,
                    self.settings.engine_stealth,
                    self.settings.storage_dir.as_deref(),
                )
                .await
            }
            // Benchmark/recording reference only.
            Kind::Chromium => Launched::launch_chromium(&self.executable).await,
        }
        .map_err(failure)?;
        let cdp = launched
            .cdps
            .first()
            .cloned()
            .ok_or_else(|| failure("engine opened no CDP connection".into()))?;
        let instance = Instance {
            pid: launched.pid,
            kind: self.kind,
            cdp,
            cdp_launched: Mutex::new(Some(launched)),
        };
        Ok(Arc::new(instance))
    }

    fn sample(&self, inner: &mut Inner) {
        let mut total = 0u64;
        let mut per_slot = Vec::new();
        for slot in &inner.slots {
            let rss = slot.instance.as_ref().map_or(0, |instance| instance.rss());
            per_slot.push(rss);
            total += rss;
        }
        if total == 0 {
            inner.last_rss = None;
            return;
        }
        inner.last_rss = Some(total);
        if total > inner.peak_rss {
            inner.peak_rss = total;
        }
        if per_slot
            .iter()
            .any(|rss| *rss >= self.settings.rss_mib * 1024 * 1024)
        {
            inner.recycling = true;
        }
    }

    fn should_restart(settings: &Settings, slot: &Slot, now: Instant) -> bool {
        if slot.instance.is_none() {
            return false;
        }
        if settings.restart_contexts > 0 && slot.contexts_closed >= settings.restart_contexts as u64
        {
            return true;
        }
        settings.restart_seconds > 0
            && slot.launched_at.is_some_and(|launched| {
                now.duration_since(launched).as_secs() >= settings.restart_seconds
            })
    }

    async fn stop_slot(&self, inner: &mut Inner, index: usize) {
        let instance = inner.slots[index].instance.take();
        let slot = &mut inner.slots[index];
        slot.busy = false;
        slot.last_idle = Instant::now();
        slot.launched_at = None;
        slot.contexts_closed = 0;
        inner
            .pools
            .retain(|pool| pool.instance_pid != instance.as_ref().map(|i| i.pid));
        if let Some(instance) = instance {
            instance.close().await;
        }
        if inner.slots.iter().all(|slot| slot.instance.is_none()) {
            inner.recycling = false;
            inner.last_rss = None;
            inner.pools.clear();
        }
    }

    pub async fn acquire(self: &Arc<Self>) -> Result<(usize, Arc<Instance>), WorkerError> {
        loop {
            {
                let mut inner = self.inner.lock().await;
                if inner.closing {
                    return Err(WorkerError::Failure("RuntimeError".into()));
                }
                if !inner.recycling {
                    if let Some(index) = inner.slots.iter().position(|slot| !slot.busy) {
                        let alive = match inner.slots[index].instance.clone() {
                            Some(instance) => instance.alive().await,
                            None => true,
                        };
                        if !alive {
                            // A dead engine is replaced on the spot; other
                            // slots being busy must not turn this into 502.
                            self.stop_slot(&mut inner, index).await;
                        }
                        if inner.slots[index].instance.is_none() {
                            let instance = self.spawn_instance().await?;
                            let slot = &mut inner.slots[index];
                            slot.instance = Some(Arc::clone(&instance));
                            slot.launched_at = Some(Instant::now());
                            slot.contexts_closed = 0;
                            inner.launches += 1;
                        }
                        inner.slots[index].busy = true;
                        inner.active += 1;
                        self.sample(&mut inner);
                        let instance = Arc::clone(
                            inner.slots[index]
                                .instance
                                .as_ref()
                                .expect("instance launched"),
                        );
                        return Ok((index, instance));
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(15)).await;
        }
    }

    pub async fn release(&self, index: usize) {
        let mut inner = self.inner.lock().await;
        if let Some(slot) = inner.slots.get_mut(index) {
            slot.busy = false;
            slot.last_idle = Instant::now();
        }
        inner.active = inner.active.saturating_sub(1);
        self.sample(&mut inner);
        if inner.active > 0 {
            return;
        }
        let now = Instant::now();
        let recycling = inner.recycling;
        let mut stopped = Vec::new();
        for (index, slot) in inner.slots.iter().enumerate() {
            if slot.instance.is_none() {
                continue;
            }
            if recycling {
                stopped.push((index, true));
            } else if Self::should_restart(&self.settings, slot, now) {
                stopped.push((index, false));
            }
        }
        for (index, recycled) in stopped {
            if recycled {
                inner.rss_closures += 1;
            } else {
                inner.restart_closures += 1;
            }
            self.stop_slot(&mut inner, index).await;
        }
    }

    pub async fn monitor(self: Arc<Self>) {
        loop {
            tokio::time::sleep(Duration::from_millis(250)).await;
            let mut inner = self.inner.lock().await;
            if inner.slots.iter().all(|slot| slot.instance.is_none()) {
                continue;
            }
            self.sample(&mut inner);
            if inner.active > 0 {
                continue;
            }
            let now = Instant::now();
            let recycling = inner.recycling;
            let idle_seconds = self.settings.idle_seconds as f64;
            let mut stopped = Vec::new();
            for (index, slot) in inner.slots.iter().enumerate() {
                if slot.instance.is_none() {
                    continue;
                }
                if recycling {
                    stopped.push((index, 1));
                } else if Self::should_restart(&self.settings, slot, now) {
                    stopped.push((index, 2));
                } else if slot.last_idle.elapsed().as_secs_f64() >= idle_seconds {
                    stopped.push((index, 3));
                }
            }
            for (index, reason) in stopped {
                match reason {
                    1 => inner.rss_closures += 1,
                    2 => inner.restart_closures += 1,
                    _ => inner.idle_closures += 1,
                }
                self.stop_slot(&mut inner, index).await;
            }
        }
    }

    pub async fn stats(&self) -> Value {
        let inner = self.inner.lock().await;
        let mut map = Map::new();
        map.insert("launches".into(), json!(inner.launches));
        map.insert(
            "running".into(),
            json!(inner.slots.iter().any(|slot| slot.instance.is_some())),
        );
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
        let (index, _instance) = self.acquire().await?;
        self.release(index).await;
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
        for index in 0..inner.slots.len() {
            if inner.slots[index].instance.is_some() {
                self.stop_slot(&mut inner, index).await;
            }
        }
    }

    async fn note_closed_context(&self, index: usize) {
        let mut inner = self.inner.lock().await;
        if let Some(slot) = inner.slots.get_mut(index) {
            slot.contexts_closed += 1;
        }
    }

    pub async fn render_fixture(self: &Arc<Self>, fixture: &str) -> Result<Value, WorkerError> {
        let origin_url = format!("http://127.0.0.1:{}", self.settings.fixture_port);
        let url = format!("{origin_url}/{fixture}");
        let origin =
            Origin::parse(&origin_url).map_err(|_| WorkerError::Failure("ValueError".into()))?;
        let (index, instance) = self.acquire().await?;
        let cdp = instance.cdp();
        let outcome = tokio::time::timeout(render_timeout(), async {
            self.fixture_pool_render(&instance, index, &cdp, &url, &origin)
                .await
        })
        .await;
        self.note_closed_context(index).await;
        self.release(index).await;
        match outcome {
            Ok(result) => result,
            Err(_) => Err(WorkerError::Timeout),
        }
    }

    async fn fixture_pool_render(
        self: &Arc<Self>,
        instance: &Arc<Instance>,
        slot: usize,
        cdp: &Cdp,
        url: &str,
        origin: &Origin,
    ) -> Result<Value, WorkerError> {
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
                let context = PageContext::new(cdp).await?;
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
                let guard = guard::install(&page, origin, false, false, Arc::clone(&self.counters))
                    .await
                    .ok();
                (page, 0, guard)
            }
        };
        match fixture_snapshot(&TargetPage::cdp(page.clone()), url).await {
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

    /// Run an action script (event dispatcher + action engine + verifier +
    /// recovery) on a fresh page in a worker slot.
    pub async fn run_actions(
        self: &Arc<Self>,
        request: &ActionScriptRequest,
    ) -> Result<Value, WorkerError> {
        let (index, instance) = self.acquire().await?;
        let cdp = instance.cdp();
        let outcome = tokio::time::timeout(RENDER_TIMEOUT, async {
            let context = PageContext::new(&cdp).await?;
            let outcome = async {
                let page = context.new_page().await?;
                let handle = TargetPage::cdp(page.clone());
                let outcome = script_run(&handle, request).await;
                page.close().await;
                outcome
            }
            .await;
            context.close().await;
            outcome
        })
        .await;
        self.note_closed_context(index).await;
        self.release(index).await;
        match outcome {
            Ok(result) => result,
            Err(_) => Err(WorkerError::Timeout),
        }
    }

    pub async fn render_target(
        self: &Arc<Self>,
        request: &TargetRequest,
    ) -> Result<Value, WorkerError> {
        let origin =
            Origin::parse(&request.url).map_err(|_| WorkerError::Failure("ValueError".into()))?;
        let (index, instance) = self.acquire().await?;
        let cdp = instance.cdp();
        let outcome = tokio::time::timeout(render_timeout(), async {
            let context = PageContext::new(&cdp).await?;
            let outcome = async {
                let page = context.new_page().await?;
                let guard = guard::install(
                    &page,
                    &origin,
                    true,
                    request.allow_images,
                    Arc::clone(&self.counters),
                )
                .await
                .ok();
                let handle = TargetPage::cdp(page.clone());
                let outcome = target_render(
                    &handle,
                    request,
                    self.settings.policy.enterprise(),
                    &self.counters,
                )
                .await;
                if let Some(guard) = guard {
                    guard.stop(&page).await;
                }
                page.close().await;
                outcome
            }
            .await;
            context.close().await;
            outcome
        })
        .await;
        self.note_closed_context(index).await;
        self.release(index).await;
        match outcome {
            Ok(result) => result,
            Err(_) => Err(WorkerError::Timeout),
        }
    }

    /// Navigate a fresh page to `url` and resolve a DOM query on it through
    /// the page's own JavaScript runtime (selectors, text, `elementFromPoint`
    /// hit-testing and `getBoundingClientRect` boxes).
    pub async fn dom_query(
        self: &Arc<Self>,
        url: &str,
        query: &browser_core::LocatorQuery,
    ) -> Result<Value, WorkerError> {
        use browser_core::ElementLocator;
        let origin = Origin::parse(url).map_err(|_| WorkerError::Failure("ValueError".into()))?;
        let (index, instance) = self.acquire().await?;
        let cdp = instance.cdp();
        let outcome = tokio::time::timeout(RENDER_TIMEOUT, async {
            let context = PageContext::new(&cdp).await?;
            let outcome = async {
                let page = context.new_page().await?;
                let guard = guard::install(&page, &origin, true, false, Arc::clone(&self.counters))
                    .await
                    .ok();
                let result = async {
                    page.goto(url, Duration::from_secs(15)).await?;
                    let dom = browser_core::LiveDom::new(page_ops::PageEvaluator::new(&page));
                    dom.locate(query)
                        .await
                        .map_err(|_| WorkerError::Failure("ValueError".into()))
                }
                .await;
                if let Some(guard) = guard {
                    guard.stop(&page).await;
                }
                page.close().await;
                result
            }
            .await;
            context.close().await;
            outcome
        })
        .await;
        self.note_closed_context(index).await;
        self.release(index).await;
        match outcome {
            Ok(Ok(elements)) => Ok(json!({"count": elements.len(), "elements": elements})),
            Ok(Err(error)) => Err(error),
            Err(_) => Err(WorkerError::Timeout),
        }
    }
}

impl Runtime {
    /// One BrowserPage control step: `Open` allocates a slot and a fresh
    /// page context; every other op runs against that live page over CDP.
    pub async fn page_op(
        self: &Arc<Self>,
        session: Option<String>,
        request: PageRequest,
    ) -> Result<Value, WorkerError> {
        let action = request.action_name();
        match request {
            PageRequest::Open => Ok(json!(self.page_open().await)),
            PageRequest::Recover { url, restore } => {
                let Some(id) = session.filter(|id| !id.is_empty()) else {
                    return Ok(json!(ActionResult::failure(
                        action,
                        "session_id is required"
                    )));
                };
                Ok(json!(self.page_recover(id, url, restore).await))
            }
            other => {
                let Some(id) = session.filter(|id| !id.is_empty()) else {
                    return Ok(json!(ActionResult::failure(
                        action,
                        "session_id is required"
                    )));
                };
                let entry = self.pages.lock().await.get(&id).cloned();
                let Some(session) = entry else {
                    return Ok(json!(ActionResult::failure(
                        action,
                        format!("session `{id}` not found")
                    )));
                };
                let _serial = session.lock.lock().await;
                if matches!(&other, PageRequest::Close) {
                    self.drop_session(&id, &session).await;
                    return Ok(json!(ActionResult::success(action).with_session(&id)));
                }
                if !session.instance.alive().await {
                    self.drop_session(&id, &session).await;
                    return Ok(json!(system_failure(
                        action,
                        &id,
                        format!("browser engine for session `{id}` crashed")
                    )));
                }
                let outcome = tokio::time::timeout(
                    Duration::from_secs(150),
                    run_page_request(&session, &id, other),
                )
                .await
                .unwrap_or_else(|_| {
                    ActionResult::failure(action, "action timed out after 150s").with_session(&id)
                });
                if !outcome.ok && !session.instance.alive().await {
                    self.drop_session(&id, &session).await;
                    let reason = format!(
                        "browser engine for session `{id}` crashed: {}",
                        outcome.reason.unwrap_or_default()
                    );
                    return Ok(json!(system_failure(action, &id, reason)));
                }
                Ok(json!(outcome))
            }
        }
    }

    async fn drop_session(&self, id: &str, session: &Arc<PageSession>) {
        self.pages.lock().await.remove(id);
        session.page.close().await;
        session.context.close().await;
        self.note_closed_context(session.slot).await;
        self.release(session.slot).await;
    }

    /// Rebuild a page/context under the session id a crashed worker lost.
    async fn page_recover(
        self: &Arc<Self>,
        id: String,
        url: Option<String>,
        restore: Option<PageRestore>,
    ) -> ActionResult {
        let existing = self.pages.lock().await.remove(&id);
        if let Some(old) = existing {
            let _serial = old.lock.lock().await;
            old.page.close().await;
            old.context.close().await;
            self.note_closed_context(old.slot).await;
            self.release(old.slot).await;
        }
        let reopen = url.filter(|url| !url.is_empty()).map(|url| (url, restore));
        self.open_page(Some(id), reopen).await
    }

    async fn page_open(self: &Arc<Self>) -> ActionResult {
        self.open_page(None, None).await
    }

    /// Allocate a slot and a fresh page context. With a fixed id the session is
    /// rebuilt under the name the caller already holds (recover); an optional
    /// `(url, restore)` reopens the page and reinstates cookie/localStorage state.
    async fn open_page(
        self: &Arc<Self>,
        fixed_id: Option<String>,
        reopen: Option<(String, Option<PageRestore>)>,
    ) -> ActionResult {
        let recover = fixed_id.is_some();
        let action = if recover { "recover" } else { "open" };
        let acquired = tokio::time::timeout(Duration::from_secs(30), self.acquire()).await;
        let (slot, instance) = match acquired {
            Ok(Ok(pair)) => pair,
            Ok(Err(error)) => {
                return ActionResult::failure(action, format!("browser slot failed: {error:?}"))
            }
            Err(_) => return ActionResult::failure(action, "no free browser slot within 30s"),
        };
        let cdp = instance.cdp();
        let context = match PageContext::new(&cdp).await {
            Ok(context) => context,
            Err(error) => {
                self.release(slot).await;
                return ActionResult::failure(action, format!("page context failed: {error:?}"));
            }
        };
        let page = match context.new_page().await {
            Ok(page) => page,
            Err(error) => {
                context.close().await;
                self.note_closed_context(slot).await;
                self.release(slot).await;
                return ActionResult::failure(action, format!("new page failed: {error:?}"));
            }
        };
        let serial = self.page_serial.fetch_add(1, Ordering::Relaxed);
        let id = fixed_id.unwrap_or_else(|| format!("p-{}-{}", std::process::id(), serial + 1));
        let seed = page_ops::Seed::new(
            serial.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(17) ^ (instance.pid as u64),
        );
        let probe = page_ops::digest(&page).await;
        let refs =
            page_ops::PageRefs::new(page_ops::PageEvaluator::new(&page), id.clone(), id.clone());
        let session = Arc::new(PageSession {
            slot,
            instance: Arc::clone(&instance),
            context,
            page: page.clone(),
            seed,
            lock: Mutex::new(()),
            refs: Mutex::new(refs),
        });
        self.pages
            .lock()
            .await
            .insert(id.clone(), Arc::clone(&session));
        let mut data = json!({
            "url": probe.as_ref().map(|digest| digest.url.clone()).unwrap_or_default(),
            "title": probe.as_ref().map(|digest| digest.title.clone()).unwrap_or_default(),
            "ready_state": probe.as_ref().map(|digest| digest.ready_state.clone()).unwrap_or_default(),
            "active_sessions": self.pages.lock().await.len(),
        });
        if let Some((url, restore)) = reopen {
            if let Some(restore) = restore.as_ref() {
                restore_cookies(&page, &url, &restore.cookies).await;
            }
            let nav =
                page_ops::navigate(&page, &id, &url, Duration::from_secs(30), &session.seed).await;
            if !nav.ok {
                let reason = nav
                    .reason
                    .clone()
                    .unwrap_or_else(|| "reopen navigation failed".to_string());
                let kind = nav
                    .error_kind
                    .unwrap_or_else(|| ErrorKind::classify(&reason));
                return ActionResult::failure(action, reason)
                    .with_session(&id)
                    .with_error_kind(kind);
            }
            if let Some(restore) = restore.as_ref() {
                restore_storage(&page, &restore.local_storage).await;
            }
            data = json!({
                "url": nav.data.get("url").cloned().unwrap_or(Value::Null),
                "title": probe.as_ref().map(|digest| digest.title.clone()).unwrap_or_default(),
                "ready_state": probe.as_ref().map(|digest| digest.ready_state.clone()).unwrap_or_default(),
                "reopened": true,
                "restored_cookies": restore.as_ref().map(|r| r.cookies.len()).unwrap_or(0),
                "restored_local_storage": restore.as_ref().map(|r| r.local_storage.len()).unwrap_or(0),
                "active_sessions": self.pages.lock().await.len(),
            });
        } else if recover {
            data["reopened"] = json!(false);
        }
        ActionResult::success(action)
            .with_session(&id)
            .with_data(data)
    }
}

fn system_failure(action: &str, session: &str, reason: String) -> ActionResult {
    ActionResult::failure(action, reason)
        .with_session(session)
        .with_error_kind(ErrorKind::Crashed)
}

async fn restore_cookies(page: &Page, url: &str, pairs: &[String]) {
    let Ok(parsed) = url::Url::parse(url) else {
        return;
    };
    let origin = format!(
        "{}://{}",
        parsed.scheme(),
        parsed
            .host_str()
            .map(|host| match parsed.port() {
                Some(port) => format!("{host}:{port}"),
                None => host.to_string(),
            })
            .unwrap_or_default()
    );
    let cookies: Vec<Value> = pairs
        .iter()
        .filter_map(|pair| pair.split_once('='))
        .filter(|(name, _)| !name.trim().is_empty())
        .map(|(name, value)| json!({"name": name.trim(), "value": value.trim(), "url": origin}))
        .collect();
    if cookies.is_empty() {
        return;
    }
    let _ = page
        .cdp
        .call(
            "Network.setCookies",
            json!({"cookies": cookies}),
            Some(&page.session),
        )
        .await;
}

async fn restore_storage(page: &Page, entries: &std::collections::BTreeMap<String, String>) {
    if entries.is_empty() {
        return;
    }
    let Ok(map) = serde_json::to_string(entries) else {
        return;
    };
    let script = format!(
        r#"(() => {{
            const entries = {map};
            let count = 0;
            for (const key of Object.keys(entries)) {{
                try {{ localStorage.setItem(key, entries[key]); count += 1; }} catch (error) {{}}
            }}
            return count;
        }})()"#
    );
    let _ = page.evaluate(&script).await;
}

async fn run_page_request(session: &PageSession, id: &str, request: PageRequest) -> ActionResult {
    let page = &session.page;
    let seed = &session.seed;
    let mut dom = session.refs.lock().await;
    match request {
        PageRequest::Navigate { url, timeout_ms } => {
            let timeout = timeout_ms
                .map(|ms| Duration::from_millis(ms.clamp(50, 44_000)))
                .unwrap_or_else(|| Duration::from_secs(30));
            let result = page_ops::navigate(page, id, &url, timeout, seed).await;
            if result.ok {
                dom.on_navigation();
            }
            result
        }
        PageRequest::Snapshot => page_ops::snapshot(page, id, &mut dom).await,
        PageRequest::Click { locator } => page_ops::click(page, id, &locator, seed, &mut dom).await,
        PageRequest::Fill { locator, text } => {
            page_ops::fill(page, id, &locator, &text, seed, &mut dom).await
        }
        PageRequest::TypeText { text } => page_ops::type_text(page, id, &text, seed).await,
        PageRequest::PressKey { key } => page_ops::press_key(page, id, &key, seed).await,
        PageRequest::Scroll {
            delta_px,
            locator,
            to_bottom,
            max_steps,
            timeout_ms,
            block,
        } => {
            let options = crate::control::ScrollOptions {
                delta_px,
                locator,
                to_bottom,
                max_steps,
                timeout_ms,
                block,
            };
            page_ops::scroll_with(page, id, &options, seed, &mut dom).await
        }
        PageRequest::Wait {
            condition,
            timeout_ms,
        } => page_ops::wait(page, id, &condition, timeout_ms.unwrap_or(10_000)).await,
        PageRequest::Screenshot { full_page } => page_ops::screenshot(page, id, full_page).await,
        PageRequest::Cookies { request } => super::page_cookies::cookies(page, id, &request).await,
        PageRequest::State { action } => super::page_cookies::state(page, id, &action).await,
        PageRequest::Upload { locator, files } => {
            super::page_files::upload(page, id, &locator, &files, &mut dom).await
        }
        PageRequest::Download { locator, save_dir } => {
            super::page_files::download(page, id, &locator, save_dir.as_deref(), seed, &mut dom)
                .await
        }
        PageRequest::Open | PageRequest::Close | PageRequest::Recover { .. } => {
            ActionResult::failure("page", "unexpected operation").with_session(id)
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

/// A renderable page backed by one CDP session.
#[derive(Clone)]
pub struct TargetPage {
    page: Page,
}

impl TargetPage {
    pub fn cdp(page: Page) -> Self {
        Self { page }
    }

    pub async fn evaluate(&self, expression: &str) -> Result<Value, String> {
        self.page.evaluate(expression).await
    }

    pub async fn trace_snapshot(&self) -> Value {
        let targets = self
            .page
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
        let requests = self
            .page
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

    pub async fn goto(&self, url: &str, timeout: Duration) -> Result<NavResponse, WorkerError> {
        self.page.goto(url, timeout).await
    }

    pub async fn aria_snapshot(&self) -> Result<String, WorkerError> {
        self.page.aria_snapshot().await
    }

    pub async fn refs(&self) -> Result<Value, WorkerError> {
        self.page.refs().await
    }

    pub async fn clearance_cookie(&self) -> bool {
        self.page.clearance_cookie().await
    }

    pub async fn click_turnstile(&self) -> Value {
        self.page.click_turnstile().await
    }

    pub async fn human_click(&self, x: f64, y: f64, width: f64, height: f64, seed: u64) -> bool {
        self.page.human_click(x, y, width, height, seed).await
    }

    pub async fn human_type(&self, text: &str, seed: u64) -> bool {
        self.page.human_type(text, seed).await
    }

    pub async fn human_scroll(&self, delta: i64, seed: u64) -> bool {
        self.page.human_scroll(delta, seed).await
    }

    pub async fn close(&self) {
        self.page.close().await
    }
}

impl crate::agent::PageDriver for TargetPage {
    fn evaluate<'a>(
        &'a self,
        expression: &'a str,
    ) -> crate::browser::BoxFuture<'a, Result<Value, String>> {
        Box::pin(async move { self.page.evaluate(expression).await })
    }

    fn input<'a>(
        &'a self,
        method: &'a str,
        params: Value,
    ) -> crate::browser::BoxFuture<'a, Result<Value, String>> {
        Box::pin(async move { self.page.dispatch_input(method, params).await })
    }
}

pub struct ActionScriptRequest {
    pub url: Option<String>,
    pub steps: Vec<crate::agent::Action>,
}

async fn script_run(
    page: &TargetPage,
    request: &ActionScriptRequest,
) -> Result<Value, WorkerError> {
    if let Some(url) = &request.url {
        page.goto(url, Duration::from_secs(15)).await?;
    }
    let engine = crate::agent::ActionEngine::new(Arc::new(page.clone()));
    let report = engine.script(&request.steps).await;
    let state = page
        .evaluate(
            "({ url: String(location.href || ''), title: String(document.title || ''), \
             scroll_y: Number(window.scrollY || 0), \
             text: String(document.body ? document.body.innerText : '').slice(0, 4000) })",
        )
        .await
        .unwrap_or(Value::Null);
    let mut body = serde_json::to_value(&report).unwrap_or(Value::Null);
    body["state"] = state;
    Ok(body)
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
    [
        "cf-browser-verification",
        "just a moment",
        "turnstile",
        "captcha",
    ]
    .iter()
    .any(|marker| lowered.contains(marker))
}

fn challenged_header(headers: &std::collections::HashMap<String, String>) -> bool {
    header(headers, "cf-mitigated").is_some_and(|value| value.eq_ignore_ascii_case("challenge"))
}

async fn target_render(
    page: &TargetPage,
    request: &TargetRequest,
    stealth: bool,
    counters: &Arc<Counters>,
) -> Result<Value, WorkerError> {
    let mut response = page.goto(&request.url, Duration::from_secs(15)).await?;
    if let Some(token) = &request.token {
        inject_token(page, token).await?;
    } else if super::challenge::settle(page, stealth).await? {
        // A cf_clearance cookie landed in this session's cookie jar: rerun the
        // same request on the same profile, identity and context.
        response = page.goto(&request.url, Duration::from_secs(15)).await?;
    }
    if super::challenge::probe(page).await?.detected() || challenged_header(&response.headers) {
        return Err(WorkerError::Challenge);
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
    let has_form = prepared
        .get("form")
        .and_then(Value::as_bool)
        .unwrap_or(false);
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
    for (index, action) in actions.iter().enumerate() {
        let timeout = Duration::from_millis(action.timeout_ms.unwrap_or(5_000));
        let seed = action
            .humanize_seed
            .unwrap_or(0xFA57_1A7E_5EED_0000u64 ^ index as u64);
        let humanize = action.humanize.unwrap_or(false);
        if let Some(selector) = &action.fill {
            let value = match (&action.value, &action.value_env) {
                (Some(value), _) => value.clone(),
                (None, Some(env)) => std::env::var(env).map_err(|_| {
                    WorkerError::Access(format!("Missing environment variable {env}"))
                })?,
                (None, None) => String::new(),
            };
            wait_selector(page, selector, timeout).await?;
            if humanize {
                let focused = page
                    .evaluate(&js::focus_for_typing(selector))
                    .await
                    .map_err(|_| WorkerError::Failure("Error".into()))?;
                if focused != Value::Bool(true) || !page.human_type(&value, seed).await {
                    return Err(WorkerError::Failure("Error".into()));
                }
            } else {
                let filled = page
                    .evaluate(&js::fill(selector, &value))
                    .await
                    .map_err(|_| WorkerError::Failure("Error".into()))?;
                if filled != Value::Bool(true) {
                    return Err(WorkerError::Failure("Error".into()));
                }
            }
        } else if let Some(selector) = &action.click {
            wait_selector(page, selector, timeout).await?;
            if humanize {
                let center = page
                    .evaluate(&js::center(selector))
                    .await
                    .map_err(|_| WorkerError::Failure("Error".into()))?;
                let x = center.get("x").and_then(Value::as_f64);
                let y = center.get("y").and_then(Value::as_f64);
                let width = center.get("width").and_then(Value::as_f64).unwrap_or(24.0);
                let height = center.get("height").and_then(Value::as_f64).unwrap_or(18.0);
                let (Some(x), Some(y)) = (x, y) else {
                    return Err(WorkerError::Failure("Error".into()));
                };
                if !page.human_click(x, y, width, height, seed).await {
                    return Err(WorkerError::Failure("Error".into()));
                }
            } else {
                let clicked = page
                    .evaluate(&js::click(selector))
                    .await
                    .map_err(|_| WorkerError::Failure("Error".into()))?;
                if clicked != Value::Bool(true) {
                    return Err(WorkerError::Failure("Error".into()));
                }
            }
        } else if let Some(text) = &action.type_text {
            if !page.human_type(text, seed).await {
                return Err(WorkerError::Failure("Error".into()));
            }
        } else if let Some(delta) = action.scroll {
            if !page.human_scroll(delta, seed).await {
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
