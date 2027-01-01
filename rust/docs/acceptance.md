# 本地验收数据与平台说明

以下数据于 2026-12-30 在 Windows x86_64 本机用 release 二进制和仓库内置样本测得，命令为 `python -B measure_stats.py`（不传二进制时按平台取 `./target/release/camoufox-replay[.exe]`）。这是本地固定样本（含本地 mock Camoufox worker），不是真实线上流量，命中率和比例不代表部署后的真实表现。渲染延迟基线（串行/并发 p50/p95/p99）统一按 [perf-standard.md](perf-standard.md) 用 `bench_render.py` 测量，Windows/Linux 数值见该文档。

## 本地样本 `/stats` 结果

普通内置样本（`--engine chromium`，`--rss-mib 2048`）：

| 阶段 | requests | l0_cache | l1_http | revalidated_304 | blocked | camoufox_share | browser_share | avg_rss_mb | peak_rss_mb | peak_rss_with_l4_mb | backend_peak_rss_mb |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 静态样本、304 再验证和 3 个拒绝样本后 | 6 | 1 | 2 | 1 | 3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| 再加 changed、dynamic 两个浏览器样本后 | 8 | 1 | 2 | 1 | 3 | 0.0 | 0.25 | 0.0 | 0.0 | 0.0 | 0.0 |
| 空闲回收后 | 8 | 1 | 2 | 1 | 3 | 0.0 | 0.25 | 0.0 | 0.0 | 0.0 | 0.0 |

该轮浏览器 `launches=1`、`browser_hits=2`、`idle_closures=1`；`changed` 和 `dynamic` 走 Chromium 回放，计入 `legacy_chromium_requests=2`，`obscura_renders=0`。

Camoufox 改走路径（本地 mock worker，非真实 Camoufox）：`requests=2`、`obscura_renders=2`、`camoufox_renders=1`、`camoufox_share=0.5`，RSS 字段同样为 0。

RSS 采样在 Linux 读取 `/proc/*/status`，在 Windows 改用 ToolHelp 进程快照配合 `GetProcessMemoryInfo` 读取工作集，因此 Windows 上 `avg_rss_mb`、`peak_rss_mb`、`peak_rss_with_l4_mb`、`backend_peak_rss_mb` 不再恒为 0。上面记录的 Windows 历史数据是在该修复之前采集的；最新内存水位可用 `python3 -B measure_stats.py ./target/release/camoufox-replay` 复测。

## aarch64 可编译性

- 本机已安装 target：`x86_64-pc-windows-gnu`、`x86_64-unknown-linux-gnu`；未安装 `aarch64-unknown-linux-gnu`。
- 尝试 `rustup target add aarch64-unknown-linux-gnu` 下载 `rust-std` 超时，未完成安装。
- `cargo check --offline --target aarch64-unknown-linux-gnu` 在依赖检查阶段报 `error[E0463]: can't find crate for 'std'`，确认原因是缺少该 target 的标准库。
- 因此当前无法在本机给出 aarch64 编译通过的结论。补装 target 后还需要可用的 aarch64 Linux 交叉 C 工具链/链接器（项目依赖含 C/汇编构建的加密和 QuickJS 组件），再用 `CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc cargo check --target aarch64-unknown-linux-gnu` 验证。

## 文档对齐备注

- L0 为容量 256 的进程内 LRU 缓存，键包含 URL、Accept、Accept-Language 和出口 IP，TTL 默认 30 秒；过期后用 ETag/Last-Modified 条件请求刷新。当前缓存锁不提供跨请求 single-flight。
- 静态提取 使用 `rquickjs`（QuickJS 绑定），不是 veri；每次转换独立上下文、16 MiB 内存上限、约 100 ms 时限。
- Windows 上 cgroup v2 参数会被拒绝；Camoufox 每 worker 使用 Job Object 内存上限。

## Windows RSS 复测（2026-12-30，端口 8801）

`/render/static` 5 次全部 200（首次 1.58 ms，之后约 10 ms 的 L0 命中）；`/render/dynamic` 5 次全部 200（冷启动 1327.6 ms，之后 70–267 ms）。`/stats`：`requests=10`、`l0_cache=4`、`l1_http=1`、`legacy_chromium_requests=5`、`browser_hits=5`、`avg_rss_mb=188.92`、`peak_rss_mb=299.15`、`peak_rss_with_l4_mb=299.15`、`camoufox_share=0.0`，`browser.engine=chromium`、`launches=1`、`context_limit=4`。授权目标的浏览器渲染结果（200）会写回 L0，同一目标连续两次请求实测只触发 1 次浏览器请求、第 2 次计入 `l0_cache`。
