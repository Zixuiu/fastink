//! Slot-bounded worker pool.
//!
//! Concurrency is derived from the memory budget (`slot_limit`: one slot
//! reserves 110 MiB and never exceeds the requested ceiling). Waiters queue
//! behind a bounded queue so a burst turns into backpressure (`PoolError::Busy`)
//! instead of unbounded memory growth, and the pool tracks occupancy plus the
//! idle window used to reclaim idle worker sessions.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, TryAcquireError};

use crate::session::{slot_limit, Backend};

#[derive(Clone, Debug)]
pub struct PoolConfig {
    /// Maximum concurrent leases (slots).
    pub slots: usize,
    /// Maximum waiting requests before new arrivals are rejected as busy.
    pub queue_capacity: usize,
    /// How long one waiter may queue for a slot.
    pub acquire_timeout: Duration,
    /// How long a fully idle pool may sit before idle reclamation fires.
    pub idle_timeout: Duration,
}

impl PoolConfig {
    pub fn new(slots: usize) -> Self {
        Self {
            slots: slots.max(1),
            queue_capacity: 64,
            acquire_timeout: Duration::from_secs(30),
            idle_timeout: Duration::from_secs(120),
        }
    }

    /// Size the slot ceiling from the memory budget (cgroup v2 limit or host
    /// memory) and the per-slot reservation.
    pub fn from_memory(requested: Option<usize>, memory_bytes: Option<u64>) -> Self {
        Self::new(slot_limit(requested, memory_bytes))
    }

    pub fn with_queue_capacity(mut self, queue_capacity: usize) -> Self {
        self.queue_capacity = queue_capacity;
        self
    }

    pub fn with_acquire_timeout(mut self, acquire_timeout: Duration) -> Self {
        self.acquire_timeout = acquire_timeout;
        self
    }

    pub fn with_idle_timeout(mut self, idle_timeout: Duration) -> Self {
        self.idle_timeout = idle_timeout;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoolError {
    /// The bounded wait queue is full: caller should back off.
    Busy,
    /// Waited for a slot past `acquire_timeout`.
    Timeout,
    /// The pool was closed.
    Closed,
}

impl PoolError {
    pub fn code(self) -> &'static str {
        match self {
            PoolError::Busy => "pool_busy",
            PoolError::Timeout => "pool_timeout",
            PoolError::Closed => "pool_closed",
        }
    }
}

pub struct WorkerPool {
    semaphore: Arc<Semaphore>,
    config: PoolConfig,
    waiting: AtomicUsize,
    in_use: AtomicUsize,
    peak_in_use: AtomicUsize,
    acquired: AtomicU64,
    released: AtomicU64,
    queued: AtomicU64,
    rejected_busy: AtomicU64,
    rejected_timeout: AtomicU64,
    wait_us: AtomicU64,
    idle_reclaims: AtomicU64,
    last_release: Mutex<Instant>,
}

pub struct PoolLease {
    pool: Arc<WorkerPool>,
    _permit: OwnedSemaphorePermit,
    acquired_at: Instant,
    released: bool,
}

impl PoolLease {
    pub fn held(&self) -> Duration {
        self.acquired_at.elapsed()
    }

    /// Hand the slot back explicitly; dropping the lease does the same.
    pub fn release(mut self) {
        if !self.released {
            self.released = true;
            self.pool.release();
        }
    }
}

impl Drop for PoolLease {
    fn drop(&mut self) {
        if !self.released {
            self.released = true;
            self.pool.release();
        }
    }
}

impl WorkerPool {
    pub fn new(config: PoolConfig) -> Arc<Self> {
        let slots = config.slots.max(1);
        Arc::new(Self {
            semaphore: Arc::new(Semaphore::new(slots)),
            config,
            waiting: AtomicUsize::new(0),
            in_use: AtomicUsize::new(0),
            peak_in_use: AtomicUsize::new(0),
            acquired: AtomicU64::new(0),
            released: AtomicU64::new(0),
            queued: AtomicU64::new(0),
            rejected_busy: AtomicU64::new(0),
            rejected_timeout: AtomicU64::new(0),
            wait_us: AtomicU64::new(0),
            idle_reclaims: AtomicU64::new(0),
            last_release: Mutex::new(Instant::now()),
        })
    }

    pub fn config(&self) -> &PoolConfig {
        &self.config
    }

    pub fn capacity(&self) -> usize {
        self.config.slots
    }

    /// Bytes of memory the pool's slot ceiling reserves.
    pub fn budget_bytes(&self) -> u64 {
        self.config.slots as u64 * Backend::Fastink.slot_bytes()
    }

    fn mark_used(&self) {
        self.acquired.fetch_add(1, Ordering::Relaxed);
        let now = self.in_use.fetch_add(1, Ordering::SeqCst) + 1;
        let mut peak = self.peak_in_use.load(Ordering::Relaxed);
        while now > peak {
            match self.peak_in_use.compare_exchange_weak(
                peak,
                now,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(current) => peak = current,
            }
        }
    }

    fn release(&self) {
        self.in_use.fetch_sub(1, Ordering::SeqCst);
        self.released.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut last) = self.last_release.lock() {
            *last = Instant::now();
        }
    }

    /// Take one slot. A free slot returns immediately; otherwise the caller
    /// waits in the bounded queue and is rejected with `Busy` once the queue
    /// is full, or with `Timeout` after `acquire_timeout`.
    pub async fn acquire(self: &Arc<Self>) -> Result<PoolLease, PoolError> {
        match Arc::clone(&self.semaphore).try_acquire_owned() {
            Ok(permit) => {
                self.mark_used();
                return Ok(PoolLease {
                    pool: Arc::clone(self),
                    _permit: permit,
                    acquired_at: Instant::now(),
                    released: false,
                });
            }
            Err(TryAcquireError::Closed) => return Err(PoolError::Closed),
            Err(TryAcquireError::NoPermits) => {}
        }
        let queued = self.waiting.fetch_add(1, Ordering::SeqCst) + 1;
        if queued > self.config.queue_capacity {
            self.waiting.fetch_sub(1, Ordering::SeqCst);
            self.rejected_busy.fetch_add(1, Ordering::Relaxed);
            return Err(PoolError::Busy);
        }
        self.queued.fetch_add(1, Ordering::Relaxed);
        let started = Instant::now();
        let permit = tokio::time::timeout(
            self.config.acquire_timeout,
            Arc::clone(&self.semaphore).acquire_owned(),
        )
        .await;
        self.waiting.fetch_sub(1, Ordering::SeqCst);
        match permit {
            Ok(Ok(permit)) => {
                self.wait_us
                    .fetch_add(started.elapsed().as_micros() as u64, Ordering::Relaxed);
                self.mark_used();
                Ok(PoolLease {
                    pool: Arc::clone(self),
                    _permit: permit,
                    acquired_at: Instant::now(),
                    released: false,
                })
            }
            Ok(Err(_)) => Err(PoolError::Closed),
            Err(_) => {
                self.rejected_timeout.fetch_add(1, Ordering::Relaxed);
                Err(PoolError::Timeout)
            }
        }
    }

    pub fn in_use(&self) -> usize {
        self.in_use.load(Ordering::SeqCst)
    }

    pub fn waiting(&self) -> usize {
        self.waiting.load(Ordering::SeqCst)
    }

    /// True when the pool has been completely idle for `idle_timeout`. The
    /// caller can then reclaim idle worker sessions; the window restarts so
    /// one idle period fires one reclamation.
    pub fn idle_expired(&self) -> bool {
        if self.in_use() > 0 {
            return false;
        }
        let Ok(mut last) = self.last_release.lock() else {
            return false;
        };
        if last.elapsed() >= self.config.idle_timeout {
            *last = Instant::now();
            self.idle_reclaims.fetch_add(1, Ordering::Relaxed);
            true
        } else {
            false
        }
    }

    pub fn report(&self) -> Value {
        let in_use = self.in_use();
        let queued = self.queued.load(Ordering::Relaxed);
        let avg_wait_ms = if queued == 0 {
            0.0
        } else {
            self.wait_us.load(Ordering::Relaxed) as f64 / queued as f64 / 1000.0
        };
        json!({
            "capacity": self.config.slots,
            "in_use": in_use,
            "waiting": self.waiting(),
            "peak_in_use": self.peak_in_use.load(Ordering::Relaxed),
            "occupancy": in_use as f64 / self.config.slots.max(1) as f64,
            "acquired": self.acquired.load(Ordering::Relaxed),
            "released": self.released.load(Ordering::Relaxed),
            "queued": queued,
            "queue_capacity": self.config.queue_capacity,
            "avg_wait_ms": avg_wait_ms,
            "rejected_busy": self.rejected_busy.load(Ordering::Relaxed),
            "rejected_timeout": self.rejected_timeout.load(Ordering::Relaxed),
            "idle_reclaims": self.idle_reclaims.load(Ordering::Relaxed),
            "idle_timeout_seconds": self.config.idle_timeout.as_secs(),
            "slot_bytes": Backend::Fastink.slot_bytes(),
            "budget_bytes": self.budget_bytes(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_follow_the_memory_budget() {
        let config = PoolConfig::from_memory(Some(8), Some(1024 * 1024 * 1024));
        assert_eq!(config.slots, 8);
        let config = PoolConfig::from_memory(Some(32), Some(1024 * 1024 * 1024));
        assert_eq!(config.slots, 9);
        let pool = WorkerPool::new(PoolConfig::new(3));
        assert_eq!(pool.capacity(), 3);
        assert_eq!(pool.budget_bytes(), 3 * 110 * 1024 * 1024);
    }

    #[tokio::test]
    async fn leases_cap_concurrency_and_are_returned_on_drop() {
        let pool = WorkerPool::new(PoolConfig::new(2));
        let first = pool.acquire().await.unwrap();
        let second = pool.acquire().await.unwrap();
        assert_eq!(pool.in_use(), 2);
        let third = {
            let pool = Arc::clone(&pool);
            tokio::spawn(async move { pool.acquire().await.map(|lease| lease.held()) })
        };
        drop(first);
        let lease = third.await.unwrap().unwrap();
        drop(second);
        drop(lease);
        assert_eq!(pool.in_use(), 0);
        let report = pool.report();
        assert_eq!(report["peak_in_use"], 2);
        assert_eq!(report["acquired"], 3);
        assert_eq!(report["released"], 3);
    }

    #[tokio::test]
    async fn bounded_queue_rejects_busy_and_times_out() {
        let pool = WorkerPool::new(
            PoolConfig::new(1)
                .with_queue_capacity(1)
                .with_acquire_timeout(Duration::from_millis(30)),
        );
        let held = pool.acquire().await.unwrap();
        let waiting = {
            let pool = Arc::clone(&pool);
            tokio::spawn(async move { pool.acquire().await.map(|_| ()) })
        };
        // Give the waiter a chance to enter the queue.
        tokio::time::sleep(Duration::from_millis(10)).await;
        assert_eq!(pool.waiting(), 1);
        let busy = pool.acquire().await;
        assert!(matches!(busy, Err(PoolError::Busy)));
        let timed_out = waiting.await.unwrap();
        assert!(matches!(timed_out, Err(PoolError::Timeout)));
        drop(held);
        let report = pool.report();
        assert_eq!(report["rejected_busy"], 1);
        assert_eq!(report["rejected_timeout"], 1);
        assert_eq!(report["in_use"], 0);
    }

    #[tokio::test]
    async fn waiter_gets_slot_released_by_peer() {
        let pool = WorkerPool::new(PoolConfig::new(1));
        let held = pool.acquire().await.unwrap();
        let acquiring = {
            let pool = Arc::clone(&pool);
            tokio::spawn(async move { pool.acquire().await.map(|_| true) })
        };
        tokio::time::sleep(Duration::from_millis(10)).await;
        assert_eq!(pool.waiting(), 1);
        held.release();
        assert!(acquiring.await.unwrap().unwrap());
        assert_eq!(pool.in_use(), 0);
        assert_eq!(pool.report()["queued"], 1);
    }

    #[tokio::test]
    async fn idle_window_fires_once_per_idle_period() {
        let pool = WorkerPool::new(PoolConfig::new(2).with_idle_timeout(Duration::from_millis(30)));
        assert!(!pool.idle_expired());
        let lease = pool.acquire().await.unwrap();
        assert!(!pool.idle_expired());
        drop(lease);
        tokio::time::sleep(Duration::from_millis(45)).await;
        assert!(pool.idle_expired());
        assert!(!pool.idle_expired());
        assert_eq!(pool.report()["idle_reclaims"], 1);
    }
}
