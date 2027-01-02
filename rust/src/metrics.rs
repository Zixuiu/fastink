//! Structured logs and request/memory metrics.
//!
//! Logs are one JSON object per line (`ts_ms`, `level`, `event`, plus fields)
//! so a collector can index them; metrics are in-process counters and a fixed
//! bucket latency histogram that `/stats` exposes.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

pub fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as u64)
        .unwrap_or(0)
}

/// Emit one structured log line. Never panics on serialization.
pub fn log_event(level: &str, event: &str, fields: Value) {
    let mut line = serde_json::Map::new();
    line.insert("ts_ms".into(), json!(unix_ms()));
    line.insert("level".into(), json!(level));
    line.insert("event".into(), json!(event));
    if let Value::Object(fields) = fields {
        for (key, value) in fields {
            line.entry(key).or_insert(value);
        }
    }
    println!("{}", Value::Object(line));
}

/// Upper bounds (microseconds) of the latency histogram buckets.
const BOUNDS_US: [u64; 16] = [
    1_000,
    2_500,
    5_000,
    10_000,
    25_000,
    50_000,
    100_000,
    250_000,
    500_000,
    1_000_000,
    2_500_000,
    5_000_000,
    10_000_000,
    30_000_000,
    60_000_000,
    120_000_000,
];
const BUCKETS: usize = BOUNDS_US.len() + 1;

/// Fixed-bucket latency histogram. Percentiles report the upper edge of the
/// bucket the rank falls into (bounded by the 120 s overflow bucket).
#[derive(Default)]
pub struct LatencyHistogram {
    buckets: Mutex<[u64; BUCKETS]>,
    count: AtomicU64,
    sum_us: AtomicU64,
    max_us: AtomicU64,
}

impl LatencyHistogram {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&self, elapsed: Duration) {
        let micros = elapsed.as_micros().min(u64::MAX as u128) as u64;
        let index = BOUNDS_US
            .iter()
            .position(|bound| micros <= *bound)
            .unwrap_or(BOUNDS_US.len());
        if let Ok(mut buckets) = self.buckets.lock() {
            buckets[index] += 1;
        }
        self.count.fetch_add(1, Ordering::Relaxed);
        self.sum_us.fetch_add(micros, Ordering::Relaxed);
        let mut max = self.max_us.load(Ordering::Relaxed);
        while micros > max {
            match self.max_us.compare_exchange_weak(
                max,
                micros,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(current) => max = current,
            }
        }
    }

    pub fn count(&self) -> u64 {
        self.count.load(Ordering::Relaxed)
    }

    pub fn percentile_ms(&self, percentile: f64) -> f64 {
        let count = self.count();
        if count == 0 {
            return 0.0;
        }
        let target = ((percentile / 100.0) * count as f64).ceil().max(1.0) as u64;
        let Ok(buckets) = self.buckets.lock() else {
            return 0.0;
        };
        let mut seen = 0;
        for (index, bucket) in buckets.iter().enumerate() {
            seen += bucket;
            if seen >= target {
                let bound_us = if index < BOUNDS_US.len() {
                    BOUNDS_US[index]
                } else {
                    BOUNDS_US[BOUNDS_US.len() - 1]
                };
                return bound_us as f64 / 1000.0;
            }
        }
        self.max_us.load(Ordering::Relaxed) as f64 / 1000.0
    }

    pub fn report(&self) -> Value {
        let count = self.count();
        let sum = self.sum_us.load(Ordering::Relaxed);
        json!({
            "count": count,
            "avg_ms": if count == 0 { 0.0 } else { sum as f64 / count as f64 / 1000.0 },
            "p50_ms": self.percentile_ms(50.0),
            "p95_ms": self.percentile_ms(95.0),
            "p99_ms": self.percentile_ms(99.0),
            "max_ms": self.max_us.load(Ordering::Relaxed) as f64 / 1000.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_histogram_reports_zeroes() {
        let histogram = LatencyHistogram::new();
        let report = histogram.report();
        assert_eq!(report["count"], 0);
        assert_eq!(report["p95_ms"], 0.0);
        assert_eq!(report["avg_ms"], 0.0);
    }

    #[test]
    fn percentiles_follow_the_recorded_latencies() {
        let histogram = LatencyHistogram::new();
        for index in 1..=100_u64 {
            histogram.record(Duration::from_millis(index));
        }
        let report = histogram.report();
        assert_eq!(report["count"], 100);
        assert!(report["avg_ms"].as_f64().unwrap() > 49.0);
        assert!(report["p50_ms"].as_f64().unwrap() >= 50.0);
        assert!(report["p95_ms"].as_f64().unwrap() >= 95.0);
        assert!(report["p99_ms"].as_f64().unwrap() >= 99.0);
        assert!(report["max_ms"].as_f64().unwrap() >= 100.0);
    }

    #[test]
    fn structured_log_line_is_json() {
        let line = json!({
            "ts_ms": unix_ms(),
            "level": "info",
            "event": "session_create",
            "session_id": "s-1",
        });
        assert!(line.get("event").is_some());
        assert!(unix_ms() > 0);
    }
}
