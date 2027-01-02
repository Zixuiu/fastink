# 页面控制三入口一致性核对（HTTP / MCP / CLI）

核对基线：`main` b7ebb997；2027-01-02 在 `main` d50ab22 复检：PR #135 的版本化 `ElementRef` 与多通道定位链只在
`browser-core` 库内提供（见 [locator-element-ref.md](../rust/docs/locator-element-ref.md)），未接入三个入口；
2027-01-02 在 `main` `5878b48` 再复检：PR #142 已把快照 ref 绑定到 `data-fastink-ref` 标记（元素移除报 `stale`），
2027-01-02 在 `main` `22eee8c` 再复检：PR #146 新增 `cookies` / `state` 两个动作，PR #150 新增 `task`
（open / navigate / snapshot / click / fill / type_text / press_key / scroll / screenshot / cookies / state /
close / task，共 13 个动作），下表已按现状列出。
核对范围：`POST /page/*`、MCP `page_*` 工具、CLI `fastink-engine page <op>`。
结论：三个入口共用同一条执行链路（CLI 与 MCP 都调 `mcp::post_page` 打到服务的 `/page/<op>`，
服务端 `Service` 实现 `BrowserPage`，最终由 worker 的 `Runtime::page_op` 在 CDP 上执行），
动作集合与字段名一致；差异集中在 **入口层的错误封装、参数校验位置、超时上限**，以及
**没有带版本的 ElementRef 过期协议**（只有快照标记的 stale 检测）。详见 [browser-page-control.md](../rust/docs/browser-page-control.md)。

## 1. 动作集合与字段名

| 动作 | HTTP `POST /page/<op>` | MCP 工具 | CLI `page <op>` | 必填字段 |
| --- | --- | --- | --- | --- |
| open | `open` | `page_open` | `open` | 无 |
| navigate | `navigate` | `page_navigate` | `navigate` | `session_id`, `url` |
| snapshot | `snapshot` | `page_snapshot` | `snapshot` | `session_id` |
| click | `click` | `page_click` | `click` | `session_id`, `locator` |
| fill | `fill` | `page_fill` | `fill` | `session_id`, `locator`, `text` |
| type_text | `type_text` | `page_type_text` | `type_text` | `session_id`, `text` |
| press_key | `press_key` | `page_press_key` | `press_key` | `session_id`, `key` |
| scroll | `scroll` | `page_scroll` | `scroll` | `session_id`, `delta_px` |
| screenshot | `screenshot` | `page_screenshot` | `screenshot` | `session_id`（`full_page` 可选，默认 `false`） |
| cookies | `cookies` | `page_cookies` | `cookies` | `session_id`, `action`（`get`/`set`/`clear`） |
| state | `state` | `page_state` | `state` | `session_id`, `action`（`save`/`load`/`clear`）, `name` |
| task | `task` | `page_task` | `task` | `task`（`url` 可选，`limits` 可选） |
| close | `close` | `page_close` | `close` | `session_id` |

- 字段名三入口统一：`session_id`、`url`、`locator`、`text`、`key`、`delta_px`、`full_page`。
  CLI 的 `--session`、`--delta-px`、`--full-page` 分别映射为这三个字段（`rust/src/main.rs:122-161`）。
- 动作集合没有缺项：HTTP 的分支在 `rust/src/service.rs:1273-1370`（`page_http`），MCP 的 13 个 `page_*` 工具
  （加 `render`、`dom_query` 共 15 个）在 `rust/src/mcp.rs:225-419`，CLI 的动作名是自由字符串（`rust/src/main.rs:86-90`），由服务端校验。
- HTTP 额外接受 `POST /page` + body 里的 `op`（`service.rs:1068-1078`）；MCP 与 CLI 只用 `/page/<op>`。
- locator 形态：HTTP 既接受 `{"locator":{...}}` 也接受扁平的 `selector`/`ref`/`x`/`y`（`service.rs:909-924`）；
  MCP 只声明嵌套 `locator`（`mcp.rs:210-222`），CLI 只构造嵌套 `locator`（`main.rs:130-147`）。
  三处最终都走同一个 `Locator::kind()`，混用/缺通道/非法 ref 的拒绝规则一致（`control/action.rs:33-69`）。
- HTTP `POST /page/scroll` 的 `delta_px` 必须是整数，否则 422（`service.rs:1117-1126`）；
  MCP schema 声明 integer（`mcp.rs:322`）；CLI `--delta-px` 可选，缺省由服务端拒绝。三处行为一致。

## 2. 超时

所有页面动作的超时都在 worker 内统一施加，因此三个入口实际生效的上限一致：

| 层次 | 位置 | 上限 | 触发后的表现 |
| --- | --- | --- | --- |
| navigate 内部导航 | `worker/runtime.rs:783` → `page_ops.rs:316-354` | 30s | `ok=false`，`reason="navigation failed: ..."` |
| 其它动作外层 | `worker/runtime.rs:712-719` | 45s | `ok=false`，`reason="action timed out after 45s"` |
| open 抢槽位 | `worker/runtime.rs:727-734` | 30s | `ok=false`，`reason="no free browser slot within 30s"` |
| 服务→worker 提交 | `browser.rs:318-327` | 70s | 504 `{"error":"Page action timed out"}` → `decode_reply` 转成 422 ActionResult |
| MCP / CLI 的 HTTP 客户端 | `mcp.rs:33-37` | 90s | 传输层错误；MCP 转成 `isError` 文本，CLI 返回非零退出码 |
| `state load` 内部导航 | `worker/page_cookies.rs`（两次 30s `Page.goto`） | 45s 外层上限 | `ok=false`，`reason="action timed out after 45s"` |

注意点：

- `open` 不走 45s 外层超时（`worker/runtime.rs:687-688` 在超时块之前直接返回），只有 30s 抢槽位上限；
  `PageContext::new` / `new_page` 本身无超时，最坏情况由服务端 70s 兜底，此时 HTTP 返回
  `{"error":"Page action timed out"}` 而**不是** ActionResult 形状。
- 原始 HTTP 调用方不受 90s 客户端上限约束；MCP 与 CLI 共享 90s（同一个 `client()`）。正常路径下
  70s 服务端上限先触发，三者观察到的失败原因一致；但若服务端卡死超过 90s，MCP/CLI 会先报传输层错误。

## 3. 错误码与错误形状

| 场景 | HTTP | MCP | CLI |
| --- | --- | --- | --- |
| 动作成功 | 200 + ActionResult | `isError:false`，text 为 ActionResult JSON | 打印 ActionResult JSON，退出 0 |
| 动作失败（校验或执行） | 422 + ActionResult，`reason` 非空 | `isError:true`，text 为 `"page_x failed (422 ...): <reason>\n<json>"` | 打印 ActionResult JSON 到 stdout，`reason` 到 stderr，退出非零 |
| 未知端点 `POST /page/nope` | 404 `{"error":"unknown page endpoint /page/nope"}` | 同上封装成 `isError:true`（不是 JSON-RPC `-32602`） | `page nope failed (404 Not Found): unknown page endpoint /page/nope`，退出非零 |
| MCP 未知非 `page_` 工具 | 不适用 | JSON-RPC 错误 `-32602`（`mcp.rs:429-431`） | 不适用 |
| 非法 JSON / 非对象 body | 422 + ActionResult（`action:"page"`，`reason="invalid JSON body: ..."` / `"request body must be a JSON object"`，`service.rs:1052-1066`） | 不可达（payload 由 serde 构造） | 不可达（payload 由 serde 构造） |
| 缺必填参数（如 click 无 locator） | 422 ActionResult | 同上封装成 `isError:true`，**不是** `-32602`（与 render/dom_query 缺参返回 `-32602` 不一致） | 422，非零退出 |
| navigate 命中 SSRF 守卫 | 422 ActionResult，`reason="BlockedBySSRF: ..."`（`service.rs:962-965`） | 同 422 封装 | 同 422 |

- 未知端点 404、非法 JSON 422 在 HTTP 层统一；MCP 与 CLI 是 HTTP 客户端，只能把 404/422 状态码折叠进文本或退出码。
- `GET /page/*` 落到通用 GET 路由，返回 404 `{"error":"Unknown fixture or endpoint"}`（`service.rs:882-887`），
  与 POST 未知端点的错误文案不同（状态码一致）。
- 服务层校验失败（缺 session、locator 非法）构造的 ActionResult 不带 `session_id`；
  worker 侧 `action timed out after 45s` 会带 `session_id`；worker 侧 `session ... not found` 又不带
  （`service.rs:929-930`、`worker/runtime.rs:690-702, 712-719`）。字段形状随失败发生位置漂移。

## 4. ElementRef 过期

当前代码里**没有带版本的 ElementRef 过期协议**：`ElementRef` 只有 `kind`/`target`/`rect` 三个字段
（`control/action.rs:82-87`），没有 `state_id` 或签发时间；`PageSnapshot.state_id`（`control/action.rs:123`）
也没有被任何动作校验。但自 PR #142（`4aff4e5`）起，快照会把 `eN` 打到元素的 `data-fastink-ref` 上
（`worker/js.rs`），`worker/page_ops.rs` 的 `ref_rect` 按标记解析：快照后元素被移除时返回
`ref eN is stale: element was removed; take a new snapshot`，不会静默命中下一个元素；只有没做过快照的
旧式调用仍回退到 `a[href], button` 的下标（`LEGACY_REFS_SELECTOR`）。因此：

- ref 格式非法：三入口都返回 422，`reason="invalid ref `x`: expected e1..eN"`（`control/action.rs:59`）。
- 快照后元素被移除：三入口都返回 422，`reason` 含 `stale`（见 `rust/docs/l2-stability-acceptance.md`）。
- ref 下标越界（无快照回退路径）：返回 422，`reason="ref `eN` does not exist on the page"`。
- 三入口在过期检测上一致（都走同一个 `/page/<op>` 实现）；错误码层面没有单独的「ref 过期」码，仍是 422。

## 5. 结论

- 动作集合、字段名、必填参数、成功返回结构：三入口一致。
- navigate 30s、动作 45s：三入口一致（统一在 worker 施加）；`open` 无 45s 上限、服务端 70s 兜底返回非 ActionResult。
- ElementRef 过期：无带版本协议；快照后的 ref 靠 `data-fastink-ref` 标记能报 `stale`，未快照的旧式下标调用仍可能静默错点；越界/格式错误三入口都是 422 且原因一致。
- 未知端点 404、非法 JSON 422：HTTP 层一致；MCP 把 `page_*` 的未知工具/缺参降级为 `isError` 文本而不是 JSON-RPC `-32602`。
