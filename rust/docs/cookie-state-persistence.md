# Cookie 与会话登录态（BrowserPage L2）

在现有 BrowserPage 十个动作之上补两件事：**按 session 隔离的 cookie jar**（`cookies`）和
**登录态持久化**（`state`：cookie + localStorage 存档、恢复、清除）。全部走真 CDP
（`Network.getAllCookies` / `Network.setCookie` / `Network.setCookies` /
`Network.clearBrowserCookies` + 页面内 `localStorage`），纯 Rust，无新 crate、无 Python/Node。

三入口共用同一实现：`POST /page/cookies`、`POST /page/state` → `Service`（`BrowserPage` trait）
→ worker `Runtime::page_op` → `worker/page_cookies.rs`。

## 接口约定

### POST /page/cookies

请求体：`{"session_id": "...", "action": "get" | "set" | "clear", ...}`

| action | 额外字段 | 返回 `data` |
| --- | --- | --- |
| `get` | — | `{"count": N, "cookies": [CookieView...]}` |
| `set` | `name`（必填）、`value`、`domain` 或 `url`（二选一必填）、`path`、`expires`（unix 秒，省略/0 = 会话 cookie）、`httpOnly`（也接受 `http_only`）、`secure`、`sameSite`（`Lax`/`Strict`/`None`，也接受 `same_site`） | `{"stored": true, "cookie": CookieView, "count": N}` |
| `clear` | — | `{"cleared": N, "remaining": 0}` |

`CookieView`（get / set 都返回同一形状，字段统一 snake_case）：

```json
{
  "name": "session",
  "value": "abc123",
  "domain": "127.0.0.1",
  "path": "/",
  "expires": 1767225600.0,
  "http_only": true,
  "secure": false,
  "same_site": "Lax"
}
```

- 会话 cookie 的 `expires` 为 `-1`，`same_site` 为空时返回 `null`。
- `set` 之后回读 jar 校验，没存进去就返回 `ok=false`（不假装成功）。
- `clear` 之后回读 jar，仍有残留则返回 `ok=false`。
- 每个 `/page/open` 会话在独立浏览器上下文里（`Target.createBrowserContext`），cookie jar 天然隔离；
  `get` / `clear` 只命中本会话的 jar，跨 session 不串。

### POST /page/state

请求体：`{"session_id": "...", "action": "save" | "load" | "clear", "name": "<状态名>"}`

| action | 行为 | 返回 `data` |
| --- | --- | --- |
| `save` | 把本会话 cookie jar + 当前页面 origin 的 localStorage 写入 `OBSCURA_STATE_DIR` | `{"name", "cookies": N, "local_storage_keys": N, "origins": [...], "url", "file", "bytes"}`（只给计数，不回显 cookie / storage 值） |
| `load` | 读档 → `Network.setCookies` 写回 cookie → 必要时导航到存档 URL → 写 localStorage → 重新加载页面 | `{"name", "cookies": N, "local_storage_keys": N, "url", "reloaded": true}` |
| `clear` | 删除存档文件 | `{"name", "removed": true|false}`（文件本就不存在时 `ok=true, removed=false`） |

- `name` 只允许 ASCII 字母、数字、`-`、`_`、`.`，最长 64 字符；含 `/`、`\`、`..` 或空白一律 422 拒绝。
- 未设置 `OBSCURA_STATE_DIR` 时一律 422，`reason` 说明持久化已关闭（默认关闭）。

## 存储与路径安全

- 目录来自环境变量 `OBSCURA_STATE_DIR`（服务进程读取；worker 子进程继承）。
- 文件名 = `<净化后的 name 前 24 字符>-<sha256(name) 前 16 位 hex>.json`，由
  `control::session_store::state_file` 生成并校验 `path.parent() == dir`；名字里的路径分隔符/`..`
  在进入拼路径之前就被 `validate_name` 拒绝，因此不存在穿越出目录的路径。
- 文件含 cookie 值：目录权限 `0700`，文件权限 `0600`；写入走同目录临时文件 + `rename` 原子替换。
- 存档 JSON 结构：`{"version": 1, "name", "saved_at", "url", "origins": {"<origin>": {"k": "v"}}, "cookies": [CookieView...]}`；
  读取时校验 `version == 1`，文件上限 8 MiB。

## 安全边界

- **cookie 值不落日志**：全链路没有打印请求体或响应体的日志；`save` / `load` 的返回只给 cookie 数量和
  localStorage key 数量，不回显 cookie 值或 storage 值（`get` 的响应按调用方要求返回 cookie 列表）。
- **不返回 Authorization / 密码字段**：这套接口只读写 cookie jar 和 localStorage，不解析或回显
  HTTP 请求头（`Authorization` 等）和页面表单里的密码字段；存档文件也只包含 cookie + localStorage。
- 写 cookie 前校验：`name` 不含 `=` / `;`；`name` / `value` 不含 `\r`、`\n`、NUL，防止通过 CRLF 伪造
  `Set-Cookie` 头；`domain` 不含空白和 `/`；`url` 只接受 `http` / `https`；`expires` 必须为非负有限数。
- 加载存档时不会向任意地址发请求之外的动作：导航只走已有的 `Page.goto`（存档里的 URL 是保存时页面自己的 URL）。
- `navigate` 的 SSRF 守卫仍然生效；测试环境用 `OBSCURA_SSRF_ALLOWLIST=127.0.0.1,::1`。

## 错误码

与现有 `/page/*` 一致：成功 200；动作失败 / 参数非法 / 状态文件不存在 / 持久化未开启 / 路径穿越名字
都返回 422 + `ok=false` + 非空 `reason`；未知端点 404；请求体不是 JSON 对象 422。

## 三入口

| 入口 | 位置 | 形式 |
| --- | --- | --- |
| HTTP | `rust/src/service.rs` `page_http` | `POST /page/cookies`、`POST /page/state`（也接受 `POST /page` 带 `op`） |
| MCP | `rust/src/mcp.rs` | `page_cookies`、`page_state`（参数同 HTTP 字段名，`page_` 前缀自动映射到 `/page/<op>`） |
| CLI | `rust/src/main.rs` `fastink-engine page` | `page cookies --action get\|set\|clear ...`、`page state --action save\|load\|clear --name ...` |

CLI 例：

```
fastink-engine page cookies -e http://127.0.0.1:8793 --session p-1 --action set \
  --name session --value abc123 --domain 127.0.0.1 --path / --same-site Lax --json
fastink-engine page cookies -e http://127.0.0.1:8793 --session p-1 --action get --json
fastink-engine page state   -e http://127.0.0.1:8793 --session p-1 --action save --name alice --json
fastink-engine page state   -e http://127.0.0.1:8793 --session p-2 --action load --name alice --json
fastink-engine page state   -e http://127.0.0.1:8793 --session p-2 --action clear --name alice --json
```

## 实现落点

| 层 | 文件 | 内容 |
| --- | --- | --- |
| 类型 | `rust/src/control/action.rs` | `CookieSpec`（校验/规范化）、`CookieRequest`、`StateAction`、`PageRequest::{Cookies, State}`、`BrowserPage::{cookies, state}` |
| 存储 | `rust/src/control/session_store.rs` | `OBSCURA_STATE_DIR`、名字校验、文件名哈希、原子私有写、读/删 |
| worker | `rust/src/worker/page_cookies.rs` | CDP cookie 读写清、state 存档/恢复（含 localStorage 与 reload） |
| worker 路由 | `rust/src/worker/runtime.rs` | `run_page_request` 两个分支 |
| 服务 | `rust/src/service.rs` | `/page/cookies`、`/page/state` 路由与 `BrowserPage` 实现 |
| MCP | `rust/src/mcp.rs` | `page_cookies`、`page_state` 工具与 schema |
| CLI | `rust/src/main.rs` | `page` 新增 `--action/--name/--value/--domain/--path/--expires/--http-only/--secure/--same-site` |

## 测试

- 单测：`control/action.rs`（cookie/state 线格式、别名、校验拒绝 CRLF/坏域名/坏 path/坏 sameSite）、
  `control/session_store.rs`（名字穿越拒绝、文件名不出目录、存档读写删、0600/0700 权限、版本校验）、
  `worker/page_cookies.rs`（CDP 字段映射与还原）、`mcp.rs`（14 个工具与 schema）、
  `service.rs`（缺 session / 非法 action → 422，不假装成功）、`main.rs`（CLI 参数到 payload 映射）。
- 真引擎 E2E：`rust/tests/cookie_state.rs`（需引擎二进制与 `OBSCURA_STATE_DIR`）：
  - `c01` 设置 cookie → 刷新后页面读到；返回 domain/path/expires/http_only/secure/same_site；
    httpOnly cookie 不出现在 `document.cookie`；
  - `c02` get + clear 后 cookie 失效；
  - `c03` 两个 session 的 cookie jar 不串；
  - `c04` save → 新 session load → 仍是登录态（cookie + localStorage 都恢复），clear 后 load 404→422 失效；
  - `c05` 路径穿越名字（`../evil`、`a/b`、`.secret`、`..` 等）全部 422，目录外无文件；
  - `c06` CLI 与 MCP 的 `cookies` / `state` 入口调同一核心。
