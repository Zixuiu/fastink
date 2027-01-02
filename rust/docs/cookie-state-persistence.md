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
| `load` | 读档 → `Network.setCookies` 写回 cookie → 必要时导航到存档 URL → 写 localStorage → 重新加载页面（`reloaded` 只表示存档 URL 非空，不保证一定发生了第二次导航） | `{"name", "cookies": N, "local_storage_keys": N, "url", "reloaded": true}` |
| `clear` | 删除存档文件 | `{"name", "removed": true|false}`（文件本就不存在时 `ok=true, removed=false`） |

- `name` 先去掉首尾空白再校验，只允许 ASCII 字母、数字、`-`、`_`、`.`，最长 64 字符；
  含 `/`、`\`、`..`、`以 `.` 开头或中间空白一律 422 拒绝（首尾空白会被 trim 后接受）。
- 未设置 `OBSCURA_STATE_DIR` 时一律 422，`reason` 说明持久化已关闭（默认关闭）。

## 存储与路径安全

- 目录来自环境变量 `OBSCURA_STATE_DIR`（服务进程读取；worker 子进程继承）。
- 文件名 = `<净化后的 name 前 24 字符>-<sha256(name) 前 16 位 hex>.json`，由
  `control::session_store::state_file` 生成并校验 `path.parent() == dir`；名字里的路径分隔符/`..`
  在进入拼路径之前就被 `validate_name` 拒绝，因此不存在穿越出目录的路径。
- 文件含 cookie 值：目录由本服务创建时用 `0700`，文件由新临时文件 `0600` 写入后 `rename` 原子替换
  （已存在的目录不会被重新 chmod；每次保存都会生成新的 0600 文件）。
- 存档 JSON 结构：`{"version": 1, "name", "saved_at", "url", "origins": {"<origin>": {"k": "v"}}, "cookies": [CookieView...]}`；
  读取时校验 `version == 1`，超过 8 MiB 的文件在 `load` 时被拒绝（`save` 端不做大小上限拦截）。

## 安全边界

- **cookie 值不落日志**：全链路没有打印请求体或响应体的日志；`save` / `load` 的返回只给 cookie 数量和
  localStorage key 数量，不回显 cookie 值或 storage 值（`get` / `set` 的响应按调用方要求返回 cookie 列表，
  其中 `set` 回显的就是调用方刚传入的值）。校验失败与 CDP 失败信息只给字段名与原因，不回显 cookie 值；
  唯一例外是请求 JSON 类型不对时 `serde_json` 的错误串（如把 `value` 传成数字）会带出该标量。
- **调用方需可信**：`/page/cookies` 与 `/page/state` 没有鉴权（与其它 `/page/*` 一致），`get` 会返回真实
  cookie 值，因此服务只能绑定在可信的本地/内网调用方上。
- **不返回 Authorization / 密码字段**：这套接口只读写 cookie jar 和 localStorage，不解析或回显
  HTTP 请求头（`Authorization` 等）和页面表单里的密码字段；存档文件也只包含 cookie + localStorage。
- 写 cookie 前校验：`name` 不含 `=` / `;`；`name` / `value` 不含 `\r`、`\n`、NUL，防止通过 CRLF 伪造
  `Set-Cookie` 头；`domain` 不含空白和 `/`；`url` 只接受 `http` / `https`；`expires` 必须为非负有限数。
- 加载存档时导航只走已有的 `Page.goto`，URL 取自存档里保存时页面的 `location.href`；存档 URL 为空
  （如 `about:blank`）时只写回 cookie，不导航也不恢复 localStorage。
- **已知缺口**：`/page/navigate` 走的服务端 SSRF 守卫不会作用于 `state load` 里的 `Page.goto`（该导航直接在
  worker 内发起），因此存档文件必须存放在只有服务账号可写的目录里；`OBSCURA_SSRF_ALLOWLIST=127.0.0.1,::1`
  只在测试环境生效。E2E 用 `OBSCURA_SSRF_ALLOWLIST=127.0.0.1,::1` 允许本机 fixture 导航。

## 错误码

与现有 `/page/*` 一致：成功 200；动作失败 / 参数非法 / 状态文件不存在 / 持久化未开启 / 路径穿越名字
都返回 422 + `ok=false` + 非空 `reason`；未知端点 404；请求体不是 JSON 对象 422。
三入口（HTTP / MCP / CLI）错误码一致：MCP 把非 200 或 `ok=false` 转成 `isError` 文本并附原文，CLI 同样打印原文并非零退出。

## 超时

与其它 `/page/*` 共用同一套上限：worker 外层 45s（超时返回 `action timed out after 45s`），
服务→worker 提交 70s，MCP / CLI 的 HTTP 客户端 90s。`state load` 最多做两次 30s 导航
（存 URL 一次、恢复 localStorage 后重新加载一次），整体仍受 45s 外层上限约束，最坏会以 45s 超时失败。

`OBSCURA_STATE_DIR` 未设时 `state` 在名字校验通过后立即返回 422（`state persistence is disabled`），
不触碰文件系统、不建目录也不落盘；该分支目前没有自动化测试覆盖（E2E harness 总是设置该变量）。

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
  `worker/page_cookies.rs`（CDP 字段映射与还原）、`mcp.rs`（15 个工具与 schema：`render`、`dom_query` + 13 个 `page_*`）、
  `service.rs`（缺 session / 非法 action → 422，不假装成功）、`main.rs`（CLI 参数到 payload 映射）。
- 真引擎 E2E：`rust/tests/cookie_state.rs`（需引擎二进制与 `OBSCURA_STATE_DIR`）：
  - `c01` 设置 cookie → 刷新后页面读到；返回 domain/path/expires/http_only/secure/same_site；
    httpOnly cookie 不出现在 `document.cookie`；
  - `c02` get + clear 后 cookie 失效；
  - `c03` 两个 session 的 cookie jar 不串；
  - `c04` save → 新 session load → 仍是登录态（cookie + localStorage 都恢复），clear 后 load 404→422 失效；
  - `c05` 路径穿越名字（`../evil`、`a/b`、`.secret`、`..` 等）全部 422，目录外无文件；
  - `c06` CLI 与 MCP 的 `cookies` / `state` 入口调同一核心。
