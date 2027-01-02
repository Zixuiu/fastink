# Browser core 类型层与 DOM 元素定位

`rust/browser-core` 是浏览器控制层的公共类型与契约，`fastink-engine` 的
`/dom/query`、`dom` 子命令与 MCP `dom_query` 工具都建立在它之上。

## 核心类型

- `LocatorQuery`（serde 标签 `kind`）：`css {selector, all}`、`id {id}`、
  `text {text, exact, tag}`、`point {x, y}`、`box {selector}`、`xpath {expression, all}`、
  `role {role, name, exact}`、`ref {ref_id}`（按元素上的 `data-fastink-ref` 属性匹配）。
- `DomElement`：`tag / id / classes / text / rect / attributes`。
- `Rect {x, y, width, height}`：`center()`、`contains()`、`is_empty()`。
- `PageState`：`url / title / ready_state / viewport / element_count`。
- `DomError`：`InvalidQuery / InvalidSelector / ElementNotFound / Ambiguous /
  StaleElementRef / Timeout / Unsupported / Backend / Source`，`kind()` 给 HTTP / MCP
  用的稳定错误码（`ambiguous_locator`、`stale_element_ref` 等）。
- 多通道定位与带版本的 `ElementRef` 生命周期见
  [locator-element-ref.md](locator-element-ref.md)（已接入 `/page/*`、MCP `page_*` 与 CLI `page`）。

## 八个核心 trait

| trait | 职责 |
| --- | --- |
| `BrowserBackend` | 进程级入口：`navigate(url)`、`shutdown()` |
| `PageController` | 单页驱动：`goto`、`evaluate`、`state` |
| `ElementLocator` | `locate` / `locate_one` / `bounding_box` |
| `ActionExecutor` | `click`、`type_text`、`scroll_by` |
| `StateObserver` | `observe`、`wait_for` |
| `ActionVerifier` | 按 `Expectation` 校验动作结果 |
| `SessionStore` | 会话记录 `load` / `save` / `remove` |
| `TaskScheduler` | 任务 `submit` / `cancel` / `status` |

## DOM 定位实现

- `StaticDom`：纯 Rust（`scraper`）解析 HTML 字符串，支持 `css` / `id` /
  `text` / `xpath`（纯 Rust 子集）/ `role`（隐式角色 + 无障碍名称）/ `ref`；
  `point`、`box` 需要排版，返回 `DomError::Unsupported`。
- `LiveDom<E: JsEvaluator>`：在已渲染页面里执行脚本，`css` 用
  `querySelector(All)`、`id` 用 `getElementById`、`text` 扫描元素文本（取最内层
  命中）、`xpath` 用 `document.evaluate`、`role` 走页面内 ARIA 角色/无障碍名称脚本、
  `ref` 按 `data-fastink-ref` 属性匹配、`point` 用 `elementFromPoint`（会下钻开放的
  shadow root）、`box` 用 `getBoundingClientRect`。

## 挂载

- `POST /dom/query`，请求体：
  `{"url"|"html": "...", "query": {...}, "backend"?: "static"|"live"}`，
  响应 `{"ok": true, "backend": "...", "count": n, "elements": [...]}`。
  `backend` 默认 `static`（拉取 HTML 或解析内联 HTML）；`live` 走 worker 渲染页。
- `fastink-engine dom <url> --selector h1 [--json]`，可选
  `--selector-all / --id / --text [--exact] [--tag] / --xpath / --role [--name] [--exact] / --ref /
  --point x,y / --box <css>` 与 `--html <markup>`、`--backend static|live`。
- MCP 工具 `dom_query`（`url` + `query` + 可选 `backend`）。
- `xpath` / `role` / `ref` 三种查询在 HTTP `POST /dom/query`、MCP `dom_query` 与 CLI `dom`
  （`--xpath / --role [--name] [--exact] / --ref`）三处都可用，MCP 工具描述已同步。
