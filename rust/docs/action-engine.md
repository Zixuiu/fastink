# 事件派发 + 动作引擎 + 校验与恢复

`rust/src/agent/` 是 FastInk 的页面操控层：事件派发（CDP Input 域）、动作引擎（13 个动作）、动作校验（轮询）和错误恢复（重试 / 重新定位 / 滚动到可见 / DOM 退化路径）。全部 Rust 实现，不经过 Python / Node / Playwright。

## 模块

| 文件 | 职责 |
| --- | --- |
| `agent/input.rs` | `EventDispatcher`：鼠标（移动 / 按下 / 抬起 / 点击 / 双击 / 右键 / 滚轮）、键盘（单键 / 组合键 / 逐字符输入 / `Input.insertText`），走 `Input.dispatchMouseEvent` / `Input.dispatchKeyEvent` / `Input.insertText` |
| `agent/locator.rs` | `Locator`：selector、ref（`e1`…，按 `a[href], button, input, select, textarea, [role=button], [role=link]` 顺序）、坐标 `{x, y}` 三路定位；`resolve` 返回元素矩形中心、可见 / 可点（命中测试）/ 可用 / 聚焦 / 文本 / 值 / 勾选状态 |
| `agent/action.rs` | `ActionEngine`：`click` / `double_click` / `right_click` / `hover` / `fill` / `type` / `press` / `submit` / `select` / `scroll` / `focus` / `wait` / `assert` |
| `agent/verify.rs` | `Verifier`：动作后校验，40ms 轮询直到条件成立或超时 |
| `agent/recovery.rs` | `RecoveryPolicy` / `locate`：缺失重试、导航中等待 `document.readyState`、被遮挡或隐藏时 `scrollIntoView` 后重新定位、禁用态重试、遮挡不解决时退化到 DOM 点击 |

`Locator` 是接口最小版：等共享 ElementLocator 落地后只替换 `locator::resolve` 的实现，动作层不需要改。

## 动作 JSON

动作是一组 `{"action": "...", ...}` 步骤。元素动作都接受 `locator`（字符串 selector、`{"ref":"e1"}`、`{"x":10,"y":20}`）、`timeout_ms` 和 `verify`（动作后校验）。

```json
[
  {"action": "fill", "locator": "#q", "value": "hello world",
   "verify": {"selector": "#q", "value": "hello world"}},
  {"action": "select", "locator": "#sel", "value": "b",
   "verify": {"selector": "#picked", "text_equals": "b"}},
  {"action": "click", "locator": "#inc",
   "verify": {"selector": "#out", "text_equals": "1"}},
  {"action": "type", "locator": "#name", "text": "ada", "clear": true},
  {"action": "press", "key": "Control+a"},
  {"action": "submit", "locator": "#go",
   "verify": {"url_contains": "/done"}},
  {"action": "scroll", "delta_y": 600, "verify": {"scroll_changed": true}},
  {"action": "focus", "locator": "#focusable"},
  {"action": "wait", "selector": "#late"},
  {"action": "assert", "check": {"selector": "#out", "text": "done"}}
]
```

动作细节：

- `click` / `double_click` / `right_click` / `hover`：定位到元素中心后发 CDP 鼠标序列；双击用 `clickCount` 1→2，右键用 `button: "right"`（`buttons: 2`）。`locator` 为坐标时跳过元素查找。
- `fill`：用原生 value setter 写入并触发 `input` / `change`，写完立即核对值。
- `type`：焦点元素逐字符发 `keyDown` / `keyUp`；给了 `locator` 会先点击聚焦，`clear` 会全选后 `Delete`。没有 `locator` 时打到当前焦点。
- `press`：单键或组合键（`Control+a`、`Shift+Tab`，修饰键位掩码 Alt=1 / Ctrl=2 / Meta=4 / Shift=8）。
- `submit`：`form.requestSubmit()`；不在表单里时按按钮点击，仍无表单则退化按 Enter。
- `select`：按 `option.value` 或选项文本匹配后写 `value` 并触发 `input` / `change`；找不到选项直接报错。
- `scroll`：滚轮事件（视口中心或指定元素中心），位置没变时退化 `window.scrollBy`。
- `focus`：`el.focus()`，确认 `document.activeElement`。
- `wait`：`ms` 定时或等 `locator` / `selector` 出现（走恢复循环）。
- `assert`：直接跑校验，不通过即失败。

## 校验（verify / assert）

`Check` 的每个给定字段都必须成立，任一字段都可以单独用：

- 页面级：`url_contains`、`url_equals`、`title_contains`、`dom_changed`、`scroll_changed`（后两项对比动作前基线：URL / 标题 / 滚动位置 / DOM 签名）。
- 元素级（`selector` 可选，默认 `body`）：`text`（包含）、`text_equals`、`value`、`value_contains`、`visible`、`enabled`、`checked`、`focused`；`hidden` 指定必须不可见或不存在（单独一个 selector）。
- `timeout_ms` 覆盖默认校验超时（动作校验 3s）。

失败时返回最后一次轮询的具体原因和耗时，例如 `#out text "0" is not "1"`。

## 恢复策略

`RecoveryPolicy` 默认值：`max_attempts = 3`、`retry_delay = 120ms`、`scroll_into_view = true`、`wait_navigation = true`（最多等 3s `readyState` 离开 `loading`）、`dom_fallback = true`。

| 情况 | 处理 |
| --- | --- |
| 元素缺失 | 每 120ms 重新定位，直到动作超时；超时报 `Missing` |
| 导航中 | 先等 `document.readyState` 不是 `loading` 再定位 |
| 元素不可见 / 被遮挡 | `scrollIntoView({block:'center'})` 后立即重新定位，最多 3 轮 |
| 元素在视口外 | 普通路径下也先滚到可见再发鼠标事件 |
| 元素禁用 | 等待重试，直到超时（`Disabled`） |
| 遮挡解决不了 / 输入通道失败 | `click` 退化到 DOM `el.click()`（记录 `dom_fallback` 步骤）；`scroll` 轮子无效时退化 `window.scrollBy` |
| 校验失败 | 返回 `Verification` 错误，带轮询次数、耗时、最后原因 |

每个动作结果 `ActionOutcome` 带 `attempts`、`elapsed_ms`、`recovered`（恢复步骤列表）、`verified`、`detail`。

## worker 入口

worker 的 `TargetSpec` 新增 `kind: "actions"`：

```json
{"id": 1, "target": {"kind": "actions", "url": "http://127.0.0.1:9000/page", "steps": [ ... ]}}
```

返回 `{"completed": n, "total": m, "outcomes": [...], "error": ..., "state": {"url", "title", "scroll_y", "text"}}`。

## 测试

- 单元测试（`rust/src/agent/tests.rs`）：用记录型 mock 页检查 CDP 事件序列、按键表、定位三路、校验轮询、恢复循环、13 个动作的成败路径。
- 真引擎集成测试：`cargo test agent:: -- --nocapture`，用 `/root/bin/obscura`（或 `FASTINK_ENGINE_BIN`）打开本地 fixture：点击改文本、双击、右键、hover、迟到元素、屏外元素滚动、填表 + 下拉 + 输入 + 提交跳转 + 断言、滚动位置校验、缺失元素报错。找不到引擎二进制时这几条自动跳过。
