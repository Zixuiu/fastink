use std::collections::HashSet;
use std::fs;
use std::sync::Mutex;

use serde_json::{json, Value};

use crate::browser::BrowserStats;

const MIB: f64 = 1_048_576.0;

#[derive(Default)]
pub struct Stats {
    counters: Mutex<Counters>,
    memory: Mutex<Memory>,
}

#[derive(Default)]
struct Counters {
    requests: u64,
    l0: u64,
    l1: u64,
    js: u64,
    l2: u64,
    l2_attempts: u64,
    l2_unsolved: u64,
    l3: u64,
    l4: u64,
    legacy: u64,
    revalidated: u64,
    thin: u64,
    browser_requests: u64,
    browser_hits: u64,
    blocked: u64,
    failed: u64,
}

#[derive(Default)]
struct Memory {
    sum: u128,
    count: u64,
    peak: u64,
    peak_with_l4: u64,
    l4_peak: u64,
}

pub enum Event {
    Request,
    Cache,
    Http,
    Js,
    L2,
    L2Attempt,
    L2Unsolved,
    L3,
    L4,
    Legacy,
    Revalidated,
    Thin,
    BrowserRequest,
    BrowserHit,
    Blocked,
    Failed,
}

impl Stats {
    pub fn count(&self, event: Event) {
        let mut counters = self.counters.lock().unwrap();
        match event {
            Event::Request => counters.requests += 1,
            Event::Cache => counters.l0 += 1,
            Event::Http => counters.l1 += 1,
            Event::Js => counters.js += 1,
            Event::L2 => counters.l2 += 1,
            Event::L2Attempt => counters.l2_attempts += 1,
            Event::L2Unsolved => counters.l2_unsolved += 1,
            Event::L3 => counters.l3 += 1,
            Event::L4 => counters.l4 += 1,
            Event::Legacy => counters.legacy += 1,
            Event::Revalidated => {
                counters.l1 += 1;
                counters.revalidated += 1;
            }
            Event::Thin => counters.thin += 1,
            Event::BrowserRequest => counters.browser_requests += 1,
            Event::BrowserHit => counters.browser_hits += 1,
            Event::Blocked => counters.blocked += 1,
            Event::Failed => counters.failed += 1,
        }
    }

    pub fn sample_memory(&self, l4_worker: Option<u32>) {
        let (bytes, l4_bytes) = process_tree_rss(l4_worker);
        let mut memory = self.memory.lock().unwrap();
        memory.sum += bytes as u128;
        memory.count += 1;
        memory.peak = memory.peak.max(bytes);
        memory.peak_with_l4 = memory.peak_with_l4.max(bytes + l4_bytes);
        memory.l4_peak = memory.l4_peak.max(l4_bytes);
    }

    pub fn report(
        &self,
        browser: BrowserStats,
        secondary_l3: Option<BrowserStats>,
        fallback_l4: Option<BrowserStats>,
        camoufox: bool,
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
        let active_targets = browser.active_contexts()
            + secondary_l3
                .as_ref()
                .map_or(0, BrowserStats::active_contexts)
            + fallback_l4
                .as_ref()
                .map_or(0, BrowserStats::active_contexts);
        json!({
            "requests": counters.requests,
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
            "l1_5_js": counters.js,
            "l2_cfsolve": counters.l2,
            "l2": {
                "attempts": counters.l2_attempts,
                "unsolved": counters.l2_unsolved,
                "solver": l2,
            },
            "l3_engine": counters.l3,
            "l4_camoufox": counters.l4,
            "l4_ratio": ratio(counters.l4),
            "legacy_chromium_requests": counters.legacy,
            "l3_browser": secondary_l3.as_ref().or_else(|| (!camoufox).then_some(&browser)),
            "l4_browser": fallback_l4.as_ref().or_else(|| camoufox.then_some(&browser)),
            "revalidated_304": counters.revalidated,
            "thin_http_responses": counters.thin,
            "avg_rss_mb": memory.sum as f64 / memory.count.max(1) as f64 / MIB,
            "peak_rss_mb": memory.peak as f64 / MIB,
            "peak_rss_with_l4_mb": memory.peak_with_l4 as f64 / MIB,
            "l4_peak_rss_mb": memory.l4_peak as f64 / MIB,
            "active_targets": active_targets,
        })
    }
}

fn process_tree_rss(l4_worker: Option<u32>) -> (u64, u64) {
    let mut pending = vec![(std::process::id(), false)];
    let mut seen = HashSet::new();
    let mut kib = [0_u64; 2];
    while let Some((pid, parent_in_l4)) = pending.pop() {
        if !seen.insert(pid) {
            continue;
        }
        let in_l4 = parent_in_l4 || l4_worker == Some(pid);
        if let Ok(status) = fs::read_to_string(format!("/proc/{pid}/status")) {
            if let Some(value) = status.lines().find_map(|line| line.strip_prefix("VmRSS:")) {
                if let Some(amount) = value
                    .split_whitespace()
                    .next()
                    .and_then(|n| n.parse::<u64>().ok())
                {
                    kib[usize::from(in_l4)] += amount;
                }
            }
        }
        // Linux tracks children per thread. The Tokio worker that launched
        // Python need not be the process's main thread.
        if let Ok(tasks) = fs::read_dir(format!("/proc/{pid}/task")) {
            for task in tasks.flatten() {
                if let Ok(children) = fs::read_to_string(task.path().join("children")) {
                    pending.extend(
                        children
                            .split_whitespace()
                            .filter_map(|id| id.parse::<u32>().ok())
                            .map(|child| (child, in_l4)),
                    );
                }
            }
        }
    }
    (kib[0] * 1024, kib[1] * 1024)
}
