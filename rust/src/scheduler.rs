//! Priority + fair task scheduler with timeouts and cooperative cancellation.
//!
//! Requests are queued per tenant (the session key). The dispatcher admits at
//! most `concurrency` running tasks, picks the highest priority available,
//! and rotates between tenants inside one priority level so one busy tenant
//! cannot starve the others. A task is bounded by its own deadline (queue wait
//! plus run time) and can be cancelled while queued or running.

use std::any::Any;
use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{json, Value};
use tokio::sync::{oneshot, Notify};

type BoxTaskResult = Result<Box<dyn Any + Send>, TaskError>;
type BoxTaskFuture = Pin<Box<dyn Future<Output = BoxTaskResult> + Send>>;
type TaskFn = Box<dyn FnOnce() -> BoxTaskFuture + Send>;

/// Lower rank wins: High is served before Normal before Low.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    High,
    Normal,
    Low,
}

impl Priority {
    pub fn from_str(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "high" => Priority::High,
            "low" => Priority::Low,
            _ => Priority::Normal,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TaskMeta {
    /// Fairness group: requests from the same tenant share a round-robin slot.
    pub tenant: String,
    pub priority: Priority,
    /// Deadline for the whole task, queue wait included.
    pub timeout: Duration,
}

impl TaskMeta {
    pub fn new(tenant: impl Into<String>, priority: Priority, timeout: Duration) -> Self {
        Self {
            tenant: tenant.into(),
            priority,
            timeout,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskError {
    Timeout,
    Cancelled,
    Overloaded,
    Failed(String),
}

impl TaskError {
    pub fn code(&self) -> &'static str {
        match self {
            TaskError::Timeout => "timeout",
            TaskError::Cancelled => "cancelled",
            TaskError::Overloaded => "overloaded",
            TaskError::Failed(_) => "failed",
        }
    }
}

#[derive(Default)]
struct CancelState {
    cancelled: AtomicBool,
    notify: Notify,
}

/// Cooperative cancellation token shared by the handle and the running task.
#[derive(Clone, Default)]
pub struct CancelToken(Arc<CancelState>);

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.0.cancelled.store(true, Ordering::SeqCst);
        self.0.notify.notify_waiters();
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.cancelled.load(Ordering::SeqCst)
    }

    pub async fn cancelled(&self) {
        loop {
            if self.is_cancelled() {
                return;
            }
            let waiter = self.0.notify.notified();
            if self.is_cancelled() {
                return;
            }
            waiter.await;
        }
    }
}

/// Handle to a queued or running task. Dropping it cancels the task.
pub struct TaskHandle<T> {
    result: Option<oneshot::Receiver<BoxTaskResult>>,
    token: CancelToken,
    _marker: PhantomData<fn() -> T>,
}

impl<T> TaskHandle<T> {
    pub fn cancel(&self) {
        self.token.cancel();
    }

    pub fn token(&self) -> CancelToken {
        self.token.clone()
    }
}

impl<T: Send + 'static> TaskHandle<T> {
    pub async fn wait(mut self) -> Result<T, TaskError> {
        let receiver = self.result.take().expect("a task handle is awaited once");
        match receiver.await {
            Ok(Ok(boxed)) => boxed
                .downcast::<T>()
                .map(|value| *value)
                .map_err(|_| TaskError::Failed("task result type changed".into())),
            Ok(Err(error)) => Err(error),
            Err(_) => Err(TaskError::Cancelled),
        }
    }
}

impl<T> Drop for TaskHandle<T> {
    fn drop(&mut self) {
        // A dropped handle means nobody waits for the result: stop the work.
        if self.result.is_some() {
            self.token.cancel();
        }
    }
}

struct QueuedJob {
    seq: u64,
    tenant: String,
    priority: Priority,
    enqueued_at: Instant,
    deadline: Instant,
    token: CancelToken,
    run: Option<TaskFn>,
    reply: Option<oneshot::Sender<BoxTaskResult>>,
}

struct QueueState {
    tenants: HashMap<String, VecDeque<QueuedJob>>,
    last_served: HashMap<String, u64>,
    serve_tick: u64,
    seq: u64,
    queued: usize,
    running: usize,
    peak_queued: usize,
    peak_running: usize,
    dispatched: u64,
    completed: u64,
    succeeded: u64,
    failed: u64,
    timed_out: u64,
    cancelled: u64,
    overloaded: u64,
    expired_in_queue: u64,
    wait_us: u64,
    per_tenant: HashMap<String, u64>,
}

impl QueueState {
    fn new() -> Self {
        Self {
            tenants: HashMap::new(),
            last_served: HashMap::new(),
            serve_tick: 0,
            seq: 0,
            queued: 0,
            running: 0,
            peak_queued: 0,
            peak_running: 0,
            dispatched: 0,
            completed: 0,
            succeeded: 0,
            failed: 0,
            timed_out: 0,
            cancelled: 0,
            overloaded: 0,
            expired_in_queue: 0,
            wait_us: 0,
            per_tenant: HashMap::new(),
        }
    }

    /// Highest priority first; inside one priority the tenant that was served
    /// least recently runs next (round-robin), ties broken by arrival order.
    fn pop_next(&mut self) -> Option<QueuedJob> {
        let mut chosen: Option<(Priority, u64, u64, String)> = None;
        for (tenant, queue) in &self.tenants {
            let Some(head) = queue.front() else {
                continue;
            };
            let last = self.last_served.get(tenant).copied().unwrap_or(0);
            let key = (head.priority, last, head.seq);
            if chosen
                .as_ref()
                .is_none_or(|(p, l, s, _)| (key.0, key.1, key.2) < (*p, *l, *s))
            {
                chosen = Some((key.0, key.1, key.2, tenant.clone()));
            }
        }
        let (_, _, _, tenant) = chosen?;
        let job = self.tenants.get_mut(&tenant)?.pop_front();
        if self.tenants.get(&tenant).is_some_and(|q| q.is_empty()) {
            self.tenants.remove(&tenant);
        }
        self.serve_tick += 1;
        self.last_served.insert(tenant, self.serve_tick);
        self.queued = self.queued.saturating_sub(1);
        job
    }

    fn note_outcome(&mut self, outcome: &BoxTaskResult) {
        match outcome {
            Ok(_) => self.succeeded += 1,
            Err(TaskError::Timeout) => self.timed_out += 1,
            Err(TaskError::Cancelled) => self.cancelled += 1,
            Err(_) => self.failed += 1,
        }
    }
}

struct Shared {
    queue: Mutex<QueueState>,
    wake: Notify,
    concurrency: usize,
    queue_capacity: usize,
}

#[derive(Clone, Debug)]
pub struct SchedulerConfig {
    pub concurrency: usize,
    pub queue_capacity: usize,
}

impl SchedulerConfig {
    pub fn new(concurrency: usize) -> Self {
        Self {
            concurrency: concurrency.max(1),
            queue_capacity: 64,
        }
    }

    pub fn with_queue_capacity(mut self, queue_capacity: usize) -> Self {
        self.queue_capacity = queue_capacity;
        self
    }
}

pub struct Scheduler {
    shared: Arc<Shared>,
}

impl Scheduler {
    pub fn new(config: SchedulerConfig) -> Self {
        let shared = Arc::new(Shared {
            queue: Mutex::new(QueueState::new()),
            wake: Notify::new(),
            concurrency: config.concurrency.max(1),
            queue_capacity: config.queue_capacity,
        });
        tokio::spawn(dispatch(Arc::clone(&shared)));
        Self { shared }
    }

    /// Queue a task. `run` is only invoked once the dispatcher admits it.
    pub fn submit<T, F, Fut>(&self, meta: TaskMeta, run: F) -> TaskHandle<T>
    where
        T: Send + 'static,
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = Result<T, TaskError>> + Send + 'static,
    {
        let token = CancelToken::new();
        let (reply, receiver) = oneshot::channel();
        let boxed: TaskFn = Box::new(move || {
            Box::pin(async move {
                run()
                    .await
                    .map(|value| Box::new(value) as Box<dyn Any + Send>)
            })
        });
        let now = Instant::now();
        let handle = TaskHandle {
            result: Some(receiver),
            token: token.clone(),
            _marker: PhantomData,
        };
        let mut queue = self.shared.queue.lock().unwrap();
        if queue.queued >= self.shared.queue_capacity {
            queue.overloaded += 1;
            let _ = reply.send(Err(TaskError::Overloaded));
            return handle;
        }
        queue.seq += 1;
        let seq = queue.seq;
        let tenant = meta.tenant.clone();
        let job = QueuedJob {
            seq,
            tenant: tenant.clone(),
            priority: meta.priority,
            enqueued_at: now,
            deadline: now + meta.timeout,
            token,
            run: Some(boxed),
            reply: Some(reply),
        };
        queue.tenants.entry(tenant).or_default().push_back(job);
        queue.queued += 1;
        queue.peak_queued = queue.peak_queued.max(queue.queued);
        drop(queue);
        self.shared.wake.notify_one();
        handle
    }

    pub fn report(&self) -> Value {
        let queue = self.shared.queue.lock().unwrap();
        let avg_wait_ms = if queue.dispatched == 0 {
            0.0
        } else {
            queue.wait_us as f64 / queue.dispatched as f64 / 1000.0
        };
        json!({
            "concurrency": self.shared.concurrency,
            "queue_capacity": self.shared.queue_capacity,
            "queued": queue.queued,
            "running": queue.running,
            "peak_queued": queue.peak_queued,
            "peak_running": queue.peak_running,
            "dispatched": queue.dispatched,
            "completed": queue.completed,
            "succeeded": queue.succeeded,
            "failed": queue.failed,
            "timed_out": queue.timed_out,
            "cancelled": queue.cancelled,
            "overloaded": queue.overloaded,
            "expired_in_queue": queue.expired_in_queue,
            "avg_queue_wait_ms": avg_wait_ms,
            "tenants": queue.per_tenant,
        })
    }
}

async fn dispatch(shared: Arc<Shared>) {
    loop {
        let mut batch = Vec::new();
        {
            let mut queue = shared.queue.lock().unwrap();
            while queue.running < shared.concurrency {
                let Some(mut job) = queue.pop_next() else {
                    break;
                };
                if job.token.is_cancelled() {
                    queue.cancelled += 1;
                    queue.completed += 1;
                    if let Some(reply) = job.reply.take() {
                        let _ = reply.send(Err(TaskError::Cancelled));
                    }
                    continue;
                }
                if Instant::now() >= job.deadline {
                    queue.expired_in_queue += 1;
                    queue.timed_out += 1;
                    queue.completed += 1;
                    if let Some(reply) = job.reply.take() {
                        let _ = reply.send(Err(TaskError::Timeout));
                    }
                    continue;
                }
                queue.running += 1;
                queue.peak_running = queue.peak_running.max(queue.running);
                queue.dispatched += 1;
                queue.wait_us += job.enqueued_at.elapsed().as_micros() as u64;
                batch.push(job);
            }
        }
        for mut job in batch {
            let shared = Arc::clone(&shared);
            tokio::spawn(async move {
                let remaining = job.deadline.saturating_duration_since(Instant::now());
                let token = job.token.clone();
                let tenant = job.tenant.clone();
                let future = (job.run.take().expect("dispatched job carries its task"))();
                let outcome = tokio::select! {
                    _ = token.cancelled() => Err(TaskError::Cancelled),
                    result = tokio::time::timeout(remaining, future) => match result {
                        Ok(outcome) => outcome,
                        Err(_) => Err(TaskError::Timeout),
                    },
                };
                {
                    let mut queue = shared.queue.lock().unwrap();
                    queue.running = queue.running.saturating_sub(1);
                    queue.completed += 1;
                    queue.note_outcome(&outcome);
                    *queue.per_tenant.entry(tenant).or_insert(0) += 1;
                }
                if let Some(reply) = job.reply.take() {
                    let _ = reply.send(outcome);
                }
                shared.wake.notify_one();
            });
        }
        let waiter = shared.wake.notified();
        tokio::pin!(waiter);
        waiter.as_mut().enable();
        let ready = {
            let queue = shared.queue.lock().unwrap();
            queue.running < shared.concurrency && queue.queued > 0
        };
        if ready {
            continue;
        }
        waiter.await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    async fn run_with<T>(scheduler: &Scheduler, meta: TaskMeta, value: T) -> Result<T, TaskError>
    where
        T: Send + 'static,
    {
        scheduler
            .submit(meta, move || async move { Ok(value) })
            .wait()
            .await
    }

    #[tokio::test]
    async fn returns_the_value_and_counts_the_task() {
        let scheduler = Scheduler::new(SchedulerConfig::new(2));
        let value = run_with(
            &scheduler,
            TaskMeta::new("a", Priority::Normal, Duration::from_secs(1)),
            41,
        )
        .await
        .unwrap();
        assert_eq!(value, 41);
        let report = scheduler.report();
        assert_eq!(report["completed"], 1);
        assert_eq!(report["succeeded"], 1);
        assert_eq!(report["tenants"]["a"], 1);
    }

    #[tokio::test]
    async fn running_tasks_are_bounded_by_concurrency() {
        let scheduler = Scheduler::new(SchedulerConfig::new(2));
        let active = Arc::new(AtomicU64::new(0));
        let peak = Arc::new(AtomicU64::new(0));
        let mut handles = Vec::new();
        for index in 0..8 {
            let active = Arc::clone(&active);
            let peak = Arc::clone(&peak);
            let handle = scheduler.submit(
                TaskMeta::new(
                    format!("t{index}"),
                    Priority::Normal,
                    Duration::from_secs(2),
                ),
                move || async move {
                    let now = active.fetch_add(1, Ordering::SeqCst) + 1;
                    peak.fetch_max(now, Ordering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(15)).await;
                    active.fetch_sub(1, Ordering::SeqCst);
                    Ok(())
                },
            );
            handles.push(handle);
        }
        for handle in handles {
            handle.wait().await.unwrap();
        }
        assert_eq!(peak.load(Ordering::SeqCst), 2);
        let report = scheduler.report();
        assert_eq!(report["peak_running"], 2);
        assert_eq!(report["completed"], 8);
        assert_eq!(report["running"], 0);
    }

    #[tokio::test]
    async fn timeout_bounds_a_slow_task() {
        let scheduler = Scheduler::new(SchedulerConfig::new(1));
        let result = scheduler
            .submit(
                TaskMeta::new("a", Priority::Normal, Duration::from_millis(30)),
                || async {
                    tokio::time::sleep(Duration::from_millis(200)).await;
                    Ok::<u8, TaskError>(1)
                },
            )
            .wait()
            .await;
        assert_eq!(result, Err(TaskError::Timeout));
        assert_eq!(scheduler.report()["timed_out"], 1);
    }

    #[tokio::test]
    async fn cancelling_a_running_task_stops_it() {
        let scheduler = Scheduler::new(SchedulerConfig::new(1));
        let started = Arc::new(Notify::new());
        let notify = Arc::clone(&started);
        let handle = scheduler.submit(
            TaskMeta::new("a", Priority::Normal, Duration::from_secs(5)),
            move || async move {
                notify.notify_one();
                tokio::time::sleep(Duration::from_secs(5)).await;
                Ok::<u8, TaskError>(1)
            },
        );
        started.notified().await;
        handle.cancel();
        let result = handle.wait().await;
        assert_eq!(result, Err(TaskError::Cancelled));
        let report = scheduler.report();
        assert_eq!(report["cancelled"], 1);
        assert_eq!(report["running"], 0);
    }

    #[tokio::test]
    async fn cancelling_a_queued_task_skips_it() {
        let scheduler = Scheduler::new(SchedulerConfig::new(1));
        let gate = Arc::new(Notify::new());
        let release = Arc::clone(&gate);
        let blocker = scheduler.submit(
            TaskMeta::new("a", Priority::Normal, Duration::from_secs(5)),
            move || async move {
                release.notified().await;
                Ok::<u8, TaskError>(0)
            },
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
        let ran = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&ran);
        let queued = scheduler.submit(
            TaskMeta::new("b", Priority::Normal, Duration::from_secs(5)),
            move || async move {
                flag.store(true, Ordering::SeqCst);
                Ok::<u8, TaskError>(1)
            },
        );
        queued.cancel();
        gate.notify_one();
        blocker.wait().await.unwrap();
        assert_eq!(queued.wait().await, Err(TaskError::Cancelled));
        assert!(
            !ran.load(Ordering::SeqCst),
            "cancelled queued task never ran"
        );
    }

    #[tokio::test]
    async fn high_priority_runs_before_normal_before_low() {
        let scheduler = Scheduler::new(SchedulerConfig::new(1));
        let gate = Arc::new(Notify::new());
        let release = Arc::clone(&gate);
        let blocker = scheduler.submit(
            TaskMeta::new("blocker", Priority::Normal, Duration::from_secs(5)),
            move || async move {
                release.notified().await;
                Ok::<u8, TaskError>(0)
            },
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
        let order = Arc::new(Mutex::new(Vec::new()));
        let mut handles = Vec::new();
        for (tenant, priority) in [
            ("low", Priority::Low),
            ("normal", Priority::Normal),
            ("high", Priority::High),
        ] {
            let order = Arc::clone(&order);
            let name = tenant.to_owned();
            handles.push(scheduler.submit(
                TaskMeta::new(tenant, priority, Duration::from_secs(5)),
                move || async move {
                    order.lock().unwrap().push(name);
                    Ok::<u8, TaskError>(1)
                },
            ));
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
        gate.notify_one();
        blocker.wait().await.unwrap();
        for handle in handles {
            handle.wait().await.unwrap();
        }
        assert_eq!(*order.lock().unwrap(), vec!["high", "normal", "low"]);
    }

    #[tokio::test]
    async fn equal_priority_tenants_are_served_round_robin() {
        let scheduler = Scheduler::new(SchedulerConfig::new(1));
        let gate = Arc::new(Notify::new());
        let release = Arc::clone(&gate);
        let blocker = scheduler.submit(
            TaskMeta::new("blocker", Priority::Normal, Duration::from_secs(5)),
            move || async move {
                release.notified().await;
                Ok::<u8, TaskError>(0)
            },
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
        let order = Arc::new(Mutex::new(Vec::new()));
        let mut handles = Vec::new();
        for index in 0..3 {
            for tenant in ["alpha", "beta"] {
                let order = Arc::clone(&order);
                let name = tenant.to_owned();
                let index = index;
                handles.push(scheduler.submit(
                    TaskMeta::new(tenant, Priority::Normal, Duration::from_secs(5)),
                    move || async move {
                        order.lock().unwrap().push((name, index));
                        Ok::<u8, TaskError>(1)
                    },
                ));
            }
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
        gate.notify_one();
        blocker.wait().await.unwrap();
        for handle in handles {
            handle.wait().await.unwrap();
        }
        let order = order.lock().unwrap().clone();
        let mut alpha = 0;
        let mut beta = 0;
        for (index, (tenant, _)) in order.iter().enumerate() {
            if index == 0 {
                assert!(tenant == "alpha" || tenant == "beta");
            }
            if tenant == "alpha" {
                alpha += 1;
            } else {
                beta += 1;
            }
        }
        assert_eq!((alpha, beta), (3, 3));
        // No tenant gets more than one lead over the other while both queue.
        let mut lead = 0i32;
        for (tenant, _) in &order {
            lead += if tenant == "alpha" { 1 } else { -1 };
            assert!(
                lead.abs() <= 1 || order.len() <= 2,
                "unfair interleave: {order:?}"
            );
        }
    }

    #[tokio::test]
    async fn full_queue_reports_overloaded() {
        let scheduler = Scheduler::new(SchedulerConfig::new(1).with_queue_capacity(1));
        let gate = Arc::new(Notify::new());
        let release = Arc::clone(&gate);
        let blocker = scheduler.submit(
            TaskMeta::new("a", Priority::Normal, Duration::from_secs(5)),
            move || async move {
                release.notified().await;
                Ok::<u8, TaskError>(0)
            },
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
        let queued = scheduler.submit(
            TaskMeta::new("b", Priority::Normal, Duration::from_secs(5)),
            || async { Ok::<u8, TaskError>(1) },
        );
        let rejected = scheduler.submit(
            TaskMeta::new("c", Priority::Normal, Duration::from_secs(5)),
            || async { Ok::<u8, TaskError>(1) },
        );
        assert_eq!(rejected.wait().await, Err(TaskError::Overloaded));
        gate.notify_one();
        blocker.wait().await.unwrap();
        assert_eq!(queued.wait().await.unwrap(), 1);
        assert_eq!(scheduler.report()["overloaded"], 1);
    }
}
