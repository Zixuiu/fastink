# 八阶段施工图验收对照表（逐条核对）

核对日期：2027-01-02 09:00，基线 `origin/main` = `1556ebf`（含 PR #96–#101；只读仓库 + 既有 docs / Captain artifacts `reports/`，本轮不编译、不改引擎代码）。

判定口径只用仓库里能指到的证据：具体文件 + 提交号（或 Captain artifacts 的报告文件名）。仓库里找不到记录的写「未见证据」。

> 说明：`rust/docs/roadmap.md` 已在 2027-01-02 刷新到与 main 一致（八阶段现状与最新实测数字以它为准）；本表按 main 的实际提交与文档核对，冲突时以各专题文档为准。

## 波次看板（W0–W9，2027-01-02 09:00）

| 波次 | 主题 | 状态 | issue / PR | 核对结果 |
| --- | --- | --- | --- | --- |
| W0 | 仓库卫生 | ✅ 已完成 | PR #97 / #98（CAPY-395） | `.gitattributes` 排除工具目录 + `lang-gate`（Rust ≥90%）已上；`main` 已开 required checks（`source-guard`、`binary-guard`） |
| W1 | 身份原生 | 🔄 进行中 | CAPY-396，`wave/2`（`12e61eb`） | 原生 V8 getter 已落 plugins/mimeTypes、battery、speechSynthesis、window position；待 `lies < 5` 放行 v5 与 W3 |
| W2 | TLS | ✅ 已完成 | PR #99（CAPY-391） | ClientHello fixture 29 个（Chrome 120–148）、`tls_acceptance` **60/60**（10 seed × 143–148）、`tls_fixture_diff` 14/29（135–148 通过，120–134 为历史基线，见 [network-fingerprint-alignment.md](network-fingerprint-alignment.md)） |
| W3 | 换 V8 | 🔄 进行中 | CAPY-398 | probe 红 ≤3 放行 W6 |
| W4 | 排版 | 🔄 进行中 | CAPY-394 / CAPY-405（issue #95） | 元素级（2px 内）：94 站基线 **33.2%**（50 计分页、PASS 0）；34 站子集 **44.9%**（28 计分页、PASS 1）；元素级、两批站点集与参数不同不可互比，未达 95% |
| W5 | paint | 🔄 进行中 | CAPY-397 | — |
| W6 | blob Worker | 🔄 进行中 | CAPY-392 | 目标第一个非 0 token + pcap |
| W7 | 行为层 | 🆕 已排队 | CAPY-402 | 目标 AUC < 0.6 → `bench/humanize/v1.json` |
| W8 | 存活调度 | 🆕 已排队 | CAPY-403 | 目标 burned < 5% → `bench/resilience/v1.json`；内核去外置（`fastink-native`）因 BoringSSL `links` 冲突搁置，见 issue #100 |
| W9 | 开源门面 | ✅ 已完成 | PR #96（`wave/w9`） | README 三句定位 + 对比表 + MCP 定义 + known-gap；发 Release `v0.147.0`（标签 `fc3ea45`） |
| W9 | 单二进制 | 🆕 本版只串壳 | CAPY-404 | 本版只串壳；`fastink-native` 卡在 issue #100，未产出可交付二进制 |

- 过渡版 `v5-legacy-obscura`（CAPY-393，Release `obscura-20270102-4e7efec-legacy`，基线 `4e7efec`）是旧架构过渡包：实测 PSS 稳态 p95 50.3 MiB / 峰值 p95 75.9 MiB（stealth，10 profile 轮转 example.com/example.org），见 [memory-gate.md](memory-gate.md)「过渡版 v5-legacy-obscura 实测」、[deploy-runbook.md](deploy-runbook.md) 过渡版一节。

## 总览

| 阶段 | 要求一句话 | 判定 | 主要缺口 |
| --- | --- | --- | --- |
| 0 | CI 焊门（anti-regression、source-guard + binary-guard、ps/ldd/grep 三条红线） | **达标** | 2027-01-02 09:00 起 `main` 已开 required status checks（`source-guard`、`binary-guard`），另加 `lang-gate`（W0）；源码 guard 已扩到拦 `Command::new("chromium"/"google-chrome"/"chrome"/"firefox")`（本轮补齐） |
| 1 | JS 伪装下沉 Rust（native_bindings、getter `[native code]`、bootstrap 无 canvas/audio 噪点注入） | **达标** | 无（本轮已整份删除 `spoof_identity.js`，并清掉 bootstrap/webgl.js 里 Firefox 专用的 JS WebGL/navigator 伪装；Canvas2D/WebGL 的 DOM 门面仍在 JS，但绘图/噪点/身份值都走 Rust op 或 profile） |
| 2 | taffy layout + elementFromPoint，layout 20/20 门线 | **达标（内置 fixture 20/20；真站未达）** | 20/20 结果只记在文档里，仓库内没有提交布局 diff 的 JSON；真站 golden 元素级（2px 内）：94 站基线 **33.2%**（50 计分页、PASS 0）；34 站子集 **44.9%**（28 计分页、PASS 1）；元素级、两批站点集与参数不同不可互比，未达 95%（W4/CAPY-394/405，issue #95） |
| 3 | TLS 字节级 fixture（ClientHello 逐字节 diff）、JA4/CH/HTTP2 | **达标** | 只锁定 Chrome 145–147；最新 Chrome Stable 159 JA4 已变，wreq 最高 148，明确「就近沿用 143–147」 |
| 4 | canvas(skia+seed 噪点)/WebGL/字体/音频真身 | **达标** | WebGL 软件身份是 profile 值（llvmpipe/SwiftShader 字符串），可选 SwiftShader helper 默认关且未单独实测 |
| 5 | V8 行为探针 67/67 | **达标** | 原 50 项 + 新增 17 项（Error.stack async 帧 2 项、getter/Proxy/`__defineGetter__`/构造函数 name/UAData 三重检查 15 项）；en-US 与 en-AU 身份均 67/67（CAPY-379，2027-01-02） |
| 6 | Turnstile 自解三层（demo ≥60%，Kasada/DataDome 0% 且干净 409） | **达标** | 整页 Cloudflare 质询与真实 sitekey 仍 0 通过（明确不做，README 写明）；Kasada 20 次里 stealth 档拿到的是正常页，不是质询 |
| 7 | 内存：稳态 60–110MB、峰值 ≤180MB | **达标（第三轮峰值 82–90MB，门线已同步为 110/110）** | 第三轮新引擎（`098c7d3` / CAPY-364）已编好但尚未上线 |
| 8 | AI 闭环：每 6h 检测 → 建 issue → 修 → 全绿开 PR | **达标** | 「修」按设计由人工 / 线程做，不是自动改代码；2027-01-02 已有一轮真正跑了引擎检测的完整实录（红 → #69/#70 → 修 → 全绿，见 `ai-loop.md`）；全绿 PR 仍是 open 未合的 #68；反爬 / layout / 内存步骤仍需带引擎的机器单独补跑 |
| 红线 | 单二进制/单引擎、无 camoufox 进程、无 Playwright/CDP 连外部 Chrome、policy 两档同引擎 | **达标（带一条注意）** | 可选 `--cfsolve-bin` 会 spawn 一个外部求解二进制（默认关，需显式传参），守卫正则不覆盖它 |

## 阶段 0：CI 焊门

| 要求 | 当前证据（commit / 文件 / 报告） | 判定 |
| --- | --- | --- |
| anti-regression workflow | `.github/workflows/anti-regression.yml`（`a1f774e`，CAPY-326）；触发 push main / PR main / workflow_dispatch；job `source-guard` + `binary-guard` | 达标 |
| source-guard（grep 无 spawn 外部浏览器） | `scripts/anti-regression.sh` `guard_source`：`grep -rnE 'Command::new\([^)]*(camoufox\|chromium\|google-chrome\|chrome\|firefox\|playwright)\|execve\|playwright' rust/src rust/device-profile`（`a1f774e` 为窄口，2027-01-02 扩成现正则）；另 `guard_package_name` 查 Cargo 包名 | 达标 |
| binary-guard（ldd 无 mozjs/libxul、ps 无 camoufox/firefox） | 同 workflow 的 `binary-guard`：`cargo build --release --locked` → `scripts/anti-regression.sh ldd <binary>`、`ps`（`a1f774e`） | 达标 |
| CI 确实绿 | `rust/docs/anti-regression.md` 记 `7c61146` 的 run `53225168174` 两 job success（Captain artifacts `reports/CAPY-347.md`）；包名改名 `08aac67` / 合入 `7c61146` | 达标 |
| bench/detection 骨架 | `bench/detection/{README.md,sites.json,gates.json,schema/,results/,loop/,fixtures/}`（`a1f774e`） | 达标 |

缺口：
- ~~`main` 没开 required status checks~~（2027-01-02 09:00 已开：`source-guard`、`binary-guard`，改动走分支 PR 过检查后自合；另加 `lang-gate`，见 W0 PR #97/#98）。
- 源码 guard 已扩成拦 `Command::new(...camoufox|chromium|google-chrome|chrome|firefox|playwright)` 与 `execve` / `playwright`（`scripts/anti-regression.sh`、`.github/workflows/anti-regression.yml`、`rust/docs/anti-regression.md` 同步，当前树命中 0：`rust/src` 的 `Command::new` 只有 python、`/bin/true`、引擎自己 `worker/engine.rs`、`current_exe()` `browser.rs` 和可选 cfsolve `l2_cfsolve.rs`）。`ps` guard 仍只查 camoufox/firefox 进程，这是按规格「不许有 camoufox/firefox 进程」写的；外部 chromium 进程由源码 guard 在先拦住。

## 阶段 1：JS 伪装下沉 Rust

| 要求 | 当前证据 | 判定 |
| --- | --- | --- |
| `native_bindings.rs` | `rust/device-profile/src/native_bindings.rs`（`3037ddb`，后续 `63c289f`）；`rust/docs/device-profile-native-bindings.md`（window viewport / NavigatorUAData / Intl getter 为 V8 accessor） | 达标 |
| 原生 getter + `[native code]` | `kernel_patch.py` 的 `apply_device_profile` / `apply_device_profile_js` 装 `Navigator.prototype` / `Screen.prototype` 原生 getter；`63c289f` 修 WebIDL Illegal invocation + native toString；`tools/v8_behavior_probe.py` native-toString 6 项在 `726d0db` 后 50/50（含 `function get userAgent() { [native code] }`） | 达标 |
| bootstrap.js 无 canvas/audio 注入 | `rust/docs/device-profile-native-bindings.md`「Second pass」：`_obNoiseSeed`、alpha 循环、sample 循环已删，改叫 `op_obscura_canvas_noise` / `op_obscura_audio_noise`；`kernel_patch.py` grep 只剩 `__obscuraCore.ops.op_obscura_audio_noise`（L330）与 `op_obscura_canvas_noise`（L9385）调用，噪点逻辑在 Rust 侧（`rust/device-profile/src/noise.rs`；skia 终稿在 `rust/obscura-kernel/canvas_skia.rs`） | 达标（仅就「噪点注入」） |

本轮补完（2027-01-02，CAPY-370 残留线程）：
- `rust/src/worker/spoof_identity.js`（1327 行）与 `rust/src/worker/spoof.rs`（41 行）已整份删除，`runtime.rs` 不再注册页面 init script；`--spoof identity` 保留为兼容空开关。替代路径是引擎原生 getter（`rust/device-profile/src/native_bindings.rs` + `rust/obscura-kernel/kernel_patch.py` 的 `apply_device_profile` / `apply_device_profile_js`）与服务下发的 `FASTINK_DEVICE_PROFILE` / `TZ`。
- bootstrap.js / webgl.js 里 Firefox 专用的 WebGL/navigator JS 伪装已从 `kernel_patch.py` 源头移除：`_obscuraWebGLFFParams*`、`_obscuraWebGLFirefoxParam`、`_obscuraWebGLPrecision`、`_obscuraWebGLExtensions1FF/2FF`、Firefox WebGL 版本/精度分支、`_obscuraFamilySurface` 的 oscpu/buildID/vendorSub/serial/doNotTrack JS getter。
- 仍保留在 JS 的是渲染/绑定门面而非身份伪装：Canvas2D 与 WebGL 的 DOM API 类转发到 Rust op（`op_canvas_skia_*`、`op_obscura_canvas_*_noise`、native WebGL helper），WebGL vendor/renderer 读 Rust profile 写入的全局值。
- 回归（本轮重编 `release-dist`，sha256 `0f62159e72ec863a…`）：V8 行为探针 en-US 会话 **50/50**；CreepJS **chromium false / like headless 0% / headless 0% / stealth 0% / lies 0**；browserleaks fonts 出表（U+20B9 `891,2100` 六列一致）；`cargo test --locked --release` 全过。

## 阶段 2：taffy layout + elementFromPoint，layout 20/20

| 要求 | 当前证据 | 判定 |
| --- | --- | --- |
| taffy layout | Obscura `obscura-render` 本身是 taffy 驱动（`reports/CAPY-317.md` 结论）；`rust/obscura-kernel/layout_patch.py`（`4691d64`、`04c4af5`、`c521065`、`95be4fa`）改 `vendor/taffy block.rs` 的 clear clearance 等 | 达标 |
| elementFromPoint | `rust/src/worker/js.rs` 的 `TURNSTILE_CLICK` 用 `document.elementFromPoint(x, y)` 命中挑战 iframe；`rust/src/worker/challenge.rs` 引用（`917102d`）；`rust/docs/cloudflare-challenge-status.md` 记无 layout 时回落到 DOM 查找 | 达标 |
| 20/20 门线 | `tools/layout_diff.py` + `tools/layout-diff/fixtures/`（20 页）；`rust/docs/layout-parity-harness.md` 记三轮：失败页 20/20 → 5/20 → **0/20**，最大像素误差 727 → 259 → **2.0px**，超阈值对 47 → 19 → 0；第二轮 commit `95be4fa`（`04c4af5` 记第一轮数据）；`reports/CAPY-317.md` | 达标 |

缺口：
- 20/20 的逐页结果只在文档 / 报告里；2027-01-02 起 34 真站 golden 的 JSON/报告已入库（`bench/layout-results/golden-2027-01-02.{json,md}`），`layout-parity-harness.md` 记了「写前/写后」的数字与口径（CAPY-388）。
- 真站 golden 元素级（2px 内）：94 站基线 **33.2%**（50 计分页、PASS 0）；34 站子集 **44.9%**（28 计分页、PASS 1）；元素级、两批站点集与参数不同不可互比，**未达 95% 目标**，属 W4（CAPY-394 / CAPY-405，issue #95）。原始结果见 `bench/layout-results/golden-2027-01-02-expanded.json`、`golden-2027-01-02-fg-r6.json`。
- categorical 样式差异仍有 8 条（06/13/17 页颜色与字体串，不影响几何），文档已如实记。
- 20 个 fixture 是 `file://` 内置页，不是公网站点；文档承认没有对真实站点做过完整 parity。

## 阶段 3：TLS 字节级 fixture、JA4 / CH / HTTP2

| 要求 | 当前证据 | 判定 |
| --- | --- | --- |
| ClientHello 逐字节 diff 的 fixture | `fixtures/tls/chrome-{145,146,147}.bin` + `.json`（`d4b28c3`）；`fixtures/tls/README.md`；抓包工具 `tools/tls_fixtures/capture_chrome_clienthello.py`、`regenerate.sh` | 达标 |
| 逐字节 diff 工具 | `tools/tls_fixture_diff.py`（`d4b28c3`），掩掉 random/session id/GREASE/key_share/ECH/extension 顺序后逐字段比 + JA4 全等；`rust/tls-examples/clienthello_dump.rs`（由 kernel_patch 安装的示例）；验收矩阵 `tools/tls_acceptance.py` | 达标 |
| 实测通过 | `reports/CAPY-328.md`：10 profile × Chrome 145/146/147 **30/30 全过**，规范化 sha256 `1b1879b829b20820…`；JA4 `t13d1516h2_8daaf6152771_d8a2da3f94cd` 与真 Chrome 143–146 逐字符一致 | 达标 |
| CH / HTTP2 | `rust/docs/network-fingerprint-alignment.md`：HTTP/2 SETTINGS `1:65536;2:0;4:6291456;6:262144`、WINDOW_UPDATE 15663105、Akamai `52d84b11…`、导航/子资源头序、`sec-ch-ua*` 与 `device_profile.py` 同表；回归工具 `tools/http2_wire_probe.py`；`kernel_patch.py` 的 Chrome 版 `NET_PATCHES`（CAPY-304） | 达标 |

缺口：
- 只锁定 Chrome 145–147（+143/144 实测同 JA4）。2027-01-02 CAPY-375 复测：Chrome 159 档案比当前多 `0xca34`(trust_anchors)、`0x12e0`(server_padding，field trial 相关，默认稳定版常不发) 和 ML-DSA sigalgs `0x0904/0905/0906`；159 自身有 17 扩展 `t13d1517h2_…_cb7bf5808d99` / 18 扩展 `t13d1518h2_…_4980c97edce0` 两态，wreq/btls 0.5.6 没有注入扩展或 trust_anchors 的 Rust API，本轮确认「不能对齐、UA 加权就近沿用 143–147」（详见 `rust/docs/network-fingerprint-alignment.md` 末尾「159 字节级差距实测」；对照工具 `tools/tls_profile_diff.py`；`bench/detection/fixtures/chrome-stable.json` 记录档案）。当前引擎对外声称的 TLS 身份仍落后最新 Stable，这是已知、已记录的缺口。

## 阶段 4：canvas / WebGL / 字体 / 音频真身

| 要求 | 当前证据 | 判定 |
| --- | --- | --- |
| canvas 真光栅化（skia） | `rust/obscura-kernel/canvas_skia.rs`（`91aab2d`，tiny-skia CPU 光栅化，路径/描边/字形/渐变/图片）；`kernel_patch.py` 的 `apply_skia_canvas`（`b38f0a5`、幂等 `3c2481e`）；`reports/CAPY-349.md`（合回 main、`release-dist` 87.76MB） | 达标 |
| canvas seed 噪点 | `canvas_skia.rs` `finalize` 按 profile seed 做 ±1/255 alpha 扰动；`7c8b0a3` 修「种子失效」回归（`__obscura_canvas_noise_seed`）；`rust/docs/acceptance.md`「本轮修掉的两处 stealth 破绽」第 1 条：同 seed 稳定、10 seed 10 个不同 FPJS visitor id（CAPY-361） | 达标 |
| WebGL | `rust/docs/webgl-software-rendering.md`（默认 `native-webgl` 返回真对象、软件渲染身份、参数/扩展表；`728f736`）；`0c69cdb` OffscreenCanvas 接软件 WebGL；`7c8b0a3` 企业档 GPU 池改 llvmpipe（去 SwiftShader 标 like headless 6%→0%）；CAPY-345/361 报告 | 达标 |
| 字体 | `rust/obscura-kernel/font_patch.py`；`b764282`（CAPY-346 字体/音频真身）；`README.md`：browserleaks Font Metrics `4cc91b2b…`、Unicode Glyphs `273c4817…`、U+20B9 `891/2100`（economy CAPY-362、stealth CAPY-361）；CreepJS Fonts lie 清零（`6283962` 后 lies 0） | 达标 |
| 音频 | `rust/device-profile/src/noise.rs` + `op_obscura_audio_noise`（`3037ddb`）；`b764282`（CAPY-346 音频真身）；`reports/CAPY-346.md`、`reports/CAPY-354.md` 记 CreepJS Audio 不标 lie | 达标 |

缺口：
- 可选 feature `webgl-swiftshader`（真 SwiftShader helper）默认关，文档未见该 feature 单独编译实测记录。
- 字体度量 / 文字绘制跨进程不稳定等旧缺口已在 2027-01-02 09:00 的 [roadmap.md](roadmap.md) 刷新中更新，与本表口径一致；数字仍以 `acceptance.md`、`README.md` 的 2027-01-02 实测为准。

## 阶段 5：V8 行为探针 67/67

| 要求 | 当前证据 | 判定 |
| --- | --- | --- |
| 50 项探针台 | `tools/v8_behavior_probe.py`（`a3ad12d`），期望值钉真 Chrome 151 实测；`rust/docs/v8-behavior-probe.md` | 达标 |
| 引擎侧 50/50 | `726d0db`（CAPY-356）：Navigator.prototype 补到 Chrome 的 81 个成员 + `date.epoch-to-string` 时区化；`rust/docs/v8-behavior-probe.md`「引擎实测（CAPY-356）：50/50」；`rust/docs/acceptance.md`：economy 与 stealth 两档均 **50/50**（en-US 会话，economy CAPY-356/362，stealth CAPY-361） | 达标 |

缺口：
- 探针 `intl.dtf-locale` 曾把期望硬编码成 `en-US`，随到非 en 语种身份（如 en-CA / pt-BR / de-DE）时会红（49/50）；2027-01-02 已改成「`resolvedOptions().locale` 必须等于 `navigator.language`」，在 en-CA / zh-CN 身份下复跑 50/50（见 `ai-loop.md`「本地闭环实录」）。

## 阶段 6：Turnstile 自解三层

| 要求 | 当前证据 | 判定 |
| --- | --- | --- |
| 检测层（扫挑战标记 → 409） | `rust/src/challenge.rs`（`917102d`，`30e8f1e` 去掉裸 `cf-chl` 误判，`73f6205` 加 gzip/brotli 解压 + Vercel checkpoint + `denied_challenge()`）；`rust/docs/cloudflare-challenge-status.md`「阶段 6」第 1 条 | 达标 |
| 自解层（shadow DOM 事件派发 + 等 cf_clearance，仅 stealth） | `rust/src/worker/challenge.rs`、`rust/src/worker/js.rs` 的 `TURNSTILE_CLICK`（`elementFromPoint` 网格命中 → pointerover/pointerenter/pointermove/pointerdown/mousedown/pointerup/mouseup/click 全序列，`composed:true`）→ 15s 每 500ms 轮询 `cf_clearance` / token → 同会话重跑（`917102d`、`fe253be`） | 达标 |
| demo ≥60% | `rust/docs/acceptance.md`：stealth 档 Cloudflare Turnstile demo **20/20（100%）**（CAPY-361）；economy **20/20**（CAPY-350）；`reports/CAPY-331.md`/`CAPY-350` 记录 20 次实测 2.74s 均值 | 达标 |
| Kasada / DataDome 0% 但干净 409 | `rust/docs/cloudflare-challenge-status.md`：DataDome 20/20 干净 409 `CHALLENGE_DETECTED`（CAPY-350）；Kasada economy 20×409（`73f6205`，CAPY-367 修前 20×422） | 达标（带口径注：stealth 档 2027-01-02 那次 `www.kasada.io` 拿到的是 200 正常页，不是质询，文档明说「不作为过 Kasada 质询的证据」） |

缺口：
- 整页 Cloudflare 质询（`Just a moment...`）与真实 sitekey Turnstile 仍 0 通过，明确不做（`cloudflare-challenge-status.md` 历史记录 + README 已知缺口）。这是规格允许的 0%／写「不过」，不算违约，但属未解决能力缺口。
- economy 档不自解（检测到直接 409），规格要求「自解三层」在 economy 下不生效，文档已说明。

## 阶段 7：内存（稳态 60–110MB、峰值 ≤180MB）

| 要求 | 当前证据 | 判定 |
| --- | --- | --- |
| 稳态 60–110MB | 第三轮（`098c7d3`，CAPY-364）：`rust/docs/memory-gate.md`「2027-01-02 阶段 7 第三轮」两轮 10 profile PSS 95 分位 **64.1 / 63.5 MiB**（区间 37.4–64.1）；第二轮（`34aea42`，CAPY-355）稳态 107.2 / 107.9 MiB 为对照；`README.md` 验收表已换新数 | 达标 |
| 峰值 ≤180MB | 第三轮两轮峰值 95 分位 **89.9 / 82.0 MiB**（区间 37.7–89.9），峰值也进了 110MB（README 门线改为「稳态 ≤110 / 峰值 ≤110」）；第二轮 126.6 / 130.1 MiB 为对照 | 达标 |
| 做法与实现 | `rust/obscura-kernel/memory_patch.py`（`098c7d3`，幂等）：每 25ms 对自身可执行文件的只读/可执行映射 `madvise(MADV_DONTNEED)` 回收静态 V8 代码页，`--heap-growing-percent=30`；`rust/src/service.rs` + `worker/engine.rs`（`34aea42`）的 `malloc_trim(0)` / malloc env / `OBSCURA_COMPACT_CDP=1` | 达标 |
| 量法与无退化 | `rust/memory_pss.py`（每 50ms 读 `/proc/<pid>/smaps_rollup` PSS，10 profile）；第三轮复测 V8 50/50、CreepJS chromium false / 0% 全项 / lies 0、browserleaks fonts 不变、`cargo test --locked --release` 57 passed（`rust/docs/memory-gate.md`） | 达标 |

缺口：
- 第三轮新引擎（87,800,912 字节，sha `bb2ccfe8…`）只在临时机编出并实测，**尚未部署上线**（`memory-gate.md` 备注「部署只换引擎二进制」）；线上 `/opt/obscura/obscura` 仍是上一版 `ff931224`，对应第二轮数字。
- 门线已同步：`tools/fingerprint-baseline/memory_gate.py` 的默认门线从旧的 `DEFAULT_PEAK_MIB=250` / `DEFAULT_STEADY_MIB=100` 改为 `110` / `110`，与 `rust/docs/memory-gate.md`、根目录 `README.md`「验收线」第 2 行的 PSS 门线「稳态 ≤110 / 峰值 ≤110」一致（本轮改动；脚本量的是 `run_baseline.py` 的 RSS 口径，正式判定量法仍是 `rust/memory_pss.py`）。
- 多 session 共享 V8 isolate 未做（一槽一进程一 isolate，每 isolate 35–40 MiB 固定开销），文档列为已知缺口。
- stealth 档没有单独重测内存（README 注：计量对象与服务档无关）。
- 过渡版 `v5-legacy-obscura`（CAPY-393，Release `obscura-20270102-4e7efec-legacy`，旧架构）实测 stealth 档 10 profile 稳态 p95 **50.3 MiB**、峰值 p95 **75.9 MiB**（页面轮转 example.com / example.org，口径不同不可与第三轮直接对比）；见 [memory-gate.md](memory-gate.md)「过渡版 v5-legacy-obscura 实测」。

## 阶段 8：AI 闭环

| 要求 | 当前证据 | 判定 |
| --- | --- | --- |
| 每 6h 跑检测 | `.github/workflows/ai-detect-loop.yml`（`9cc0175`、`9431ada`、`9586a2d`）：`cron: "23 */6 * * *"` + workflow_dispatch；`rust/docs/ai-loop.md` | 达标（结构） |
| 建 issue（按指纹去重） | `tools/ai-loop/file_issues.py`；标签 `auto-detect-regression`；2027-01-02 实录：`created #69 [ai-detect] site:creepjs`、`created #70 [ai-detect] v8:intl.dtf-locale`（`bench/detection/loop/2027-01-02/red-run/issues-created.json`）；此前 #66 / #67（2027-01-01，已 closed） | 达标 |
| 修 | 文档明确「不自动改代码」，由人工 / 线程按 issue 修；2027-01-02 实录里两条红分别由线程修掉：探针 locale 口径（`tools/v8_behavior_probe.py`）、`/render` 不认 `settle_ms` + CreepJS lie 提取（`rust/src/service.rs`、`rust/benchmark.py`） | 达标（人工 / 线程环节，已有一次实证） |
| 全绿开 PR | `tools/ai-loop/open_green_pr.sh`，`red_total == 0 && pushed` 时执行；实测 PR `Zixuiu/fastink#68`（`chore(detection): ai-detect-loop 2027-01-01 检测结果全绿`）处于 open 未合（`reports` / NOTES 记待用户定）；2027-01-02 全绿这一轮该脚本检测到已有 open PR 会跳过，不新开不合并 | 达标 |
| 实际闭环跑通 | 2027-01-02 临时机 e043b9d7c006 本地 economy 实例（端口 18891）：第 1 轮 `aggregate.py` 报 `red items: 2`（`site:creepjs`、`v8:intl.dtf-locale`）→ `file_issues.py` 建 #69/#70 → 修 → 第 2 轮 `v8 50/50`、`creepjs lies 0`、`aggregate.py` 报 `red items: 0`；记录在 `bench/detection/loop/2027-01-02/`（`red-run/` 存红轮，顶层是绿轮）与 `bench/detection/results/economy/<identity_hash>/` 5 份 seed × site 结果；过程见 `rust/docs/ai-loop.md`「本地闭环实录」 | 达标 |

缺口（阶段 8 收尾后剩下的）：
- 「修」按规格仍是人工 / 线程环节，workflow 不会自己改代码（设计如此）；自动化的只有「检测 → 建 issue → 开 PR」。
- 2027-01-02 这轮实录只跑了 V8 探针 + 检测站（5 站，1 profile）；反爬站（antibot）、`layout-diff` /
  `fingerprint-baseline` / `memory-gate` 仍需要带引擎的机器单独补跑后放入 `raw/`。
- 全绿 PR #68 仍 open 未合（等用户定），且它是 2027-01-01 空检测那一轮开的。
- `bench/detection/results/` 在 main 上现在有这一轮的 5 份结果，但只有 1 个 seed，周报的跨 seed 趋势还看不出东西。

## 规格红线与当前证据

| 红线 | 当前证据 | 判定 |
| --- | --- | --- |
| 单二进制 / 单引擎 | `rust/Cargo.toml` `name = "fastink-engine"`（`08aac67`，合 `7c61146`）；`CONTRIBUTING.md` 第 3 条；CI `package-name` + `source-guard` 绿（`reports/CAPY-347.md`）；`rust/src` 只有一个引擎后端（`worker/engine.rs` 起 `obscura`）；旧 `camoufox_runner.py` 已不在仓库 | 达标 |
| 无 camoufox 进程 | `scripts/anti-regression.sh guard_ps` 在 CI `binary-guard` 通过（`7c61146` run `53225168174`）；仓库内 camoufox 只出现在 `device-profile` 数据来源描述与历史文档 | 达标 |
| 无 Playwright / CDP 连外部 Chrome | `rust/src`、`rust/device-profile` 无 `playwright`（`scripts/anti-regression.sh source` 绿）；`rust/src` 里 `Command::new` 只有 python、`/bin/true`、引擎自身、`current_exe()`、可选 `l2_cfsolve`。**注意**：`tools/layout_diff.py`、`tools/tls_fixtures/capture_chrome_clienthello.py`、`tools/fingerprint-baseline/*` 用 Playwright 起参照 Chromium，仅作测试台生成 fixture / 对比参照，不进服务运行路径（`rust/docs/layout-parity-harness.md`、`fixtures/tls/README.md` 有写明） | 达标（带注意） |
| policy=economy\|stealth 同引擎两档 | `README.md` 第 14 行与「验收线」；`rust/docs/acceptance.md`「policy=stealth 档实测」：同一二进制 `obscura ff931224` + `fastink-engine ed07665b` 跑两档，`--policy` 定档；差异只在 `session.rs` 的 `ENTERPRISE_GPUS` / 屏幕池 / 代理档（`7c8b0a3`）；`rust/src/session.rs` + `accept_session.py` 校验 `backend_used` 全局只有一个值 | 达标 |

红线相关的残留路径（诚实记录）：
- `rust/src/l2_cfsolve.rs` 可通过 `--cfsolve-bin` + `--cfsolve-profiles` 显式启用一个外部 `cfsolve` 求解二进制（`Command::new(&self.config.binary)`，`main.rs` L300 起，需两个参数同时给才启用，默认关）。它不在四条 guard 的拦截范围内（正则不命中），若规格把「任何外部浏览器/求解进程」都算红线，这里是唯一可被配置打开的缺口；线上当前部署未启用（`NOTES` 部署参数只有 `--engine-executable / --engine-stealth --spoof identity`）。
- 引擎二进制体积 87.8MB、静态链接 V8，属单二进制设计内；`ldd` 无 mozjs/libxul 已由 CI 验证。
