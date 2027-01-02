# FastInk 路线图：八阶段进度与实测数字（长期维护）

给后续每次接手的人看的一页总账：八个阶段各自做到哪、仓库里已经有哪条实测数字、还差什么、以及怎么把仓库里已有的入口跑起来。

口径：

- **只写仓库里已有的记录**。每个数字后面标出处文件，出处里没有的数这里不写；出处只记了「没有实测」的项，这里如实写「仓库内暂无记录」。
- 版本与状态截至 `2027-01-02`（含 00:00–01:20 这一轮的提交与实测），以 `main` 上的提交和文件为准。
- 交付物是**单二进制单引擎** `fastink-engine`（Obscura 内核）；`policy=economy|stealth` 是同一引擎的两档 profile 难度，不是两个后端（见 [architecture.md](architecture.md)）。历史文档里出现的 Camoufox 只是当时的对照臂，不是交付物。

## 1. 八阶段进度表

| 阶段 | 状态 | 已落地的 commit / 文件 | 实测数字（仓库记录） | 剩余缺口 |
| --- | --- | --- | --- | --- |
| 0 CI 焊门 | 已完成（CI 已转绿） | `a1f774e`：`.github/workflows/anti-regression.yml`、`scripts/anti-regression.sh`、`bench/detection/` 骨架；`08aac67` / `7c61146` 包名与 CLI 改名 `fastink-engine`（CAPY-324）；文档 [anti-regression.md](anti-regression.md) | 四条硬检查：ps 无 camoufox/firefox、ldd 无 mozjs/libxul、源码无 `execve`/`playwright`/`Command::new("camoufox`、Cargo 包名不含 camoufox；`source-guard` 约 10 秒、`binary-guard` 5–10 分钟（[anti-regression.md](anti-regression.md)）；2027-01-02 在 `7c61146` 上的 run `53225168174`：`source-guard` 与 `binary-guard` 都是 success，检查 4 转绿（Captain artifacts `reports/CAPY-347.md`、[anti-regression.md](anti-regression.md)） | `main` 没开分支保护，门靠 CI 红灯 + 合入前自觉（[anti-regression.md](anti-regression.md)「CI 触发条件」注） |
| 1 JS 下沉 Rust | 进行中 | `61751f2`（原生 device-profile 绑定）、`c7bfc29`（device-profile crate）、`ee8d007`（forged 噪点种子）、`3037ddb`（`device-profile/src/native_bindings.rs` 的 native window/`navigator.userAgentData`/Intl getter 与 `noise.rs` 的 canvas/audio 确定性噪点进 main，bootstrap.js 在 `__obscura_native_profile` 时跳过对应块）；`rust/obscura-kernel/kernel_patch.py` 的 `apply_device_profile_js` 把 navigator 值交给原生 getter | 下沉后 V8 探针：带原生 profile（`FASTINK_DEVICE_PROFILE` + `TZ`）**47–48/50**（4 个随机会话身份），与不带 profile 的 JS 伪装路径同分，红项集合一致；原生 getter 把 `Navigator.prototype` 自有属性数 17 → 29、`navigator.userAgentData` 变原生对象 | bootstrap.js 里剩余的伪装层与大批 getter 还没全部搬完（`3037ddb` 合入的只是一批） |
| 2 layout | 已完成（20/20 全过） | `4691d64`、`04c4af5`、`c521065`、`95be4fa`（第二轮修掉最后 5 页）：`rust/obscura-kernel/layout_patch.py`（幂等，`build.sh --patch` 自动打）、`tools/layout_diff.py` + 20 个确定性 fixture；文档 [layout-parity-harness.md](layout-parity-harness.md) | 失败页（>2px 或元素缺失）**20/20 → 5/20 → 0/20**；最大像素误差 **727px → 259px → 2.0px**；超阈值元素-属性对 **47 → 19 → 0**；categorical 样式差异 **589 → 8 → 8**（余下 8 条是 06/13/17 页的颜色与字体串，不影响几何）（[layout-parity-harness.md](layout-parity-harness.md)「2027-01-01 实测」「第二轮」） | 几何已 0 失败；categorical 样式差异 8 条仍在（不影响几何） |
| 3 TLS 回归 | 已完成 | `d4b28c3`（`fixtures/tls/chrome-{145,146,147}.bin` + `tools/tls_fixture_diff.py` + `tools/tls_acceptance.py` + `clienthello_dump` 示例）、`3c0b49f`、`59d167c`、`55fa073`（Chrome 159 身份 fixture）；文档 [network-fingerprint-alignment.md](network-fingerprint-alignment.md) | Obscura `--stealth` JA4 = `t13d1516h2_8daaf6152771_d8a2da3f94cd`，与真 Chrome 143/144/145/146 **逐字符一致**；UA 覆盖 143/144/145/146 四档 JA4 均相同；验收矩阵 `tools/tls_acceptance.py --profiles 10 --versions 145,146,147` 实测 **30/30 全过**（30/30 这个计数记录在 Captain artifacts 的 `reports/CAPY-328.md`，仓库内只有同一矩阵的命令与口径，见 [network-fingerprint-alignment.md](network-fingerprint-alignment.md)「回归测试」） | Chrome 159 的 JA4 已实测为 `t13d1518h2_8daaf6152771_4980c97edce0`（扩展数 16→18），但 wreq-util 内置档位最高到 Chrome148，**159 不新增档位，UA 加权表沿用 143–147**（[network-fingerprint-alignment.md](network-fingerprint-alignment.md)「真 Chrome 159 实测」） |
| 4 canvas·WebGL·字体·音频 | 进行中 | `8182bec`、`c972b3e`、`187a00f`：`rust/obscura-kernel/kernel_patch.py`（webgl/forged 噪点）、`webgl_runtime.sh`、`font_patch.py`；`728f736`（WebGL 身份合入 main：默认 `getContext` 返回真对象 + SwiftShader 身份，[webgl-software-rendering.md](webgl-software-rendering.md)）；`3037ddb`（Rust 侧 canvas/audio 确定性噪点 `rust/device-profile/src/noise.rs`）；`0c69cdb`（OffscreenCanvas 接上软件 WebGL，CAPY-345）；`20e1be5` / `c976420`（修 664996c 的 UA 守卫导致的 chromium 回退，CAPY-342）；文档 [detection-panel.md](detection-panel.md)、[render-parity.md](render-parity.md)、[webgl-software-rendering.md](webgl-software-rendering.md) | SwiftShader 真渲染：画红三角 `readPixels` 两次哈希一致 `7437bbc5`、中心像素 `[255,0,0,255]`、`glError=0`；`VENDOR/RENDERER` = `WebKit` / `WebKit WebGL`，扩展表 WebGL1 35 个 / WebGL2 29 个与 Chrome 逐项相同；WebGL 页峰值 80.8 MiB vs 无 WebGL 页 42.5 MiB；Canvas 签名每轮不同、唯一性 100%（[webgl-software-rendering.md](webgl-software-rendering.md)、[fingerprint-baseline.md](fingerprint-baseline.md)）。**WebGL 身份（`728f736`）**：默认 `getContext('webgl'\|'webgl2')` 返回真对象（`[object WebGLRenderingContext]` / `[object WebGL2RenderingContext]`），`UNMASKED_VENDOR_WEBGL` = `Google Inc. (Google)`、`UNMASKED_RENDERER_WEBGL` = `ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)`，扩展 WebGL1 36 个 / WebGL2 30 个，46 项参数与真 Chromium 156 + SwiftShader **零差异**（[webgl-software-rendering.md](webgl-software-rendering.md)、`rust/obscura-kernel/webgl_identity_probe.py`）。**画布真光栅化 + seed 噪点（CAPY-316）**：形状绘制同 seed 跨进程字节一致、10 个 seed 10 个不同哈希（Captain artifacts 的 CAPY-316 复测；仓库内暂无记录）。**CreepJS 复测（CAPY-345，含 OffscreenCanvas WebGL 补丁的新编）**：`chromium: false`、`like headless` 0%、`headless` 0%、`stealth` 0%、lies 2 条（Screen `bb9079de`、Fonts `45d08730`，已进 `lies < 5` 门线）、WebGL 段 `params (78) 57a605ae` / `exts (66) 1de0171c` / gpu SwiftShader 串；HTMLCanvas 与 OffscreenCanvas、主框架与 iframe 都拿到 36 扩展 WebGL 对象；`performance.getEntries()` 4 条（1 navigation + 3 resource）；其余 Canvas 2d / Audio / Navigator / WebRTC / DOMRect 段仍 blocked（Captain artifacts `reports/CAPY-345.md`；WebGL 部分见 [webgl-software-rendering.md](webgl-software-rendering.md)「OffscreenCanvas 也走软件 WebGL（CAPY-345）」）。旧值（CAPY-310）：33% / 13% / 20%、lies 6、WebGL 默认 blocked（Captain artifacts 的 CAPY-310 复测；仓库内暂无记录） | 字体度量仍是硬缺口：browserleaks Fonts 的 Font Metrics 全为 `0,2100`（2026-12-31 部署版 0.3.0 基线，[detection-panel.md](detection-panel.md)）；渲染对齐里 `system-ui` 700 字重等 2 条几何断言失败（[render-parity.md](render-parity.md)，确定性 CSS 样本像素一致 74/91、几何断言 326/330）；pixelscan 扫描停在 `Collecting Data…`；**文字绘制跨进程不稳定**（CAPY-316 实测，引擎既有问题）；可选 feature `webgl-swiftshader` 未单独编译实测；行内元素宽高 / 字体页复测还未合（CAPY-344 已实测 0×0→77×145，机器没后等新机验证，Captain artifacts `NOTES.md`「2027-01-02 00:56 机器现状」） |
| 5 V8 50 项 | 进行中（48/50 通过） | `a3ad12d`：`tools/v8_behavior_probe.py`（50 项，期望值钉真 Chrome 151 实测）；`664996c`、`0750fa3`（修掉 18 条红项：Chrome 栈格式、native source / getter 标记、`Symbol.toStringTag`、Window/Screen 原型链、亚毫秒 `performance` 秒表）；`48e9cb2`（文档记录结果）；文档 [v8-behavior-probe.md](v8-behavior-probe.md) | 测试台在真 Chrome 上 `50/50 pass`；引擎侧（最新 main + kernel_patch，`fastink-engine --policy economy --obscura-stealth --spoof identity`）红项 **18 → 2**、**48/50 通过**（[v8-behavior-probe.md](v8-behavior-probe.md)「引擎实测（CAPY-330）」）；带 / 不带原生 device profile 对照各 4 个会话身份：**47–48/50**，红项集合一致（[v8-behavior-probe.md](v8-behavior-probe.md)「引擎实测（CAPY-341）」）；`20e1be5` / `c976420` 修 chromium 守卫时同身份仍是 47/50（Captain artifacts `reports/CAPY-342.md`） | 剩 3 条红项：`prototype.navigator-own-count`（原生 29 / JS 17 vs 81，Chrome 那批 Web API 没实现）、`date.epoch-to-string`（按会话身份给真实时区，与 TZ=UTC 期望值差偏移）、`intl.dtf-locale`（随机到非 `en-US` 身份 locale 时红）；`20e1be5` 修 CreepJS chromium 守卫时同身份探针仍是 47/50、红项不变（Captain artifacts `reports/CAPY-342.md`）；`bench/detection/loop/2027-01-01/economy.json`（`ai-detect/results` 分支）里 `checks.v8 = null`，因为 GitHub runner 上没有引擎二进制 |
| 6 Turnstile 三层 | 进行中（分支未合 main） | 分支 `feat/capy-331-turnstile-three-layers`（`cec82a2`、`51b7a23`、`1334bd2`）：`rust/src/challenge.rs`、`rust/src/worker/challenge.rs` 等 15 个文件、+700 行；文档在该分支的 [cloudflare-challenge-status.md](cloudflare-challenge-status.md) 末节 | main 上现有口径：4 个测试 key 页裸跑与 `--stealth` 各 **5/5**，真实 sitekey（SolveGate）**0/5**（补自动点击后仍 0/5）；站点通过率 6 站里只有 browserleaks canvas 3/3 过（[turnstile-benchmark.md](turnstile-benchmark.md)、[site-pass-rate.md](site-pass-rate.md)） | 三层的分支还没合入 main，也没有「三层」自身的前后实测数字；整页质询现状见 [cloudflare-challenge-status.md](cloudflare-challenge-status.md)（真实 sitekey 的挑战脚本在 iframe 内抛 `TypeError` 后静默中止） |
| 7 内存 | 已完成（稳态、峰值都压进 110 MB） | `fbe8b86`、`1367419`、`370bbcd`：一个槽位一个引擎进程（110 MiB 预算）、`rust/obscura-kernel/memory_patch.py`（V8 keepalive 线程栈 8→2 MiB、`RenderResourceCache` 64→16 MiB）、缓存字节上限 16 MiB；2027-01-02 第二轮：`rust/src/service.rs` `/render` 后 `malloc_trim(0)`、`rust/src/worker/engine.rs` 给引擎带 `MALLOC_TRIM_THRESHOLD_` / `MALLOC_MMAP_THRESHOLD_` / `OBSCURA_COMPACT_CDP=1`；文档 [memory-gate.md](memory-gate.md) | 10 个 profile PSS（2027-01-02 优化前）：稳态 **68.7–122.7 MB**（95 分位 122.7）、峰值 **68.1–131.9 MB**（95 分位 131.9）；优化后两轮：稳态 **68.0–107.2 / 67.6–107.9 MB**（95 分位 **107.2 / 107.9**）、峰值 **68.1–126.6 / 74.2–130.1 MB**（95 分位 126.6 / 130.1）；共 10 个 profile 中最重的 CreepJS 稳态 122.7 → 107 档；改前（4 条 CDP 连接）稳态 176.9 / 峰值 222.5 MB；PSS 构成：引擎 `.text` 32.2 + `.rodata` 17.6、V8 堆约 41、服务主进程 malloc arena 12.9→3.7；门线「稳态 ≤110 / 峰值 ≤110」；2027-01-02 第三轮：引擎每 25 ms 对自身可执行文件的只读（offset 0）与可执行映射 `madvise(MADV_DONTNEED)`，默认 V8 参数加 `--heap-growing-percent=30`，两轮稳态 95 分位 **64.1 / 63.5 MB**、峰值 **89.9 / 82.0 MB**（[memory-gate.md](memory-gate.md)、[README.md](../../README.md)「内存实测」） | 多 session 共享 V8 isolate 未做（现在是一槽一进程一 isolate） |
| 8 AI 闭环 | 已完成 | `9cc0175`（workflow + `tools/ai-loop/`）、`9431ada`、`9586a2d`（开 PR 权限）、`55fa073`（Chrome 159 fixture）；文档 [ai-loop.md](ai-loop.md) | 每 6 小时一轮，红项按指纹建 issue 去重，全绿才开 PR、不自动合并；手动 dispatch 实测 `chrome stable: 159.0.8154.112 tls.verified=True`、`red items: 0`（Captain artifacts `reports/CAPY-334.md`、`reports/CAPY-336.md`；仓库内口径见 [ai-loop.md](ai-loop.md)） | 仓库变量 `FASTINK_BASE_URL` 没设时，runner 上 v8 / layout / memory / benchmark 全部记 `skipped`（`ai-detect/results` 分支 `bench/detection/loop/2027-01-01/economy.json`），检测站的趋势要等设了地址才有的写入 `results/` |

## 2. 实测数字表

每条注明出处文件；同一指标有多轮时给最新一轮，并在括号里注旧值。

| 指标 | 实测值 | 出处 |
| --- | --- | --- |
| CreepJS `headless %` / `like headless %` / `stealth %`（CAPY-345 新编 + OffscreenCanvas WebGL） | **0% / 0% / 0%**（旧值 CAPY-310：33% / 13% / 20%；更早 0% / 6% / 20%，见 [fingerprint-baseline.md](fingerprint-baseline.md)） | Captain artifacts `reports/CAPY-345.md` |
| CreepJS 判 `chromium` | 新编复测为 **`false`**（`20e1be5` / `c976420` 修回 664996c 的 UA 守卫回退，Captain artifacts `reports/CAPY-342.md`；旧值：身份轮换 5 轮里读到的 2 轮都是 `true`，FP ID 两轮相同 `518714e278bc3d30`，[anti-detect-validation.md](anti-detect-validation.md)） | Captain artifacts `reports/CAPY-345.md`、`reports/CAPY-342.md` |
| CreepJS lie 数 | **2 条**（Screen `bb9079de`、Fonts `45d08730`），已进验收线 `lies < 5`（旧值 6 条）；同轮 WebGL 段出数据（`params (78)` / `exts (66)` / SwiftShader）、`performance.getEntries()` 4 条（1 navigation + 3 resource）。旧口径只有验收线与 schema（`bench/detection/loop/README.md` 的 `lies_max: 4` 是格式示例，不是实测） | Captain artifacts `reports/CAPY-345.md`、`bench/detection/README.md` |
| V8 行为 50 项（引擎侧） | 红项 **18 → 2**，**48/50 通过**；带 / 不带原生 profile 各 4 个身份实测 **47–48/50**，红项集合一致；剩 `prototype.navigator-own-count`（原生路径 29、JS 路径 17，vs 81）、`date.epoch-to-string`（时区偏移）、`intl.dtf-locale`（随机到非 `en-US` locale 时红） | [v8-behavior-probe.md](v8-behavior-probe.md)「引擎实测（CAPY-330）」「引擎实测（CAPY-341）」、提交 `664996c` / `48e9cb2`、Captain artifacts `reports/CAPY-342.md` |
| WebGL 身份（默认软件渲染） | 默认 `getContext` 返回真 WebGL 对象、SwiftShader 身份（`UNMASKED_VENDOR_WEBGL` = `Google Inc. (Google)`、`UNMASKED_RENDERER_WEBGL` = `ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)`）；扩展 WebGL1 36 / WebGL2 30，46 项参数与真 Chrome 156 + SwiftShader 零差异；`HTMLCanvasElement` 与 `OffscreenCanvas`（主框架与 iframe 四种组合）都返回同一对象 / 身份 / 36 扩展（CAPY-345，修复前 `OffscreenCanvas` 为 `null`） | [webgl-software-rendering.md](webgl-software-rendering.md)「OffscreenCanvas 也走软件 WebGL（CAPY-345）」、`rust/obscura-kernel/webgl_identity_probe.py`、提交 `728f736` / `0c69cdb`、Captain artifacts `reports/CAPY-345.md` |
| 画布真光栅化 + seed 噪点 | 形状绘制同 seed 跨进程字节一致、10 个 seed 10 个不同哈希；文字绘制跨进程不稳定（引擎既有问题） | Captain artifacts 的 CAPY-316 复测（仓库内暂无记录）、提交 `3037ddb` |
| layout 失败页 / 最大像素误差 | 20/20 → 5/20 → **0/20**；727px → 259px → **2.0px**；超阈值元素-属性对 47 → 19 → 0；categorical 589 → 8 → 8（余 8 条不影响几何） | [layout-parity-harness.md](layout-parity-harness.md)、提交 `95be4fa` |
| 渲染对齐（91 个确定性 CSS 样本） | 像素一致 74/91、结构一致 74/91；上游几何断言 326/330（Chromium 329/330） | [render-parity.md](render-parity.md) |
| TLS / JA4（Chrome 143–147） | `t13d1516h2_8daaf6152771_d8a2da3f94cd`，与真 Chrome 逐字符一致；peetprint `1d4ffe9b0e34acac0bd883fa7f79d7b5`；Akamai h2 `1:65536;2:0;4:6291456;6:262144 \| 15663105 \| 0 \| m,a,s,p` | [network-fingerprint-alignment.md](network-fingerprint-alignment.md) |
| TLS 验收矩阵 | 10 profile × Chrome 145/146/147 = **30/30** 通过（记录在 Captain artifacts `reports/CAPY-328.md`；仓库内是同一矩阵的命令与口径） | [network-fingerprint-alignment.md](network-fingerprint-alignment.md)、`fixtures/tls/README.md` |
| Chrome 159 fixture | JA4 `t13d1518h2_8daaf6152771_4980c97edce0`、peetprint `493a80d6a4267c7820685d29d92aa946`；扩展 16→18 个；cipher / groups / HTTP2 SETTINGS / 头顺序没变；Identity 版本 159.0.8154.112 | [network-fingerprint-alignment.md](network-fingerprint-alignment.md)、`bench/detection/fixtures/chrome-stable.json` |
| kernel_patch 重复运行（CAPY-348） | 在已打过补丁的树上重跑是纯 no-op（退出码 0、全树 703 个文件 sha256 不变），自测 `test_kernel_patch_idempotency.py` 两遍 PASS | [kernel-patch-idempotency.md](kernel-patch-idempotency.md)、提交 `a3ae4d2`、Captain artifacts `reports/CAPY-348.md` |
| 内存（10 profile，PSS） | 2027-01-01 版：稳态 68.8–120.5 MB（95 分位 120.5），峰值 69.2–131.1 MB（95 分位 131.1）；2027-01-02 第二轮前：稳态 95 分位 122.7 / 峰值 131.9，第二轮后：稳态 107.2 / 107.9、峰值 126.6 / 130.1；第三轮基线 115.6 / 131.4，第三轮后两轮：稳态 95 分位 **64.1 / 63.5**（区间 37.4–64.1），峰值 **89.9 / 82.0**；改前（4 连接）176.9 / 222.5 | [memory-gate.md](memory-gate.md)、[README.md](../../README.md) |
| 内存门线（引擎基线，RSS） | 峰值 ≤ 250 MiB、稳态 ≤ 100 MiB；2026-12-31 裸跑 169.9 / 172.4 峰值、70.4 / 74.2 稳态；`--stealth` 172.0 / 172.5、72.6 / 74.1；V8 堆 1024→256 实验档 159.8 / 163.7、62.9 / 63.1 | [memory-gate.md](memory-gate.md) |
| PSS 量法 | `rust/memory_pss.py` 每 50 ms 读 `/proc/<pid>/smaps_rollup` 的 `Pss`（没装 smem 时标来源 `smaps_rollup`），10 个 profile 各起一个服务实例渲染 1 页，取 95 分位 | [memory-gate.md](memory-gate.md)、[README.md](../../README.md) |
| 会话一致性 | 同一 `session_id` 连续 10 次请求 UA / 时区 / WebGL renderer / canvas 哈希字节一致；TTL 到期整体换新；`backend_used` 全局只有一个值 | [acceptance.md](acceptance.md) |
| Turnstile 公开演示页 | 4 个测试 key 页裸跑与 `--stealth` 各 5/5（拿 token 中位耗时裸跑 2411–5947 ms、stealth 2242–4157 ms）；SolveGate 真实 sitekey 裸跑与 stealth 各 0/5（加自动点击后仍 0/5） | [turnstile-benchmark.md](turnstile-benchmark.md) |
| 公开检测站通过率 | browserleaks canvas 3/3；bot.sannysoft、pixelscan 部分通过 3/3；nopecha Turnstile / nopecha Cloudflare / scrapingcourse Cloudflare 各 0/3 | [site-pass-rate.md](site-pass-rate.md) |
| 反爬/反检测三路对照（历史，含 Camoufox 对照臂） | 4 个测试 key 页 Obscura 5/5、Camoufox 3/3、Camoufox 单独 3/3；真实 sitekey 与整页质询三路各 0；bot.sannysoft Obscura 29 过 / 2 挂 | [anti-detect-validation.md](anti-detect-validation.md) |
| 并发（跨 URL） | 修前 4 并发墙钟 5.72 s → 修后 1.46 s（−74%），8 并发 3.30 s；`worker_slots` 1→8 时 `avg_rss` 69→78 MB、`peak_rss` 75→102 MB | [concurrency-claims-review.md](concurrency-claims-review.md) |
| 延迟（economy，2027-01-01 临时机） | 静态页串行 p50 14.7 ms / p95 28.3 ms（30/30）；轻动态页 p50 190.6 ms / p95 351.0 ms（20/20）；缓存命中 p50 11.3 ms | [benchmark.md](benchmark.md) |
| 引擎启动 | `obscura serve` 冷启动微基准中位 25.0 ms（裸跑）/ 21.9 ms（stealth） | [fingerprint-baseline.md](fingerprint-baseline.md) |

## 3. 未完成 / 已知缺口

- **Kasada / DataDome / Shape 不过。** 现在明确不写「能过」：没有求解器，不做自解；README 的验收线写的是「Kasada / DataDome 允许 0%，并且如实写『不过』」（[README.md](../../README.md)「验收线」第 5 行）。阶段 6 分支里把它们写成「检测到就返回干净的 409 `CHALLENGE_DETECTED`」。
- **整页 Cloudflare 质询（`Just a moment...`）和真实 sitekey Turnstile 仍然 0 通过。** 卡点是挑战脚本在 iframe 里做完环境自检后静默中止（真实 sitekey 是它的 VM 断言抛 `TypeError`），不是 API 面缺几个接口（[cloudflare-challenge-status.md](cloudflare-challenge-status.md)、[site-pass-rate.md](site-pass-rate.md)）。
- **多 session 共享 V8 isolate 未做。** 阶段 7 的做法是一个槽位一个引擎进程（单 V8 isolate），把每 isolate 约 35–40 MiB 的固定开销线性堆上去；共享 isolate 能再省一截，但目前没做（[memory-gate.md](memory-gate.md)「2027-01-01 阶段 7」）。
- **峰值内存已压进 110 MiB。** 阶段 7 第三轮给引擎加了代码页回收（每 25 ms `madvise(MADV_DONTNEED)` 自身只读/可执行文件映射）和 `--heap-growing-percent=30`：10 profile 两轮稳态 95 分位 64.1 / 63.5 MB、峰值 89.9 / 82.0 MB，门线改为「稳态 ≤110 / 峰值 ≤110」（[memory-gate.md](memory-gate.md)、[README.md](../../README.md)）。
- **线上 `/opt/obscura/obscura` 还是旧二进制。** 永久机 8793 用的是 `/opt/obscura/obscura`（Obscura 0.3.0，与 [site-pass-rate.md](site-pass-rate.md) 的「与云电脑部署版同二进制」同一个）；阶段 2/3/4/7 的补丁编译都是在临时机上做的，还没按 [deploy-runbook.md](deploy-runbook.md) 走 `scripts/deploy-engine.sh` 换上去。所以线上 CreepJS 的 WebGL 段仍是 blocked，要换含 `0c69cdb` 补丁的新编引擎才会出数据（Captain artifacts `reports/CAPY-345.md`「Needs」）。换法、校验与回滚都在那份 runbook 里，**编译仍在临时机、永久机只下载替换重启**。
- **阶段 1 的 `native_bindings.rs` 不在 main。** 目前 main 上只有 device-profile 的原生绑定和 `apply_device_profile_js`，bootstrap.js 仍是主要伪装层（阶段 1 那批改动的编译与探针实测也还没落数字）。
- **阶段 6 三层 Turnstile 在分支上。** `feat/capy-331-turnstile-three-layers` 未合 main、也没有自身的前后实测数（`rust/src/challenge.rs`、`rust/src/worker/challenge.rs`）。
- **阶段 0 的 `main` 没有 GitHub 层分支保护。** 包名检查已随 `08aac67` / `7c61146` 转绿（run `53225168174` 两个 job 都是 success，Captain artifacts `reports/CAPY-347.md`），但直接推 `main` 仍靠自觉；要强制拦截得开 required status checks（[anti-regression.md](anti-regression.md)）。
- **阶段 5 V8 剩 3 项红项。** 引擎侧 48/50 通过（红项 18 → 2；带 / 不带 profile 各 4 身份 47–48/50），剩 `prototype.navigator-own-count`（原生 29 / JS 17 vs 81，Chrome 那批 Web API 没实现）、`date.epoch-to-string`（按会话身份输出真实时区，与 TZ=UTC 期望值差偏移）、`intl.dtf-locale`（随机到非 `en-US` 身份 locale 时红）（[v8-behavior-probe.md](v8-behavior-probe.md)「引擎实测（CAPY-330）」「引擎实测（CAPY-341）」、提交 `664996c`、Captain artifacts `reports/CAPY-342.md`）。
- **CreepJS 仍余 2 条 lie（Screen / Fonts）与若干 blocked 段。** lies 已降到 2 条（门线 `lies < 5` 内），同轮 `chromium: false`、`headless 0%`、WebGL 段出数据（params 78 / exts 66 / SwiftShader）、`performance.getEntries()` 4 条；但 Canvas 2d / Audio / Navigator / WebRTC / DOMRect 等段仍 blocked，属 Obscura 既有缺口（Captain artifacts `reports/CAPY-345.md`）。
- **行内元素宽高 / 字体页复测还未合。** CAPY-344 已实测行内元素宽高从 0×0 → 77×145，引擎编好后临时机没了，等新机验证再合入（Captain artifacts `NOTES.md`「2027-01-02 00:56 机器现状」）。
- **文字绘制跨进程不确定。** CAPY-316 实测：形状绘制同 seed 跨进程字节一致（10 个 seed 10 个不同哈希），文字绘制跨进程不稳定，属引擎既有问题（Captain artifacts 的 CAPY-316 复测；仓库内暂无记录）。
- **WebGL 可选 feature `webgl-swiftshader` 未单独编译实测。** 默认关，只有编了该 feature 且设 `OBSCURA_WEBGL_SWIFTSHADER=1` 才走 native SwiftShader helper；这条代码路径只复用了之前验过的 helper，没单独跑过编译与探针（[webgl-software-rendering.md](webgl-software-rendering.md)）。
- **Chrome 159 的 TLS 档位沿用 143–147。** wreq-util 内置最高 Chrome148 且 132–148 复用同一套 ClientHello，对齐不了 159 的 `t13d1518h2_…_4980c97edce0`；等 wreq-util 升级再加 `159 => Profile::ChromeXXX` 并写进 UA 加权表（[network-fingerprint-alignment.md](network-fingerprint-alignment.md)）。
- **字体度量（browserleaks Fonts 的 width 全 0）与 pixelscan 扫描卡住**，见阶段 4 那行与 [detection-panel.md](detection-panel.md)。
- **AI 闭环的检测数据还是空的。** 仓库变量 `FASTINK_BASE_URL` 没设时 runner 上全部跳过，`results/` 里还没有逐 seed 的检测结果（[ai-loop.md](ai-loop.md)、`ai-detect/results` 分支）。

## 4. 怎么跑起来

**机器纪律**：编译只在临时机，永远不要在这台永久机上编译；同一台临时机同一时间只跑一个编译，并发只开 `-j4`（[build.md](build.md)）。

```sh
# 引擎内核（含 kernel_patch / font_patch / layout_patch / memory_patch，均幂等；kernel_patch 重跑为纯 no-op 由 a3ae4d2 修好，自测 rust/obscura-kernel/test_kernel_patch_idempotency.py）
cd /root/obscura
bash /path/to/fastink/rust/obscura-kernel/build.sh --patch
# 产物：/root/obscura/target/release-dist/obscura

# FastInk 服务
cd /path/to/fastink/rust
cargo build --locked --release
cargo test --locked
./target/release/fastink-engine --port 8793 --policy economy

# CI 焊门（本地复跑，和 CI 走同一份脚本）
cd /path/to/fastink
bash scripts/anti-regression.sh all          # 或 source / package-name / ps / ldd
```

```sh
# V8 50 项行为探针（期望值钉真 Chrome 151）
python3 tools/v8_behavior_probe.py --base-url http://127.0.0.1:8793 --policy economy --json v8.json
python3 tools/v8_behavior_probe.py --cdp http://127.0.0.1:9222 --only error-stack
python3 tools/v8_behavior_probe.py --list

# layout 对齐（Chromium vs Obscura，20 个内置 fixture，>2px 判失败）
python3 tools/layout_diff.py --obscura-bin /opt/obscura/obscura --out /tmp/layout-out
python3 tools/layout_diff.py --chromium-cdp http://127.0.0.1:9333 --obscura-cdp http://127.0.0.1:9222 --out /tmp/layout-out

# TLS 字节级回归
python3 tools/tls_fixture_diff.py --fixture fixtures/tls/chrome-145.bin \
    --obscura-dump <clienthello_dump> --ua "<Chrome 145 UA>"
python3 tools/tls_acceptance.py --obscura-dump <clienthello_dump> --profiles 10 --versions 145,146,147

# 检测站 / 反爬站基准（服务已经在跑）
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group detection,antibot,memory
python3 rust/bench_detect_sites.py --binary /opt/obscura/obscura --runs 3 --mode both \
    --out tools/site-pass-rate/results/site-pass-rate-20261231.json
python3 rust/bench_turnstile.py --binary /root/obscura-base --runs 5 --mode both \
    --timeout 20 --out tools/turnstile-benchmark/results/turnstile-20261230.json

# 内存：10 个 profile 的 PSS（每 50 ms 读 /proc/<pid>/smaps_rollup）
python3 rust/memory_pss.py --profiles 10 --pages <5 个页面 URL 或 fixture 名，逗号分隔>   # 实测用的是 CreepJS、BrowserLeaks Canvas、FingerprintJS demo、bot.sannysoft、example.com 轮换
# 内存门线（5 轮 --public，超线退 1）
cd tools/fingerprint-baseline
python3 memory_gate.py --engine obscura --binary /opt/obscura/obscura --runs 5 --public

# 会话一致性验收
python3 rust/accept_session.py --base-url http://127.0.0.1:8793 --policy stealth --ttl-wait 0
```

AI 闭环的手动一轮补跑（Chrome 身份 → 检测 → 汇总 → 建 issue → 开 PR）连同 `aggregate.py` / `summarize.py` 的完整命令在 [ai-loop.md](ai-loop.md)「本地 / 临时机怎么手动补跑」一节。
