# 复杂动态网页兼容：SPA 路由、懒加载、虚拟列表与 wait_for

面向真实动态站点（SPA 路由、懒加载列表、虚拟列表）的页面控制增强。接口先定后实现，HTTP `/page/*`、MCP `page_*`、CLI `fastink-engine page` 三入口共用同一套实现（CLI 与 MCP 都走 `POST /page/<op>`）。

## 1. 等待条件 `wait_for`

任何动作成功后都可以附带 `wait_for`（在动作返回前必须满足），也可以单独调 `POST /page/wait`（MCP `page_wait`、CLI `page wait --wait-for`）。

条件对象（JSON）：

```json
{"kind": "selector", "selector": "#app", "state": "present"}
{"kind": "selector", "selector": ".spinner", "state": "absent"}
{"kind": "text", "text": "加载完成", "state": "present"}
{"kind": "network_idle", "idle_ms": 500}
{"kind": "js", "expression": "window.__ready === true"}
```

- `selector.state`：`present`（默认，别名 `appear`）/ `absent`（别名 `disappear`）/ `visible` / `hidden`。
- `text.state`：`present`（默认）/ `absent`。
- `network_idle.idle_ms`：最近 `idle_ms` 毫秒内没有在途请求且无新的请求活动（默认 500，范围 1–60000）。
- `js.expression`：按 `Boolean(expr)` 求值，为真即命中。

超时参数：请求体根上的 `timeout_ms`（默认 10000，范围 1–120000）。

失败分类沿用 L2 约定（`ActionResult.reason` 前缀 + `data.error_kind`）：

| 条件 | 超时分类 | 示例 reason |
| --- | --- | --- |
| selector/text 等待出现（present/visible） | `Missing` | `Missing: timed out after 300ms waiting for selector \`#late\` to be present` |
| selector/text 等待消失、network_idle、js | `TimeoutError` | `TimeoutError: timed out after 600ms waiting for network idle for 400ms` |

HTTP 仍返回 422 + `ok=false`，MCP `isError=true`，CLI 非零退出码。

CLI 简写（`--wait-for`）：`selector:#id`、`selector-gone:#id`、`selector-visible:#id`、`selector-hidden:#id`、`text:完成`、`text-gone:加载中`、`network-idle[:500]`、`js:window.ready === true`；也可以直接传 JSON 对象字符串。

## 2. SPA 路由感知

- `snapshot` 每次都读实时 `location.href` / DOM，不需要整页刷新：点击 `history.pushState` 链接后，下一次 `snapshot` 的 `data.url` 已是新路由，`data.aria` / `dom_hash` 是新视图。
- `snapshot.data.route`：`{"url", "previous_url", "changed", "history_length"}`。当 URL 与上一次记录的路由不同（pushState/replaceState/popstate）时 `changed=true`，并把新路由记入控制层导航历史。
- `navigate` 回包 `data.url` 是请求 URL，`data.current_url` 是加载完成并执行过页面脚本后的实际 URL；直接导航到 SPA 路由 URL（服务端回落到同一个壳）同样反映新路由。

## 3. 滚动：元素可见 / 滚到底等新内容 / 虚拟列表

`POST /page/scroll`（MCP `page_scroll`、CLI `page scroll`）三种模式，恰好选一种：

| 模式 | 请求 | 行为 |
| --- | --- | --- |
| 滚轮 | `{"delta_px": 600}` | 原有的人化滚轮滚动 |
| 滚到元素可见 | `{"locator": {"selector": "#row-50"}, "block": "center"}` | `scrollIntoView({block})`，回包 `data.mode="into_view"`、`in_viewport`、`rect`、`scroll_y`、`scroll_height` |
| 滚到底等新内容 | `{"to_bottom": true, "max_steps": 10, "timeout_ms": 10000}` | 反复滚到文档底部并等网络空闲；高度稳定再确认一次才停，受 `max_steps`（默认 10，上限 100）与总超时（默认 10000ms，上限 120000ms）限制 |

`to_bottom` 回包 `data`：`mode="to_bottom"`、`steps`、`max_steps`、`timeout_ms`、`height_before`、`height_after`、`scroll_y`、`reached_bottom`、`cancelled`、`item_count`。最多比固定上限多滚一次确认。滚不到底时仍返回 `ok=true` 并给出 `reached_bottom=false`（已达到次数/时间上限）；元素定位不到时返回 `Missing`。

`snapshot.data.items[]` 返回当前已渲染列表项：最大的列表容器（`role=list` / `role=listbox` / `ul` / `ol`）的直接子元素，每项 `{index, tag, id, text, visible}`；有 `data-index` 时 `index` 取它，否则用位置序号。虚拟列表只挂载当前窗口，`items` 就只报当前窗口；滚到底后能读到末项。

## 4. 三入口

```
POST /page/wait        {"session_id":"..","wait_for":{...},"timeout_ms":5000}
POST /page/navigate    {"session_id":"..","url":"..","wait_for":{...},"timeout_ms":5000}
POST /page/scroll      {"session_id":"..","to_bottom":true,"max_steps":10,"timeout_ms":5000}
                       {"session_id":"..","locator":{"selector":"#row-99"},"block":"center"}

fastink-engine page wait --session p-1 --wait-for 'text:登录成功' --timeout-ms 5000
fastink-engine page navigate --session p-1 --url http://127.0.0.1:9/spa --wait-for 'selector:#to-about'
fastink-engine page scroll --session p-1 --to-bottom --max-steps 5 --timeout-ms 5000
fastink-engine page scroll --session p-1 --selector '#row-99' --block center

MCP: page_wait / page_navigate.wait_for / page_scroll.{locator,to_bottom,max_steps,timeout_ms}
```

## 5. 测试

- 单测：`control/wait.rs`（四种条件 JSON/简写解析、校验、失败分类）、`control/action.rs`（滚动三模式互斥、wait 请求线格式）、`main.rs`（CLI 参数到 HTTP payload）。
- 真引擎端到端：`rust/tests/dynamic_pages.rs`，本地 127.0.0.1 fixture 服务 + `OBSCURA_SSRF_ALLOWLIST=127.0.0.1,::1`：
  - `d01`：SPA pushState 两次切换 + popstate 回退 + 直接 navigate 路由 URL，`snapshot` 反映新 URL/新元素/`route.changed`，`navigate --wait-for` 命中；
  - `d02`：懒加载列表滚两次后 item 数量 3 → 9，`scroll --to-bottom` 等完剩余批次并停在 9 项；
  - `d03`：selector 出现/消失、text 出现、js 为真、network_idle 命中及各超时，校验 `Missing` / `TimeoutError` 分类；
  - `d04`：虚拟列表刚开始只有顶部窗口，`scroll --to-bottom` 后 `snapshot.data.items` 有 `Row 99`（`index=99`）；
  - `d05`：`scroll` 定位到元素可见、缺元素报 `Missing`，以及 CLI `scroll --to-bottom` / `navigate --wait-for` / `wait --wait-for` 与 MCP `page_wait` / `page_scroll` 入口。
