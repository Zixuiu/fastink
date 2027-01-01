# 渲染性能测试标准（Linux / Windows 通用）

本标准定义 FastInk 本地内置样本的渲染性能验收口径，Windows 与 Linux 使用同一套指标、同一套采样参数和同一个脚本 `rust/bench_render.py`。两边只差构建方式、启动方式和 Obscura 引擎（Linux 默认 Obscura，Windows 默认 Chromium）。

## 指标定义

- 延迟：客户端从发出请求到读完响应体的耗时（毫秒）。p50/p95/p99 用 nearest-rank 计算，即升序第 `ceil(p/100 × N)` 个样本。
- 串行：每条路由先预热 1 次（不计入样本），再逐条请求、无间隔。
- 并发：固定客户端数 N，一次性发出 M 个请求；报告 p50/p95/p99 和吞吐 `rps = M / 总耗时`。
- 成功判定：HTTP 200 且快照正文包含路由标记——`/render/static` 包含 `Version 1`，`/render/dynamic` 包含 `Rendered by JavaScript`。
- `/stats` 口径：采样前后各读一次，对比 `requests`、`l0_cache`、`l1_http`、`obscura_renders`、`camoufox_renders`、`failed`、`avg_rss_mb`、`peak_rss_mb`、`camoufox_share`、`browser.launches`、`browser.context_limit`。RSS 数值以 MiB 计（Linux 读 `/proc`，Windows 用 ToolHelp 进程工作集）。
- 缓存口径（2026-12-31 起）：`/render/dynamic` 的串行与并发采样都带 `Cache-Control: no-cache`（服务对带该请求头的请求跳过 L0 读取并重新渲染），用来量 Obscura 引擎的真实耗时；同一轮里另外单独采一组不带头的「串行(带缓存)」样本，量同一 URL 在默认 30 秒 TTL 内命中 L0 的端到端延迟。两列都报，判定标准相同。

## 采样参数

| 项目 | 固定值 |
| --- | --- |
| 预热 | 每路由 1 次，不计入统计 |
| 串行样本 | `/render/static` 30 次，`/render/dynamic` 20 次 |
| 并发档位 | 4 客户端 × 12 请求、8 客户端 × 16 请求（每路由） |
| 请求顺序 | 先串行（static → dynamic），再按档位并发；同一档位内 static → dynamic |
| 缓存 TTL | 服务默认 30 秒（walk 期间重访走 L0） |
| 引擎 | 按平台默认：Linux `obscura`，Windows `chromium` |
| 服务参数 | 脚本拉起时默认 `--port 0`；为保持浏览器热复用，Windows 建议再传 `--rss-mib 2048` |

## 可复现命令

脚本会用 `--port 0` 拉起内置样本服务，不会占用固定端口。

Linux（在 `rust/` 目录，release 二进制）：

```sh
cargo build --locked --release
python3 -B bench_render.py ./target/release/camoufox-replay --engine obscura \
  --json /tmp/linux-bench.json
```

Windows（PowerShell 或 Git Bash，release 二进制）：

```powershell
cargo build --locked --release
python -B bench_render.py .\target\release\camoufox-replay.exe --engine chromium `
  --service-arg=--rss-mib --service-arg=2048 --json $env:TEMP\win-bench.json
```

同时给 Windows 和 Linux 写同一份 JSON 便于对照，也可直接指向已运行的服务（例如 8793）：

```sh
python3 -B bench_render.py --base-url http://127.0.0.1:8793 --json /tmp/bench.json
```

注意：

- Windows 默认 `--rss-mib` 对 Chromium 是 512 MiB，采样中浏览器会反复回收重启（本轮实测 `browser.launches` 达 28，static p50 约 10 ms、dynamic p50 约 748 ms）；固定 `--rss-mib 2048` 后 `launches=1`，才是可对照的热命中基线。
- Linux 容器里 Obscura 并发上限由 CPU 核数决定（1.25 核容器 `context_limit=1`），并发档 dynamic 会排队，p50 随客户端数线性上升；Windows 本机 `context_limit=4`。对照并发数字时要同时看 `/stats` 的 `browser.context_limit`。
- 并发档打的是同一个 URL，服务端 L0 的 single-flight 会把同 key 的并发请求串起来（只有一个请求进浏览器，其余等待后重查缓存），所以 dynamic 并发档量到的是排队时长，p50 随客户端数线性上升是预期行为，不代表引擎并行能力。跨 URL 并发用 `bench_targets_concurrency.py` 量（见 [concurrency-claims-review.md](concurrency-claims-review.md)）。
- `--worker rust` 的 Camoufox 尝试值（Linux 曾测出 15946 ms，已回滚）不进入正式基线。正式基线只用默认 `--worker auto`。
- L0 缓存默认 30 秒（`--cache-ttl-seconds`）；同一路由的重复请求（含 `/render/dynamic`）在 TTL 内直接命中缓存、不再访问上游或浏览器。只比较引擎渲染耗时（不复用缓存结果）时，启动服务加 `--cache-ttl-seconds 0` 关闭 L0。
- 共享宿主机负载会显著放大 p95/p99；每次复跑都记录日期、宿主负载和 `/stats` 快照。

## 2026-12-30 基线对照

### Linux（云电脑 x86_64，共享宿主机，Obscura=Obscura，`--base-url http://127.0.0.1:8793`）

| 路由 | 模式 | 样本数 | p50 | p95 | p99 | min / max | 成功率 | 内容校验 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `/render/static` | 串行 | 30 | 0.7 ms | 3.3 ms | 4.1 ms | 0.3 / 4.1 ms | 30/30 200 | 30/30 |
| `/render/dynamic` | 串行 | 20 | 230.9 ms | 339.8 ms | 380.4 ms | 144.5 / 380.4 ms | 20/20 200 | 20/20 |
| `/render/static` | 并发 4 | 12 | 1.7 ms | 5.2 ms | 5.2 ms | 0.8 / 5.2 ms | 12/12 200 | 12/12 |
| `/render/dynamic` | 并发 4 | 12 | 636.8 ms | 839.4 ms | 839.4 ms | 334.5 / 839.4 ms | 12/12 200 | 12/12 |
| `/render/static` | 并发 8 | 16 | 8.1 ms | 14.8 ms | 14.8 ms | 2.8 / 14.8 ms | 16/16 200 | 16/16 |
| `/render/dynamic` | 并发 8 | 16 | 1857.4 ms | 3033.7 ms | 3033.7 ms | 322.0 / 3033.7 ms | 16/16 200 | 16/16 |

`/stats` 增量：requests +108、l0_cache +58、l1_http +1、obscura_renders +49、camoufox_renders +0、failed +0；`avg_rss_mb` 190.6、`peak_rss_mb` 239.7、`browser.launches` 2、`browser.context_limit` 1。与前次 wave2 记录的 dynamic p50 230.6 ms 一致。

### Windows（本机 x86_64，release 二进制，`--engine chromium --rss-mib 2048`）

| 路由 | 模式 | 样本数 | p50 | p95 | p99 | min / max | 成功率 | 内容校验 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `/render/static` | 串行 | 30 | 0.4 ms | 0.6 ms | 0.6 ms | 0.4 / 0.6 ms | 30/30 200 | 30/30 |
| `/render/dynamic` | 串行 | 20 | 39.0 ms | 136.2 ms | 141.1 ms | 28.9 / 141.1 ms | 20/20 200 | 20/20 |
| `/render/static` | 并发 4 | 12 | 1.6 ms | 8.9 ms | 8.9 ms | 1.2 / 8.9 ms | 12/12 200 | 12/12 |
| `/render/dynamic` | 并发 4 | 12 | 101.9 ms | 244.9 ms | 244.9 ms | 59.1 / 244.9 ms | 12/12 200 | 12/12 |
| `/render/static` | 并发 8 | 16 | 2.6 ms | 4.5 ms | 4.5 ms | 1.2 / 4.5 ms | 16/16 200 | 16/16 |
| `/render/dynamic` | 并发 8 | 16 | 235.1 ms | 355.8 ms | 355.8 ms | 136.0 / 355.8 ms | 16/16 200 | 16/16 |

`/stats` 增量：requests +108、l0_cache +58、l1_http +1、obscura_renders +0（Chromium 回放计入 `legacy_chromium_requests`）、camoufox_renders +0、failed +0；`avg_rss_mb` 1024.1、`peak_rss_mb` 1712.9、`browser.launches` 1、`browser.context_limit` 4。

### 两边对照要点

- static 两边都是 L0 命中：Linux 0.7 ms、Windows 0.4 ms，同一量级；p95 受调度抖动影响。
- dynamic 串行：Linux Obscura p50 230.9 ms，Windows Chromium p50 39.0 ms（同机热页面复用）；不能跨引擎直接比较，只与同一引擎的历史值比。
- 并发 dynamic：Linux `context_limit=1` 全部串行排队（并发 8 时 p50 1.86 s），Windows `context_limit=4` 时 8 客户端 p50 235 ms。
- 内存：Windows 的 `avg_rss_mb`/`peak_rss_mb` 含 Chromium 进程工作集（本轮 avg 1024 MB、peak 1713 MB）；Linux 本轮 avg 191 MB、peak 240 MB（服务 + Obscura）。两边都按同一 `/stats` 字段读取，但进程组成不同。
- Camoufox / 真实公网站点不在本标准内，单独按 README 的 CAPY-117 记录；不要把尝试性的 `--worker rust` Camoufox 数据写进基线。

## 优化方向（Linux/Windows 统一）

总方向：快、省内存、效率高——延迟越低越好，能同时开的渲染窗口越多越好（`context_limit` 越大越好），内存占用越低越好（peak/avg RSS 低、回收重启次数少）。

要盯的 `/stats` 指标：`browser.context_limit`、`browser.launches`、`browser.idle_closures` / `rss_closures` / `restart_closures`、`peak_rss_bytes` / `avg_rss_mb`、`blocked_images` / `blocked_fonts` / `blocked_media` / `blocked_trackers`、`cgroup_oom_kills`、`browser.engine`、`l0_cache` 命中。

当前基线：

- Windows：`/render/static` p50 0.4 ms，`/render/dynamic` p50 39 ms，`context_limit` 4。
- Linux 8793：static 0.7 ms，dynamic 230.9 ms（旧二进制）/ 300.0 ms（新二进制默认 worker）；`--worker rust` 曾测到 15946 ms，已回滚。

已知优化方向：

- 给 Linux 机器加 CPU 核，提高 `context_limit`。
- 查清 Obscura 比 Chromium 慢约 6 倍的原因，或统一两边引擎。
- 修 `--worker rust` 每次冷启动浏览器的问题。
- 两边都做浏览器预热池（Obscura/Camoufox 启动预热已默认开启，见下节）。

## 启动预热（2026-12-30）

服务启动后异步预热 Obscura 浏览器（一个空闲实例 + FixturePool 里一个预热页），配置 Camoufox 时同时预热 Camoufox；传 `--no-prewarm` 关闭。预热实例同样受 `--idle-seconds` 空闲回收与 `--rss-mib` 水位回收约束。

实测（本机 32 核、宿主 load ~40，Obscura 0.1.0-dev，Obscura 预热 3 次）：`/render/dynamic` 首个请求 211–498 ms（中位 411 ms），不预热时 2016–2501 ms（中位 2274 ms）；`browser.launches` 均为 1。Obscura 进程稳态 RSS 预热后 31–41 MiB、首个请求后 57–60 MiB（< 80 MiB 门线），服务进程树峰值 225–244 MiB，与不预热时的 240–246 MiB 持平。


## L0 缓存命中实测（2026-12-30，设备 5e664cc90d01，Obscura=Obscura）

同一 URL（`/render/dynamic`）在 30 秒 TTL 内的重复请求：预热 1 次后连续请求 50 次，对比关闭缓存（`--cache-ttl-seconds 0`）与开启缓存（默认 30 秒）。CPU 为服务进程树（含浏览器子进程）的 `/proc` utime+stime 增量，RSS 取 `/stats` 的进程树采样。

| 模式 | 样本 | p50 | p95 | 每请求 CPU | Obscura 渲染次数 | L0 命中 | 峰值 RSS | 平均 RSS |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 关闭缓存（`--cache-ttl-seconds 0`） | 50 | 139.5 ms | 228.6 ms | 19.8 ms | 50 | 0 | 258.5 MB | 212.6 MB |
| 开启缓存（TTL 30 秒） | 50 | 1.28 ms | 2.25 ms | 0.6 ms | 0 | 50 | 226.3 MB | 99.1 MB |

- 命中时延 p50 从 139.5 ms 降到 1.28 ms（约 109 倍），p95 228.6 → 2.25 ms；重复请求不再触发 Obscura 浏览器（50 → 0），每请求进程树 CPU 约降到 1/30（共享宿主机上 CPU 绝对值波动较大，同一轮另测到关闭缓存 88.0 ms/请求、开启 1.0 ms/请求）。
- 缓存条目很小（该页 `approx_bytes` 145），/stats 的 `cache` 字段：`entries` 1、`approx_bytes` 145、`ttl_seconds` 30、`evictions` 0。
- 失效验证（TTL 2 秒的实测）：第二次请求命中缓存（`obscura_renders` 不变）；带 `Cache-Control: no-cache` 立即重新渲染；TTL 到期后重新渲染；`POST /cache/invalidate?url=<URL 编码>` 返回 `{"invalidated":1}` 且下一次请求重新渲染。
- 复现脚本：`/root/.capy/work/cache-bench.py <release 二进制> <obscura 二进制> 50`（设备本地脚本，未入库）。
