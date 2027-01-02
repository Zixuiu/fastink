# 整页 Cloudflare 质询（Just a moment）在 Obscura 上的现状

> **口径说明**：本文是历史记录，写于单二进制单引擎合入之前。文中的「Camoufox」/「Obscura」是当时并排跑的对照臂（用来量差距和抄算法与分布数据），不是现在的交付物。现在的 fastink 只有一个可执行文件 `fastink-engine`、一个引擎；`policy=economy|stealth` 是同一引擎的两档 profile 难度（`economy` 普通消费者设备 / `stealth` 企业无 GPU、软件渲染的高匿名设备），不是两个后端。

结论：**目前 Obscura 过不了整页 Cloudflare 交互质询（`Just a moment...`）。** 引擎本身没有求解器，也没有可调开关能绕过；这不是 FastInk 参数没配对，而是 Obscura 这个引擎在质询执行链路上过不了 Turnstile 的客户端校验。

## 2026-12-31 深挖：组件其实渲染了，卡在 iframe 挑战脚本后半段

- **「iframe 里 `body.children=0` 所以组件没渲染」是误判**：Turnstile 把 widget 放在挂在 iframe `body` 上的闭合 ShadowRoot 里，Chromium 里 `document.body.childNodes.length` 同样为 0。用 `Element.prototype.attachShadow` hook 捕获 shadowRoot 后，Obscura 下 iframe 里已经有 `<style>` + loading spinner，`title = Checking your Browser…`。
- **同出口对照（云电脑）**：`https://free.pirten.com/login` 上 Camoufox 正常渲染出「Verify you are human」勾选框（截图确认），Obscura 同页停 spinner；`https://solvegate.io/demo` 上 Camoufox、Chromium headless、Obscura 都停在 spinner。因此用 Pirten 做对照页。
- **执行链对照**（hook `fetch` / `XMLHttpRequest` / `sendBeacon` / `WebSocket` / `Worker` / `createObjectURL`）：
  - Chromium：iframe load → `createObjectURL(new Blob(['"you"==="bot"'], {type:'text/javascript'}))` → `new Worker(blob)`（环境自检，立刻 `postMessage` / `addEventListener` / `terminate`）→ 约 0.5 s 后 append iframe + `XHR POST /fo/...` → `GET /di/...` → 跑 460 字节的 blob Worker → 继续并渲染勾选框。
  - Obscura：同样走到 `createObjectURL`（内容一致）→ `new Worker(blob)` → terminate 之后再无任何 DOM / 网络 / 定时器动作，没有 `/fo/`、没有 `/di/`，一直停 spinner。`window.onerror` / `unhandledrejection` 无输出（异常被脚本内部 `try/catch` 吞掉）。
  - Obscura 的 blob Worker 能创建并运行（`__blobStore` 已支持），`new Worker(...)` 未抛错；但 blob 的 `script src` / `fetch(blob:)` 在 Obscura 失败（`net::ERR_FAILED`），已用页面级注入验证（拦截 `script.src` / `fetch` / XHR 写回 `__blobStore` 后，顶层 blob 脚本可执行、blob fetch 可读）。
- **能力面差异**（iframe 内 102 项探针）：Obscura 缺 `VisualViewport`、`ReportingObserver`、`MediaSource`、`MediaRecorder`、`DataTransferItem`、`AudioWorkletNode`、`Element.requestFullscreen`、WebGL；Obscura 多出 `chrome`、`navigator.deviceMemory`、`navigator.gpu`、`navigator.share`、`navigator.userAgentData`（Camoufox 没有）。在 Obscura 里补齐这 7 个缺失 API + 假 WebGL 桩 + 顶层 blob 补丁后复测，仍停在 Worker 自检之后，未触发 `/fo/`。
- **其它已排查能力**：脚本用到的 `crypto.subtle.digest`、`BigInt`、`crypto.getRandomValues`、`ReadableStream.prototype.pipeTo`、`PerformanceObserver`、blob Worker、`URL.createObjectURL/revokeObjectURL` 在 Obscura 都可用；native-webgl 构建（`/root/obscura-locale/target/release/obscura` + WebGL runtime）在 Pirten 上同样停 spinner，裸跑与 `--stealth` 一致。
- **当前卡点结论**：不是「组件没渲染」，而是 Turnstile challenge 脚本在 iframe 内做完环境自检后静默中止、没发 `/fo/`；尚未定位到具体是哪一个自检条件。下一步需要拿到被 `try/catch` 吞掉的异常（或让环境自检通过），再复测。

## 实测（临时机，2026-12-30）

目标：`https://nopecha.com/demo/cloudflare`（普通 curl 403，正文标题 `Just a moment...`，带 `cf-turnstile-response` 隐藏域）。

测试了这些配置：

- `obscura fetch --stealth --wait 12 --timeout 25 --dump html`（标准构建）
- 同上但带 native-webgl + SwiftShader（`getContext('webgl')` 为真）
- `obscura serve --stealth && CDP` 驱动，等待 15s / 40s

结果一致：

- 页面标题始终是 `Just a moment...`，没有 `cf_clearance` cookie，`cf-turnstile-response` 为空。
- 没有 JS 未捕获异常；页面没有出现 `challenge-error-text` 错误提示。
- 40 秒后仍无 token。

## 卡在哪一步（CDP 抓到的执行链）

注入探针记录脚本加载和 DOM 操作：

1. 质询页加载成功：`/cdn-cgi/challenge-platform/h/g/orchestrate/chl_page/v1` 与 `https://challenges.cloudflare.com/turnstile/v0/g/17ee31ac63b7/api.js?onload=...&render=explicit` 都出现在 `document.scripts`，`window.turnstile` 对象和 `render` 都存在。
2. 质询脚本确实调用了 `window.turnstile.render(container, { sitekey: '0x4AAAAAAAAjq6WYeRDKmebM', action: 'interactive', ... })`，返回了 widget id（`cf-chl-widget-...`）。
3. `document.createElement('iframe')` 被调用三次，其中一个 iframe 的 src 指向 `https://challenges.cloudflare.com/cdn-cgi/challenge-platform/h/g/turnstile/f/av0/rch/zmuov/0x4AAAAAAAAjq6WYeRDKmebM/ligh...`；iframe 挂在 closed shadow root 里（所以 `document.querySelectorAll('iframe')` 看不到）。
4. 同时有一次 XHR 到 `/cdn-cgi/challenge-platform/h/g/fo/...`。
5. 之后没有下一步：Turnstile 没发出 token，页面一直停在“Performing security verification”。

也就是说页面不是没加载起来，而是 Turnstile 在 iframe 内判定客户端不过关（或某个依赖能力缺失）。

## Obscura 自身能提供什么

- 源码和文档里没有 Cloudflare / Turnstile 求解器。`docs/Configure-stealth-and-proxies.md` 明确列出 **“Cloudflare interactive challenges”** 与 Datadome/Akamai active challenges 是当前 stealth 做不到的。
- `obscura fetch` 也没有 `--solve-challenge` 之类参数；FastInk 现有 Camoufox 的 `solve_turnstile()`（点击 widget 等 token）在 Obscura 分支里已经有注释写明 “Obscura cannot solve Turnstile”。
- 上一轮在 Camoufox headless 和 Xvfb 有头模式下跑 nopecha 整页质询也失败（见 CAPY-85 记录），说明这类整页质询对自动化引擎本就很挑；不是换成 Obscura 才有的问题。
- 本机能看到的浏览器能力缺口（`typeof` 探针）：`Permissions`、`caches`、`trustedTypes`、`isSecureContext`、`crossOriginIsolated`、`ServiceWorker`、`WorkerGlobalScope` 等都缺失或为 `undefined`，访问 `indexedDB` 直接抛异常；这些都会影响 Turnstile 的判定，但要补齐并稳定通过需要上游对引擎做较深改造，不是页面级脚本能补的。
- 2026-12-31 更新：上述页面级 Web API 已由内核补丁补齐（见 [obscura-kernel-stealth.md](obscura-kernel-stealth.md) 的 Web API surface 段），但用补齐后的 `release-dist` 二进制复测 `https://nopecha.com/demo/cloudflare`（`--stealth fetch --wait 25`）结果不变：标题仍为 `Just a moment...`，`cf-turnstile-response` 为空（0 字节），没有拿到 `cf_clearance`。说明 Turnstile 的阻塞点在这批 API 之外。

## 可行路径（按落地难度排序）

1. **保留一个真实浏览器通道做整页质询**（推荐）：Camoufox 不再用 Camoufox，换成 Chromium（`--headless=new` 或有头 + Xvfb，Playwright 驱动）。FastInk 的 `browser_worker.py` 里 Camoufox 本来就靠 Playwright 协议走，切换引擎改动小；整页质询依赖真实浏览器的渲染与 API 面，这是目前最稳的路。
2. **外部 token 服务**：用 Capsolver/2Captcha 之类拿 Turnstile token 后走 `inject_token` 已有路径；稳定性看服务，成本另计。
3. **等上游**：向 h4ckf0r0day/obscura 反馈缺的 Web API / Turnstile 行为差异；短期不现实。
4. **换目标分开处理**：无整页质询的目标继续 Obscura（如今已有真实 GPU 字符串 + 更完整假 WebGL），只有带整页质询的授权目标走 Camoufox 真实浏览器。

## 复现命令

```sh
# 1) 看标题是否仍是 Just a moment
obscura fetch --stealth --wait 15 --timeout 30 --dump html "https://nopecha.com/demo/cloudflare" \
  | grep -o -m1 '<title>[^<]*</title>'

# 2) 看有没有 cookie / token（CDP 或 Playwright 驱动后）
#    document.title、document.querySelector('[name="cf-turnstile-response"]').value、document.cookie
```

临时机测试命令与抓包脚本已留在 `~/.capy/work`（`cf_run3.py`、`cdp_ws.py`），换目标时可直接复用。

## 2026-12-31 补充：fetch/XHR 请求头修正 + 真实 sitekey 仍卡 VM TypeError

- 重建了带全部内核补丁的 obscura（release-dist，`--features render,stealth,native-webgl`），在临时机上复现 free.pirten.com/login：
  - **测试 sitekey**（`1x00000000000000000000AA`，captcha-test.pages.dev）在 Obscura 能一路通过并拿到 `XXXX.DUMMY.TOKEN.XXXX`，说明 Turnstile 基础链路可用。
  - **真实 sitekey**（pirten，`0x4AAAAAAG-DJZY6T59n0qI4`）的挑战脚本（`.../turnstile/f/av0/rch/.../auto/fbE/new/flexible`）在 iframe 内抛 `TypeError`（空 message），由 CF 自己的虚拟机断言抛出（`if(!<typecheck>(<var>))throw new TypeError`，被检查的变量是 `undefined`），随后无 `/fo/` 请求，widget 停在空白。已在多种随机混淆下反复见到同一形态。
  - 之前一轮（未带 Firefox 网络对齐的 `/opt/obscura/obscura`）是发出 `POST /fo/...` 但返回 `400 {"d":"..."}`，同样拿不到 token。
- 发现并修掉一个引擎级请求头问题：Obscura 的脚本 `fetch()` / `XMLHttpRequest` 沿用了 wreq Firefox 配置的**顶层导航默认头**（`Accept: text/html,...`、`Sec-Fetch-Dest: document`、`Sec-Fetch-Mode: navigate`、`Sec-Fetch-Site: none`）且**不带 Referer**。用 httpbun.com 回显对比确认后，在 `kernel_patch.py` 的 `stealth_fetch_all` 里补成 fetch/XHR 语义（`Accept: */*`、`Sec-Fetch-Dest: empty`、`Sec-Fetch-Mode: cors`、`Sec-Fetch-Site: same-origin|cross-site`、`Referer` 为文档冷启动源）。修后 `/fo/` 的 400 仍然复现，TypeError 也未消失，但请求头现在与浏览器一致。
- 仍缺：CF 的 Turnstile 真实挑战在 Obscura 里是 `undefined` 被当函数调用。已比对 Firefox 159（Camoufox）与 Obscura 的 `window`/`navigator`/`document` API 差集，并把缺失的 Firefox API（`find`/`createExpression`/`queryCommand*`/`requestStorageAccess`/`userActivation` 等）用 init script 补齐后复测，仍是同一个 TypeError，说明不是这些顶层 API 缺失。

### CAPY-234 后续尝试（2026-12-31 10:30 UTC）

在固定挑战脚本后对 `if(cond)throw new TypeError` 做通用插桩（从 throw 反向找配对的 `if(`，打印条件文本 + 各标识符 `typeof`），反复看到的是同一形态：

- `!Dwb(kind, op, twb, value)` → `twb(value)` 为 false；`value` 是 `undefined`；
- `!B(206215, hs, yy)` / `!C8(Zz)` / `!MDb(..., MW, wU)` → 被检查的变量是 `undefined`；
- 其中一次定位到失败发生在一个形如 `function h3(yy){ ... if(!B(206215,hs,yy))throw new TypeError; ... }` 的入口（CF 字节码解释器调用操作）。

没走通的尝试：

1. 把挑战脚本里的 `throw new TypeError` 全改成 `console.error` 跳过 → 仍失败；
2. 把断言换成可调用 Proxy 继续跑 → 页面卡死/超时；
3. 补齐 Firefox 有而 Obscura 缺的接口（`navigator.usb/bluetooth/serial/hid/scheduling/xr/vibrate/registerProtocolHandler/mediaSession/userActivation/managed`、`Document.createExpression/hasStorageAccess/startViewTransition`、`Element.requestFullscreen` 等）→ 同一个 TypeError；
4. 给挑战脚本字符串表里的 399 个 window 上未定义的标识符装 getter 陷阱 → api.js 的 postMessage handler 先抛 `Cannot read properties of undefined`，流程被打断；
5. CDP `Debugger.setPauseOnExceptions('all')` 抓异常上下文 → Obscura 的 Debugger 域没有发出 `paused` 事件。

探针脚本留在临时机 `~/.capy/work/fi/`（`p31` 固定脚本重放、`p33/p35/p38` 抛错条件插桩、`p26` 请求头回显、`p28/p40` API 面差集、`p41` window getter 陷阱），细报告见 CAPY-234。

## 2027-01-01 阶段 6：交互挑战三层（单引擎进程内）

全部在 `fastink-engine` 进程里做，不换身份、不换档、不换引擎；上层不假装能过整页质询。

1. **检测层（渲染后）**：`rust/src/challenge.rs` 扫渲染结果 HTML 的挑战标记（`cf-challenge` / `cf-browser-verification`、Turnstile 的 `challenges.cloudflare.com/turnstile` 或空的 `cf-turnstile-response` 字段、`px-captcha`、DataDome 的 `captcha-delivery` / `datadome-captcha`），再看 `document.title`。裸的 `cf-chl` 前缀不在硬标记里：每个嵌入的 widget 的 token 字段 id 都叫 `cf-chl-widget-<id>_response`，会误伤已有 token 的普通页。命中就由 worker 返回 409 `{"error":"CHALLENGE_DETECTED","challenge_detected":true}`，服务层烧会话并原样透传（带 `backend_used`/`session_id`/`identity_hash`），**不返回假 HTML**。
2. **轻量自解（只在 `policy=stealth` 试；`policy=economy` 直接 409）**：`rust/src/worker/challenge.rs`。先派真实指针事件序列到 Turnstile checkbox——`rust/src/worker/js.rs::TURNSTILE_CLICK` 先在开放 shadow root 里找 `input[type=checkbox]`/`[role=checkbox]`/`label`/`button`，再用 `document.elementFromPoint(x, y)` 在挑战 iframe 的上下文里网格命中（closed shadow root 拿不到节点，命中测试是唯一入口），然后按 `pointerover → pointerenter → pointermove → pointerdown → mousedown → pointerup → mouseup → click → pointerout → pointerleave` 全序列派发（`composed: true` 跨 shadow 边界），不是只派 `click()`。之后 15 秒内每 500ms 轮询 `Network.getAllCookies` 里的 `cf_clearance`（或 token 字段变非空）；cookie 出现就用同一会话、同一 profile、同一 context 重跑原请求再走一遍检测层；失败返回 409 `CHALLENGE_DETECTED`。
   - **layout 依赖点**：`elementFromPoint` 要真实盒子几何（CAPY-317 taffy layout）。没 layout 时它返回 `null`，JS 回落到开放 shadow root 的 DOM 查找，找不到就 `clicked=false`，自解老实失败返回 409，不会瞎点坐标。
3. **Kasada / DataDome / Shape / PerimeterX**：明确不做自解，检测到就返回干净的 409。README 已留一行：「已知缺口，需要真人或商业打码，不在本项目范围」。

实测数据与验收结果见 CAPY-331 报告（`reports/CAPY-331.md`）。

## 2027-01-02 实测（CAPY-350，临时机 e043b9d7c006，stealth 档，每站 20 次）

环境：`main` 上 rebase 后的 `feat/capy-331-turnstile-three-layers`（含 CAPY-350 的两处修正），干净上游 Obscura 树 `5bafa46` + `build.sh --patch` 的 `release-dist` 二进制，`fastink-engine --policy stealth --engine-stealth --cache-ttl-seconds 0 --workers 1`，`/render?url=<站点>` 带 `Cache-Control: no-cache` 逐次请求（禁用缓存，每次都真渲染）。

| 站点 | 次数 | 通过（200） | 通过率 | 干净 409 `CHALLENGE_DETECTED` | 失败但没标 challenge |
| --- | --- | --- | --- | --- | --- |
| Cloudflare Turnstile demo（`demo.turnstile.workers.dev`，公开测试 sitekey） | 20 | 20 | **100%** | 0 | 0 |
| Kasada（`www.kasada.io`） | 20 | 20 | 100% | 0 | 0 |
| DataDome（`datadome.co/bot-management/`） | 20 | 0 | **0%** | 20 | 0 |

- `/stats`：`requests=60`、`browser_requests=40`（Turnstile + Kasada 各 20 次渲染）、`blocked=20`（DataDome 全在 HTTP 探测层判成 409，不进渲染器）、`failed=0`、`l0_cache=0`、`replayed_304=0`、`consecutive_burns=0`。
- Turnstile 20 次耗时 2.39–3.12 s（均值 2.74 s），Kasada 2.21–5.14 s（3.46 s），DataDome 0.03–0.09 s（0.06 s）。第 1 次 Turnstile 请求渲染后探到 `markers=["turnstile"]`（token 字段为空）走了自解轮询，同一次请求内拿到 token 变成 200；其余 19 次渲染完 token 已经填好，直接 200。
- Kasada 说明：`www.kasada.io` 从该出口拿到的是 200 正常页，没有出现 Kasada 质询页，所以 20 次全是 200；它不作为「过 Kasada 质询」的证据。
- DataDome 20 次全部 409 `{"error":"CHALLENGE_DETECTED","challenge_detected":true}`（HTTP 探测看到 403 且正文带 `captcha-delivery`），0 次 422「origin denied」、0 次未标 challenge 的失败。

本轮修的两处缺陷（都在分支上，已合 main）：

1. **`cf-chl` 硬标记会把已出 token 的普通页误判成质询**：Turnstile 组件渲染后 token 字段 id 是 `cf-chl-widget-<id>_response`，命中 `cf-chl` 后 `detected()` 永远为真，20 次全变 15 s 后 409（通过率 0%）。修复：硬标记去掉裸 `cf-chl`，只保留 `cf-challenge` / `cf-browser-verification` 等。
2. **403 页面不读正文，DataDome 被判成 422**：`l1_http.rs` 之前对 401/403/407/429/451 直接不读 body，`challenge_page()` 无从看到 `captcha-delivery`，返回 422 且不带 `challenge_detected`。修复：被拒状态也读最多 64 KiB 正文再分类（超限就停读，仍是拒绝终态），带 DataDome 标记的 403 归 409 `CHALLENGE_DETECTED`。

## 2027-01-02 Kasada 403 改判 409（CAPY-367 门线复测遗留项）

- **现象**：economy 档测 `www.kasada.io` 20 次全是 422 `{"error":"The origin denied access"}`（L1 预检 15–30 ms，无渲染日志），违反「失败必须干净 409 `CHALLENGE_DETECTED`」的验收规则。
- **根因**：该站 403 回包是 Vercel 边缘的质询页（`<title>Vercel Security Checkpoint</title>`），带 `Content-Encoding: gzip`；L1 探测流式读到的还是压缩字节，`challenge_page()` 在压缩字节里找不到明文标记，就按普通拒绝回 422。回包正文里并没有 `Kasada` / `kpsdk` 字样。
- **修复**：
  1. `rust/src/l1_http.rs` 读完正文后按 `Content-Encoding` 解压 gzip / brotli（有界，解码失败回退原字节），压缩的拒绝页也能读出标记。
  2. `rust/src/challenge.rs` 硬标记加 `vercel security checkpoint`。
  3. `l1_http.rs` 新增 `Reply::denied_challenge()`：只在 401/403/407/429/451 上再认 `kpsdk` / `x-kpsdk` / `kasada` / `the origin denied access` 这类反爬拒绝特征；不在 200 页面上生效，避免把正文提到 Kasada 的正常页误判成质询。
  4. `rust/src/service.rs` 分类改为 `challenge_page() || denied_challenge() || cf-mitigated` 归 409；没有任何特征、正文只有 `Access denied` 的普通 403 仍是 422。
- **复测（economy，每站 20 次）**：Kasada 20×409 `CHALLENGE_DETECTED`（修前 20×422）；DataDome 20×409 不变；Turnstile demo 20×409 不变；example.com 20×200 不变。单测 `cargo test -j4` 61 passed。

## 2027-01-02 blob Worker 本地解析：economy 也能拿到 Turnstile token（CAPY-392）

**现象**：Turnstile 的挑战脚本先用 `URL.createObjectURL(new Blob([...]))` 造一个 blob Worker，再在其中做 `fetch` / `XHR` / `importScripts` / `<script src="blob:...">` 自检。修复前这些请求都落到网络层，返回 `net::ERR_FAILED`；blob Worker 里的相对地址又以无法作基址的 `blob:` 地址解析，直接抛 `Invalid URL`，所以 Turnstile 的 `/fo/`、`/di/` 请求一个都没发出，economy 档一直是 0 token。

**修复**（全部在引擎内核补丁里，幂等，`kernel_patch.py::apply_blob_local`）：

1. `URL.createObjectURL` 同步把内容与 MIME 登记到 Rust 侧的 blob 注册表（新增 op `op_blob_put` / `op_blob_get` / `op_blob_revoke`）；`revokeObjectURL` 同步删除。
2. 页面 / Worker 的 `fetch`、异步与同步 `XHR`、动态 `script.src` 遇到 `blob:` 直接从注册表出内容，不再走网络；HTML 解析出来的 `<script src="blob:...">` 在 `obscura-browser` 的 `fetch_classic_scripts` 里也走本地注册表。
3. blob Worker 的相对地址解析基准改为 blob 内部 URL（`blob:https://host/uuid` → `https://host/uuid`），`fetch` / `Request` / 嵌套 `Worker` / `importScripts` 四处统一，不再报 `Invalid URL`。
4. `policy=economy` 遇到 Turnstile 组件时不再立刻 409：先给页面 10 秒让组件自己把 token 填上（不点击、不换身份、不换引擎），拿到就正常 200，拿不到仍如实返回 409 `CHALLENGE_DETECTED`；`stealth` 档行为保持不变。

**实测**（临时机 e043b9d7c006，独立引擎树 `5bafa46` + `build.sh --patch`，出口 IP 23.109.214.189）：

| 项目 | 修复前 | 修复后 |
| --- | --- | --- |
| blob 探针（主页面 fetch/XHR/script src、Worker 启动/fetch/XHR/importScripts/相对地址 fetch，共 8 项） | 1/8（只有 Worker 能启动） | **8/8** |
| WebAssembly（主页面 / Worker 里 `WebAssembly` 命名空间完整，实例化返回 42，Worker `instantiateStreaming`） | 主页面通过，Worker 里相对 fetch 报 `Invalid URL` | 主页面与 Worker 均通过（`inst:42`、`stream:42`） |
| Cloudflare Turnstile demo，economy 20 次 | 0/20（干净 409） | **20/20 token**（均 5.10 s） |
| Cloudflare Turnstile demo，stealth 20 次 | 20/20 | **20/20 token**（均 4.57 s，无退化） |
| v8 行为探针（两档） | — | **67/67** 通过 |
| CreepJS（stealth） | — | `chromium=false`、headless/like headless/stealth 全 0%、lies 0 |
| CreepJS（economy） | — | lies 0；Worker 段本次 seed 置信度 moderate（1 条 worker 红项，见下） |

**仍然存在的限制**：

- Worker 目前还是与页面共享同一个 V8 isolate 的 `eval` 沙箱（不是独立的 V8 isolate / 线程），Turnstile 的 blob Worker 在这个沙箱里已经能跑完 fetch/XHR/importScripts 并发出 `/fo/`、`/di/`，但隔离度与真实浏览器不同。
- WebAssembly 面本身已经完整（Memory/Module/Instance/instantiate/instantiateStreaming 都在，主页面与 Worker 都能真实实例化）；之前 Worker 里唯一失败的是相对地址 fetch，不是 WASM。
- 整页 Cloudflare interstitial（`Just a moment...`）仍然不在自解范围，两档都如实返回 409；Kasada / DataDome 同样不做自解。
- economy 的 CreepJS Worker 段这次 seed 报 `confidence: moderate`（`worker lang/timezone=['en-US (1 US dollar)', 'America/Chicago (360)']`）；页面段 lies 0，stealth 档 Worker 段通过。该项与本轮 blob 改动无关，是 profile 随机到时区/语言组合的既有波动，留给后续 profile 一致性线程。
