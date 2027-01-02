# 页面跳转与异常处理（L2）：重定向链、JS 弹窗、错误分类

在现有 BrowserPage 十个动作之上补三件事：**navigate 的重定向链与跳数上限**、**JS alert/confirm/prompt 弹窗记录与应答**、
**统一的结构化错误分类**。全部纯 Rust + 页面自身 JS（V8），无新 crate、无 Python/Node。

三入口共用同一实现：`POST /page/navigate` / `POST /page/dialog` → `Service`（`BrowserPage` trait）
→ worker `Runtime::page_op` → `worker/page_ops.rs` / `worker/redirects.rs` / `worker/page_dialogs.rs`。

## 1. navigate：重定向链与最大跳数

请求体在原有 `{"session_id","url"}` 基础上新增两个可选字段：

| 字段 | 默认 | 说明 |
| --- | --- | --- |
| `max_redirects` | `10` | 允许跟随的 3xx 跳数，上限 100；超过即 `TooManyRedirects`（422），不加载页面 |
| `timeout_ms` | `30000` | 本次导航超时，超时归类为 `TimeoutError` |

成功返回的 `data` 保留原有 `status` / `url` / `body_bytes` / `seed`，并新增：

```json
{
  "status": 200,
  "url": "http://127.0.0.1:PORT/hop3",
  "redirect_count": 2,
  "redirects": [
    {"status": 302, "url": "http://127.0.0.1:PORT/hop1", "method": "GET",
     "location": "http://127.0.0.1:PORT/hop2"},
    {"status": 301, "url": "http://127.0.0.1:PORT/hop2", "method": "GET",
     "location": "http://127.0.0.1:PORT/hop3"}
  ]
}
```

- `redirects` 每项是一跳：该跳请求的 `url`、`method`、响应 `status`、解析后的下一跳 `location`。
- 没有重定向时 `redirects` 为 `[]`、`redirect_count` 为 `0`（字段始终存在）。
- 超限时返回 `ok=false`、`reason` 以 `TooManyRedirects:` 开头、`error.kind="TooManyRedirects"`，
  `data` 里带 `max_redirects` 和已探测到的 `redirects`。
- 链路来源：fastink 在导航前用关闭自动跟随的 HTTP 探测（同一 SSRF 白名单 / 每跳校验）拿到 Location 链，
  再让引擎正常加载目标 URL（引擎自身照常跟随重定向并渲染最终页）。

## 2. JS 弹窗：默认自动接受 + 主动应答 + 只读查询

页面脚本执行前注入 shim（`Page.addScriptToEvaluateOnNewDocument` + 当前文档立即执行），接管
`window.alert/confirm/prompt`：

- 默认策略 `auto_accept=true`：alert 忽略、`confirm` 返回 `true`、`prompt` 返回 `prompt_text`（未设置则返回调用方给的默认值，否则空串）。
- 每次调用都记录 `{seq, type, message, default_prompt, accepted, handled, url}`，保留最近 50 条会话级历史。
- **每次页面动作的结果**（navigate / click / snapshot …）如果触发了弹窗，会在 `data.dialogs` 里带出本次新增的弹窗记录。
- 环境变量 `FASTINK_DIALOG_AUTO_ACCEPT=0` 可把默认改成不自动接受（按 `policy.accept` 应答）。

### POST /page/dialog

请求体：`{"session_id": "...", "action": "accept" | "dismiss" | "list", "auto_accept": bool, "prompt_text": "..."}`（除 session_id 外都可选）

| action | 行为 | 返回 `data` |
| --- | --- | --- |
| `list` / 省略 | 只读：返回最近一次弹窗、历史和当前策略，不改任何东西 | `{"action":"list","last_dialog":{...}|null,"dialogs":[...],"seen":[...],"policy":{...}}` |
| `accept` | 把最近一次弹窗标记为已接受（`accepted=true, handled="manual"`），并让后续弹窗按接受应答 | 同上（`action="accept"`） |
| `dismiss` | 把最近一次弹窗标记为已拒绝（`accepted=false, handled="manual"`），并让后续弹窗按拒绝应答 | 同上（`action="dismiss"`） |

- `auto_accept` / `prompt_text` 同时可以随任意 action 一起传，用于切换自动接受策略和 prompt 返回值。
- 所有弹窗操作成功都返回 200 + `ok=true`；缺 `session_id` 或非法 JSON 返回 422；未知端点 404。

## 3. 错误分类

失败结果 `ok=false` 的返回结构不变（`reason` 文本照旧），新增可选字段：

```json
"error": {"kind": "ConnectionRefused"}
"error": {"kind": "HttpError", "status": 429}
```

| `error.kind` | 触发 |
| --- | --- |
| `DnsError` | 域名解析失败（`ERR_NAME_NOT_RESOLVED` / lookup 失败） |
| `ConnectionRefused` | 连接被拒 / 连接被重置 |
| `TlsError` | 自签或校验失败的证书、TLS 握手失败 |
| `TimeoutError` | 导航超时（`timeout_ms`）、CDP 调用超时、动作 45s 总超时 |
| `TooManyRedirects` | 重定向超过 `max_redirects` |
| `HttpError` | 无正文的 4xx/5xx 响应（引擎 `ERR_HTTP_RESPONSE_CODE_FAILURE`），带 `status` |
| `Crashed` | 引擎/页面目标崩溃、CDP 连接断开 |
| `Missing` | 现有缺元素（选择器无命中、ref 不存在）——与既有分类同名 |
| `Stale` | 现有过期 ref（元素被移除）——与既有分类同名 |
| `BlockedBySSRF` | SSRF 守卫拦截 |
| `Other` | 其它未归类失败 |

分类函数在 `rust/src/control/errors.rs`，worker 导航错误（`WorkerError::Navigation`）直接带分类，
页面动作失败从 `reason` 文本归类（`stale` → `Stale`、`matched no element` / `does not exist on the page` → `Missing`），
因此既有的 Missing / Stale 误判面不变，只是多了结构化字段。

## 4. 三入口

| 入口 | 位置 | 形式 |
| --- | --- | --- |
| HTTP | `rust/src/service.rs` `page_http` | `POST /page/navigate`（`max_redirects` / `timeout_ms`）、`POST /page/dialog` |
| MCP | `rust/src/mcp.rs` | 新增 `page_dialog`（`session_id` + `action` / `auto_accept` / `prompt_text`） |
| CLI | `rust/src/main.rs` `fastink-engine page` | `page dialog --session <id> --action accept\|dismiss\|list [--auto-accept] [--prompt-text]`；`page navigate --max-redirects --timeout-ms` |

错误码沿用现有风格：成功 200，动作失败 / 参数非法 422，未知端点 404。

## 5. 测试（本机真引擎 E2E）

`rust/tests/nav_dialog_errors.rs`（`OBSCURA_SSRF_ALLOWLIST=127.0.0.1,::1`，真引擎 + 本地 fixture；无引擎时打印跳过）：

- 302→301 链：`redirects` 两跳、`status`/`url`/`method`/`location` 正确、最终 `status=200`、`url=/hop3`。
- 无限重定向 `/chain/0`：默认 10 跳超限报 `TooManyRedirects`；`max_redirects=2` 限流生效；2 跳链配 `max_redirects=2` 成功、配 1 超限；非整数 `max_redirects` 422。
- `/alert` 页：`alert`/`confirm`/`prompt` 自动接受，页面拿到 `true|dflt`，`data.dialogs` 记录三条；
  `/page/dialog` dismiss/accept 切换策略并改最近一条记录；关闭 `auto_accept` 后 confirm/prompt 应答为 `false|null`。
- openssl 自签 HTTPS：报 `TlsError`；连不上的端口：`ConnectionRefused`；`/slow` + `timeout_ms=400`：`TimeoutError`；
  空正文 429：`HttpError` + `status=429`；`.invalid` 域名：`DnsError`；不存在的选择器：`Missing`。
- CLI `page dialog` 与 `page navigate --max-redirects` 走同一接口。
