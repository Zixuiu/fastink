# FastInk 路线图：八阶段进度与实测数字（长期维护）

给后续每次接手的人看的一页总账：八个阶段各自做到哪、仓库里已经有哪条实测数字、还差什么、以及怎么把仓库里已有的入口跑起来。

口径：

- **只写仓库里已有的记录**。每个数字后面标出处文件，出处里没有的数这里不写；出处只记了「没有实测」的项，这里如实写「仓库内暂无记录」。
- 版本与状态截至 `2027-01-02`（09:00 现状），以 `main` 上的提交和文件为准（当前 `main` 为 `1556ebf`，含 PR #96–#101）。
- 交付物是**单二进制单引擎** `fastink-engine`（Obscura 内核）；`policy=economy|stealth` 是同一引擎的两档 profile 难度，不是两个后端（见 [architecture.md](architecture.md)）。历史文档里出现的 Camoufox 只是当时的对照臂，不是交付物。

## 0. 波次看板（W0–W9，2027-01-02 09:00）

| 波次 | 主题 | 状态 | issue / PR | 当前数字 |
| --- | --- | --- | --- | --- |
| W0 | 仓库卫生（语言条 Rust≥90% + lang-gate） | ✅ 已完成 | PR #97 / #98（CAPY-395） | `source-guard`、`binary-guard`、`lang-gate` 均绿；`main` 已开强制检查 |
| W1 | 身份原生 | 🔄 进行中 | CAPY-396，分支 `wave/2`（`12e61eb`） | 原生 V8 getter 已落 plugins/mimeTypes/battery/speechSynthesis/window position；`lies < 5` 放行 v5 与 W3 |
| W2 | TLS | ✅ 已完成 | PR #99（CAPY-391） | ClientHello fixture 29 个（Chrome 120–148）；`tls_acceptance` **60/60**；`tls_fixture_diff --all-fixtures` 14/29（135–148 通过，120–134 为历史基线） |
| W3 | 换 V8 | 🔄 进行中 | CAPY-398 | probe 红 ≤3 放行 W6 |
| W4 | 排版 | 🔄 进行中 | CAPY-394 / CAPY-405（issue #95） | 元素级（2px 内）：94 站基线 **33.2%**（50 计分页、PASS 0）；34 站子集 **44.9%**（28 计分页、PASS 1）；元素级、两批站点集与参数不同不可互比，未达 95% |
| W5 | paint | 🔄 进行中 | CAPY-397 | — |
| W6 | blob Worker | 🔄 进行中 | CAPY-392 | ROI 第一，目标第一个非 0 token + pcap |
| W7 | 行为层 | 🆕 已排队 | CAPY-402 | 目标 AUC < 0.6 → `bench/humanize/v1.json` |
| W8 | 存活调度 | 🆕 已排队 | CAPY-403 | 目标 burned < 5% → `bench/resilience/v1.json` |
| W9 | 开源门面 | ✅ 已完成 | PR #96（分支 `wave/w9`） | 发 Release `v0.147.0`（标签打在 `fc3ea45`） |
| W9 | 单二进制 | 🆕 本版只串壳 | CAPY-404（内核去外置卡点见 issue #100） | 未产出可交付二进制；`fastink-native` 因 BoringSSL `links` 冲突搁置 |

- 过渡版 `v5-legacy-obscura`（CAPY-393，Release `obscura-20270102-4e7efec-legacy`，基线 `4e7efec`）是旧架构过渡包，等 W1 合入后按最新 `main` 重编正式版；见 [deploy-runbook.md](deploy-runbook.md)「过渡版」一节。

## 1. 八阶段进度表

| 阶段 | 状态 | 已落地的 commit / 文件 | 实测数字（仓库记录） | 剩余缺口 |
| --- | --- | --- | --- | --- |
| 0 CI 焊门 | 已完成（CI 已转绿，main 已开强制检查：`source-guard`、`binary-guard`，2027-01-02 起直接 push main 会被拒） | `a1f774e`：`.github/workflows/anti-regression.yml`、`scripts/anti-regression.sh`、`bench/detection/` 骨架；`08aac67` / `7c61146` 包名与 CLI 改名 `fastink-engine`（CAPY-324）；2027-01-02 源码 guard 正则从只认 camoufox/execve/playwright 扩为拦 `Command::new(...camoufox\|chromium\|google-chrome\|chrome\|firefox\|playwright)`（`scripts/anti-regression.sh`、workflow、[anti-regression.md](anti-regression.md)）；文档 [anti-regression.md](anti-regression.md) | 四条硬检查：ps 无 camoufox/firefox、ldd 无 mozjs/libxul、源码无外部浏览器 spawn / `execve` / `playwright`、Cargo 包名不含 camoufox；扩口后当前树 `guard_source` 命中 0；`source-guard` 约 10 秒、`binary-guard` 5–10 分钟（[anti-regression.md](anti-regression.md)）；2027-01-02 在 `7c61146` 上的 run `53225168174`：`source-guard` 与 `binary-guard` 都是 success（Captain artifacts `reports/CAPY-347.md`、[anti-regression.md](anti-regression.md)） | 2027-01-02 09:00 已在 GitHub 开 required status checks（`source-guard`、`binary-guard`），改动一律走分支 PR 过检查后自合；`lang-gate` 见 W0（PR #97/#98） |
| 1 JS 下沉 Rust | 达标 | `61751f2`（原生 device-profile 绑定）、`c7bfc29`（device-profile crate）、`ee8d007`（forged 噪点种子）、`3037ddb`（`rust/device-profile/src/native_bindings.rs` 的 native window/`navigator.userAgentData`/Intl getter 与 `noise.rs` 的 canvas/audio 确定性噪点进 main，bootstrap.js 在 `__obscura_native_profile` 时跳过对应块）、`63c289f`（WebIDL Illegal invocation + native toString 修复）、`726d0db`（`Navigator.prototype` 补到 Chrome 的 81 个成员，CAPY-356）、`21d19cb`（`spoof_identity.js` 在原生 profile 下整段早退）；`rust/obscura-kernel/kernel_patch.py` 的 `apply_device_profile_js` 把 navigator 值交给原生 getter | 原生 getter 把 `Navigator.prototype` 自有属性数 17 → 29 → **81**（Chrome 同值）；带原生 device profile（`FASTINK_DEVICE_PROFILE` + `TZ`）的 V8 行为探针 en-US 会话 **50/50**（CAPY-356 / 362，见 [v8-behavior-probe.md](v8-behavior-probe.md)） | bootstrap.js 里剩余的伪装层（WebGL 补丁、canvas 2D 方法转发、profile JS 等）与大批 getter 还没全部搬完；`rust/src/worker/spoof_identity.js`（1327 行）仍在仓库（现在原生 profile 下早退，CAPY-322 已建议整份删） |
| 2 layout | 已完成（20/20 全过） | `4691d64`、`04c4af5`、`c521065`、`95be4fa`（第二轮修掉最后 5 页）：`rust/obscura-kernel/layout_patch.py`（幂等，`build.sh --patch` 自动打）、`tools/layout_diff.py` + 20 个确定性 fixture；文档 [layout-parity-harness.md](layout-parity-harness.md) | 失败页（>2px 或元素缺失）**20/20 → 5/20 → 0/20**；最大像素误差 **727px → 259px → 2.0px**；超阈值元素-属性对 **47 → 19 → 0**；categorical 样式差异 **589 → 8 → 8**（余下 8 条是 06/13/17 页的颜色与字体串，不影响几何）（[layout-parity-harness.md](layout-parity-harness.md)「2027-01-01 实测」「第二轮」） | 几何已 0 失败（20 个内置 fixture）；categorical 样式差异 8 条仍在（不影响几何）；20/20 结果只在文档里、仓库内没有提交布局 diff 的 JSON；**真站 golden 元素级（2px 内）：94 站基线 33.2%（50 计分页、PASS 0）；34 站子集 44.9%（28 计分页、PASS 1）；元素级、两批站点集与参数不同不可互比，未达 95% 目标**（`bench/layout-results/golden-2027-01-02-expanded.json`、`golden-2027-01-02-fg-r6.json`，W4/CAPY-394/405，issue #95） |
| 3 TLS 回归 | 已完成 | `d4b28c3`（`fixtures/tls/chrome-{145,146,147}.bin` + `tools/tls_fixture_diff.py` + `tools/tls_acceptance.py` + `clienthello_dump` 示例）、`3c0b49f`、`59d167c`、`55fa073`（Chrome 159 身份 fixture）；文档 [network-fingerprint-alignment.md](network-fingerprint-alignment.md) | Obscura `--stealth` JA4 = `t13d1516h2_8daaf6152771_d8a2da3f94cd`，与真 Chrome 143/144/145/146 **逐字符一致**；UA 覆盖 143/144/145/146 四档 JA4 均相同；验收矩阵 `tools/tls_acceptance.py --profiles 10 --versions 145,146,147` 实测 **30/30 全过**（30/30 这个计数记录在 Captain artifacts 的 `reports/CAPY-328.md`，仓库内只有同一矩阵的命令与口径，见 [network-fingerprint-alignment.md](network-fingerprint-alignment.md)「回归测试」） | Chrome 159 的 JA4 已实测为 `t13d1518h2_8daaf6152771_4980c97edce0`（扩展数 16→18），但 wreq-util 内置档位最高到 Chrome148，**159 不新增档位，UA 加权表沿用 143–147**（[network-fingerprint-alignment.md](network-fingerprint-alignment.md)「真 Chrome 159 实测」） |
| 4 canvas·WebGL·字体·音频 | 已完成（两档验收达标） | `8182bec`、`c972b3e`、`187a00f`（`kernel_patch.py` webgl/forged 噪点）、`webgl_runtime.sh`、`font_patch.py`；`728f736`（WebGL 身份进 main）；`3037ddb`（Rust 侧 canvas/audio 确定性噪点 `rust/device-profile/src/noise.rs`）；`0c69cdb`（OffscreenCanvas 接软件 WebGL，CAPY-345）；`91aab2d` / `3c2481e`（`canvas_skia.rs` tiny-skia 真光栅化、幂等）；`b764282`（CAPY-346 profile 字体与音频真身）；`7c8b0a3`（canvas 噪点种子回落 profile seed、企业档 GPU 池改 llvmpipe，CAPY-361）；`6283962`（Navigator lie 清零，CAPY-359）；文档 [webgl-software-rendering.md](webgl-software-rendering.md)、[detection-panel.md](detection-panel.md) | SwiftShader/llvmpipe 真渲染：`UNMASKED_VENDOR_WEBGL` = `Google Inc. (Google)`、`UNMASKED_RENDERER_WEBGL` = `ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)`（economy），扩展 WebGL1 36 / WebGL2 30、46 项参数与真 Chromium 156 零差异；stealth 企业档用 `Mesa` / `llvmpipe (LLVM 18.1.8, 256 bits)`；**CreepJS（最新两档验收，CAPY-365 / 361）**：`chromium: false`、`like headless 0%`、`headless 0%`、`stealth 0%`、**lies 0**（`.lies` 元素 0、`.lies.hash` 段空）、WebGL `params (78)` / `exts (66)` 出数据；**FingerprintJS 10 个身份种子 10/10 visitor id 互不相同**（同 seed 重跑一致）；browserleaks fonts：Font Metrics `4cc91b2b8115b8dca6518f140d92d65d`（445 fonts / 5 unique metrics）、Unicode Glyphs `273c4817`、U+20B9 `891,2100`（CAPY-362 / 364） | 可选 `webgl-swiftshader` 未单独实测；CAPY-365 两档整机验收里 browserleaks Font Metrics 的指纹格 `#fonts-metrics-hash` 为空（度量表与 Unicode Glyphs 正常，CAPY-360 同样为空，待查）；Canvas 2d / Audio / Navigator / WebRTC / DOMRect 段在 CreepJS 里仍部分 blocked（[acceptance.md](acceptance.md) 注 1、Captain artifacts `reports/CAPY-345.md`）；文字绘制跨进程不确定属引擎既有问题（CAPY-316 复测，仓库内暂无记录） |
| 5 V8 50 项 | 已完成（50/50，en-US 会话口径） | `a3ad12d`（`tools/v8_behavior_probe.py` 50 项，期望值钉真 Chrome 151 实测）；`664996c`、`0750fa3`（修 18 条红项）；`726d0db`（CAPY-356：`Navigator.prototype` 补齐 81 成员 + `date.epoch-to-string` 时区化）；文档 [v8-behavior-probe.md](v8-behavior-probe.md) | 测试台在真 Chrome 上 `50/50 pass`；引擎侧红项 **18 → 2 → 0**：economy **50/50**（CAPY-356 / 362）、stealth **50/50**（CAPY-361）、第三轮内存引擎复测 **50/50**（CAPY-364）；固定 en-US 身份时两档都是 **50/50 pass, 0 fail**（[v8-behavior-probe.md](v8-behavior-probe.md)、[acceptance.md](acceptance.md)） | 探针 `intl.dtf-locale` 期望硬编码 `en-US`，会话随机到非 en 语种身份（pt-BR / de-DE / ru-RU / zh-CN / en-AU）时这一条会红（49/50），属探针口径问题，非引擎缺陷（[acceptance.md](acceptance.md) 注 2） |
| 6 Turnstile 三层 | 已完成（主线已合，自解层只在 stealth 生效） | `917102d`、`30e8f1e`（去裸 `cf-chl` 误判）、`73f6205`（CAPY-367/368：拒绝体 gzip/brotli 解压 + Kasada/Vercel 拒页判干净 409）：`rust/src/challenge.rs`、`rust/src/worker/challenge.rs`、`rust/src/worker/js.rs` 的 `TURNSTILE_CLICK`、`rust/src/l1_http.rs`；文档 [cloudflare-challenge-status.md](cloudflare-challenge-status.md)、[acceptance.md](acceptance.md) | 检测层：命中挑战标记返回 **409 `CHALLENGE_DETECTED`**；自解层（`elementFromPoint` 派全序列点击 + 轮询 `cf_clearance`，仅 stealth）：Cloudflare Turnstile demo stealth **20/20（100%）**（CAPY-361），economy **0/20，20 次干净 409**（CAPY-365 / 367，设计上 economy 不自解）；DataDome **20×409**（CAPY-350 / 365）；Kasada 在 `73f6205` 修前是 20×422，修后复测 **20×409**（CAPY-368）；同轮两档整机验收里 Kasada 两档拿到 20/20 正常页（CAPY-365，不作过质询证据）；reCAPTCHA v3 demo economy 20/20 | 整页 Cloudflare 质询（`Just a moment...`）与真实 sitekey Turnstile 仍 **0 通过**（明确不做，README 如实写「不过」）；economy 档不自解是设计（[acceptance.md](acceptance.md) 注 3） |
| 7 内存 | 已完成（稳态、峰值都压进 110 MB） | `fbe8b86`、`1367419`、`370bbcd`：一槽位一引擎进程（110 MiB 预算）、`rust/obscura-kernel/memory_patch.py`（V8 keepalive 线程栈 8→2 MiB、`RenderResourceCache` 64→16 MiB）、缓存字节上限 16 MiB；第二轮 `34aea42`：`/render` 后 `malloc_trim(0)`、引擎带 `MALLOC_TRIM_THRESHOLD_` / `MALLOC_MMAP_THRESHOLD_` / `OBSCURA_COMPACT_CDP=1`；第三轮 `098c7d3`（CAPY-364）：`memory_patch.py` 每 25 ms 对自身可执行文件只读/可执行映射 `madvise(MADV_DONTNEED)` + 默认 V8 参数 `--heap-growing-percent=30`；文档 [memory-gate.md](memory-gate.md) | 10 profile PSS，第三轮改前稳态 95 分位 115.6 / 峰值 131.4；**第三轮后两轮**：稳态 95 分位 **64.1 / 63.5 MB**（区间 37.4–64.1）、峰值 **89.9 / 82.0 MB**（区间 37.7–89.9）；两档整机验收（CAPY-365）单实例 PSS 稳态 p95 economy 63.1 / stealth 60.9 MB、峰值 75.1 / 74.0 MB；门线 **稳态 ≤110 / 峰值 ≤110**（[memory-gate.md](memory-gate.md)、[README.md](../../README.md)「内存实测」）；`tools/fingerprint-baseline/memory_gate.py` 默认门线已同步 110/110 | 第三轮新引擎（87,800,912 字节，sha `bb2ccfe8…`）尚未部署上线；多 session 共享 V8 isolate 未做（一槽一进程一 isolate）；stealth 档未单独重测内存（计量对象与服务档无关，README 注） |
| 8 AI 闭环 | 部分达标（检测/建 issue/开 PR 有，自动修复无） | `9cc0175`（workflow + `tools/ai-loop/`）、`9431ada`、`9586a2d`（开 PR 权限）、`55fa073`（Chrome 159 fixture）；文档 [ai-loop.md](ai-loop.md) | 每 6 小时一轮；红项按指纹建 issue 去重（issue #66/#67 实测存在并已关）；全绿才开 PR、不自动合并；手动 dispatch 实测 `chrome stable: 159.0.8154.112 tls.verified=True`、`red items: 0`；唯一落盘一轮 `bench/detection/loop/2027-01-01/economy.json` 因 `FASTINK_BASE_URL` 未设在 runner 上 v8 / layout / memory / benchmark 全 skipped，`red-items.total=0` 是空检测绿 | 「修」是人工/线程步骤，无自动修复；全绿 PR `Zixuiu/fastink#68` 是空检测绿且仍 open 未合；没有一次「红→修→全绿」的完整实录 |

## 2. 实测数字表

每条注明出处文件；同一指标有多轮时给最新一轮，并在括号里注旧值。

| 指标 | 实测值 | 出处 |
| --- | --- | --- |
| CreepJS `headless %` / `like headless %` / `stealth %` | **0% / 0% / 0%**（economy 与 stealth 两档；CAPY-365 整机验收 / CAPY-361） | [acceptance.md](acceptance.md)、Captain artifacts `reports/CAPY-365.md`、`reports/CAPY-361.md` |
| CreepJS 判 `chromium` | 两档均 **`false`**（`20e1be5` / `c976420` 修 UA 守卫回退） | [acceptance.md](acceptance.md)、Captain artifacts `reports/CAPY-342.md`、`reports/CAPY-365.md` |
| CreepJS lie 数 | **0**（`.lies` 元素 0、`.lies.hash` 段空；旧值 2 条 Screen/Fonts，CAPY-345） | [acceptance.md](acceptance.md)、提交 `6283962`、Captain artifacts `reports/CAPY-359.md`、`reports/CAPY-365.md` |
| CreepJS WebGL 段 | `params (78)` / `exts (66)` 出数据；economy GPU 为 SwiftShader 身份、stealth 为 `Mesa` / `llvmpipe` | [acceptance.md](acceptance.md)、[webgl-software-rendering.md](webgl-software-rendering.md) |
| V8 行为 50 项（引擎侧） | **50/50**（en-US 会话；economy CAPY-356/362、stealth CAPY-361、第三轮内存引擎 CAPY-364）；非 en 身份 `intl.dtf-locale` 红一条（49/50，探针口径） | [v8-behavior-probe.md](v8-behavior-probe.md)、[acceptance.md](acceptance.md)、提交 `726d0db` |
| FingerprintJS | 10 个身份种子 **10/10 visitor id 互不相同**；同身份 10 次 10/10 一致（economy `40955f01…`、stealth `30009781…`） | [acceptance.md](acceptance.md)、Captain artifacts `reports/CAPY-365.md` |
| browserleaks fonts | Unicode Glyphs `273c4817`、U+20B9 `891,2100`（两档一致）；Font Metrics `4cc91b2b8115b8dca6518f140d92d65d`（445 fonts / 5 unique metrics，CAPY-362/364；CAPY-365 指纹格为空待查） | [acceptance.md](acceptance.md)、[README.md](../../README.md) |
| WebGL 身份（默认软件渲染） | 默认 `getContext` 返回真 WebGL 对象；扩展 WebGL1 36 / WebGL2 30；46 项参数与真 Chrome 156 + SwiftShader 零差异；`HTMLCanvasElement` 与 `OffscreenCanvas` 同身份 | [webgl-software-rendering.md](webgl-software-rendering.md)、提交 `728f736` / `0c69cdb` |
| canvas 真光栅化 + seed 噪点 | 同 seed 跨进程字节一致、10 个 seed 10 个不同哈希 / 10 个不同 FPJS visitor id | [acceptance.md](acceptance.md)、提交 `7c8b0a3`、Captain artifacts `reports/CAPY-361.md` |
| layout 失败页 / 最大像素误差 | 20/20 → 5/20 → **0/20**；727px → 259px → **2.0px**；超阈值元素-属性对 47 → 19 → 0；categorical 589 → 8 → 8（余 8 条不影响几何） | [layout-parity-harness.md](layout-parity-harness.md)、提交 `95be4fa` |
| 渲染对齐（91 个确定性 CSS 样本） | 像素一致 74/91、结构一致 74/91；上游几何断言 326/330（Chromium 329/330） | [render-parity.md](render-parity.md) |
| TLS / JA4（Chrome 143–147） | `t13d1516h2_8daaf6152771_d8a2da3f94cd`，与真 Chrome 逐字符一致；peetprint `1d4ffe9b0e34acac0bd883fa7f79d7b5`；Akamai h2 `1:65536;2:0;4:6291456;6:262144 \| 15663105 \| 0 \| m,a,s,p` | [network-fingerprint-alignment.md](network-fingerprint-alignment.md) |
| TLS 验收矩阵 | 10 profile × Chrome 145/146/147 = **30/30** 通过（记录在 Captain artifacts `reports/CAPY-328.md`；仓库内是同一矩阵的命令与口径） | [network-fingerprint-alignment.md](network-fingerprint-alignment.md)、`fixtures/tls/README.md` |
| Chrome 159 fixture | JA4 `t13d1518h2_8daaf6152771_4980c97edce0`、peetprint `493a80d6a4267c7820685d29d92aa946`；扩展 16→18 个；cipher / groups / HTTP2 SETTINGS / 头顺序没变；Identity 版本 159.0.8154.112 | [network-fingerprint-alignment.md](network-fingerprint-alignment.md)、`bench/detection/fixtures/chrome-stable.json` |
| kernel_patch 重复运行（CAPY-348） | 在已打过补丁的树上重跑是纯 no-op（退出码 0、全树 703 个文件 sha256 不变），自测 `test_kernel_patch_idempotency.py` 两遍 PASS | [kernel-patch-idempotency.md](kernel-patch-idempotency.md)、提交 `a3ae4d2` |
| 内存（10 profile，PSS） | 第三轮后两轮：稳态 95 分位 **64.1 / 63.5 MB**（区间 37.4–64.1）、峰值 **89.9 / 82.0 MB**（区间 37.7–89.9）；第三轮基线 115.6 / 131.4；第二轮 107.2 / 107.9 稳态、126.6 / 130.1 峰值；改前（4 连接）176.9 / 222.5 | [memory-gate.md](memory-gate.md)、[README.md](../../README.md)、提交 `098c7d3` |
| 内存门线（当前） | **稳态 ≤110 MB、峰值 ≤110 MB**（PSS 95 分位，10 profile）；`tools/fingerprint-baseline/memory_gate.py` 默认门线同步 110/110 | [memory-gate.md](memory-gate.md)、[README.md](../../README.md)、`tools/fingerprint-baseline/README.md` |
| 过渡版 PSS（v5-legacy-obscura，CAPY-393） | stealth 档 10 profile（页面轮转 example.com / example.org）稳态 p95 **50.3 MiB**（49.4–50.3）、峰值 p95 **75.9 MiB**（50.3–75.9）；口径与第三轮 5 个重页不同，不可直接对比 | [memory-gate.md](memory-gate.md)、[deploy-runbook.md](deploy-runbook.md) |
| PSS 量法 | `rust/memory_pss.py` 每 50 ms 读 `/proc/<pid>/smaps_rollup` 的 `Pss`（没装 smem 时标来源 `smaps_rollup`），10 个 profile 各起一个服务实例渲染 1 页，取 95 分位 | [memory-gate.md](memory-gate.md)、[README.md](../../README.md) |
| 会话一致性 | 同一 `session_id` 连续 10 次请求 UA / 时区 / WebGL renderer / canvas 哈希字节一致；TTL 到期整体换新；`backend_used` 全局只有一个值 | [acceptance.md](acceptance.md) |
| Turnstile demo（20 次） | stealth **20/20（100%）**；economy **0/20**（20 次干净 409 `CHALLENGE_DETECTED`，设计上 economy 不自解） | [acceptance.md](acceptance.md)、Captain artifacts `reports/CAPY-365.md`、`reports/CAPY-361.md` |
| 反爬站（20 次/站，economy） | DataDome 20×409、Kasada 20×409（`73f6205` 修后，CAPY-368）、Turnstile demo 20×409、reCAPTCHA v3 demo 20/20 | Captain artifacts `reports/CAPY-367.md`、`reports/CAPY-368.md`、[benchmark.md](benchmark.md) |
| 普通站通过率（economy） | example.com 对照 20/20；扩样 11 个普通站扣掉出口 IP 拖死的 gnu.org 后合计 **220/220（100%）** | Captain artifacts `reports/CAPY-367.md`、[benchmark.md](benchmark.md) |
| 公开检测站通过率（较早记录） | browserleaks canvas 3/3；bot.sannysoft、pixelscan 部分通过 3/3；nopecha Turnstile / nopecha Cloudflare / scrapingcourse Cloudflare 各 0/3 | [site-pass-rate.md](site-pass-rate.md) |
| 并发（跨 URL） | 修前 4 并发墙钟 5.72 s → 修后 1.46 s（−74%），8 并发 3.30 s；`worker_slots` 1→8 时 `avg_rss` 69→78 MB、`peak_rss` 75→102 MB | [concurrency-claims-review.md](concurrency-claims-review.md) |
| 延迟（economy，2027-01-01 临时机） | 静态页串行 p50 14.7 ms / p95 28.3 ms（30/30）；轻动态页 p50 190.6 ms / p95 351.0 ms（20/20）；缓存命中 p50 11.3 ms | [benchmark.md](benchmark.md) |
| 引擎启动 | `obscura serve` 冷启动微基准中位 25.0 ms（裸跑）/ 21.9 ms（stealth） | [fingerprint-baseline.md](fingerprint-baseline.md) |

## 3. 未完成 / 已知缺口

- **Kasada / DataDome / Shape 的交互挑战不过。** 不做自解，不做假页面：渲染后检测到挑战一律返回干净的 409 `CHALLENGE_DETECTED`（`73f6205` 把被压缩的 Vercel checkpoint 403 解出来并按 409 判，Kasada 不再落 422，CAPY-368）。README 验收线写的是「Kasada / DataDome 允许 0%，并且如实写『不过』」（[README.md](../../README.md)「验收线」第 5 行）。
- **整页 Cloudflare 质询（`Just a moment...`）和真实 sitekey Turnstile 仍然 0 通过。** 卡点是挑战脚本在 iframe 里做完环境自检后静默中止（真实 sitekey 是它的 VM 断言抛 `TypeError`），不是 API 面缺几个接口（[cloudflare-challenge-status.md](cloudflare-challenge-status.md)、[site-pass-rate.md](site-pass-rate.md)）。
- **economy 档不做 Turnstile 自解（设计如此）。** 检测层看到 turnstile 标记直接返回干净 409；只有 `policy=stealth` 走 `elementFromPoint` 点击 + 轮询 `cf_clearance`（CAPY-361 20/20）（[acceptance.md](acceptance.md) 注 3）。
- **多 session 共享 V8 isolate 未做。** 阶段 7 的做法是一个槽位一个引擎进程（单 V8 isolate），把每 isolate 约 35–40 MiB 的固定开销线性堆上去（[memory-gate.md](memory-gate.md)「2027-01-02 阶段 7」）。
- **线上引擎还是上一版二进制。** 永久机 8793 用的 `/opt/obscura/obscura` 是 `ff931224…`（Release `obscura-20270102-7c8b0a3`），服务端最新是 `fastink-engine-20270102-73f6205`（只换服务端 runbook）；第三轮内存新引擎（`bb2ccfe8…`，CAPY-364）只在临时机编出并实测，还没按 [deploy-runbook.md](deploy-runbook.md) 换上去（[deploy-runbook.md](deploy-runbook.md)、Captain artifacts `reports/CAPY-361.md`、`reports/CAPY-369.md`）。
- **阶段 1 已完成。** `spoof_identity.js` / `spoof.rs` 已删除，bootstrap/webgl.js 里的 Firefox 专用 WebGL/navigator JS 伪装已从 kernel_patch 移除；剩余 JS 只是 Canvas2D/WebGL 的 DOM 门面，调用 Rust op 与 profile 值。
- **可选 `webgl-swiftshader` feature 未单独编译实测。** 默认关，只有编了该 feature 且设 `OBSCURA_WEBGL_SWIFTSHADER=1` 才走 native SwiftShader helper（[webgl-software-rendering.md](webgl-software-rendering.md)）。
- **browserleaks Font Metrics 指纹格本轮为空。** CAPY-365 两档整机验收里 `#fonts-metrics-hash` 为空，度量表（`U+20B9 891,2100` 等 6 列一致）与 Unicode Glyphs `273c4817` 正常；CAPY-360 同样为空，待查（[acceptance.md](acceptance.md) 注 1）。
- **阶段 0 的 `main` 没有 GitHub 层分支保护。** 源码 guard 已扩成拦 `Command::new(...chromium/google-chrome/chrome/firefox/camoufox/playwright)`，但直接推 `main` 仍靠自觉；要强制拦截得开 required status checks（[anti-regression.md](anti-regression.md)）。
- **AI 闭环的检测数据还是空的。** 仓库变量 `FASTINK_BASE_URL` 没设时 runner 上全部跳过，`results/` 里还没有逐 seed 的检测结果，全绿 PR `Zixuiu/fastink#68` 是空检测绿且未合（[ai-loop.md](ai-loop.md)、`ai-detect/results` 分支；见 acceptance-matrix.md 阶段 8）。
- **Chrome 159 的 TLS 档位沿用 143–147。** wreq-util 内置最高 Chrome148，对齐不了 159 的 `t13d1518h2_…_4980c97edce0`；等 wreq-util 升级再补（[network-fingerprint-alignment.md](network-fingerprint-alignment.md)）。
- **`--cfsolve-bin` 是唯一可选外部进程路径。** `rust/src/l2_cfsolve.rs` 需显式传 `--cfsolve-bin` + `--cfsolve-profiles` 才启用，默认关，四条 guard 正则不拦（[acceptance-matrix.md](acceptance-matrix.md) 红线节）。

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
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group antibot --policy economy --antibot-runs 20
python3 rust/bench_turnstile.py --binary /root/obscura-base --runs 5 --mode both \
    --timeout 20 --out tools/turnstile-benchmark/results/turnstile-20261230.json

# 内存：10 个 profile 的 PSS（每 50 ms 读 /proc/<pid>/smaps_rollup
python3 rust/memory_pss.py --profiles 10 --pages <5 个页面 URL 或 fixture 名，逗号分隔>   # 实测用的是 CreepJS、BrowserLeaks Canvas、FingerprintJS demo、bot.sannysoft、example.com 轮换
# 内存门线（默认稳态/峰值各 110 MiB，超线退 1）
cd tools/fingerprint-baseline
python3 memory_gate.py --engine obscura --binary /opt/obscura/obscura --runs 5 --public

# 会话一致性验收
python3 rust/accept_session.py --base-url http://127.0.0.1:8793 --policy stealth --ttl-wait 0
```

AI 闭环的手动一轮补跑（Chrome 身份 → 检测 → 汇总 → 建 issue → 开 PR）连同 `aggregate.py` / `summarize.py` 的完整命令在 [ai-loop.md](ai-loop.md)「本地 / 临时机怎么手动补跑」一节。
