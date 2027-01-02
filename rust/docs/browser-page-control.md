# BrowserPage 控制层（Rust）

交互式页面控制面：服务端的 `BrowserPage` trait + worker 侧真 CDP 动作、HTTP `/page/*`
会话端点、MCP `page_*` 十二个工具（含 cookie 与会话登录态）。既有 `/render` 契约完全没动。

## 组成

| 层 | 文件 | 内容 |
| --- | --- | --- |
| 类型 / trait | `rust/src/control/action.rs` | `Locator`（selector / ref / x,y 三路）、`ElementRef`、`PageState`、`StateDigest` / `StateChange`、`ActionResult`、`PageRequest`、`BrowserPage` trait、`decode_reply` |
| worker 动作 | `rust/src/worker/page_ops.rs` | 8 个真 CDP 动作：`navigate`、`snapshot`、`click`、`fill`、`type_text`、`press_key`、`scroll`、`screenshot` |
| worker 会话表 | `rust/src/worker/runtime.rs` | `Runtime::page_op`：`open` 占一个 worker 槽位；会话在 `close` 时释放槽位并关 page/context |
| 传输 | `rust/src/browser.rs`、`rust/src/worker/mod.rs` | 新增 worker 目标 `kind: "page"`（`session` + `PageRequest` flatten），复用现有 worker 子进程标准输入输出 |
| HTTP | `rust/src/service.rs` | `POST /page/<op>`（open / navigate / snapshot / click / fill / type_text / press_key / scroll / screenshot / close / tab），也接受 `POST /page` + body 里的 `op`；动作可带 `tab_id` |
| MCP | `rust/src/mcp.rs` | `page_open`、`page_navigate`、`page_snapshot`、`page_click`、`page_fill`、`page_type_text`、`page_press_key`、`page_scroll`、`page_screenshot`、`page_cookies`、`page_state`、`page_tab`、`page_close`（与 `render`、`dom_query` 并存） |
| CLI | `rust/src/main.rs` | `fastink-engine page <op>`，参数 `--session/--tab-id/--op/--url/--selector/--ref/--x/--y/--text/--key/--delta-px/--full-page/--endpoint/--json`，同样走 `POST /page/<op>` |
| 多标签页 | `rust/src/worker/runtime.rs` | 一个 page session 持有一个 browser context + 多个 tab（各自独立 CDP page），同一 session 内的动作在 session 锁下串行；关闭 session 会关掉所有 tab 并归还槽位 |
| cookie / 登录态 | `rust/src/worker/page_cookies.rs`、`rust/src/control/session_store.rs` | `cookies`（get/set/clear）与 `state`（save/load/clear），会话隔离 cookie jar + cookie/localStorage 存档，详见 [cookie-state-persistence.md](cookie-state-persistence.md) |

三个入口共用同一套实现：CLI 与 MCP 都通过 `mcp::post_page` 打到服务的 `/page/<op>`，服务端 `Service` 实现 `BrowserPage` trait，最终由 worker 的 `Runtime::page_op` 在真 CDP 页面上执行；不存在各写一套的分叉。三入口的逐项一致性（字段、超时、错误码）核对见 [docs/page-control-entry-consistency.md](../../docs/page-control-entry-consistency.md)。

## 各动作的真实原语

- **navigate**：`Page.goto`（`Page.navigate` + 网络/DOM 就绪等待），返回 HTTP 状态、最终 URL、body 字节数。
- **snapshot**：`Runtime.evaluate` 取 url/title/readyState/outerHTML/正文长度，`Accessibility.getFullAXTree`
  生成 aria 文本，`refs()` 给 e1..eN，DOM 用 sha256 做 `dom_hash`；`data.page_state` 复用
  `control::state::PageState`（视口/文档尺寸、滚动位置、console 错误数、在途请求数）。
- **click**：locator 三路解析——CSS 走 `DOM.getDocument` + `DOM.querySelector` 校验节点存在，
  ref 按快照打到元素上的 `data-fastink-ref` 标记解析（快照后元素被移除报 `stale`；没做过快照的
  旧式调用回退到 `a[href], button` 下标），坐标直接用 x/y；解析出矩形后调
  `Page.human_click`（Fitts 贝塞尔移动 + 按键停顿）。内联元素（如 `<a>`）在引擎布局里
  `getBoundingClientRect` 可能给 0×0，此时回退到 `Range.getBoundingClientRect()` 取文本节点围框。
- **fill**：解析元素 → JS 聚焦并选中已有内容 → 真点击聚焦 → 清选 → `human_type` 逐字符真键事件
  → 读回字段值，和传入文本不一致就返回 `ok=false`（不假装成功）。
- **type_text**：先确认 `document.activeElement` 可编辑，否则失败；再用 `human_type`。
- **press_key**：`Input.dispatchKeyEvent` keyDown/keyUp，支持 Enter/Tab/Escape/方向键/PageUp 等命名键
  和 `Control+a` 这类修饰键组合。
- **scroll**：前后各取一次 `scrollY / scrollHeight / innerHeight`，`Page.human_scroll` 真滚轮事件，
  没挪动就返回 `ok=false`（附带 `at_bottom` 等信息）。
- **screenshot**：`Page.captureScreenshot`（PNG，`full_page` 时 `captureBeyondViewport`），解码后校验
  PNG 魔数、宽高非零，返回 `png_base64 / bytes / width / height`。

## ActionResult

所有 HTTP 动作都返回同一个 JSON：

```json
{
  "ok": true,
  "action": "click",
  "session_id": "p-1234-1",
  "state_change": {
    "changed": true,
    "url_changed": false,
    "dom_changed": true,
    "title_changed": false,
    "before": {"url": "...", "title": "...", "ready_state": "complete", "dom_hash": "..."},
    "after": {"url": "...", "title": "...", "ready_state": "complete", "dom_hash": "..."}
  },
  "data": {"element": {"kind": "selector", "target": "#btn", "rect": {"x": 8, "y": 52, "width": 70, "height": 21}}}
}
```

失败时 `ok=false` 且 `reason` 必非空，HTTP 状态码为 422（未知端点 404、JSON 非法 422）。
MCP 侧 `isError` 跟着 `ok` 走。

## HTTP 端点

```
POST /page/open        {}
  -> {"ok":true,"session_id":"p-1234-1","action":"open",...}
POST /page/navigate    {"session_id":"..","url":"https://.."}
POST /page/snapshot    {"session_id":".."}
POST /page/click       {"session_id":"..","locator":{"selector":"#btn"}}
                       locator 也可以 {"ref":"e2"} 或 {"x":120,"y":90}
POST /page/fill        {"session_id":"..","locator":{"selector":"#name"},"text":"Rust"}
POST /page/type_text   {"session_id":"..","text":"abc"}
POST /page/press_key   {"session_id":"..","key":"Enter"}   （或 "Control+a"）
POST /page/scroll      {"session_id":"..","delta_px":600}
POST /page/screenshot  {"session_id":"..","full_page":false}
POST /page/cookies     {"session_id":"..","action":"get"|"set"|"clear", ...}
POST /page/state       {"session_id":"..","action":"save"|"load"|"clear","name":".."}
POST /page/tab         {"session_id":"..","action":"list"|"new"|"switch"|"close","tab_id":"..","url":".."}
POST /page/close       {"session_id":".."}
```

## 多标签页

一个 page session 里可以开多个标签页，全部共用同一个 browser context（cookie jar），各自是独立的 CDP page。

- `POST /page/tab`：
  - `{"session_id":"..","action":"list"}` → `data`: `{"tabs":[{"tab_id","url","title","active"}],"active_tab_id":"..","count":N}`。
  - `{"session_id":"..","action":"new","url":"http://.."}` → 新建标签并设为活动标签；`url` 可选，带 url 时会立刻导航（导航失败返回 `code=tab_navigate_failed`，`data.tab_id` 仍在）。
  - `{"session_id":"..","action":"switch","tab_id":"t-.."}` → 切换活动标签。
  - `{"session_id":"..","action":"close","tab_id":"t-.."}` → 关闭该标签并回收它的 page；关闭的是活动标签时，活动标签落到相邻标签。
- `POST /page/open` 的 `data` 里带首个标签的 `tab_id` / `active_tab_id`。
- 动作端点（navigate / snapshot / click / fill / type_text / press_key / scroll / screenshot / cookies / state）都接受可选的 `tab_id`：不传就作用在活动标签上，传了就只作用在指定标签（不会改活动标签），返回的 `data.tab_id` 标明实际作用的标签。
- 错误码（`ActionResult.code`，HTTP 仍为 422）：
  - `tab_closed`：目标标签已经被关掉；
  - `tab_last_open`：不能关掉最后一个标签；
  - `tab_not_found`：该 session 里没有这个标签（跨 session 的标签 id 也会落到这里）；
  - `tab_id_required`：`switch` / `close` 没给 `tab_id`；
  - `invalid_tab_action`：`action` 不是 list/new/switch/close；
  - `tab_navigate_failed`：`new` 带 url 但导航失败。
- 隔离与回收：同 session 的请求在 session 锁下串行，不同 session 各自独立的标签表与 context；`POST /page/close` 会关掉该 session 所有标签、关 context 并归还 worker 槽位。

`cookies` 与 `state` 的字段、存储路径与安全边界见 [cookie-state-persistence.md](cookie-state-persistence.md)。

`locator` 必须且只能是三路之一；混用、缺字段、ref 不是 `e<数字>` 都会直接被拒。
`navigate` 与 `/render` 共用 SSRF 守卫：私网/元数据地址不在 `OBSCURA_SSRF_ALLOWLIST` 里会被
直接拒绝（`BlockedBySSRF`），请求不会进 worker。

## 依赖

没有新增 crate：复用 `base64`、`sha2`、`serde_json`、`url`、`axum`；`reqwest` 从已有依赖上打开
`json` feature（同一版本，不引入新 crate）。

## CLI

```
fastink-engine page open -e http://127.0.0.1:8793
fastink-engine page navigate --session p-1-1 --url http://127.0.0.1:9000/ --json
fastink-engine page snapshot --session p-1-1 --json
fastink-engine page fill --session p-1-1 --selector '#name' --text Rust
fastink-engine page click --session p-1-1 --selector '#btn'
fastink-engine page type_text --session p-1-1 --text abc
fastink-engine page press_key --session p-1-1 --key Enter
fastink-engine page scroll --session p-1-1 --delta-px 600
fastink-engine page screenshot --session p-1-1 --full-page
fastink-engine page tab --op list --session p-1-1
fastink-engine page tab --op new --session p-1-1 --url http://127.0.0.1:9000/
fastink-engine page tab --op switch --session p-1-1 --tab-id t-1-2
fastink-engine page tab --op close --session p-1-1 --tab-id t-1-2
fastink-engine page snapshot --session p-1-1 --tab-id t-1-2
fastink-engine page close --session p-1-1
```

动作失败（HTTP 非 200 或 `ok=false`）时进程返回非零退出码并把 `reason` 打到 stderr。

## 测试

- 单测：`control/{mod,action}.rs`（locator 三路与拒绝、PageRequest 线格式、StateChange、decode_reply）、
  `worker/page_ops.rs`（命名键/单字符键解析、DOM 哈希、ref/selector 定位脚本）、
  `mcp.rs`（14 个工具与参数 schema：`render`、`dom_query` + 12 个 `page_*`）、`service.rs`（/page 错误分支永不当成功）。
- 真引擎端到端测试：`rust/tests/page_control.rs`，用 `FASTINK_TEST_ENGINE`（或本机
  `/root/obscura/target/release-dist/obscura` 等路径）起 `fastink-engine --engine-executable <obscura>`，
  对本地 fixture HTTP 服务跑 16 个用例（e01–e16）：打开测试页、snapshot、定位（selector/ref/缺元素）、
  fill、type_text（含无焦点失败）、press_key Enter 提交表单、click 改 DOM、scroll 到底、screenshot PNG、
  多页面隔离、多 Session 隔离、关闭与槽位回收、超时与错误（30s 真超时 + 422/404）、连续操作稳定性、
  3 路并发会话正确性、CLI 与 MCP 入口调用同一 `/page` 核心。没有引擎二进制时测试显式打印 skipped，
  不伪造通过。已知：`e03_locate_input_by_selector_and_ref` 依赖 `ref: "e1"`（无快照时回退到首个
  `a[href]` 内联链接），2027-01-02 临时机实测仍因该链接布局盒 0×0 报 `zero-size box` 失败（15/16）。
  另一套真引擎验收在 `rust/src/control/acceptance.rs`（`--ignored`），覆盖八动作、stale ref、隔离、
  回收、PSS 与并发，见 [l2-stability-acceptance.md](l2-stability-acceptance.md)。
