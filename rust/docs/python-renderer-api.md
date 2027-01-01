# Python 渲染器 API（单一会话渲染器 · Python 侧）

入口统一为 `/render?url=...&policy=economy|stealth`，返回 JSON 必含 `backend_used` / `session_id` / `identity_hash` / `challenge_detected`。Rust 侧的路由与 Cache 由另一条线程负责；本文记录 Python 侧的接口，供 Rust 侧对接。

## 模块划分（Python 侧只留胶水，三个入口）

| 模块 | 职责 | 不做什么 |
| --- | --- | --- |
| `profile_gen.py` | `generate(seed=None) -> profile dict`（`generate_profile(seed=, os_name=, policy=)` 的公开入口）一次抽一整套自洽设备档案；`validate_profile` / `profile_to_identity` / `validate_identity` 校验不串档。CLI：`--seed`、`--os`、`--policy`、`--json`、`--out` | 不启动浏览器、不联网 |
| `extract.py` | `html_to_text(html)` / `html_to_markdown(html)` / `extract(html)` 纯离线把 HTML 变成正文与 Markdown | 不联网、不启动浏览器 |
| `bench.py` | 反检测基准入口：转发到 `tools/anti-detect-validation/bench.py`，对 fastink-engine 的 `/render` 跑 CreepJS / BrowserScan / bot.sannysoft / FingerprintJS 与 Turnstile、Cloudflare demo，写 JSON 报告并打印汇总表 | 不启动任何浏览器进程，只发 HTTP 请求 |

`camoufox_spoof.py`（70 KB 巨石）、`camoufox_runner.py`、`obscura_runner.py`、`session.py`、`device_profile.py`、`fingerprint.py`、`browser_runtime.py` 已在单二进制单引擎改造中删除；Python 侧不再有任何起 Firefox/Camoufox/Playwright 进程的代码。

## 策略映射

| `policy` | 后端 `backend_used` | 说明 |
| --- | --- | --- |
| `economy` | `fastink-engine` | profile 档：普通消费者设备（默认） |
| `stealth` | `fastink-engine` | profile 档：企业无 GPU / 软件渲染的高匿名设备；同一个引擎 |
| `chromium` | `chromium` | 仅测试/录制/工具用，不是服务策略，接口拒绝 |

`policy` 在进程启动时确定，只决定用哪一档 profile；两档同一个引擎，同一进程不会换引擎，也没有任何升级或回退分支。

## 返回字段

每个渲染响应（成功、422 拒绝、409 阻断）都带：

- `backend_used`：当前引擎标识（单引擎后只有一个值）
- `session_id`：当前会话 ID（重建后换新）
- `identity_hash`：整套设备身份的 sha256（重建后换新）
- `challenge_detected`：本次渲染是否触发质询/403/验证码

## 会话生命周期

- TTL：默认 40 分钟（`SESSION_TTL_SECONDS = 2400`），到期整体重建。
- 热身：新会话第一次使用前，`runtime.warmup(url)` 先访问目标站首页与 `/about` 页，再打目标接口。
- burned：`status=403`、`cf-mitigated: challenge` 响应头、以及页面正文/标题里的质询与验证码标记（`just a moment`、`cf-browser-verification`、`turnstile`、`captcha` 等）都会把当前会话标记 `burned`，下一次调用前整体重建：新设备身份 + 新代理 + 空 cookie jar + 新 TTL，后端不变。
- 连续 3 次 burned：`SessionManager` 抛出 `BlockedChallenge`（`code = "BLOCKED_CHALLENGE"`），worker 返回 409，body 为 `{"error": "BLOCKED_CHALLENGE", "code": "BLOCKED_CHALLENGE", ...}`；调用方自己换 `policy`，引擎不偷偷换挡。一次干净的响应会把连续计数清零。
- 代理：`FASTINK_SESSION_PROXIES`（逗号分隔，或单个 `FASTINK_PROXY`），格式 `http://user:pass@host:port`；不配置则直连。

## worker 协议（Python worker 已删除，字段语义仍适用于 `/render`）

1. 策略参数：`--policy {economy,stealth}` 选 profile 难度档，两档走同一个引擎（单二进制 `fastink-engine`）；Python 侧的 `rust/browser_worker.py` 与 `rust/worker_http.py` 已随单引擎改造删除。
2. 请求字段 `"policy": "economy" | "stealth"` 必须与启动策略一致，不一致直接返回 400。
3. 目标渲染前 worker 会自动调用一次 `runtime.warmup(url)`（每个新会话一次）。
4. 响应 `stats` 里 `session` 字段给出当前会话快照：`policy`、`backend`、`session_id`、`identity_hash`、`generation`、`rebuilds`、`consecutive_burns`、`blocked`、`ttl_seconds`、`burned`、`warmed`、`rebuild_reason`、`proxy`、`cookies`、`os`、`chrome_major`、`timezone`、`locale`。
