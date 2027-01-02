# Agent 任务执行接口 + 元素语义识别（Rust）

> **状态（2027-01-02 按 `main` 复检）：已实现并合入 main（PR #150，merge `945d0d2`）。**
> `POST /page/task`、MCP `page_task`、CLI `fastink-engine page task` 与 `rust/tests/page_task.rs`
> 都已在 `main`；`POST /page/snapshot` 的 `data.refs` 每个条目已带第 1 节的语义字段（`rust/src/worker/js.rs`
> 的 `REFS` 抽取，`rust/src/worker/page.rs` 的 `refs()` 透传）。
> 与实现的两点记实：ref 条目里的 `id` 是 ref 编号本身（`e1`…`eN`），DOM 元素 id 在 `dom_id`（见下表）；
> 定位失败重试的实际通道只有 selector ↔ ref 两条，没有视口中心坐标通道。

把「自然语言网页任务」变成可执行动作序列的入口：`POST /page/task`、MCP `page_task`、
CLI `fastink-engine page task`。规划器是可插拔的 `Planner` trait：默认内置确定性规划器
（关键词 + 语义标签，不联网），配置了 OpenAI 兼容或 Ollama 环境变量时可走模型规划，
模型任何失败（超时、非 JSON、网络错）都回退内置规划器并在响应里记下原因。

## 1. snapshot 元素语义（`data.refs`）

`POST /page/snapshot` 的 `data.refs` 把每个可交互元素从 `e1..eN` 映射到一个语义对象，
原有字段 `role` / `name` 保留并扩展。可交互元素集合（`REFS_SELECTOR`）：

```
a[href], button, input:not([type=hidden]), textarea, select, [contenteditable=""], [contenteditable=true],
[role=button], [role=link], [role=textbox], [role=checkbox], [role=radio], [role=combobox], [role=searchbox], [role=switch]
```

每个 ref 条目的字段：

| 字段 | 类型 | 含义 |
| --- | --- | --- |
| `role` | string | 归一化语义角色：`button` / `link` / `textbox` / `checkbox` / `radio` / `select` / `slider` / `switch` / `file` / `searchbox` 等（`<select>` 记 `select`，显式 `role` 属性优先） |
| `name` | string | 可读名称，优先级 `aria-label` → `aria-labelledby` 文本 → 关联 `<label>` → 文本内容 → `placeholder` → `title` → `value`（submit 按钮） |
| `text` | string | 元素可见文本（innerText 压缩空白，最多 120 字符） |
| `tag` | string | 小写标签名 |
| `type` | string\|null | `<input>` 的 type 属性（默认 `text`） |
| `id` | string | ref 编号本身（`e1`…`eN`），与 `click`/`fill` 的 `{"ref":"eN"}` 一致 |
| `dom_id` | string\|null | 元素的 DOM id（HTML `id` 属性） |
| `placeholder` | string\|null | placeholder 属性 |
| `href` | string\|null | `<a>` 的 href 原始属性 |
| `selector` | string | 确定性 CSS 定位符：有 id → `#id`；否则 `tag[name="..."]` / `tag[aria-label="..."]`；否则 `tag:nth-of-type(n) > ...` 逐级路径 |
| `actions` | string[] | 候选动作：`textbox`/`searchbox` → `["fill","type_text","press_key","click"]`；其余可点元素 → `["click"]` |
| `visible` | bool | 有非零布局盒且 `display` 不是 `none`、`visibility` 不是 `hidden`、`opacity` 不为 0 |
| `enabled` | bool | 非 disabled 且无 `aria-disabled="true"` |
| `clickable` | bool | `visible && enabled && pointer-events != none` |
| `in_viewport` | bool | 布局盒与当前视口相交 |
| `form` | object\|null | 所属表单 `{id, name, action, method}`；不在表单里为 `null` |

ref 的编号与 `click`/`fill` 的 `{"ref":"eN"}` 定位共用同一份元素列表；快照顺序即 DOM 顺序。

## 2. `POST /page/task`

请求体（JSON 对象）：

```json
{
  "session": "p-1-1",
  "task": "点击登录按钮，在搜索框输入 Rust，然后截图",
  "url": "http://127.0.0.1:9000/",
  "limits": {"max_steps": 12, "timeout_ms": 30000}
}
```

| 字段 | 类型 | 必填 | 默认 | 含义 |
| --- | --- | --- | --- | --- |
| `session` | string | 否 | 自动开一个并在结束时关闭 | 已有会话 id；也接受别名 `session_id` |
| `task` | string | 是 | — | 自然语言任务文本（中文 / 英文关键词） |
| `url` | string | 否 | — | 先 `navigate` 到这个地址（走同一 SSRF 守卫），再执行任务步骤 |
| `limits.max_steps` | integer | 否 | 12 | 最多执行的步骤数（含重试步骤），范围 1..=50 |
| `limits.timeout_ms` | integer | 否 | 30000 | 整个任务的总时限，范围 1..=600000 |
| `max_steps` / `timeout_ms` | integer | 否 | 同上 | 顶层写法，等价于 `limits.*` |

响应沿用 `ActionResult` 外壳，与 `/page/*` 同一个 `page_reply` 编码：

```json
{
  "ok": true,
  "action": "task",
  "session_id": "p-1-1",
  "state_change": {"changed": true, "url_changed": false, "dom_changed": true, "title_changed": false, "before": {}, "after": {}},
  "data": {
    "task": "点击登录按钮，在搜索框输入 Rust，然后截图",
    "planner": "deterministic",
    "planner_error": null,
    "elapsed_ms": 812,
    "limits": {"max_steps": 12, "timeout_ms": 30000},
    "steps": [
      {
        "index": 1,
        "op": "click",
        "action": "click",
        "target": {"role": "button", "name": "登录", "text": null, "placeholder": null, "selector": null, "ref": null, "form": null},
        "locator": {"selector": "#login"},
        "resolved": {"ref": "e2", "role": "button", "name": "登录", "actions": ["click"], "visible": true, "clickable": true},
        "attempt": 1,
        "retry_of": null,
        "strategy": "primary",
        "ok": true,
        "reason": null,
        "state_change": {},
        "data": {}
      }
    ]
  }
}
```

- `planner`：`"deterministic"` / `"openai"` / `"ollama"`；模型失败回退时仍是 `"deterministic"`，
  `planner_error` 写入模型失败的原因。
- `steps[]` 每步：`index` 从 1 递增；`op` 是计划动作（`navigate`/`click`/`fill`/`type_text`/`press_key`/
  `scroll`/`screenshot`/`snapshot`）；`action` 是底层 `ActionResult.action`；`locator` 是本次实际用的
  定位符；`resolved` 是匹配到的语义元素（含 `ref`）；`strategy` 为 `primary` 或 `fallback`；
  重试步骤的 `attempt=2`、`retry_of` 指向被重试的步骤 index。
- 全程用 `session_id` 指向实际会话（自动开启的也会回传）。

### 定位失败的一步重试

`click` / `fill` 的主定位失败（元素找不到 / 无布局盒 / 零尺寸）时，下一步自动补一条
`attempt=2` 的步骤，用更宽的策略重试一次：

1. 主定位符（`selector` 优先，其次 `ref`）动作层失败（找不到 / 无布局盒 / 零尺寸等）→ 清空快照缓存重新
   `snapshot`，按语义（role + name/text/placeholder 匹配，先精确后包含）重新找元素，换另一条定位通道
   （仅 selector ↔ ref 两条；没有视口中心坐标通道）。若首次语义解析就找不到目标，重试会把匹配从精确放宽到包含，
   但沿用已有快照缓存、不重新 `snapshot`。
2. 重试仍失败 → 任务以该步失败原因结束，`ok=false`。
3. 只有「定位失败」会重试；动作已定位但执行失败（例如 fill 读回不一致）不重试。

### 错误码（与 `/page/*` 统一）

| HTTP | 场景 |
| --- | --- |
| 200 | `ok=true`，任务全部步骤成功 |
| 404 | 未知 `/page/<op>` 端点 |
| 422 | JSON 非法 / `task` 缺失或为空 / limits 越界 / 规划器无法解析任务 / 任一步骤失败（`reason` 为具体失败原因如 `step 2 click failed: ...`）/ 超时（`reason` 含 `timed out`）/ 步数用尽（`reason` 含 `max_steps`） |

失败时 `ok=false` 且 `reason` 必非空，HTTP 状态与现有 `page_reply` 一致（422）；`data.steps`
仍返回已完成与失败的步骤，方便定位卡在哪一步。

## 3. 内置确定性 Planner

按子句切分任务文本（`。`、`；`、`;`、换行，以及后接动词的 `，`/`,`，还有「然后/接着/then」），
每条子句匹配一条规则（中文 / 英文关键词）：

| 子句示例 | 动作 |
| --- | --- |
| 「打开 http://…」「访问 …」「go to http://…」「open http://…」 | `navigate` |
| 「点击登录按钮」「click the Login button」「勾选同意协议」 | `click`（role 由「按钮/链接/复选框/…」推断，name 取去掉后缀后的描述） |
| 「在搜索框输入 Rust」「在用户名输入框填入 alice」「fill Search with Rust」「type Rust into Search」 | `fill`（目标 role=textbox，name=搜索/用户名） |
| 「输入 hello」/「type hello」 | `type_text` |
| 「按回车」「按 Enter」「press Enter」 | `press_key`（回车→Enter、制表→Tab、退出→Escape） |
| 「滚动 600 像素」「向下滚动」「scroll down」 | `scroll`（默认 ±600） |
| 「截图」「全页截图」「screenshot」 | `screenshot`（提到全页/整页/full 时 `full_page=true`） |

文本值支持引号（`"…"`、`「…」`、`'…'`、`…`）剥离。无法解析出任何动作时规划失败
（422，`reason` 以 `planner could not parse task` 开头），不猜测动作。

## 4. 可插拔 Planner 与模型 provider

```rust
pub trait Planner: Send + Sync {
    fn name(&self) -> String;
    fn plan<'a>(&'a self, task: &'a str, elements: &'a [SemanticElement])
        -> BoxFuture<'a, Result<Vec<TaskAction>, String>>;
}
```

环境变量（服务进程读取）：

| 变量 | 含义 |
| --- | --- |
| `OPENAI_API_KEY` | 配了就走 OpenAI 兼容 `POST {OPENAI_BASE_URL}/chat/completions` |
| `OPENAI_BASE_URL` | 默认 `https://api.openai.com/v1` |
| `OPENAI_MODEL` | 默认 `gpt-4o-mini` |
| `OLLAMA_HOST` / `OLLAMA_BASE_URL` | 配了就走 Ollama `POST {host}/api/chat`；只设 `OLLAMA_MODEL` 时也按 `http://127.0.0.1:11434` 启用 |
| `OLLAMA_MODEL` | 默认 `llama3.2` |
| `FASTINK_PLANNER` | `deterministic`（或 `off`）强制内置；`openai` / `ollama` 强制指定；不设或其它值则按上面变量自动判断 |

模型输出版本化为 `{"steps":[{"op":"click","target":{"role":"button","name":"登录"}}, …]}`
（同 `TaskAction` 线格式）。模型调用固定 10s 超时、非 200、非 JSON、步骤无法反序列化、或计划为空时，
一律回退内置确定性 Planner，`planner_error` 记录原因。注意：当前实现的模型 10s 超时独立于任务总时限
（不从 `limits.timeout_ms` 里扣减），任务超时在规划完成后才继续约束后续步骤。

## 5. MCP 与 CLI

- MCP：新增 `page_task`，参数 schema `{session_id?, task, url?, limits?: {max_steps?, timeout_ms?}}`，
  与 HTTP 同一响应体；`ok=false` 时 `isError=true`。
- CLI：`fastink-engine page task --task "…" [--session …] [--url …] [--max-steps N] [--timeout-ms N] [-e endpoint] [--json]`，
  打 `POST /page/task`，非 200 或 `ok=false` 时非零退出并把 `reason` 打到 stderr。

## 6. 依赖

没有新增 crate：HTTP 客户端复用已有的 `reqwest`（已开 `json` feature），JSON 复用 `serde_json`。
