use std::sync::Mutex;
use std::time::Duration;

use serde_json::{json, Value};

use crate::browser::BrowserStats;
use crate::metrics::LatencyHistogram;
use crate::platform::{process_tree_pss, process_tree_rss};
use crate::session::Backend;

const MIB: f64 = 1_048_576.0;

#[derive(Default)]
pub struct Stats {
    counters: Mutex<Counters>,
    memory: Mutex<Memory>,
    latency: LatencyHistogram,
}

#[derive(Default)]
struct Counters {
    requests: u64,
    l0: u64,
    l1: u64,
    extract: u64,
    l2: u64,
    l2_attempts: u64,
    l2_unsolved: u64,
    obscura: u64,
    revalidated: u64,
    thin: u64,
    browser_requests: u64,
    browser_hits: u64,
    blocked: u64,
    failed: u64,
    backoffs: u64,
    overloaded: u64,
}

#[derive(Default)]
struct Memory {
    sum: u128,
    count: u64,
    peak: u64,
    peak_with_backend: u64,
    backend_peak: u64,
    pss_sum: u128,
    pss_peak: u64,
}

pub enum Event {
    Request,
    Cache,
    Http,
    Extract,
    L2,
    L2Attempt,
    L2Unsolved,
    Revalidated,
    Thin,
    BrowserRequest,
    BrowserHit,
    Blocked,
    Failed,
    Backoff,
    Overloaded,
}

impl Stats {
    pub fn count(&self, event: Event) {
        let mut counters = self.counters.lock().unwrap();
        match event {
            Event::Request => counters.requests += 1,
            Event::Cache => counters.l0 += 1,
            Event::Http => counters.l1 += 1,
            Event::Extract => counters.extract += 1,
            Event::L2 => counters.l2 += 1,
            Event::L2Attempt => counters.l2_attempts += 1,
            Event::L2Unsolved => counters.l2_unsolved += 1,
            Event::Revalidated => {
                counters.l1 += 1;
                counters.revalidated += 1;
            }
            Event::Thin => counters.thin += 1,
            Event::BrowserRequest => counters.browser_requests += 1,
            Event::BrowserHit => counters.browser_hits += 1,
            Event::Blocked => counters.blocked += 1,
            Event::Failed => counters.failed += 1,
            Event::Backoff => counters.backoffs += 1,
            Event::Overloaded => counters.overloaded += 1,
        }
    }

    /// Record one completed request latency.
    pub fn record_latency(&self, elapsed: Duration) {
        self.latency.record(elapsed);
    }

    pub fn count_backend(&self, backend: Backend) {
        let mut counters = self.counters.lock().unwrap();
        match backend {
            Backend::Fastink => counters.obscura += 1,
        }
    }

    pub fn sample_memory(&self, backend_worker: Option<u32>) {
        let (bytes, backend_bytes) = process_tree_rss(backend_worker);
        let pss = process_tree_pss(backend_worker);
        let mut memory = self.memory.lock().unwrap();
        memory.sum += bytes as u128;
        memory.count += 1;
        memory.peak = memory.peak.max(bytes);
        memory.peak_with_backend = memory.peak_with_backend.max(bytes + backend_bytes);
        memory.backend_peak = memory.backend_peak.max(backend_bytes);
        memory.pss_sum += pss as u128;
        memory.pss_peak = memory.pss_peak.max(pss);
    }

    pub fn report(
        &self,
        browser: BrowserStats,
        backend: Backend,
        session: Value,
        l2: Option<Value>,
    ) -> Value {
        let counters = self.counters.lock().unwrap();
        let memory = self.memory.lock().unwrap();
        let ratio = |count| {
            if counters.requests == 0 {
                0.0
            } else {
                count as f64 / counters.requests as f64
            }
        };
        json!({
            "requests": counters.requests,
            "backend": backend.as_str(),
            "session": session,
            "http_hits": counters.l1,
            "browser_requests": counters.browser_requests,
            "browser_hits": counters.browser_hits,
            "blocked": counters.blocked,
            "failed": counters.failed,
            "http_hit_rate": ratio(counters.l1),
            "browser_share": ratio(counters.browser_requests),
            "browser": browser,
            "l0_cache": counters.l0,
            "l1_http": counters.l1,
            "static_extract": counters.extract,
            "l2_cfsolve": counters.l2,
            "l2": {
                "attempts": counters.l2_attempts,
                "unsolved": counters.l2_unsolved,
                "solver": l2,
            },
            "engine_renders": counters.obscura,
            "revalidated_304": counters.revalidated,
            "thin_http_responses": counters.thin,
            "avg_rss_mb": memory.sum as f64 / memory.count.max(1) as f64 / MIB,
            "peak_rss_mb": memory.peak as f64 / MIB,
            "peak_rss_with_backend_mb": memory.peak_with_backend as f64 / MIB,
            "backend_peak_rss_mb": memory.backend_peak as f64 / MIB,
            "avg_pss_mb": memory.pss_sum as f64 / memory.count.max(1) as f64 / MIB,
            "peak_pss_mb": memory.pss_peak as f64 / MIB,
            "latency_ms": self.latency.report(),
            "backoffs": counters.backoffs,
            "overloaded": counters.overloaded,
            "active_targets": browser.active_contexts(),
        })
    }
}
