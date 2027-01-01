# 同进程多 context 并行渲染评估（2026-12-30）

## 结论

- 在同一个 Obscura 进程里、同一条 CDP 连接上创建多个 BrowserContext 可行（无报错、渲染结果正确），但**不会带来并行吞吐**：Obscura 的每条 CDP 连接独占一个渲染线程（LocalSet）和一组 V8 isolate，同一连接上的多个 context 仍在同一条渲染线程上串行执行。CPU 型样本的吞吐基本不变，多客户端时 p50 反而因为排队变差。
- 在同一个 Obscura 进程里开**多条 CDP 连接**（每条连接承载一个并发槽位的 context）可以真正并行：4 并发下本地动态样本吞吐约提升 2 倍，额外内存只有约 4–8 MB。本次已按此实现，仍是单个 Obscura 进程，不增加浏览器进程数。

## 机制与实现

- `ObscuraServer.launch` 把 `--max-connections` 从固定 1 改为并发槽位数 N。
- `browser_runtime.launch(..., connections=N)` 对同一个 Obscura 端点建立 N 条 Playwright CDP 连接；`LaunchedBrowser.new_context()` 按轮询把 context 分配到不同连接上。
- `browser_worker.py` 的 `FixturePool` 改为**每个并发槽位一个热 context**（懒创建，最多 N 个），每个 context 仍复用最多 4 次热页面；`warm()` 预热第一个槽位。
- 通用 target 渲染的 `runtime.context()` 走同一个 `new_context()` 轮询分配，多并发时自动分散到不同连接。
- 行为开关沿用现有 `--worker-slots N`（默认 `min(CPU 核数, 4)`）；N=1 时与改动前完全一致。

## 实测

### 单连接多 context vs 多连接（机制验证，本地动态样本，4 客户端，8 次请求）

| 连接数 | 固定响应延迟 | 吞吐 rps | p50 | 进程 RSS（前 → 后） |
| --- | --- | --- | --- | --- |
| 1（4 个并发 context） | 0 | 2.45–2.65 | 1.48–1.53 s | 46.3 → 61.3 MB |
| 4（每连接 1 个 context） | 0 | 1.90–2.45 | 1.48–1.93 s | 47.4 → 65.3 MB |
| 1（4 个并发 context） | 200 ms | 1.24 | 3.21 s | 46.3 → 61.3 MB |
| 4（每连接 1 个 context） | 200 ms | 2.29 | 1.67 s | 47.3 → 65.9 MB |

带 200 ms 固定响应延迟时，四条连接把网络等待真正重叠起来；单连接上的 4 个 context 仍然被同一条渲染线程串行化。四条连接只比单连接多约 4–5 MB RSS。

### 服务级 bench（2026-12-30 23:23 UTC，云电脑 x86_64，4 vCPU cgroup，引擎=Obscura，`--routes dynamic`）

命令见下方「复现」，仅跑动态样本（串行 20 次、并发 4×12、8×16；当时入口是重构前的分路由，现统一为 `/render?url=...&policy=...`）：

| 模式 | `--worker-slots 1`（改前行为） | `--worker-slots 4`（每槽位独立 CDP 连接） | 变化 |
| --- | --- | --- | --- |
| 串行 p50 / p95 | 851.9 / 1738.2 ms | 1005.8 / 1434.7 ms | 波动范围内（单请求无并发收益） |
| 并发 4 p50 / 吞吐 | 2968.9 ms / 1.18 rps | 1549.1 ms / 2.08 rps | p50 -47.8%，吞吐 +76% |
| 并发 8 p50 / 吞吐 | 6247.8 ms / 1.09 rps | 1950.7 ms / 3.42 rps | p50 -68.8%，吞吐 +214% |
| avg_rss / peak_rss | 218.9 / 253.3 MB | 241.1 / 299.8 MB | +10.2% / +18.4% |

全部 49/49 请求 HTTP 200 且快照内容校验通过，`browser.launches` 均为 1，无失败、无回收；4 个并发槽位共用同一个 Obscura 进程。宿主机为共享环境，p95/p99 受调度波动影响，上表重点看同一时段的吞吐与 p50 变化。

## 复现

```sh
cd rust && cargo build --locked --release
python3 -B bench_render.py ./target/release/camoufox-replay --engine obscura \
  --obscura-executable /root/work/rel/obscura --routes dynamic \
  --service-arg=--worker-slots --service-arg=1 --json /tmp/bench-ctx1.json
python3 -B bench_render.py ./target/release/camoufox-replay --engine obscura \
  --obscura-executable /root/work/rel/obscura --routes dynamic \
  --service-arg=--worker-slots --service-arg=4 --json /tmp/bench-ctx4.json
```

## 2027-01-01 复核（临时机 9ec3a8bd7188，cgroup 1.5 核）

- CDP 直测（`cdp_multicontext.py`）：同一条连接上 4 个 context 并发，墙钟 ≈ 4 × 单次（CPU 型页面 1458/1497 ms vs 单次 352–377 ms；网络型 1673/1595 ms vs 367–414 ms）；4 条连接各 1 个 context 并发，墙钟 479–674 ms。机制与上面的结论一致。
- 修复：`rust/src/worker/runtime.rs` 的 `spawn_instance()` 曾给 Obscura 写死 `context_limit: Some(1)`，导致 `--worker rust` 时 `--worker-slots > 1` 不生效（`/stats` 的 `active_contexts` 峰值恒为 1）。现与 Python worker 对齐（Obscura 不设槽位上限）。
- 跨 URL 并发（`bench_targets_concurrency.py`，8 个不同 URL 的授权目标，1/2/4/8 并发）：修复前 4 并发墙钟 5715 ms、8 并发 10500 ms；修复后（`--worker-slots 4`）1464 ms / 3301 ms，`--worker-slots 8` 时 2108 ms / 2223 ms。`avg_rss_mb` 69→78 MB、`peak_rss_mb` 75→102 MB（仍是单进程多连接）。
- 详细表格与复现命令见 [concurrency-claims-review.md](concurrency-claims-review.md)。
