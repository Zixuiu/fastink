# 并发衰减与多 context 并行限制：质疑复核（2027-01-01）

两条第三方质疑：

- ② 并发下性能衰减明显：动态样本（带 no-cache）串行 p50 23.6 ms，并发 4 p50 98.3 ms，并发 8 p95 321.4 ms（当时入口是重构前的分路由，现已统一为 `/render?url=...&policy=...`）。
- ③ 多 context 并行有硬限制：Obscura 每条 CDP 连接独占渲染线程和 V8 isolate，同一连接上的多个 context 不能真并行。

结论先说：

- ② 的数字属实，来自我们自己的 `README.md` 2026-12-31 03:35 UTC 基线（云电脑 1.25 核、`--worker rust`、`--worker-slots` 默认 1）。但根因是三层排队叠加，而不是「Obscura 并发不行」：同一 URL 被 缓存的 single-flight 串行化（设计如此）、Rust worker 把 Obscura 的活跃槽位写死成 1（本轮已修）、1.25 核 CPU 上限（渲染是 CPU 型任务）。
- ③ 的机制陈述正确：一条 CDP 连接就是一个 OS 线程 + 自己的 V8 isolate，同一连接上多个 `BrowserContext` 确实串行。但这不是「不了」的硬限制：FastInk 用一个 Obscura 进程开 `--worker-slots N` 条连接（`--max-connections N`）、每槽位一个 context，实测跨 URL 并发 4 并发比修复前快约 3.9 倍、8 并发快约 3.2 倍。上限是连接数/槽位数和 CPU 核数，不是 context 数。

## 测试环境

- 机器：临时机 9ec3a8bd7188，cgroup CPU 配额 1.5 核（`cpu.max 150000 100000`），宿主 load ~90–110（共享宿主机，数值抖动大）。
- 服务：`rust/` main `5044206` + 本轮修复，`cargo build --locked --release -j 4`。
- 引擎：Obscura `0.1.0-dev+d7f03a4f`（sha256 `8370429e…eb8238a`），启动参数
  `--engine obscura --worker rust --obscura-stealth --spoof camoufox`。
- 修复前的二进制同样是 `5044206` 编出来的（只差 `runtime.rs` 一行），用于交叉对照。

## 1. 质疑②：同一 URL 的动态样本

`bench_render.py` 当时的标准并发档位打的是同一个 URL 的动态样本（带 `Cache-Control: no-cache`）。修复前（`context_limit` 对 Obscura 恒为 1）与修复后、不同 `--worker-slots` 的结果：

| 二进制 | worker_slots | 串行 p50 / p95 | 并发 2 p50 | 并发 4 p50 | 并发 8 p50 | 并发 4 rps | 并发 8 rps |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 修复前 | 4 | 291.8 / 488.0 ms | 404.4 ms | 682.2 ms | 1269.7 ms | 4.85 | 3.52 |
| 修复后 | 1 | 178.4 / 309.8 ms | 449.2 ms | 753.7 ms | 1114.1 ms | 4.30 | 4.47 |
| 修复后 | 4 | 286.9 / 561.7 ms | 332.9 ms | 785.3 ms | 941.0 ms | 4.14 | 4.29 |
| 修复后 | 8 | 250.8 / 550.5 ms | 371.4 ms | 587.6 ms | 1916.8 ms | 4.37 | 2.88 |

（全部 12/16 个并发请求 HTTP 200、内容校验通过；`obscura_renders` 递增、`failed` 为 0；`avg_rss_mb` 69–78 MB、`peak_rss_mb` 75–102 MB，`browser.launches` 2。）

要点：

- 绝对值比 2026-12-31 基线高（这台宿主 load ~100、只有 1.5 核，同一批跑下来抖动也大），但形状一致：并发 4 的 p50 ÷ 串行 p50 = 753.7 / 178.4 ≈ 4.2，与质疑引用的 98.3 / 23.6 ≈ 4.2 完全重合，是线性排队。
- 吞吐不随 `worker_slots` 变化（3–5 rps 打平）：同一 URL 的并发请求不是并行渲染，而是在 缓存的 single-flight 上排队——`service.rs` 的 `resolve()` 里 `flight.acquire(key)` 包住了整段浏览器渲染，同 key 只有一个领跑者，其余等待后重查缓存（`l0_cache.rs` `Flight`）。这是有意设计（相同 URL 不重复打上游、不重复渲染）：**single-flight 是去重，不是并发**，所以旧 `bench_render.py` 的并发档位量到的是排队时长，不是并发能力；新版基准改为三组数，见 [benchmark.md](benchmark.md)。
- 结论：② 的衰减是「单 URL 串行排队 + CPU 打满」的必然结果。要在并发下变快，先分清是单 URL 还是多 URL。跨 URL 并发见第 2 节。

## 2. 本轮修复：Rust worker 的 Obscura 槽位锁 + 跨 URL 并发实测

### 2.1 根因

`rust/src/worker/runtime.rs` 的 `spawn_instance()` 给 Obscura 写了 `context_limit: Some(1)`，`runtime.acquire()` 取 `min(instance.context_limit, settings.contexts)` → 不管 `--worker-slots` 是几，同时只有一个渲染在跑。实测 8 个并发请求时 `/stats` 的 `browser.active_contexts` 峰值恒为 1。

对照 `browser_worker.py`（Python worker）：只有 Camoufox 是 `context_limit=1`，Obscura 是 `None`。所以 Rust worker 这一处是写死的回归，`rust/README.md` 里「每个并发槽位使用独立 CDP 连接与 context」的承诺在 Rust worker 上没兑现。

修复：Obscura 不再限制 `context_limit`（与 Python worker 对齐），`--worker-slots N` 真给 N 个并行槽位。

### 2.2 实测（不同 URL 才有意义）

`bench_targets_concurrency.py`：注册 8 个不同 URL 的授权目标（本地页面里 fetch 一个延迟 300 ms 的脚本），跑 1/2/4/8 并发；每格是「p50 / 整轮墙钟」，2 轮平均，单位 ms：

| 二进制 | worker_slots | 并发 1 | 并发 2 | 并发 4 | 并发 8 |
| --- | --- | --- | --- | --- | --- |
| 修复前 | 4 | 1293 / 1332 | 1278 / 2566 | 3030 / 5715 | 5350 / 10500 |
| 修复后 | 1 | 1301 / 1458 | 1475 / 2793 | 2861 / 5558 | 5483 / 11136 |
| 修复后 | 4 | 1191 / 1286 | 1231 / 1310 | 1402 / 1464 | 1704 / 3301 |
| 修复后 | 8 | 1255 / 1320 | 1465 / 1607 | 1958 / 2108 | 1896 / 2223 |

- 修复前 4 并发墙钟 5.72 s（≈ 4 × 1.4 s 串行）；修复后同参数 1.46 s（-74%），8 并发 3.30 s（两批 4 槽），`worker_slots 8` 时 8 并发 2.22 s（-79%）。
- 页面改成 CPU 型（页面内 300 ms 忙等）：修复前 4 并发墙钟 6.97 s，修复后 1.86 s；但 1.5 核的配额打满后不会有额外加速，上限是 CPU 核数。
- 内存：`worker_slots` 1→8，`avg_rss_mb` 69→78 MB、`peak_rss_mb` 75→102 MB（仍是单个 Obscura 进程 + N 条 CDP 连接 + 每槽一个 context）。多连接比多进程省得多。
- 全部请求 200 且内容校验通过，`browser.launches` 仍为 1。

## 3. 质疑③：同一 CDP 连接多 context 到底能不能并行

`obscura-cdp/src/server.rs`：

- 注释原文：「Cap on *live* CDP connections, each of which costs one OS thread and its own V8 isolates」，默认上限 `DEFAULT_MAX_CONNECTIONS = 128`，`--max-connections` 可调。
- 每条连接在 `server/owners.rs` 里配一个 `PeerThread`：独立 OS 线程 + `current_thread` tokio runtime + `LocalSet`，该连接的页面/context 都在这条线程上跑。所以同一连接上的多个 `BrowserContext` 确实串行。

直接对 `obscura serve` 实测（`cdp_multicontext.py`，不经过 FastInk；页面 1 = 300 ms 忙等，页面 2 = 300 ms 延迟脚本）：

| 页面 | 单次串行 | 单连接 4 个 context 并发 | 4 条连接各 1 个 context 并发 |
| --- | --- | --- | --- |
| CPU 型 | 352–377 ms | 墙钟 1458 / 1497 ms（4 个请求各自都等了 ~1440 ms） | 墙钟 597 / 479 ms |
| 网络型 | 367–414 ms | 墙钟 1673 / 1595 ms（各自 ~1650 ms） | 墙钟 610 / 674 ms |

单连接 4 个 context 的墙钟 ≈ 4 × 单次，4 条连接 ≈ 1.6–2.4 × 单次：机制被完全印证。

但 FastInk 已经在规避它：`--worker-slots N` 用 `--max-connections N` 启动同一个 Obscura 进程，给每个槽位分配独立 CDP 连接和独立 context（`engine.rs` 开 N 条连接，`runtime.rs` 的 `cdp_free` 借还槽位，`browser_runtime.py` 同理）。这是为什么第 2 节修复一行之后，跨 URL 并发立刻变成真并行。

所以 ③ 正确的说法是：**同一连接多 context 不并行；并行度 = 连接数 = 槽位数（`--worker-slots`）≤ CPU 核数**（渲染是 CPU 型任务）。

## 4. 适用场景建议

- 同一目标 URL 被并发请求：single-flight 会让它们排队，调大 `--worker-slots` 也没用；靠 缓存（默认 30 s TTL，命中 p50 ~1 ms）或调用方去重。基准里的并发档位只反映排队延迟。
- 多个不同 URL 并发：`--worker rust` 下把 `--worker-slots` 设成 `min(CPU 核数, 4)`（现默认值），核多可以到 8；超过核数不会再快。1.25 核的小机器 1 槽即可。
- 要不要多连接：要，每条并发槽位一条 CDP 连接（现成机制，`--max-connections = --worker-slots`），额外内存 ~4–8 MB/连接。
- 要不要多进程：不需要（同进程多连接已能并行）；只有 CPU 核数不够时才加机器或多进程。
- 升级提醒：修复前用 `--worker rust` 的部署，`--worker-slots > 1` 实际没有生效（Obscura 槽位锁 = 1）。

## 复现

```sh
cd rust
cargo build --locked --release -j 4

# A. 同一 URL 的动态样本：串行 / 并发（旧口径，注意是 single-flight 排队；并发档已改用互不相同的 URL）
python3 -B bench_concurrency.py ./target/release/camoufox-replay --engine obscura \
  --obscura-executable /path/to/obscura --contexts 1,4,8 --tiers 2:12,4:12,8:16 \
  --service-arg=--worker --service-arg=rust --service-arg=--obscura-stealth \
  --service-arg=--spoof --service-arg=camoufox --out /tmp/conc

# B. 跨 URL 并发（绕过 缓存 single-flight）
python3 -B bench_targets_concurrency.py ./target/release/camoufox-replay \
  --obscura-executable /path/to/obscura --contexts 4 --concurrency 1,2,4,8 --kind sleep

# C. CDP 层：同一连接多 context vs 多连接
python3 -B cdp_multicontext.py --obscura /path/to/obscura --pages 4 --rounds 2
```
