# Obscura 伪装层（Camoufox 风格）与对照记录

> **口径说明**：本文是历史记录，写于单二进制单引擎合入之前。文中的「Camoufox」/「Obscura」是当时并排跑的对照臂（用来量差距和抄算法与分布数据），不是现在的交付物。现在的 fastink 只有一个可执行文件 `fastink-engine`、一个引擎；`policy=economy|stealth` 是同一引擎的两档 profile 难度（`economy` 普通消费者设备 / `stealth` 企业无 GPU、软件渲染的高匿名设备），不是两个后端。

> 本轮交付不再以 Camoufox 进程存在为前提，Camoufox 只贡献 profile 分布数据。

本文记录 FastInk 给 Obscura 加的伪装能力：先梳理 Camoufox/Camoucat 的伪装实现，再列出 Obscura 已有和缺的部分、FastInk 这一层补了什么，以及实测对比与开销。

## 开关

- `--spoof camoufox`：每个 Obscura context 生成一份随机的、彼此自洽的桌面浏览器身份，通过 Playwright context 选项 + document-start init script 注入。默认 `none`，不影响现有渲染链路。
- `--obscura-stealth`：启动 Obscura 时加 `--stealth`（需要带 stealth 特性的 Obscura build，例如发布包 `obscura-x86_64-windows-stealth`）。

```sh
./target/release/camoufox-replay --port 8792 \
  --engine obscura --obscura-executable /path/to/obscura \
  --obscura-stealth --spoof camoufox
```

实现位置：`device_profile.py`（整套身份生成 + init script）、`obscura_forged_runner.py`（`ObscuraServer` 启动参数与 context 注入）、`session.py`（身份 + 代理 + cookie + TTL，遇质询/403 整体重建）、`rust/browser_worker.py`（`--policy economy|stealth`）。旧的 `camoufox_spoof.py` 已拆分为上述模块，`--spoof` / `--obscura-stealth` 仅保留为兼容参数。

## Camoufox / Camoucat 做了什么（源码位置为安装包 `camoucore/camoucat` 与 `github.com/daijro/camoufox`）

Camoufox 的伪装分三层：Python 侧生成配置（`CAMOU_CONFIG`）、启动器写 prefs（`camoucat.cfg`）、打补丁的 Firefox 内核读取配置并在 C++ 层生效（Python 侧只通过 `_build_init_script` 调原生 `setXxx` 方法）。

| 伪装项 | Camoufox 做法 | 源码位置 | Obscura 0.3.0 现状 | FastInk 这一层能否照做 |
| --- | --- | --- | --- | --- |
| 每上下文随机身份 | `generate_context_fingerprint` 用 fpgen/preset 生成 UA、platform、hardwareConcurrency、screen；`identity_salt` 固定种子 | `camoucat/fingerprints.py`（`generate_context_fingerprint`、`from_preset`、`from_fpgen`） | `profiles.rs` 8 个 Chrome UA，默认固定 profile 0，`OBSCURA_ROTATE_PROFILE=1` 才轮换；`__obscura_*` 指纹池按 context 种子（每个 browser context 抽一次，未设 `OBSCURA_FINGERPRINT_SEED` 时同进程不同 context 也互不相同），同一 context 刷新不变、新 context 换一份 | 可以：每 context 随机一份身份，跨页稳定 |
| UA / platform / Client Hints | `navigator.userAgent`、`navigator.platform`、`navigator.oscpu`、`navigator.appVersion`；`fpgen.yml` 映射 | `camoucat/fpgen.yml`、`_build_init_script`、`launcher/fingerprints.py` | 已有：stealth 下 UA/平台/UA-CH brands 自洽（`bootstrap.js` `_uaBrands`） | 可以：覆盖 UA/platform/UA-CH 高熵值 |
| 屏幕 / 窗口 | `screen.width/height/availWidth/availHeight/colorDepth`、`window.outerWidth/outerHeight/screenX/screenY`（不映射 inner/DPR） | `fpgen.yml`、`fingerprints.py` | 有屏幕池（8 个尺寸，按种子取）；窗口尺寸跟 Playwright viewport | 可以：按身份覆盖 screen 与 window，并与 viewport 对齐 |
| 时区 | `timezone` 配置 + `setTimezone`（C++，同时影响 Intl 与 Date）；geoip 或显式传入 | `fingerprints.py`、`bootstrap.js` 注释 | **没有**：内置只读宿主 TZ（默认 Europe/Berlin/Asia/Shanghai 之类），CDP `Emulation.setTimezoneOverride` 未实现（`emulation.rs` 落到 `_ => Ok({})`） | 可以：init script 改 `Intl.DateTimeFormat`、`Date.getTimezoneOffset/toString/toTimeString` |
| 语言 | `locale:*` + `navigator.language`，Playwright context `locale` | `fingerprints.py` | 有 `__obscura_language`（固定 en-US） | 可以：languages 与 Accept-Language 一起设 |
| 字体 | `fonts` 列表（`fonts.json`、`font-groups.json`）+ `setFontList`；窗口期子集抽样 | `camoucat/fingerprints.py` `_generate_random_font_subset` | `document.fonts.check` 对任何字体都返回 true（`bootstrap.js`）；`measureText` 走宿主 fontconfig，Windows 身份也会量出 DejaVu/Ubuntu/Cantarell 等 Linux 字体 | 可以：`document.fonts.check` 与 canvas `measureText` 都按身份字体表回答（非身份字体落到通用兜底，身份字体给不同的确定性字宽）；真实字形度量仍不在引擎内 |
| WebGL vendor/renderer | `webgl.py` 抽样 + `webGl:vendor/renderer` 配置 | `camoucat/webgl.py`、`fingerprint-presets.json` | 无 WebGL（Windows 标准构建里 `getContext('webgl')` 返回 null，WebGL 需要 Linux `native-webgl` 预览包） | **做不到**：没有 WebGL 上下文可改；`webgl.js` 只在 Linux 预览构建里 |
| Canvas 噪声 | `canvas_noise` 选项（默认关），内核处理 | `camoucat/async_api.py`、`fingerprints.py` `drop_audio_seed` 注释 | 只有 `_encodePNG` 的固定编码，没有像素级噪声；`_fpNoise` 定义了但未用于画布 | 可以：`getImageData` 与 `toDataURL` 加确定性噪声 |
| 音频 | Camoucat 已移除 `audio:seed`，按原生 Firefox 渲染；`audioBaseLatency` 等参数来自引擎 | `fingerprints.py` `drop_audio_seed` | 有音频参数池（`audioBaseLatency`、`audioSampleRate`、压缩器参数），离线渲染结果带种子差异 | 可以：`OfflineAudioContext.startRendering` 结果加确定性噪声 |
| 硬件并发 / 设备内存 | `navigator.hardwareConcurrency`（fpgen），Firefox 没有 deviceMemory | `fpgen.yml` | 有池，stealth 下 `[4,6,8,12,16]` 与 `[4,8]`（`bootstrap.js`） | 可以：按身份固定（不再是每次导航变） |
| navigator 其它属性 | plugins/mimeTypes、webdriver、maxTouchPoints、pdfViewerEnabled 等由内核补齐 | `camoucat.cfg`、`fingerprints.py` | 已有：5 个 PDF 插件、`webdriver=false`、permissions prompt、battery、geolocation | 已具备 |
| WebRTC | 内核补丁 `webrtc-ip-spoofing.patch` + `camoucat.cfg` 的 ICE prefs（`ice.default_address_only`、`obfuscate_host_addresses`、`proxy_only_if_behind_proxy`） | `camoucat.cfg`（35–69 行）、`init_script` 的 `setWebRTCIPv4` | stub `RTCPeerConnection`（offer SDP 为空，无 candidate） | 已具备（不泄漏本机 IP） |
| 语音列表 | `voices`（`voice-manifests.json`）+ `setSpeechVoices` | `fingerprints.py` `draw_voice_config` | 固定 1 个 `Google US English` | 可以：按身份返回 Windows/macOS/Linux 语音列表 |
| 媒体设备 | `media-device-spoofing.patch` + `draw_media_devices` | `fingerprints.py`、`media-devices.json` | 固定 4 个条目 | 可以：按身份返回枚举结果 |
| prefs / 启动参数 | `camoucat.cfg` 556 行（WebRTC、autoplay、telemetry、字体、locale 等） | Camoucat 浏览器目录 `camoucat.cfg` | Obscura 没有对应口径（不是 Gecko） | 不适用 |
| TLS / 追踪拦截 | Firefox 自身 TLS；扩展 UBO | — | stealth build 已做：wreq BoringSSL 指纹、tracker blocklist | 已具备（`--obscura-stealth`） |

## FastInk 这一层补了什么

`device_profile.py`：

- 每次 `new_context` 抽一份身份：OS（Windows/macOS/Linux 加权）、Chrome 143–146、`hardwareConcurrency`、`deviceMemory`、屏幕/任务栏/DPR、窗口尺寸与位置、locale+时区+语言列表（15 组常见搭配，彼此一致）、GPU 字符串、字体表、语音列表、媒体设备数量、canvas/audio 噪声种子。
- context 选项：`user_agent`、`viewport`、`screen`、`device_scale_factor`、`locale`、`timezone_id`、`accept-language`。
- init script：navigator（UA/UA-CH/platform/vendor/hardwareConcurrency/deviceMemory/languages/webdriver）、screen 与 window 尺寸、`Intl.DateTimeFormat` 与 `Date`（时区/偏移/字符串）、canvas `getImageData`/`toDataURL` 噪声、WebGL `getParameter` 与扩展表（有 WebGL 的引擎生效）、`OfflineAudioContext` 音频噪声、字体（`document.fonts.check` 与 canvas `measureText` 都按身份字体表：身份内字体给确定性差异字宽，身份外字体按通用兜底族计算，不会测出宿主系统字体；`measureText` 与 DOM 量度共用同一套按字符前进宽度 + 字体系数算出的纯模型宽度，不读宿主字形）、`speechSynthesis.getVoices`、`mediaDevices.enumerateDevices`、`window.chrome`；被替换的函数用 `Function.prototype.toString` 代理成 `[native code]`。

## 指纹探针对比（本机 Windows，2026-12-30，Obscura 0.3.0 stealth 构建）

本机自建探针页 `fingerprobe.html`（字段与 browserleaks/sannysoft 同类项一致）结果：

| 项目 | 裸 Obscura | Obscura + `--stealth` | Obscura + stealth + `--spoof camoufox` | Camoufox |
| --- | --- | --- | --- | --- |
| UA | Chrome/143 Windows | Chrome/145 Windows | Chrome/146 Windows | 未验证 |
| hardwareConcurrency / deviceMemory | 6 / 1（同一上下文内固定，新会话换） | 4 / 8（同一上下文内固定，新会话换） | 8 / 8（同一上下文内固定） | 未验证 |
| screen / avail | 1280×720 / 1280×720 | 1280×720 / 1280×720 | 1280×720 / 1280×680，DPR 1 | 未验证 |
| window 外框 | 1280×720 | 1280×720 | 1196×620，inner 1180×535 | 未验证 |
| 时区 / 偏移 / Date 字符串 | Asia/Shanghai / -480 / GMT+0800 | 同左 | Europe/Paris / -60 / GMT+0100 (Central European Standard Time) | 未验证 |
| locale | en-US | en-US | fr-FR | 未验证 |
| canvas(`toDataURL`) 哈希 | 每次随种子变 | 每次随种子变 | 随上下文种子变（同一上下文两次一致） | 未验证 |
| canvas(`getImageData`) 哈希 | `3a11ee33`（恒定） | `3a11ee33`（恒定） | `75a7b6be`（带噪声，逐种子变） | 未验证 |
| 音频离线渲染和 | 124.0426–124.0434（随种子） | 同左 | 124.0440 + 噪声 | 未验证 |
| `document.fonts.check` 命中数（探测 16 个字体） | 16（全 true） | 16 | 6（只认身份字体表） | 未验证 |
| 字体探测（26 个字体，`fonts.check` 与 canvas `measureText`） | 26 全命中，含 DejaVu/Ubuntu/Cantarell | 26 全命中 | 两张表一致，只命中身份字体；Windows 身份下 Linux 字体均为 false（详见下方 2026-12-30 F3 复测） | 未验证 |
| speechSynthesis 语音 | 1（Google US English） | 1 | 5（Windows 语音） | 未验证 |
| enumerateDevices | 4 条固定 | 4 条固定 | 5 条（audio×2 + output×2 + video） | 未验证 |
| WebGL | null | null | null（引擎无 WebGL） | 未验证 |
| WebRTC candidate | 无 | 无 | 无 | 未验证 |

Camoufox 列未验证：本机 Camoucat 159 浏览器在 Playwright 1.49 下启动握手超时（`BrowserType.launch: Timeout 180000ms`），未能完成启动；Camoucat 0.5.12 的 fpgen 模型已按 pin 安装，但该浏览器没有连上。

公开检测页 `https://bot.sannysoft.com/` 三组都已跑通（文本保存在 `artifacts` 的对应对照记录中）：三组均 `WebDriver missing (passed)`、`WebDriver Advanced passed`、`Chrome present`、`skip` 等，主要差异在 UA 版本、语言和窗口/屏幕尺寸；WebGL 两项都是 `Canvas has no webgl context`。

## 开销（`rust/docs/perf-standard.md` 口径，本机 Windows release，`--rss-mib 2048`，`--engine obscura`）

| 配置 | static p50 / p95 | dynamic 串行 p50 / p95 / p99 | 并发 4 dynamic p50 / rps | 并发 8 dynamic p50 / rps | avg_rss_mb | peak_rss_mb |
| --- | --- | --- | --- | --- | --- | --- |
| 裸 Obscura | 0.9 / 10.3 ms | 149.8 / 197.0 / 202.9 ms | 468.3 / 7.95 | 898.9 / 7.86 | 187.3 | 244.1 |
| Obscura + stealth | 0.9 / 10.9 ms | 143.3 / 163.7 / 165.8 ms | 436.6 / 8.98 | 887.0 / 8.57 | 188.9 | 247.4 |
| Obscura + stealth + spoof | 0.9 / 11.0 ms | 158.1 / 187.1 / 188.1 ms | 536.0 / 7.29 | 983.6 / 7.95 | 191.8 | 245.4 |

`/stats` 增量三组一致：requests 108、l0_cache 58、l1_http 1、obscura_renders 49、failed 0、launches 1、context_limit 4。

- spoof 相比裸 Obscura：动态串行 p50 +8.3 ms（+5.5%），avg_rss +4.5 MB（+2.4%），peak_rss +1.3 MB。
- stealth 本身在样本上几乎没有额外开销（动态串行 p50 甚至略低，属同机波动范围）。

## 差距 / 未做

- **WebGL**：标准构建没有原生 WebGL 上下文；伪装层现在会自己建假 WebGL 上下文并补齐 `WebKit`/`WebKit WebGL` 外观、扩展方法、`toStringTag` 和按 seed 的 `readPixels` 噪声（见 `rust/docs/webgl-software-rendering.md`）。真实 SwiftShader 渲染走 Linux `native-webgl` 预览构建 + 运行时；在本机实测上下文/参数/着色器可用，但绘制与回读会触发 SwiftShader 段错误。
- **Obscura 内核内伪装**：本机缺 MSVC（`v8` crate 的 Windows 预编译只针对 `x86_64-pc-windows-msvc`），无法在本机编译 Obscura；临时编译机上 apt 安装与回传通道不稳定，尚未完成内核补丁的编译验证。拟在 Obscura 内核里补的项：`Emulation.setTimezoneOverride` / `setLocaleOverride` 落到 `Date` 与请求头、`Screen`/窗口与 `hardwareConcurrency` 的每 context 种子、canvas 像素噪声、语音/媒体设备列表（`crates/obscura-js/js/bootstrap.js` 与 `crates/obscura-cdp/src/domains/emulation.rs`）。
- **Camoufox 对照列**：未验证（见上）。
- 字体表同时约束 `document.fonts.check`、canvas `measureText` 与 JS 可读的 DOM 宽度（F3/F4，2026-12-30）：`measureText` 按字体系数与逐字符前进宽度直接算，不再乘宿主字宽；单行文本元素的 `offsetWidth`/`clientWidth`/`scrollWidth`、`getBoundingClientRect`/`getClientRects`、`Range` 同组方法用同一模型返回（含内边距与边框），非身份字体按通用兜底族算。页面实际绘制字形仍由宿主字体渲染，不在引擎内替换。
- `Function.prototype.toString` 代理会改变 `Function.prototype.toString.toString()` 的输出。
