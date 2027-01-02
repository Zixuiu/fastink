use std::collections::HashMap;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex as StdMutex, MutexGuard};
use std::time::Duration;

use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::control::PageRequest;
use crate::platform::{Group, Limit};
use crate::targets::{Action, Target};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{mpsc, oneshot, Mutex, OwnedSemaphorePermit, Semaphore};
use tokio::task::JoinHandle;
use tokio::time::timeout;

pub type Reply = (StatusCode, Value);
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// A browser tier behind the service. Tests substitute a mock so the
/// degradation paths run without spawning a browser process.
pub trait Engine: Send + Sync {
    fn stats(&self) -> BrowserStats;

    fn worker_pid(&self) -> Option<u32>;

    fn render<'a>(&'a self, fixture: &'a str) -> BoxFuture<'a, Reply>;

    fn render_target<'a>(
        &'a self,
        target: &'a Target,
        token: Option<String>,
    ) -> BoxFuture<'a, Reply>;

    fn page<'a>(&'a self, _session: Option<String>, request: PageRequest) -> BoxFuture<'a, Reply> {
        let action = request.action_name();
        Box::pin(async move {
            (
                StatusCode::NOT_IMPLEMENTED,
                json!({"ok": false, "action": action, "reason": "page control unsupported by this engine"}),
            )
        })
    }

    fn warmup<'a>(&'a self) -> BoxFuture<'a, ()> {
        Box::pin(async {})
    }

    /// Locate elements on a rendered page. Backends that cannot drive a live
    /// page keep this default so existing implementations stay valid.
    fn dom_query<'a>(
        &'a self,
        url: &'a str,
        query: &'a browser_core::LocatorQuery,
    ) -> BoxFuture<'a, Reply> {
        let _ = (url, query);
        Box::pin(async {
            (
                StatusCode::NOT_IMPLEMENTED,
                json!({"error": "dom_query is not supported by this backend"}),
            )
        })
    }

    fn shutdown<'a>(&'a self) -> BoxFuture<'a, ()>;

    /// Retire the session: stop accepting new work, let in-flight jobs finish
    /// (bounded), then shut the worker down.
    fn retire<'a>(&'a self) -> BoxFuture<'a, ()> {
        self.shutdown()
    }

    /// True once retirement started; new work must go to a fresh session.
    fn is_retiring(&self) -> bool {
        false
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct BrowserStats {
    #[serde(default)]
    engine: String,
    launches: u64,
    running: bool,
    active_contexts: u64,
    process_tree_rss_bytes: Option<u64>,
    peak_rss_bytes: u64,
    idle_closures: u64,
    rss_closures: u64,
    #[serde(default)]
    restart_closures: u64,
    #[serde(default)]
    cgroup_oom_kills: u64,
    #[serde(default)]
    context_limit: usize,
    #[serde(default)]
    memory_max_bytes: Option<u64>,
    #[serde(default)]
    blocked_images: u64,
    #[serde(default)]
    blocked_media: u64,
    #[serde(default)]
    blocked_fonts: u64,
    #[serde(default)]
    blocked_trackers: u64,
    #[serde(default)]
    blocked_websockets: u64,
    #[serde(default)]
    blocked_binary: u64,
    #[serde(default)]
    blocked_external: u64,
    #[serde(default)]
    blocked_redirect: u64,
}

impl BrowserStats {
    fn append_history(&mut self, previous: &Self) {
        self.launches += previous.launches;
        self.idle_closures += previous.idle_closures;
        self.rss_closures += previous.rss_closures;
        self.restart_closures += previous.restart_closures;
        self.cgroup_oom_kills += previous.cgroup_oom_kills;
        self.blocked_images += previous.blocked_images;
        self.blocked_media += previous.blocked_media;
        self.blocked_fonts += previous.blocked_fonts;
        self.blocked_trackers += previous.blocked_trackers;
        self.blocked_websockets += previous.blocked_websockets;
        self.blocked_binary += previous.blocked_binary;
        self.blocked_external += previous.blocked_external;
        self.blocked_redirect += previous.blocked_redirect;
        self.engine.clone_from(&previous.engine);
        self.context_limit = previous.context_limit;
        self.memory_max_bytes = previous.memory_max_bytes;
        self.peak_rss_bytes = self.peak_rss_bytes.max(previous.peak_rss_bytes);
    }

    pub fn active_contexts(&self) -> u64 {
        self.active_contexts
    }
}

#[derive(Clone)]
pub struct Config {
    pub fixture_port: u16,
    pub engine_executable: Option<PathBuf>,
    pub contexts: usize,
    pub idle_seconds: u64,
    pub worker_idle_seconds: u64,
    pub rss_mib: u64,
    pub restart_contexts: usize,
    pub restart_seconds: u64,
    pub reference: bool,
    pub engine_stealth: bool,
    /// Profile difficulty tier handed to the worker; the lightweight
    /// Turnstile self-solve runs only on the stealth tier.
    pub policy: crate::session::Policy,
    pub spoof: Option<String>,
    pub cgroup: Option<Limit>,
    pub chromium_executable: Option<PathBuf>,
    pub identity: Option<crate::session::Identity>,
    pub proxy: Option<String>,
    /// Persistent engine storage directory for this session's worker.
    pub storage_dir: Option<PathBuf>,
}

pub struct Browser {
    config: Config,
    worker: Mutex<Option<Worker>>,
    worker_pid: Arc<StdMutex<Option<u32>>>,
    stats: Arc<StdMutex<BrowserStats>>,
    slots: Arc<Semaphore>,
    retiring: AtomicBool,
}

/// Upper bound a retiring session waits for its in-flight jobs to finish
/// before the worker is torn down anyway.
const RETIRE_GRACE: Duration = Duration::from_secs(55);

struct Worker {
    input: mpsc::Sender<Job>,
    task: JoinHandle<()>,
}

struct Job {
    target: JobTarget,
    response: PendingReply,
}

struct PendingReply {
    reply: oneshot::Sender<Reply>,
    _slot: OwnedSemaphorePermit,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum JobTarget {
    Warmup,
    Fixture {
        fixture: String,
    },
    Target {
        url: String,
        main_selector: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        token: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        actions: Option<Vec<Action>>,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        allow_images: bool,
    },
    Page {
        #[serde(skip_serializing_if = "Option::is_none")]
        session: Option<String>,
        #[serde(flatten)]
        request: PageRequest,
    },
    DomQuery {
        url: String,
        query: browser_core::LocatorQuery,
    },
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Message {
    Render {
        id: u64,
        status: u16,
        body: Value,
        stats: Option<BrowserStats>,
    },
    Stats {
        stats: BrowserStats,
    },
}

impl Browser {
    pub fn new(config: Config) -> Self {
        // "chromium" here is the benchmark/recording reference only.
        let engine = if config.engine_executable.is_some() {
            "fastink-engine"
        } else {
            "chromium-bench-reference"
        };
        let stats = BrowserStats {
            engine: engine.into(),
            context_limit: config.contexts,
            memory_max_bytes: config.cgroup.as_ref().map(|limit| limit.bytes),
            ..BrowserStats::default()
        };
        Self {
            slots: Arc::new(Semaphore::new(config.contexts.max(1))),
            config,
            worker: Mutex::new(None),
            worker_pid: Arc::new(StdMutex::new(None)),
            stats: Arc::new(StdMutex::new(stats)),
            retiring: AtomicBool::new(false),
        }
    }

    pub fn retiring(&self) -> bool {
        self.retiring.load(Ordering::SeqCst)
    }

    pub fn obscura(&self) -> bool {
        self.config.engine_executable.is_some()
    }

    pub fn stats(&self) -> BrowserStats {
        self.stats.lock().unwrap().clone()
    }

    fn pid_guard(&self) -> MutexGuard<'_, Option<u32>> {
        self.worker_pid.lock().unwrap()
    }

    pub async fn render(&self, fixture: &str) -> Reply {
        self.submit(JobTarget::Fixture {
            fixture: fixture.to_owned(),
        })
        .await
    }

    pub async fn warmup(&self) -> bool {
        let reply = timeout(Duration::from_secs(45), self.submit(JobTarget::Warmup))
            .await
            .unwrap_or((StatusCode::GATEWAY_TIMEOUT, json!({})));
        reply.0 == StatusCode::OK
    }

    pub async fn render_target(&self, target: &Target) -> Reply {
        self.render_target_with_token(target, None).await
    }

    pub async fn render_target_with_token(&self, target: &Target, token: Option<String>) -> Reply {
        let job = JobTarget::Target {
            url: target.url.to_string(),
            main_selector: target.main_selector.clone(),
            token,
            actions: target.actions.clone(),
            allow_images: target.allow_images,
        };
        timeout(Duration::from_secs(52), self.submit(job))
            .await
            .unwrap_or_else(|_| {
                (
                    StatusCode::GATEWAY_TIMEOUT,
                    json!({"error": "Render timed out"}),
                )
            })
    }

    pub async fn page(&self, session: Option<String>, request: PageRequest) -> Reply {
        let job = JobTarget::Page { session, request };
        timeout(Duration::from_secs(70), self.submit(job))
            .await
            .unwrap_or_else(|_| {
                (
                    StatusCode::GATEWAY_TIMEOUT,
                    json!({"error": "Page action timed out"}),
                )
            })
    }

    pub async fn dom_query(&self, url: &str, query: &browser_core::LocatorQuery) -> Reply {
        let job = JobTarget::DomQuery {
            url: url.to_owned(),
            query: query.clone(),
        };
        timeout(Duration::from_secs(35), self.submit(job))
            .await
            .unwrap_or_else(|_| {
                (
                    StatusCode::GATEWAY_TIMEOUT,
                    json!({"error": "DOM query timed out"}),
                )
            })
    }

    async fn submit(&self, target: JobTarget) -> Reply {
        if self.retiring() {
            return retired();
        }
        let Ok(slot) = self.slots.clone().acquire_owned().await else {
            return unavailable();
        };
        if self.retiring() {
            return retired();
        }
        let input = {
            let mut worker = self.worker.lock().await;
            if worker
                .as_ref()
                .is_none_or(|worker| worker.input.is_closed())
            {
                if let Some(previous) = worker.take() {
                    let _ = previous.task.await;
                }
                match self.start() {
                    Ok(new_worker) => *worker = Some(new_worker),
                    Err(error) => {
                        eprintln!("Browser worker failed to start: {error}");
                        return unavailable();
                    }
                }
            }
            worker.as_ref().unwrap().input.clone()
        };
        let (reply, response) = oneshot::channel();
        if input
            .send(Job {
                target,
                response: PendingReply { reply, _slot: slot },
            })
            .await
            .is_err()
        {
            return worker_crashed();
        }
        response.await.unwrap_or_else(|_| worker_crashed())
    }

    fn start(&self) -> std::io::Result<Worker> {
        let config = &self.config;
        let mut command = Command::new(std::env::current_exe()?);
        command.arg("worker");
        command
            .arg("--fixture-port")
            .arg(config.fixture_port.to_string())
            .arg("--contexts")
            .arg(config.contexts.to_string())
            .arg("--idle-seconds")
            .arg(config.idle_seconds.to_string())
            .arg("--worker-idle-seconds")
            .arg(config.worker_idle_seconds.to_string())
            .arg("--rss-mib")
            .arg(config.rss_mib.to_string())
            .arg("--restart-contexts")
            .arg(config.restart_contexts.to_string())
            .arg("--restart-seconds")
            .arg(config.restart_seconds.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true);
        if let Some(executable) = &config.engine_executable {
            command.arg("--engine-executable").arg(executable);
        }
        if let Some(executable) = &config.chromium_executable {
            command.arg("--chromium-executable").arg(executable);
        }
        if config.engine_stealth {
            command.arg("--engine-stealth");
        }
        command.arg("--policy").arg(config.policy.as_str());
        if let Some(spoof) = &config.spoof {
            command.arg("--spoof").arg(spoof);
        }
        if let Some(identity) = &config.identity {
            let override_json = identity.worker_override().to_string();
            command.env("FASTINK_IDENTITY", override_json);
            command.env("FASTINK_IDENTITY_SEED", identity.seed.to_string());
            command.env("OBSCURA_FINGERPRINT_SEED", identity.seed.to_string());
            // The engine installs the same profile as native V8 getters
            // (navigator / screen / window / Intl), so the page reads one
            // device description instead of a JS spoof layer.
            command.env("FASTINK_DEVICE_PROFILE", identity.device_profile_json());
            command.env("TZ", &identity.timezone);
        }
        if let Some(storage) = &config.storage_dir {
            command.arg("--storage-dir").arg(storage);
        }
        if let Some(proxy) = &config.proxy {
            command.env("FASTINK_PROXY", proxy);
            command.env("HTTP_PROXY", proxy);
            command.env("HTTPS_PROXY", proxy);
            command.env("ALL_PROXY", proxy);
            command.env("http_proxy", proxy);
            command.env("https_proxy", proxy);
        }
        let group = config.cgroup.as_ref().map(Group::create).transpose()?;
        if let Some(group) = &group {
            group.attach_command(&mut command)?;
        }
        // Publish the worker PID under the same lock used by the RSS sampler.
        // A sample concurrent with spawn can then attribute the entire branch.
        let child = {
            let mut worker_pid = self.pid_guard();
            let child = command.spawn()?;
            if let Some(group) = &group {
                group.attach_child(&child)?;
            }
            *worker_pid = child.id();
            child
        };
        let (input, pending) = mpsc::channel(config.contexts);
        let stats = Arc::clone(&self.stats);
        let worker_pid = Arc::clone(&self.worker_pid);
        let task = tokio::spawn(async move {
            run_worker(child, pending, stats, group).await;
            *worker_pid.lock().unwrap() = None;
        });
        Ok(Worker { input, task })
    }

    /// Stop accepting new jobs, wait until every in-flight job released its
    /// slot (bounded by `RETIRE_GRACE`), then shut the worker down. A request
    /// whose 409 burns the session therefore no longer kills the renders that
    /// share the session.
    pub async fn retire(&self) {
        if self.retiring.swap(true, Ordering::SeqCst) {
            return;
        }
        let permits = self.config.contexts.max(1) as u32;
        if timeout(RETIRE_GRACE, self.slots.clone().acquire_many_owned(permits))
            .await
            .is_err()
        {
            eprintln!("Browser retire grace expired with in-flight jobs");
        }
        self.shutdown().await;
    }

    pub async fn shutdown(&self) {
        if let Some(Worker { input, task }) = self.worker.lock().await.take() {
            drop(input);
            let _ = task.await;
        }
    }
}

impl Engine for Browser {
    fn stats(&self) -> BrowserStats {
        Browser::stats(self)
    }

    fn worker_pid(&self) -> Option<u32> {
        *self.pid_guard()
    }

    fn render<'a>(&'a self, fixture: &'a str) -> BoxFuture<'a, Reply> {
        Box::pin(async move { Browser::render(self, fixture).await })
    }

    fn render_target<'a>(
        &'a self,
        target: &'a Target,
        token: Option<String>,
    ) -> BoxFuture<'a, Reply> {
        Box::pin(async move { Browser::render_target_with_token(self, target, token).await })
    }

    fn warmup<'a>(&'a self) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            Browser::warmup(self).await;
        })
    }

    fn page<'a>(&'a self, session: Option<String>, request: PageRequest) -> BoxFuture<'a, Reply> {
        Box::pin(async move { Browser::page(self, session, request).await })
    }

    fn dom_query<'a>(
        &'a self,
        url: &'a str,
        query: &'a browser_core::LocatorQuery,
    ) -> BoxFuture<'a, Reply> {
        Box::pin(async move { Browser::dom_query(self, url, query).await })
    }

    fn shutdown<'a>(&'a self) -> BoxFuture<'a, ()> {
        Box::pin(async move { Browser::shutdown(self).await })
    }

    fn retire<'a>(&'a self) -> BoxFuture<'a, ()> {
        Box::pin(async move { Browser::retire(self).await })
    }

    fn is_retiring(&self) -> bool {
        Browser::retiring(self)
    }
}

fn unavailable() -> Reply {
    (StatusCode::BAD_GATEWAY, json!({"error": "RuntimeError"}))
}

fn retired() -> Reply {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        json!({"error": "SessionRetired"}),
    )
}

fn worker_crashed() -> Reply {
    (StatusCode::BAD_GATEWAY, json!({"error": "WorkerCrashed"}))
}

async fn run_worker(
    mut child: Child,
    mut pending: mpsc::Receiver<Job>,
    stats: Arc<StdMutex<BrowserStats>>,
    group: Option<Group>,
) {
    let mut input = child.stdin.take().expect("piped browser worker stdin");
    let mut output =
        BufReader::new(child.stdout.take().expect("piped browser worker stdout")).lines();
    let mut next_id = 0_u64;
    let mut replies: HashMap<u64, PendingReply> = HashMap::new();
    let history = stats.lock().unwrap().clone();
    let mut reap = tokio::time::interval(Duration::from_millis(250));
    loop {
        tokio::select! {
            _ = reap.tick() => {
                // A caller that timed out drops its receiver: release the slot
                // it occupied instead of holding it until the engine replies.
                replies.retain(|_, reply| !reply.reply.is_closed());
            }
            job = pending.recv() => {
                let Some(job) = job else { break };
                if job.response.reply.is_closed() {
                    continue;
                }
                next_id += 1;
                let line = json!({
                    "id": next_id,
                    "target": job.target,
                })
                .to_string()
                    + "\n";
                if input.write_all(line.as_bytes()).await.is_err() {
                    break;
                }
                replies.insert(next_id, job.response);
            }
            line = output.next_line() => {
                let Ok(Some(line)) = line else { break };
                match serde_json::from_str(&line) {
                    Ok(Message::Stats { stats: mut sample }) => {
                        sample.append_history(&history);
                        *stats.lock().unwrap() = sample;
                    }
                    Ok(Message::Render { id, status, body, stats: sample }) => {
                        if let Some(mut sample) = sample {
                            sample.append_history(&history);
                            *stats.lock().unwrap() = sample;
                        }
                        if let Some(reply) = replies.remove(&id) {
                            let status = StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_GATEWAY);
                            let _ = reply.reply.send((status, body));
                        }
                    }
                    Err(error) => {
                        eprintln!("Invalid browser worker response: {error}");
                        break;
                    }
                }
            }
        }
    }
    // Every job still in flight lost its worker: answer it with an explicit
    // crash marker so the service can classify it (Crashed) and retry.
    for (_, reply) in replies.drain() {
        let _ = reply.reply.send(worker_crashed());
    }
    {
        let mut latest = stats.lock().unwrap();
        latest.running = false;
        latest.active_contexts = 0;
        latest.process_tree_rss_bytes = None;
    }
    pending.close();
    drop(input);
    // Continue draining stdout while Python closes the driver and any browser.
    let drain = async { while let Ok(Some(_)) = output.next_line().await {} };
    if timeout(Duration::from_secs(32), async {
        tokio::join!(child.wait(), drain)
    })
    .await
    .is_err()
    {
        let _ = child.kill().await;
    }
    if let Some(group) = group {
        stats.lock().unwrap().cgroup_oom_kills += group.oom_kills();
        drop(group);
    }
    drop(replies);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn timed_out_job_releases_its_slot() {
        let mut command = Command::new("sh");
        command
            .arg("-c")
            .arg("cat > /dev/null")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true);
        let child = command.spawn().expect("spawn silent worker");
        let (pending, receiver) = mpsc::channel::<Job>(4);
        let stats = Arc::new(StdMutex::new(BrowserStats::default()));
        let task = tokio::spawn(run_worker(child, receiver, stats, None));
        let slots = Arc::new(Semaphore::new(1));
        let permit = slots.clone().acquire_owned().await.unwrap();
        assert_eq!(slots.available_permits(), 0);
        let (reply, response) = oneshot::channel();
        pending
            .send(Job {
                target: JobTarget::Warmup,
                response: PendingReply {
                    reply,
                    _slot: permit,
                },
            })
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(slots.available_permits(), 0, "in-flight job holds its slot");
        drop(response);
        tokio::time::sleep(Duration::from_millis(700)).await;
        assert_eq!(
            slots.available_permits(),
            1,
            "timed-out job must release its slot before the engine answers"
        );
        drop(pending);
        let _ = timeout(Duration::from_secs(5), task).await;
    }
}
