# 本地验收数据与平台说明

以下数据于 2026-12-30 在 Windows x86_64 本机用 release 二进制和仓库内置样本测得，命令为 `python -B measure_stats.py`（不传二进制时按平台取 `./target/release/fastink-engine[.exe]`）。这是本地固定样本（含本地 mock Camoufox worker），不是真实线上流量，命中率和比例不代表部署后的真实表现。性能与通过率基线按 [benchmark.md](benchmark.md) 的三组数（检测站组 / 反爬站组 / 内存实测）用 `benchmark.py` 测量。

## 本地样本 `/stats` 结果

普通内置样本（`--engine chromium`，`--rss-mib 2048`）：

| 阶段 | requests | l0_cache | l1_http | revalidated_304 | blocked | browser_share | avg_rss_mb | peak_rss_mb | peak_rss_with_backend_mb | backend_peak_rss_mb |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 静态样本、304 再验证和 3 个拒绝样本后 | 6 | 1 | 2 | 1 | 3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| 再加 changed、dynamic 两个浏览器样本后 | 8 | 1 | 2 | 1 | 3 | 0.0 | 0.25 | 0.0 | 0.0 | 0.0 | 0.0 |
| 空闲回收后 | 8 | 1 | 2 | 1 | 3 | 0.0 | 0.25 | 0.0 | 0.0 | 0.0 | 0.0 |

该轮浏览器 `launches=1`、`browser_hits=2`、`idle_closures=1`；`changed` 和 `dynamic` 走 Chromium 回放，计入 `legacy_chromium_requests=2`，`obscura_renders=0`。

Camoufox 改走路径（本地 mock worker，非真实 Camoufox）：`requests=2`、`obscura_renders=2`、`camoufox_renders=1`、`camoufox_share=0.5`，RSS 字段同样为 0。

RSS 采样在 Linux 读取 `/proc/*/status`，在 Windows 改用 ToolHelp 进程快照配合 `GetProcessMemoryInfo` 读取工作集，因此 Windows 上 `avg_rss_mb`、`peak_rss_mb`、`peak_rss_with_l4_mb`、`backend_peak_rss_mb` 不再恒为 0。上面记录的 Windows 历史数据是在该修复之前采集的；最新内存水位可用 `python3 -B measure_stats.py ./target/release/fastink-engine` 复测。

## aarch64 可编译性

- 本机已安装 target：`x86_64-pc-windows-gnu`、`x86_64-unknown-linux-gnu`；未安装 `aarch64-unknown-linux-gnu`。
- 尝试 `rustup target add aarch64-unknown-linux-gnu` 下载 `rust-std` 超时，未完成安装。
- `cargo check --offline --target aarch64-unknown-linux-gnu` 在依赖检查阶段报 `error[E0463]: can't find crate for 'std'`，确认原因是缺少该 target 的标准库。
- 因此当前无法在本机给出 aarch64 编译通过的结论。补装 target 后还需要可用的 aarch64 Linux 交叉 C 工具链/链接器（项目依赖含 C/汇编构建的加密和 QuickJS 组件），再用 `CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc cargo check --target aarch64-unknown-linux-gnu` 验证。

## 文档对齐备注

- 缓存是进程内 L0 LRU（`--cache-max-mib` 默认 16 MiB），键 = `sha256(url + Accept + Accept-Language + 出口 IP + policy)`，TTL 默认 5 分钟（`--cache-ttl-seconds` 默认 300）；过期后用 ETag/Last-Modified 条件请求刷新。缓存读取路径带跨请求 single-flight：同一 key 的并发请求只由一个领跑者去取上游 / 渲染，其余等待后重查缓存。它是**去重**不是并发，见 [benchmark.md](benchmark.md)。
- JS 转换 使用 `rquickjs`（QuickJS 绑定），不是 veri；每次转换独立上下文、16 MiB 内存上限、约 100 ms 时限。
- Windows 上 cgroup v2 参数会被拒绝；每 worker 的内存上限在 Windows 上用 Job Object（`--backend-memory-mib`）。

## Windows RSS 复测（2026-12-30，端口 8801）

静态样本 5 次全部 200（首次 1.58 ms，之后约 10 ms 的缓存命中）；动态样本 5 次全部 200（冷启动 1327.6 ms，之后 70–267 ms）。该轮用的是重构前的分路由，现统一为 `/render?url=...&policy=...`。`/stats`：`requests=10`、`l0_cache=4`、`l1_http=1`、`legacy_chromium_requests=5`、`browser_hits=5`、`avg_rss_mb=188.92`、`peak_rss_mb=299.15`、`peak_rss_with_l4_mb=299.15`、`camoufox_share=0.0`，`browser.engine=chromium`、`launches=1`、`context_limit=4`。授权目标的浏览器渲染结果（200）会写回缓存，同一目标连续两次请求实测只触发 1 次浏览器请求、第 2 次计入 `l0_cache`。


## 会话一致性验收（2027-01-01）

脚本 `rust/accept_session.py` 检查三件事，任一条不过退出码为 1：

1. **同一 session_id 连续 10 次请求身份完全一致**：脚本起一个本地探针页，读 `navigator.userAgent`、`Intl.DateTimeFormat().resolvedOptions().timeZone`、WebGL `UNMASKED_RENDERER_WEBGL`、canvas 2D 数据哈希；10 次请求的这四个字段必须字节一致。
2. **会话 TTL 到期整体重建后不混用身份**：同一 `session_id` 过 TTL 后再请求，返回的 `session_id` / `identity_hash` 整体换新，重建后的身份在新的重复请求之间保持稳定，且新旧字段不是半旧半新。自起服务时把 TTL 压到秒级（`--session-ttl-seconds 45`）来观测重建，正式 TTL 是 30–45 分钟。
3. **`/render` 日志里 `backend_used` 只有一个值**：扫描服务日志里所有 `backend_used` 字段，要求每行至多一个值、全局只有一个值（没有逐请求切后端，也没有换层）。

```sh
# 已有服务
python3 rust/accept_session.py --base-url http://127.0.0.1:8793 --policy stealth --ttl-wait 0

# 自己拉起服务，秒级 TTL 观测重建
python3 rust/accept_session.py --binary rust/target/release/fastink-engine --policy stealth --session-ttl-seconds 45 --ttl-wait 51
```

注：本轮（2027-01-01 18:5x UTC）重构后的 `/render?policy=...&session_id=...` 接口还没合入 cd11 上能跑的二进制，脚本按该接口写好但未在本机跑通；接口合入后直接执行上面的命令。

## policy=stealth 档实测（2027-01-02，临时机 e043b9d7c006）

同一套引擎两档，之前所有验收数字都来自 `economy`；这一节补上 `stealth` 档。基线 main `ac1cf4b`（含 CAPY-356 V8 50/50、CAPY-359 Navigator lie 清零 + 本节的 canvas 噪点种子与 SwiftShader 两处修复），重编产物：`obscura` release-dist `ff931224…`（87,796,816 字节）、`fastink-engine` `ed07665b…`（19,513,936 字节）。

```sh
fastink-engine --port 8911 --policy stealth \
  --engine-executable /root/obscura/target/release-dist/obscura \
  --engine-stealth --spoof identity --workers 1 \
  --idle-seconds 900 --targets targets.json --no-prewarm
```

stealth 档身份（从 worker 进程 `FASTINK_DEVICE_PROFILE` 读出，每会话随机一档）：macOS（Chrome 146，MacIntel）、en-US / America/Los_Angeles、屏幕 1440×900（avail 1440×860，dpr 1）、hardwareConcurrency 4、deviceMemory 8、**WebGL 软件渲染**（`Mesa` / `llvmpipe (LLVM 18.1.8, 256 bits)`）。同轮抓到的 stealth 身份还有 Windows/Chrome 145/en-US Chicago/1366×768 等，都是企业档池子。`economy` 档同机对照身份是 Linux 1920×1080、hc 6、NVIDIA RTX 3060。

| 检测项 | stealth 实测 | economy 对照（CAPY-358 / 354 / 356 记录） |
| --- | --- | --- |
| CreepJS `chromium` | **false** | false |
| CreepJS `% like headless` / `% headless` / `% stealth` | **0% / 0% / 0%** | 0% / 0% / 0% |
| CreepJS `lies` | **0**（页面无 `lies` 段） | 0（CAPY-359 后） |
| CreepJS WebGL | `params (78)` `cfe1995e`、`exts (66)` `1de0171c`、`images` `d7c5d5a9`，GPU 读数是 profile 里的软件渲染（无 blocked / 无 lie） | 78 / 66，GPU 为 NVIDIA |
| CreepJS FP ID（同身份同流程跑两次） | 两次都是 `00b879f79b6f…`（稳定） | 稳定 |
| browserleaks fonts | 出表：Font Metrics + Unicode Glyphs，`U+20B9 891,2100`（一行 6 列一致） | 正常（891/2100） |
| v8 行为探针 | **50/50**（en-US 会话） | 50/50（CAPY-356） |
| FingerprintJS 10 个身份种子 | **10/10 visitor id 互不相同**；同一 seed（202）重跑两次都是 `2ef495b86027…` | 全不同、同 seed 稳定 |
| Cloudflare Turnstile demo（20 次） | **20/20 通过（100%）**，无 409、无异常 | 20/20（CAPY-350） |

stealth 相对 economy 的行为差异只在「设备档 + 代理档」：企业档屏幕池（1366×768 / 1920×1080 / 1600×900 / 1440×900）、固定 hc4/dm8、WebGL 软件渲染身份（llvmpipe），以及 `--stealth-proxy-url` 的强代理池（未配置时回落到普通代理池）。引擎、V8、布局、检测项判定完全一致。

顺带记录：v8 探针的 `intl.dtf-locale` 硬编码期望 `en-US`，会话随到非 en 语种身份（如 pt-BR / America/Sao_Paulo、de-DE）时这一条会红，是探针口径问题，不是引擎缺陷；en-US 会话 50/50。

### 本轮修掉的两处 stealth 档破绽

1. **canvas 噪点种子没生效（10 个种子同一个指纹）**
   - 现象：固定同一身份、只换 `canvas_noise_seed` 时 FingerprintJS 的 visitor id 完全相同（`473ceb7e…`），`toDataURL` / `getImageData` 的像素哈希也一模一样——canvas 噪点等于关闭。
   - 根因：原生改造后 bootstrap 里的 `_obNoiseSeed()` JS 辅助函数已删（种子改由 `__obscura_canvas_noise_seed` 全局下发），但 skia 噪点路径 `_finalizePixels()` 仍按 `typeof _obNoiseSeed === 'function'` 取种子，条件永远为假 → `noise = 0`。
   - 修复：`rust/obscura-kernel/kernel_patch.py`（`apply_skia_canvas` / `apply_clean_getimagedata`）改为 `_obNoiseSeed` 存在时用它，否则读 `globalThis.__obscura_canvas_noise_seed`；`getImageData` 路径仍传 `false` 保持干净。
   - 修后：同 seed 稳定（202 两次 `2ef495b86027…`）、10 个 seed 10 个不同 id。
2. **企业档 SwiftShader 被 CreepJS 标 `like headless 6%`**
   - 现象：抓到 SwiftShader 身份的 stealth 会话，CreepJS `like headless` 6%（`hasSwiftShader`），其余 0%、lies 0；同一身份把 WebGL 换成 llvmpipe 后回到 0%。
   - 修复：`rust/src/session.rs` 的 `ENTERPRISE_GPUS` 只保留 `Mesa` / `llvmpipe (LLVM 18.1.8, 256 bits)`（软件渲染无 GPU 的设定不变，但不再用被 CreepJS 点名的 SwiftShader 字符串）。
   - 修后：stealth `like headless` 0%，`cargo test --release` 57 passed。
