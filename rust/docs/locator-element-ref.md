# 统一元素定位与 ElementRef 生命周期

> **状态（main，2027-01-02）**：本层已接入生产路径：HTTP `/page/*`、MCP `page_*`、CLI `page`
> 都经 `worker/page_ops.rs` 的 `LiveRefDom<PageEvaluator>` + `locate_target` 解析定位器，
> `RefRegistry` 按 session/page/document/dom_version 校验 ref。旧的单通道写法继续可用。

`browser-core` 提供统一元素定位器与带版本的元素引用（纯 Rust，无 Python/Node/Playwright）。
页面内 JS 只用来执行页面自身的 DOM 查询（`document.evaluate` / `querySelector` / `MutationObserver`），
控制逻辑全部在 Rust。

## 定位优先级

一个目标（`TargetQuery`）可以同时给出多路通道，按固定顺序尝试：

| 顺序 | 通道 | 说明 |
| --- | --- | --- |
| 1 | `ElementRef` | 快照发的带版本引用（`e3#d1v2`）。过期直接报错，**不会**回退到其它通道 |
| 2 | CSS | `querySelector` / `querySelectorAll` |
| 3 | Role | ARIA 角色 + 可选无障碍名称（`role=button name="Submit order"`） |
| 4 | Text | 文本匹配（可限 tag、可精确） |
| 5 | XPath | 活页走 `document.evaluate`；静态 DOM 走纯 Rust 子集 |
| 6 | 坐标 | `elementFromPoint` |

前一路通道没找到（空结果）时继续尝试下一路；通道本身非法或后端报错立即返回。
Role 的隐式角色映射（`a[href]`→link、`input[type=checkbox]`→checkbox、`select`→combobox/listbox、
`h1..h6`→heading 等）与无障碍名称（`aria-labelledby` → `aria-label` → `label[for]` → 包裹 `<label>` →
`placeholder`/`alt`/`title`/button `value` → 文本）在活页 JS 与静态 DOM 的 Rust 实现中各有一份，
规则一致。

静态 DOM 的 XPath 子集支持：`/a/b` 与 `//a/b` 步进、`*` 与标签名、`[@attr]`、`[@attr='v']`、
`contains(@attr,'v')`、`text()='v'`、`contains(text(),'v')`、`not(...)`、`[n]`、`[last()]`。

## 歧义、超时与错误码

| 情况 | 错误码（`DomError::kind()`） | 行为 |
| --- | --- | --- |
| 多元素匹配，默认策略 `ambiguity = error` | `ambiguous_locator` | 返回 `{ query, count }` |
| 多元素匹配，`ambiguity = first` | 成功 | 取文档顺序第一个，`Located.matched` 给出匹配数，`ambiguous=true`，`note` 写明“命中 N 个，取第一个” |
| `timeout_ms = 0` 且没找到 | `element_not_found` | 单次尝试 |
| `timeout_ms > 0` 轮询到截止仍没找到 | `timeout` | 返回 `{ query, timeout_ms }` |
| 过期 / 跨域 / 已移除的 ref | `stale_element_ref` | 返回 `{ ref_id, reason }`，reason 写明 unknown / 跨 session/page / 导航 / DOM 大改 / 元素被移除 |
| 非法查询、非法选择器 | `invalid_query` / `invalid_selector` | — |

轮询间隔 `poll_ms` 默认 50ms。

## ElementRef 生命周期

`RefRegistry` 为单个 (session, page) 发 ref；每次快照生成 `e1..eN`，并附带

- `token = e{n}#d{document_id}v{dom_version}`（写进元素的 `data-fastink-ref` 属性）
- `session_id` / `page_id`
- `document_id`（每次导航 +1）
- `dom_version`（每次快照 +1；大 DOM 变更 +1）

过期判定规则（任一命中即返回 `stale_element_ref`，不静默重定位）：

1. **跨 Session / 跨 Page**：ref 的 `session_id`/`page_id` 与当前注册表不一致 → `CrossScope`。
2. **导航**：`document_id` 变了；活页上 `<html data-fastink-doc>` 的文档令牌与当前不一致 → `StaleDocument`。
3. **新快照或 DOM 大改**：`dom_version` 变了；活页的 MutationObserver 累计变更节点数
   ≥ `max(32, 30% × 文档节点数)` → `ElementGone`（reason 带 “DOM changed significantly”）。
4. **元素被移除**：元素不再带该 ref 令牌 / 从文档脱离 → `ElementGone`。
5. **未知 ref**：从未发过（或已被清理）→ `Unknown`。

活页侧 `LiveRefDom<E>` 提供 `snapshot(selector)`、`resolve_ref(id)`、`on_navigation()`、
`mark_dom_changed()`，并实现 `ElementLocator`，可直接交给 `locate_target` 做优先级链解析。

## 接入方式（已接线）

- `rust/src/control/action.rs` 的 `Locator` 现在接受多路通道：`ref`/`element_ref`、`selector`/`css`、
  `role` + `name`、`text` + `tag`、`xpath`、`x`/`y`，可选 `ambiguity`（`error` 默认 / `first`）与
  `timeout_ms`；`Locator::target_query()` 把它们交给 `browser_core::TargetQuery`，按
  **ElementRef → CSS → Role → Text → XPath → 坐标** 的顺序解析（`browser_core::locate_target`）。
  混用通道时前一路命中即停止；`ref` 过期直接返回 `stale_element_ref`，不会回退到 CSS。
- `rust/src/worker/runtime.rs` 的每个 `PageSession` 持有一份 `LiveRefDom<PageEvaluator>`。`/page/snapshot`
  调用 `LiveRefDom::snapshot()`，在 `data-fastink-ref` 上写入带版本的 token，并把 `refs` 以
  `e1..eN` 为键的对象返回（值为完整 `browser_core::ElementRef`：`ref_id/token/session_id/page_id/
  document_id/dom_version/tag/element_id/text`）；`navigate` 成功后调用 `on_navigation()`；
  `click`/`fill` 通过 `locate_target(&LiveRefDom, &TargetQuery, Some(registry))` 解析。
- 三个入口字段统一：HTTP `POST /page/click|fill` 与 MCP `page_click`/`page_fill` 都同时接受嵌套
  `locator: {...}` 和扁平字段（`selector`/`ref`/`role`/`name`/`text`/`xpath`/`x`/`y` 等）；CLI
  `page click|fill` 的 `--selector/--ref/--role/--name/--match-text/--xpath/--x/--y` 构造同一个嵌套
  `locator`。`fill` 的顶层 `text` 始终是输入值，文本定位通道需放在 `locator.text`（CLI 用 `--match-text`）。
- 过期 / 未知 / 跨 session-page / 导航 / DOM 大改 / 元素被移除的 ref 在 `/page/*` 返回 HTTP 422，
  `ActionResult.kind = "stale_element_ref"`，`reason` 为 `RefRegistry`/`LiveRefDom` 给出的原因文本；
  MCP 与 CLI 在错误文本里带出同一个 `stale_element_ref` 码。
- 旧客户端不取快照直接传 `ref: "e1"` 时，首次会按当前 DOM 补发一次快照 ref 以保持兼容；一旦
  快照过，旧 ref 在导航或大 DOM 变更后按上述规则过期报错。
- `/dom/query` 的 `xpath` / `role` / `ref` 三种查询同时可用：HTTP JSON、MCP `dom_query`，
  以及 CLI `dom --xpath / --role [--name] [--exact] / --ref`。`ref` 查询按 `data-fastink-ref`
  属性匹配（与服务页快照写入的属性一致）。

## 依赖

新增 `tokio = "1"`（仅 `time` feature，仓库已有同一 crate）到 `browser-core` 用于超时轮询；
无新 crate、无外部运行时。

## 测试

- `cargo test -p browser-core`：XPath 子集、ARIA 角色/名称（静态）、ref 注册表生命周期、
  优先级链、歧义、超时、`LiveRefDom`（canned 评估器）。
- `cargo test -p fastink-engine locator_live`：真引擎（Obscura）对本地 fixture 页面跑
  Role/Name、XPath、CSS 回退、歧义、超时、迟到元素、ref 解析、导航过期、80 节点变更过期、元素移除过期。
- `cargo test --test page_control`（真引擎 fixture）：`e17` 优先级链（ref 优先于 CSS、XPath 与 Role 命中、
  扁平写法）、`e18` DOM 变化后旧 ref 在 HTTP / MCP / CLI 三个入口都报 `stale_element_ref`、
  `e19` CLI `dom` 与 MCP `dom_query` 的 `xpath` / `role` / `ref` 查询。
