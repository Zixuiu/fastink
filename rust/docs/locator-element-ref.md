# 统一元素定位与 ElementRef 生命周期

> **状态（main `d50ab22`，2027-01-02）**：本层目前只在 `browser-core` 库与测试里提供，**尚未接入**
> HTTP `/page/*`、MCP `page_*`、CLI `page` 所在的 `rust/src/control*` 与 `worker/page_ops.rs`
> （`rust/src/main.rs` 里 `mod locator_live` 只在 `#[cfg(test)]` 下编译）。三个控制入口仍使用
> 无版本的下标 ref 与单通道三选一定位，现状见 [docs/page-control-entry-consistency.md](../../docs/page-control-entry-consistency.md)。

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

## 与 BrowserPage 控制层（PR #131 / CAPY-437）的当前差异

主干 `rust/src/control/action.rs` 的 `Locator` 目前是「三选一」单通道（selector / ref / x,y），
其中 `ref` 是每次调用时 `a[href], button` 列表的下标（`e1..eN`），没有版本或文档标识，
页面导航/大改后同一个 `e1` 会静默指向新元素；也没有 Role / XPath / 文本 / 优先级链。
本层补上的正是这部分：

- 带版本与文档标识的 `ElementRef`（`ref_id/token/document_id/dom_version/session_id/page_id`）与
  `RefRegistry`/`LiveRefDom` 过期校验；
- `TargetQuery` 多通道按 ElementRef → CSS → Role/Text → XPath → 坐标 的固定优先级解析，
  歧义策略、超时、错误码；
- XPath 与 ARIA Role/无障碍名称定位（活页 JS + 静态 Rust 各一套同规则实现）。

计划接入方式（**尚未实现**，当前 `/page/snapshot` 仍返回无版本的 `e1..eN` 列表）：`/page/snapshot`
返回 `LiveRefDom::snapshot()` 的 `ElementRef` 列表，`click`/`fill` 等把 `Locator.ref_id` 交给
`locate_target(&LiveRefDom, &TargetQuery, Some(registry))`；`navigate` 后调用
`LiveRefDom::on_navigation()`；旧的 `e1..eN` 客户端仍可用 `TargetQuery::element_ref("e1")`。
本分支未改 437 的 `rust/src/control*` 与 `worker/page_ops.rs`，接入需要后续单独 PR。

## 依赖

新增 `tokio = "1"`（仅 `time` feature，仓库已有同一 crate）到 `browser-core` 用于超时轮询；
无新 crate、无外部运行时。

## 测试

- `cargo test -p browser-core`：XPath 子集、ARIA 角色/名称（静态）、ref 注册表生命周期、
  优先级链、歧义、超时、`LiveRefDom`（canned 评估器）。
- `cargo test -p fastink-engine locator_live`：真引擎（Obscura）对本地 fixture 页面跑
  Role/Name、XPath、CSS 回退、歧义、超时、迟到元素、ref 解析、导航过期、80 节点变更过期、元素移除过期。
