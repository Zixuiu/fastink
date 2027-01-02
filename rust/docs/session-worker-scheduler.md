# Session Manager / Worker Pool / Task Scheduler / Metrics

This layer sits between the HTTP surface (`/render`, `/stats`) and the existing
single-session engine (`session.rs`, `browser.rs`, the worker subprocess). It is
pure Rust and reuses the existing building blocks instead of replacing them.

## Modules

| Module | Responsibility |
| --- | --- |
| `session.rs` (extended) | Named sessions: one identity + proxy exit + cookie jar + storage directory per session key, TTL / idle / render-budget rotation, LRU cap, idle reaping. |
| `pool.rs` | Slot-bounded worker pool: slots derived from the memory budget (`slot_limit`, 110 MiB per slot), bounded wait queue (`PoolError::Busy`), acquire timeout, idle window for reclamation, occupancy metrics. |
| `scheduler.rs` | Priority queue (high / normal / low) with per-tenant round-robin fairness, queue + run timeout (`TaskError::Timeout`) and cooperative cancellation (`TaskHandle::cancel`, drop-cancels). |
| `metrics.rs` | JSON structured logs (`ts_ms`, `level`, `event`, fields) and a fixed-bucket latency histogram (p50/p95/p99). |
| `stats.rs` (extended) | `/stats` gains latency percentiles, PSS (`avg_pss_mb`, `peak_pss_mb`), backoff and overload counters. |

## Session Manager

`SessionManager::acquire()` is unchanged (the process-wide default session).
`acquire_named(key)` binds a request to a named session:

- **Identity & proxy**: every session derives its identity from its own seed
  (`Identity::generate`) and picks its own proxy exit from the rotated pool.
- **Cookies**: `Session::cookies` is already per session; named sessions never
  share a jar.
- **Storage**: with `--session-storage-root`, a session's `SessionSeed` carries
  `<root>/<safe-key>-<digest>` as `storage_dir`; the worker forwards it to the
  engine as `--storage-dir`, so cookie/localStorage files are isolated per
  session and survive worker restarts. Without the flag the engine keeps its
  private temporary store (still per session).
- **Lifecycle**: a session is rebuilt as a whole when its TTL expires, when the
  survival render budget is spent, after a configurable idle window, or when
  `burn_class` burns it. `--max-sessions` caps live named sessions; the least
  recently used one is retired on overflow. `reap_idle()` retires expired/idle
  sessions and is called from the service maintenance tick once the worker pool
  has been idle for its idle window.
- The session key comes from the `session=` query parameter or the
  `x-fastink-session` header on `/render`.

## Worker Pool

- Capacity = `slot_limit(--workers, memory limit)` — one slot reserves 110 MiB,
  so the slot ceiling never oversubscribes the cgroup budget.
- `acquire()` returns immediately when a slot is free; otherwise the request
  queues. The wait queue is bounded (`--queue-capacity`, default 64): arrivals
  beyond it get `PoolError::Busy` (HTTP 503, `retry_after_seconds`), and a waiter
  past `acquire_timeout` gets `PoolError::Timeout` (503).
- `idle_expired()` fires once per idle window; the service then calls
  `sessions.reap_idle()` to release idle sessions/engines.
- Metrics: `capacity`, `in_use`, `waiting`, `peak_in_use`, `occupancy`,
  `queued`, `rejected_busy`, `rejected_timeout`, `idle_reclaims`, `avg_wait_ms`.

## Task Scheduler

- `/render` submits a task with tenant = session key, priority = `priority=`
  query parameter or `x-fastink-priority` header, and a 78 s deadline that
  includes queue wait. `x-fastink-priority` accepts `high`, `normal`, `low`.
- The dispatcher admits at most `worker_slots` running tasks. Selection is
  highest priority first; inside one priority the tenant served least recently
  runs next (round-robin), so one busy session cannot starve others.
- Deadline expiry marks `TaskError::Timeout` (HTTP 504). `TaskHandle::cancel()`
  cancels queued or running tasks; dropping the handle (client disconnect)
  cancels the task too. A full queue yields `TaskError::Overloaded` (503).
- Metrics: `queued`, `running`, `peak_queued`, `peak_running`, `dispatched`,
  `completed`, `succeeded`, `failed`, `timed_out`, `cancelled`, `overloaded`,
  `expired_in_queue`, `avg_queue_wait_ms`, `tenants`.

## Metrics / Logging

- Every session create/retire and idle reclamation logs one JSON line:
  `{"ts_ms":…,"level":"info","event":"session_create","session_id":…}`.
- `/stats` keeps the existing fields and adds `latency_ms` (`count`, `avg_ms`,
  `p50_ms`, `p95_ms`, `p99_ms`, `max_ms`), `avg_pss_mb` / `peak_pss_mb`
  (`Pss:` from `/proc/<pid>/smaps_rollup` over the process tree, falling back
  to VmRSS), `backoffs`, `overloaded`, plus `pool` and `scheduler` sections.

## Concurrency / backpressure summary

```
client ──► scheduler (priority + fair queue, deadline, cancel)
             └─► worker pool (memory-budget slots, bounded queue)
                   └─► session (identity/proxy/cookies/storage)
                         └─► engine worker (existing Browser/Cdp path)
```

Both the scheduler and the pool reject over-capacity work with HTTP 503
(`scheduler_overloaded` / `pool_busy` / `pool_timeout`) instead of queueing
unboundedly.
