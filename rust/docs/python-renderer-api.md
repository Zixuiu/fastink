# Python 渲染器 API（Cache + 单一会话渲染器 · Python 侧）

Rust 侧的重构（`/render` 的 `mode=fast|stealth`、去掉 L1.5/L3/L4 自动降级、外层 Cache）由另一条线程负责。本文记录 Python 侧已经落地的接口，供 Rust 侧对接；`rust/src` 尚未改动时，现有 worker 参数仍可照常启动（旧的 `--obscura-stealth` / `--spoof` 参数被接受但不再改变行为）。

## 模块划分

| 模块 | 职责 | 不做什么 |
| --- | --- | --- |
| `fingerprint.py` | `generate_identity(seed=None, os_name=None)` 从同一 OS profile 一次抽整套身份；`validate_identity(identity)` 校验不串档；`context_options` / `init_script` 应用身份 | 不启动浏览器 |
| `obscura_runner.py` | `ObscuraRunner.launch(driver, executable, stealth=True, connections=N, identity=..., proxy=...)` 启动 Obscura 二进制、连 CDP、开 context | 不碰 Camoufox，不换引擎 |
| `camoufox_runner.py` | `CamoufoxRunner.launch(driver, executable, identity=..., proxy=...)` 只用这份身份起 Camoufox 并开 context | 不碰 Obscura，缺 camoufox 包直接报错 |
| `session.py` | `Session`（身份 + 代理 + cookie jar + TTL + burned 标记）与 `SessionManager`（单一会话、到期/烧毁整体重建） | 不启动浏览器 |
| `browser_runtime.py` | `launch(mode, executable=..., connections=...)` 选且只选一个后端；`BrowserRuntime(sessions=SessionManager)` 管理进程生命周期、并发槽位、把会话身份/代理/cookie 注入 context | 不做跨后端回退 |

## 模式映射

| `mode` | 后端 | 说明 |
| --- | --- | --- |
| `fast` | Obscura（`--stealth` + 会话身份注入） | 默认 |
| `stealth` | Camoufox（用会话身份起浏览器与 context） | 需要安装 camoufox 包 |
| `chromium` | 纯 Playwright Chromium | 仅测试/录制/工具用，不是服务后端 |

`mode` 在进程启动时确定；同一进程不会在两个后端之间切换。

## 与 Rust `/render` 的约定（待 Rust 侧合入）

1. `/render` 请求里的 `mode=fast|stealth` 由 Rust 路由到对应模式的 worker 进程（worker 启动时带同一个 mode），不要在 worker 内部切换后端。
2. worker 协议新增一个可选的请求字段 `"mode": "fast" | "stealth"`。`rust/browser_worker.py` 会校验它必须与启动模式一致，不一致直接返回 `{"id": ..., "status": 400, "body": {"error": "Worker runs mode X, request asked for Y"}}`，不会偷偷换后端。
3. worker 启动参数：`--mode {fast,stealth}` 加对应的 `--obscura-executable` 或 `--camoufox-executable`；不传 `--mode` 时按旧规则从可执行文件推断（有 `--camoufox-executable` → `stealth`，否则 `fast`），方便 Rust 侧分步切换。
4. 响应 `stats` 里 `session` 字段给出当前会话快照：`mode`、`backend`、`generation`、`rebuilds`、`ttl_seconds`、`burned`、`rebuild_reason`、`proxy`、`cookies`、`os`、`chrome_major`、`timezone`、`locale`。Rust 的外层 Cache 只缓存成功结果；会话重建不影响缓存键。
5. 行为变化（Rust 侧要跟着删）：Obscura 遇到质询/403/验证码不再以 `TimeoutError` 让网关升级到另一个后端；Chrome/Obscura 与 Camoufox 之间没有任何自动降级。遇到质询时 Python 记 `burned` 并让下一次渲染用新身份、下一个代理、空 cookie 在同一后端重试。

## 会话生命周期

- TTL：每次建会话在 30–45 分钟之间随机取值（`SESSION_TTL_MIN` / `SESSION_TTL_MAX`），到期整体重建。
- burned：`status=403`、`cf-mitigated: challenge` 响应头、以及页面正文/标题里的质询与验证码标记（`just a moment`、`cf-browser-verification`、`turnstile`、`captcha` 等）都会把当前会话标记 `burned`；下一次渲染前重建，`rebuild_reason` 记录原因（`burned:status 403`、`burned:challenge`、`expired`）。
- 重建内容：新指纹（整套重抽）+ 下一个代理 + 空 cookie jar + 新 TTL，同时浏览器实例在下一次取槽时重启（`BrowserRuntime` 发现会话 `generation` 变化后关闭旧实例再拉起）。
- 代理：`FASTINK_SESSION_PROXIES`（逗号分隔，或单个 `FASTINK_PROXY`），格式 `http://user:pass@host:port`；不配置则直连。
- cookie：每个 context 退出前把 cookie 写回会话，下一次渲染的新 context 用会话 cookie 恢复；重建时清空。
