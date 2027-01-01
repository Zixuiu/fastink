# Python 渲染器 API（单一会话渲染器 · Python 侧）

入口统一为 `/render?url=...&policy=economy|stealth`，返回 JSON 必含 `backend_used` / `session_id` / `identity_hash` / `challenge_detected`。Rust 侧的路由与 Cache 由另一条线程负责；本文记录 Python 侧的接口，供 Rust 侧对接。

## 模块划分

| 模块 | 职责 | 不做什么 |
| --- | --- | --- |
| `device_profile.py` | `generate_identity(seed=None, os_name=None)` 从同一 OS profile 一次抽整套设备身份；`validate_identity(identity)` 校验不串档；`context_options` / `init_script` 应用身份 | 不启动浏览器；`fingerprint.py` 仅保留为兼容转出 |
| `obscura_forged_runner.py` | `ObscuraForgedRunner.launch(driver, executable, stealth=True, connections=N, identity=..., proxy=...)` 启动 `fastink-engine` 引擎、连 CDP、开 context | 只跑这一个引擎，不换引擎 |
| `session.py` | `Session`（身份 + 代理 + cookie jar + TTL + burned 标记 + 热身标记）与 `SessionManager`（单一会话、到期/烧毁整体重建、连续 3 次烧毁返回 `BLOCKED_CHALLENGE`） | 不启动浏览器，不换后端 |
| `browser_runtime.py` | `launch(policy, executable=..., connections=...)` 选且只选一个后端；`BrowserRuntime(sessions=SessionManager)` 管理进程生命周期、并发槽位、把会话身份/代理/cookie 注入 context；`runtime.warmup(url)` 热身 | 不做跨后端回退 |
| `extract.py` | `html_to_text(html)` / `html_to_markdown(html)` / `extract(html)` 纯离线把 HTML 变成正文与 Markdown | 不联网、不启动浏览器 |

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

## worker 协议（`rust/browser_worker.py`）

1. 启动参数：`--policy {economy,stealth}` 选 profile 难度档，两档走同一个引擎（单二进制 `fastink-engine`）。
2. 请求字段 `"policy": "economy" | "stealth"` 必须与启动策略一致，不一致直接返回 400。
3. 目标渲染前 worker 会自动调用一次 `runtime.warmup(url)`（每个新会话一次）。
4. 响应 `stats` 里 `session` 字段给出当前会话快照：`policy`、`backend`、`session_id`、`identity_hash`、`generation`、`rebuilds`、`consecutive_burns`、`blocked`、`ttl_seconds`、`burned`、`warmed`、`rebuild_reason`、`proxy`、`cookies`、`os`、`chrome_major`、`timezone`、`locale`。
