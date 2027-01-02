//! In-process native render backend for fastink-engine.
//!
//! Renders pages through `browser_oxide` inside the fastink-engine process
//! itself: no browser child process, no CDP socket, no external binary. The
//! session's `device_profile::DeviceProfile` is mapped directly onto
//! browser_oxide's `StealthProfile`, so identity, screen, locale, GPU and
//! canvas/audio seeds come from the same single source of truth as the rest
//! of the service.

pub mod profile;

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use browser_oxide::{ChallengeVerdict, Page};
use device_profile::DeviceProfile;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::{mpsc, oneshot, OwnedSemaphorePermit, Semaphore};

const RENDER_TIMEOUT: Duration = Duration::from_secs(50);

pub struct NativeConfig {
    pub contexts: usize,
}

#[derive(Default)]
pub struct NativeStats {
    pub launches: u64,
    pub running: bool,
    pub active_contexts: u64,
    pub process_tree_rss_bytes: Option<u64>,
    pub peak_rss_bytes: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RenderRequest {
    pub url: String,
    #[serde(default)]
    pub main_selector: Option<String>,
    #[serde(default)]
    pub trace: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RenderReply {
    pub status: u16,
    pub body: serde_json::Value,
}

impl RenderReply {
    fn error(status: u16, name: &str) -> Self {
        Self {
            status,
            body: serde_json::json!({"error": name}),
        }
    }
}

struct Job {
    request: RenderRequest,
    reply: oneshot::Sender<RenderReply>,
    _slot: OwnedSemaphorePermit,
}

struct Counters {
    launches: AtomicU64,
    active: AtomicU64,
    peak_rss: AtomicU64,
}

pub struct NativeBackend {
    senders: Mutex<Vec<Option<mpsc::UnboundedSender<Job>>>>,
    local: tokio::sync::Mutex<()>,
    next: AtomicUsize,
    slots: Arc<Semaphore>,
    profile: browser_oxide::stealth::StealthProfile,
    counters: Arc<Counters>,
    handles: Mutex<Vec<std::thread::JoinHandle<()>>>,
}

impl NativeBackend {
    pub fn new(
        config: NativeConfig,
        device: &DeviceProfile,
        proxy: Option<&str>,
    ) -> Result<Self, String> {
        let contexts = config.contexts.max(1);
        let profile = profile::stealth_profile(device, proxy);
        let slots = Arc::new(Semaphore::new(contexts));
        let counters = Arc::new(Counters {
            launches: AtomicU64::new(0),
            active: AtomicU64::new(0),
            peak_rss: AtomicU64::new(0),
        });
        let mut senders = Vec::with_capacity(contexts);
        let mut handles = Vec::with_capacity(contexts);
        for index in 0..contexts {
            let (tx, rx) = mpsc::unbounded_channel::<Job>();
            let profile = profile.clone();
            let counters = Arc::clone(&counters);
            let handle = std::thread::Builder::new()
                .name(format!("fastink-native-{index}"))
                .spawn(move || worker_loop(rx, profile, counters))
                .map_err(|error| format!("cannot spawn native render thread: {error}"))?;
            senders.push(Some(tx));
            handles.push(handle);
        }
        Ok(Self {
            senders: Mutex::new(senders),
            local: tokio::sync::Mutex::new(()),
            next: AtomicUsize::new(0),
            slots,
            profile,
            counters,
            handles: Mutex::new(handles),
        })
    }

    pub fn profile(&self) -> &browser_oxide::stealth::StealthProfile {
        &self.profile
    }

    pub async fn render(&self, request: RenderRequest) -> RenderReply {
        let Ok(slot) = self.slots.clone().acquire_owned().await else {
            return RenderReply::error(502, "RuntimeError");
        };
        let sender = {
            let guard = self.senders.lock().unwrap();
            let count = guard.len();
            if count == 0 {
                return RenderReply::error(502, "RuntimeError");
            }
            let index = self.next.fetch_add(1, Ordering::Relaxed) % count;
            guard[index].clone()
        };
        let Some(sender) = sender else {
            return RenderReply::error(502, "RuntimeError");
        };
        let (reply, response) = oneshot::channel();
        let job = Job {
            request,
            reply,
            _slot: slot,
        };
        if sender.send(job).is_err() {
            return RenderReply::error(502, "RuntimeError");
        }
        response.await.unwrap_or_else(|_| RenderReply::error(502, "RuntimeError"))
    }

    pub async fn warmup(&self) {
        // Threads are already idle; nothing external to launch.
        let _guard = self.local.lock().await;
    }

    pub fn stats(&self) -> NativeStats {
        let rss = self_rss_bytes();
        let peak = self
            .counters
            .peak_rss
            .fetch_max(rss, Ordering::Relaxed)
            .max(rss);
        NativeStats {
            launches: self.counters.launches.load(Ordering::Relaxed),
            running: true,
            active_contexts: self.counters.active.load(Ordering::Relaxed),
            process_tree_rss_bytes: Some(rss),
            peak_rss_bytes: peak,
        }
    }

    pub async fn shutdown(&self) {
        // Dropping the senders closes every worker channel; threads exit on
        // the next recv() and are joined off the async executor.
        {
            let mut guard = self.senders.lock().unwrap();
            for sender in guard.iter_mut() {
                sender.take();
            }
        }
        let handles = {
            let mut guard = self.handles.lock().unwrap();
            std::mem::take(&mut *guard)
        };
        if !handles.is_empty() {
            let join = tokio::task::spawn_blocking(move || {
                for handle in handles {
                    let _ = handle.join();
                }
            });
            let _ = join.await;
        }
    }
}

fn self_rss_bytes() -> u64 {
    let Ok(text) = std::fs::read_to_string("/proc/self/statm") else {
        return 0;
    };
    let pages: u64 = text
        .split_whitespace()
        .nth(1)
        .and_then(|field| field.parse().ok())
        .unwrap_or(0);
    pages * 4096
}

fn worker_loop(
    mut receiver: mpsc::UnboundedReceiver<Job>,
    profile: browser_oxide::stealth::StealthProfile,
    counters: Arc<Counters>,
) {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return;
    };
    let local = tokio::task::LocalSet::new();
    local.block_on(&runtime, async move {
        while let Some(job) = receiver.recv().await {
            counters.launches.fetch_add(1, Ordering::Relaxed);
            counters.active.fetch_add(1, Ordering::Relaxed);
            let result = tokio::time::timeout(
                RENDER_TIMEOUT,
                render_job(job.request, &profile),
            )
            .await
            .unwrap_or_else(|_| RenderReply::error(504, "Render timed out"));
            let rss = self_rss_bytes();
            counters.peak_rss.fetch_max(rss, Ordering::Relaxed);
            counters.active.fetch_sub(1, Ordering::Relaxed);
            let _ = job.reply.send(result);
        }
    });
}

async fn render_job(
    request: RenderRequest,
    profile: &browser_oxide::stealth::StealthProfile,
) -> RenderReply {
    let mut page = match Page::navigate(&request.url, profile.clone(), 5).await {
        Ok(page) => page,
        Err(error) => {
            let _ = error;
            return RenderReply::error(502, "ValueError");
        }
    };
    let verdict = page.challenge_verdict();
    if matches!(verdict, ChallengeVerdict::EdgeBlock | ChallengeVerdict::SensorFail | ChallengeVerdict::ChallengeIncomplete) {
        return RenderReply {
            status: 409,
            body: serde_json::json!({
                "error": "CHALLENGE_DETECTED",
                "challenge_detected": true,
            }),
        };
    }
    let snapshot = page.text_content();
    if snapshot.trim().is_empty() {
        return RenderReply::error(502, "ValueError");
    }
    let main_sha256 = request.main_selector.as_deref().and_then(|selector| {
        page.text_of(selector).map(|text| {
            let normalized = normalize(&text);
            let digest = Sha256::digest(normalized.as_bytes());
            digest.iter().map(|byte| format!("{byte:02x}")).collect::<String>()
        })
    });
    let mut body = serde_json::json!({
        "snapshot": snapshot,
        "refs": {},
        "main_sha256": main_sha256,
    });
    if request.trace {
        body["trace"] = serde_json::json!({
            "targets": [{"target_id": "native", "type": "page", "url": page.url()}],
            "requests": [],
        });
    }
    RenderReply { status: 200, body }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_threads_start_and_stats_report_running() {
        let dp = DeviceProfile::from_seed(11, Some("linux")).expect("device profile");
        let backend = NativeBackend::new(NativeConfig { contexts: 2 }, &dp, None).expect("backend");
        let stats = backend.stats();
        assert!(stats.running);
        assert!(stats.process_tree_rss_bytes.unwrap_or(0) > 0);
    }
}
