# 整页 Cloudflare 质询（Just a moment）在 Obscura 上的现状

结论：**目前 Obscura 过不了整页 Cloudflare 交互质询（`Just a moment...`）。** 引擎本身没有求解器，也没有可调开关能绕过；这不是 FastInk 参数没配对，而是 Obscura 这个引擎在质询执行链路上过不了 Turnstile 的客户端校验。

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
- `obscura fetch` 也没有 `--solve-challenge` 之类参数；FastInk 现有 L4 的 `solve_turnstile()`（点击 widget 等 token）在 Obscura 分支里已经有注释写明 “Obscura cannot solve Turnstile”。
- 上一轮在 Camoufox headless 和 Xvfb 有头模式下跑 nopecha 整页质询也失败（见 CAPY-85 记录），说明这类整页质询对自动化引擎本就很挑；不是换成 Obscura 才有的问题。
- 本机能看到的浏览器能力缺口（`typeof` 探针）：`Permissions`、`caches`、`trustedTypes`、`isSecureContext`、`crossOriginIsolated`、`ServiceWorker`、`WorkerGlobalScope` 等都缺失或为 `undefined`，访问 `indexedDB` 直接抛异常；这些都会影响 Turnstile 的判定，但要补齐并稳定通过需要上游对引擎做较深改造，不是页面级脚本能补的。
- 2026-12-31 更新：上述页面级 Web API 已由内核补丁补齐（见 [obscura-kernel-stealth.md](obscura-kernel-stealth.md) 的 Web API surface 段），但用补齐后的 `release-dist` 二进制复测 `https://nopecha.com/demo/cloudflare`（`--stealth fetch --wait 25`）结果不变：标题仍为 `Just a moment...`，`cf-turnstile-response` 为空（0 字节），没有拿到 `cf_clearance`。说明 Turnstile 的阻塞点在这批 API 之外。

## 可行路径（按落地难度排序）

1. **保留一个真实浏览器通道做整页质询**（推荐）：L4 不再用 Camoufox，换成 Chromium（`--headless=new` 或有头 + Xvfb，Playwright 驱动）。FastInk 的 `browser_worker.py` 里 L4 本来就靠 Playwright 协议走，切换引擎改动小；整页质询依赖真实浏览器的渲染与 API 面，这是目前最稳的路。
2. **外部 token 服务**：用 Capsolver/2Captcha 之类拿 Turnstile token 后走 `inject_token` 已有路径；稳定性看服务，成本另计。
3. **等上游**：向 h4ckf0r0day/obscura 反馈缺的 Web API / Turnstile 行为差异；短期不现实。
4. **换目标分开处理**：无整页质询的目标继续 L3 Obscura（如今已有真实 GPU 字符串 + 更完整假 WebGL），只有带整页质询的授权目标走 L4 真实浏览器。

## 复现命令

```sh
# 1) 看标题是否仍是 Just a moment
obscura fetch --stealth --wait 15 --timeout 30 --dump html "https://nopecha.com/demo/cloudflare" \
  | grep -o -m1 '<title>[^<]*</title>'

# 2) 看有没有 cookie / token（CDP 或 Playwright 驱动后）
#    document.title、document.querySelector('[name="cf-turnstile-response"]').value、document.cookie
```

临时机测试命令与抓包脚本已留在 `~/.capy/work`（`cf_run3.py`、`cdp_ws.py`），换目标时可直接复用。
