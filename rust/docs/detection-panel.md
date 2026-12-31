# 第三方检测面板逐项记录（sannysoft / pixelscan / browserleaks）

用真实检测方常用的几个公开面板给 FastInk 的 Obscura 引擎（`/opt/obscura/obscura` 0.3.0，`--stealth --platform linux`）打分，逐项记录「不通过 / 可疑」的项，并记下每项的修复状态与未过原因。

- 复跑脚本：`tools/detection-panel/run_panel.py`（Playwright 通过 CDP 连接 Obscura `serve`，逐页抓取）
- 原始结果：`tools/detection-panel/results/`
- 测试日期：2026-12-31（UTC）

## 复跑方式

```bash
# 本机直接起 Obscura 跑一轮
python3 tools/detection-panel/run_panel.py --obscura /opt/obscura/obscura \
    --out /tmp/panel.json

# 只跑某几个面板
python3 tools/detection-panel/run_panel.py --sites sannysoft,webgl,fonts

# 额外注入一段 bootstrap 脚本（复测单项修复）
python3 tools/detection-panel/run_panel.py --sites sannysoft --bootstrap /tmp/fix.js
```

脚本会启动一个临时 `obscura --stealth serve`（随机端口），通过 CDP 新建 context、逐页打开并抓取：sannysoft 的整张结果表 + 被标记行、pixelscan 自动点「Scan My Browser Now」后的判定文本、browserleaks 各页的文本/哈希，并在每页同时跑一段公共探针（UA、webdriver、语言、时区、WebGL、AudioContext、视频编解码支持等）。

结果文件结构：`{engine, sites: {<site>: {common, extract, error?}}}`。

## 改前基线（部署版 obscura 0.3.0）

### bot.sannysoft.com

| 项目 | 结果 | 判定 |
| --- | --- | --- |
| User Agent / WebDriver (New) / WebDriver Advanced | 正常 | ✅ |
| Chrome (New) / Permissions (New) / Plugins | present / prompt / 5 | ✅ |
| PHANTOM_* 系列（UA/属性/ETSL/语言/WebSocket/overflow/height） | 全部 ok | ✅ |
| HEADCHR_* 系列（UA/Chrome 对象/权限/插件/iframe） | 全部 ok | ✅ |
| CHR_DEBUG_TOOLS / SELENIUM_DRIVER / CHR_BATTERY / CHR_MEMORY / TRANSPARENT_PIXEL / SEQUENTUM | 全部 ok | ✅ |
| **WebGL Vendor** | `Canvas has no webgl context` | ❌ |
| **WebGL Renderer** | `Canvas has no webgl context` | ❌ |
| **VIDEO_CODECS** | `WARN`（`h264` 为空） | ⚠️ |

### pixelscan.net

- 点「Scan My Browser Now」后进入 `Fingerprint Scan / Your Browser Fingerprint is scanning… / Collecting Data…`，持续 30 秒以上没有结果；页面控制台报 `Dynamic script fetch error: HTTP 0`。
- 结论：**扫描未能完成，拿不到判定**。

### browserleaks

| 页面 | 结果 | 判定 |
| --- | --- | --- |
| Canvas | 签名 `9a1ba4f3…5376`，唯一性 100%，支持 2D / toDataURL | ✅ |
| WebGL | `This browser supports WebGL ✖`、`WebGL 2 ✖`（无上下文，报告全空） | ❌ |
| Fonts | Unicode 字形指纹有值（`7932b488`）；但 **Font Metrics 全为 `0,2100`**，所有字体/字形宽度都是 0，度量不可用 | ❌ |
| TLS | TLS 1.3 + TLS 1.2，JA3 `9d960d20…b4c9`、JA4 `t13d1516h2_…`，无弱协议 | ✅ |
| WebRTC | 无泄漏（local/public IP 均 `-`），媒体设备列表正常 | ✅ |
| HTTP/2 | HTTP/2，Akamai 指纹 `1:65536;2:0;4:6291456;6:262144|15663105|0|m,a,s,p`（Chrome 形态） | ✅ |
| JavaScript | `navigator.appName` = **undefined**、`navigator.appCodeName` = **undefined**（Chrome 应为 `Netscape` / `Mozilla`） | ❌ |

## 已修项（改前 / 改后）

两项都写进了 `rust/obscura-kernel/kernel_patch.py` 的 bootstrap 补丁（`--stealth` 下生效），并在基线上用注入脚本实测确认过行为变化。

### 1. VIDEO_CODECS：`HTMLMediaElement.canPlayType` 恒返回 `''`

Obscura 的 `HTMLMediaElement.canPlayType` 无论传入什么都返回空串（没有编解码器），sannysoft 判 `WARN`。

补丁在 stealth 模式下按真实 Chrome 的能力返回：
`video/mp4|webm|ogg` + `avc1/h264/vp8/vp9/av01/mp4a/opus/vorbis` → `probably`，同容器不认识的 codec → `maybe`；`audio/mpeg|mp3|wav|flac|ogg|opus|aac|mp4` → `probably`；其余 `''`。

| 项目 | 改前 | 改后 |
| --- | --- | --- |
| sannysoft VIDEO_CODECS | WARN | ok（不再被标记） |
| `canPlayType('video/mp4; codecs="avc1.42E01E"')` | `""` | `"probably"` |

数据：`results/baseline-sannysoft.json` → `results/after-canplaytype-sannysoft.json`。

### 2. navigator.appName / appCodeName 为 undefined

Obscura 的 navigator 上没有这两个属性（浏览器会原样读到 `undefined`），browserleaks JavaScript 页直接标出。

补丁在 navigator 的 spoof 原型上加了两个 getter：`appName → "Netscape"`、`appCodeName → "Mozilla"`（与 Chrome 一致）。

| 项目 | 改前 | 改后 |
| --- | --- | --- |
| `navigator.appName` | `undefined` | `Netscape` |
| `navigator.appCodeName` | `undefined` | `Mozilla` |

数据：`results/baseline-browserleaks-extra.json` → `results/after-appname-javascript.json`。

## 仍未通过 / 可疑项与原因

| 项目 | 现状 | 原因 / 归属 |
| --- | --- | --- |
| **WebGL（sannysoft 两项 + browserleaks WebGL 页）** | 完全无 WebGL 上下文，WebGL 1/2 都返回 null | 当前构建的 obscura 二进制没有可用的 WebGL 后端（软件光栅化路径在 4GB / 1.25 核云电脑上跑不起来）。属于真实 WebGL 渲染那条线（`native-webgl` 构建 + 渲染子进程）的工作，本线程只把失败项记录清楚。 |
| **字体度量（browserleaks Fonts）** | Unicode 字形指纹有值，但所有字体/字形的 width 都是 0（`0,2100`） | 引擎没有真正的字形排版/测量（度量恒 0），需要真实字形度量支持。 |
| **pixelscan 判定** | 扫描停在 `Collecting Data…`，拿不到结论 | 该站扫描脚本会动态拉取远端脚本（控制台 `Dynamic script fetch error: HTTP 0`），扫描流程没有跑完；怀疑依赖上面缺失的 WebGL/字体能力，或 stealth 拦截了它的动态脚本。等 WebGL 修好后再复测确认。 |
| 语言/时区组合 | `locale=en-US` + `timeZone=Europe/Berlin`（部分轮次） | 种子从表里同时取 locale 与 timezone，但 `navigator.language` 与 Intl 默认 locale 有一处不同步（Intl 仍是 `en-US`）。属于时区语言一致性的边角，可后续修。 |

## 小结

- 明显的、能直接改的失败项已清掉两项：VIDEO_CODECS WARN、navigator.appName/appCodeName 为 undefined（都进 `kernel_patch.py`，有改前后数据）。
- 其余大头是两个引擎能力缺口：**无 WebGL**、**无真实字形度量**（字体度量全 0），以及因此连带卡住的 **pixelscan 扫描**。这三项没法靠 JS 注入糊弄过去，需要引擎层支持，记录在此供后续线程接手。
- Canvas / TLS / WebRTC / HTTP2 / sannysoft 的 PHANTOM·HEADCHR·WebDriver 等其余项在基线上就已通过。
