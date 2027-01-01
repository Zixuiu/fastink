# 本地验收数据与平台说明

以下数据于 2026-12-30 在 Windows x86_64 本机用 release 二进制和仓库内置样本测得，命令为 `python -B measure_stats.py`（不传二进制时按平台取 `./target/release/camoufox-replay[.exe]`）。这是本地固定样本（含本地 mock Camoufox worker），不是真实线上流量，命中率和比例不代表部署后的真实表现。性能与通过率基线按 [benchmark.md](benchmark.md) 的三组数（检测站组 / 反爬站组 / 内存实测）用 `benchmark.py` 测量。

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

- 缓存是进程内 L0 LRU（`--cache-max-mib` 默认 16 MiB），键 = `sha256(url + Accept + Accept-Language + 出口 IP + policy)`，TTL 默认 5 分钟（`--cache-ttl-seconds` 默认 300）；过期后用 ETag/Last-Modified 条件请求刷新。缓存读取路径带跨请求 single-flight：同一 key 的并发请求只由一个领跑者去取上游 / 渲染，其余等待后重查缓存。它是**去重**不是并发，见 [benchmark.md](benchmark.md)。
- JS 转换 使用 `rquickjs`（QuickJS 绑定），不是 veri；每次转换独立上下文、16 MiB 内存上限、约 100 ms 时限。
- Windows 上 cgroup v2 参数会被拒绝；Camoufox 每 worker 使用 Job Object 内存上限。

## Windows RSS 复测（2026-12-30，端口 8801）

静态样本 5 次全部 200（首次 1.58 ms，之后约 10 ms 的缓存命中）；动态样本 5 次全部 200（冷启动 1327.6 ms，之后 70–267 ms）。该轮用的是重构前的分路由，现统一为 `/render?url=...&policy=...`。`/stats`：`requests=10`、`l0_cache=4`、`l1_http=1`、`legacy_chromium_requests=5`、`browser_hits=5`、`avg_rss_mb=188.92`、`peak_rss_mb=299.15`、`peak_rss_with_l4_mb=299.15`、`camoufox_share=0.0`，`browser.engine=chromium`、`launches=1`、`context_limit=4`。授权目标的浏览器渲染结果（200）会写回缓存，同一目标连续两次请求实测只触发 1 次浏览器请求、第 2 次计入 `l0_cache`。


## 会话一致性验收（2027-01-01）

脚本 `rust/accept_session.py` 检查三件事，任一条不过退出码为 1：

1. **同一 session_id 连续 10 次请求身份完全一致**：脚本起一个本地探针页，读 `navigator.userAgent`、`Intl.DateTimeFormat().resolvedOptions().timeZone`、WebGL `UNMASKED_RENDERER_WEBGL`、canvas 2D 数据哈希；10 次请求的这四个字段必须字节一致。
2. **Camoufox 会话 TTL 到期整体重建后不混用身份**：同一 `session_id` 过 TTL 后再请求，返回的 `session_id` / `identity_hash` 整体换新，重建后的身份在新的重复请求之间保持稳定，且新旧字段不是半旧半新。自起服务时把 TTL 压到秒级（`--session-ttl-seconds 45`）来观测重建，正式 TTL 是 30–45 分钟。
3. **`/render` 日志里 `backend_used` 只有一个值**：扫描服务日志里所有 `backend_used` 字段，要求每行至多一个值、全局只有一个值（没有逐请求切后端，也没有换层）。

```sh
# 已有服务
python3 rust/accept_session.py --base-url http://127.0.0.1:8793 --policy stealth --expected-backend camoufox --ttl-wait 0

# 自己拉起服务，秒级 TTL 观测重建
python3 rust/accept_session.py --binary rust/target/release/camoufox-replay --service-arg=--engine --service-arg=camoufox --service-arg=--camoufox-executable --service-arg=/usr/local/bin/camoufox --policy stealth --expected-backend camoufox --session-ttl-seconds 45 --ttl-wait 51
```

注：本轮（2027-01-01 18:5x UTC）重构后的 `/render?policy=...&session_id=...` 接口还没合入 cd11 上能跑的二进制，脚本按该接口写好但未在本机跑通；接口合入后直接执行上面的命令。
