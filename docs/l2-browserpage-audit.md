# L2 BrowserPage 阶段 0：源码审计（八项能力 / 调用链 / 生命周期 / 入口现状）

> **历史标注**：本文是 2027-01-02 阶段 0 的只读审计，审计基线为 `main` @ `0b1bc88`。文中「没有 BrowserPage / Session / Action 控制面」「MCP 只有两个工具」「CLI 没有页面控制子命令」等入口缺口描述的是当时状态，后续 PR 已补齐 HTTP `/page/*`、MCP `page_*` 与 CLI `page` 入口；**现状请以 [rust/docs/browser-page-control.md](../rust/docs/browser-page-control.md) 为准**。下文保留原始审计记录，不删改。

- 审计对象：`github.com/Zixuiu/fastink` · `main` @ `0b1bc88`（2027-01-02，Merge PR #124）
- 方法：只读源码（未编译、未改代码、未启动新进程）。行号均指本次审计时的 `main`。
- 关联记录：CAPY-419 / CAPY-420（交互能力只读审计）、CAPY-431（文档口径核实）、CAPY-432（`rust/src` 深度审阅）、CAPY-438 / 439 / 440（DOM 定位 / PageState / 动作引擎，均已合入）。

## 结论先行

> 本节为 `0b1bc88` 时的结论；其中「没有 BrowserPage / Session / Action 控制面」等入口缺口已在后续 PR 补齐，现状见 [rust/docs/browser-page-control.md](../rust/docs/browser-page-control.md)。

1. **八项能力的 Rust 原语在仓库里基本都已实现**（`rust/src/worker/`、`rust/src/control/`、`rust/src/agent/`），但**只有 `navigate`（一次性）和 `snapshot` 能从 HTTP / MCP / CLI 调到**；`click / fill / type_text / press_key / scroll` 只存在于「运营方预配置的 `targets.json` actions」和「worker stdio 内部协议」里，**没有任何按请求可传动作的外部入口**；`screenshot` 只有 `control` 模块里的原语，且 `control` 模块**没有被任何入口调用**，当前是死代码（仅单测和集成测试用到）。
2. 页面没有「持久页/页句柄」概念：每次 `/render` 或 `/dom/query` 都是**新建 browserContext → 新建 page → 用完关闭**；/render 的 target 路径每个请求关闭 context 和 page。
3. HTTP 只有 `/render`、`/dom/query`、`/stats`、`/api/health`、`/cache/invalidate`；MCP 只有 `render`、`dom_query` 两个工具；CLI 只有 `render / dom / mcp / worker / humanize / record`。没有 BrowserPage / Session / Action 控制面。
4. mock / 桩都在 `#[cfg(test)]` 测试里，**生产路径没有能误开的 mock 引擎分支**；但存在「接口定义了、生产没人调」的空挂点（见 §3），这是后续接线时最容易误判为「已实现」的地方。

---

## 1. 八项能力清单

| # | 能力 | 判定 | 源码证据（路径:行号 · 函数/类型） | 对外入口现状 |
| --- | --- | --- | --- | --- |
| 1 | navigate | **部分实现** | `rust/src/worker/page.rs:614` `Page::goto`；`rust/src/worker/runtime.rs:535` `render_target` → `:822` `target_render` → `page.goto`；`rust/src/control/nav.rs:36` `Page::navigate` / `:92` `reload` / `:129` `back` | `GET /render?url=`（`service.rs:706` `render_request`，`service.rs:738-786` 构造一次性 `Target`）→ 内部 `goto`；`control/nav.rs` 未接线；无会话内导航 API |
| 2 | snapshot | **已有** | `rust/src/worker/page.rs:1061` `aria_snapshot`（`Accessibility.getFullAXTree`）、`:1098` `refs`；`rust/src/worker/snapshot.rs` 纯 Rust 树渲染；`rust/src/control/state.rs:110` `page_state`（PageState，未接线） | `GET /render` 返回 `snapshot` + `refs`；`POST /dom/query`（`dom_query.rs:30`）返回元素表；Playwright 式完整 PageState（scroll/console_errors/inflight）**未对外** |
| 3 | click | **部分实现** | `rust/src/agent/input.rs:179` `EventDispatcher::click`（`:183` `click_button`、`:203` `double_click`、`:211` `right_click`、`:217` `hover`）；`rust/src/agent/action.rs:29` `Action::Click` → `:209` `ActionEngine::execute`；`rust/src/worker/page.rs:941` `human_click`；DOM 退化 `rust/src/worker/js.rs:267` `click` | 仅 `targets.json` 预配置（`targets.rs:23` `Action.click` → `runtime.rs:983` `run_actions`）与 worker stdio `TargetSpec::Actions`（`worker/mod.rs:69`，**服务端 `JobTarget` 没有这一支**，`browser.rs:172-191`） |
| 4 | fill | **部分实现** | `rust/src/worker/js.rs:249` `fill`（原生 setter + input/change 事件）；`rust/src/agent/action.rs:36` `Action::Fill`；`rust/src/worker/runtime.rs:1007-1020`（fill 分支：focus + `human_type`/`js::fill`） | 同上：仅 `targets.json` 的 `Action.fill`（`targets.rs:17`）与 worker stdio actions |
| 5 | type_text | **部分实现** | `rust/src/worker/page.rs:975` `Page::human_type`（逐字符 keyDown/keyUp）；`rust/src/agent/input.rs:317` `type_text` / `:306` `insert_text`；`rust/src/agent/action.rs:45` `Action::Type` | 仅 `targets.json` 的 `Action.type_text`（`targets.rs:32`）与 worker stdio actions |
| 6 | press_key | **部分实现** | `rust/src/agent/input.rs:62` `KeySpec::parse`、`:292` `press_key`、`:298` `press_combo`、`:243` `key_down` / `:271` `key_up`；`rust/src/agent/action.rs:56` `Action::Press` | **无任何对外入口**：`targets.rs` 的 `Action` 里没有 press/键名；worker stdio actions 可达（`agent::Action::Press`）但服务端无生产者 |
| 7 | scroll | **部分实现** | `rust/src/worker/page.rs:1029` `human_scroll`（惯性 wheel 序列）；`rust/src/agent/input.rs:221` `EventDispatcher::wheel`；`rust/src/agent/action.rs:71` `Action::Scroll`；`rust/src/control/scroll.rs:150` `scroll_to` / `:159` `scroll_by` / `:168` `scroll_into_view` / `:186` `scroll_to_bottom`（未接线） | 仅 `targets.json` 的 `Action.scroll`（`targets.rs:35`）与 worker stdio actions；`control/scroll.rs` 未对外 |
| 8 | screenshot | **部分实现** | `rust/src/control/screenshot.rs:81` `screenshot_viewport` / `:87` `screenshot_full_page` / `:101` `screenshot_clip`（走 `Page.captureScreenshot`）；`rust/src/control/mod.rs` 只被 `main.rs:4` 声明为模块 | **无 HTTP / MCP / CLI 入口**；`control` 模块全仓无调用方（`grep -rn 'control::' rust/src` 只命中自身），当前为死代码 |

### 判定口径

- **已有**：外部请求能直接触达并拿到结果（navigate 的一次性渲染、snapshot）。
- **部分实现**：Rust 原语存在且真走 CDP，但只能由运营方在 `targets.json` 预配置，或只在 worker 内部 stdio 协议行为，请求方不能按次传参；或原语存在但**没有任何入口调用**。
- **缺失**：本仓内确实没有实现。

### 补充事实（能力细节）

- `screenshot` 原语在 CAPY-439 已对真引擎验证可用（视口 / 整页 PNG，宽高从 IHDR 读回，见 `control/screenshot.rs:19` `png_dimensions`），缺的只是把它接到入口。
- `press_key` 的键名解析在 `agent/input.rs:62`（含 Modifier 组合键），但 `worker/page.rs` 没有独立的 press 封装，全靠 `agent` 层；`targets.rs` 的 `Action` 没有键名字段。
- `fill` 与 `type_text` 是两条不同路径：`fill` = 原生 setter + 事件（`js.rs:249`），`type_text` = 逐字符 CDP 键事件（`page.rs:975`）；`agent::Action::Fill` 也走 `fill`，`Action::Type` 走逐字符。
- 页面等待：`control/wait.rs:116/147/177/219` 提供 `wait_for_load / wait_for_network_idle / wait_until(NetworkIdle) / wait_for_selector(Present/Absent/Visible/Hidden)`，全部未接线；对外唯一的等待是 `/render?settle_ms=N`（`service.rs:755-764`，上限 30s，包装成一条 `wait_ms` action）。
- 元素定位：`POST /dom/query`（`dom_query.rs:30`）→ `static`（`browser_core::StaticDom`）或 `live`（`runtime.rs:582` `Runtime::dom_query` → `browser_core::LiveDom`）。`live` 可用 CSS / id / 文本 / `point` / `box`，返回元素几何与文本（CAPY-438）。
- 动作引擎（CAPY-440）：`agent/action.rs:29` 共 13 个动作（click / double_click / right_click / hover / focus / submit / fill / type / press / select / scroll / wait / assert），带校验（`agent/verify.rs`）与恢复（`agent/recovery.rs`）。**目前只被 worker stdio 的 `TargetSpec::Actions`（`worker/mod.rs:69` → `runtime.rs:507` `run_actions`）使用，而服务端 `browser.rs:172` 的 `JobTarget` 没有 `Actions` 变体**——也就是说这条能力链在服务进程里没有入口。

---

## 2. 页面创建销毁调用链 · Session / Worker 生命周期 · 三个入口现状

### 2.1 页面创建 / 销毁调用链（真实实现）

**HTTP `/render`（一次性页面，最常用路径）**

1. 路由：`rust/src/service.rs:802` `serve` → `:851` `/render` → `:706` `render_request`。
   任意 `url` 分支（`:738`）只造一个 `Target`，动作最多一条 `wait_ms`（`:765-779`）。
2. `Service::render_target`（`service.rs:261`，见 CAPY-432）→ `SessionManager::acquire`（`session.rs:700`）。
3. `Browser::render_target_with_token`（`browser.rs:258`）→ `submit`（`browser.rs:291`）→ 起同一个二进制的子进程 `fastink-engine worker`（`browser.rs:328` `start`），stdin/stdout 逐行 JSON。
4. Worker：`worker/mod.rs:80` `run` 读 stdin 行（`:120-140`）→ `handle`（`:145`）→ `TargetSpec::Target`（`:52`、`:63`）→ `Runtime::render_target`（`runtime.rs:535`）。
5. 页面创建：`Runtime::acquire`（`runtime.rs:244`，取一个 worker 槽位，必要时 `spawn_instance`→`launch_obscura` 起 `obscura serve`）→ `PageContext::new`（`page.rs:162`，`Target.createBrowserContext`）→ `context.new_page()`（`page.rs:177`，`Target.createTarget` + `Target.attachToTarget`）→ `guard::install`（`worker/guard.rs` `Fetch.enable`）。
6. 页面销毁：`page.close()`（`page.rs:1116`，`Target.closeTarget`）→ `context.close()`（`page.rs:297`，`Target.disposeBrowserContext`）→ `note_closed_context` + `release`（`runtime.rs:402`、`:288`）。`render_target` 在 `runtime.rs:540-568` 的这段 `page.close → context.close → release` 是标准收尾。

**HTTP `POST /dom/query`（live 后端）**

`dom_query.rs:30` → `Browser::dom_query`（`browser.rs:276`，`JobTarget::DomQuery` `browser.rs:185`）→ worker `TargetSpec::DomQuery`（`worker/mod.rs:74`）→ `Runtime::dom_query`（`runtime.rs:582`）→ 同样 `PageContext::new → new_page → goto → LiveDom::locate → page.close → context.close → release`。

**worker stdio `TargetSpec::Actions`（动作引擎路径，当前服务端无调用方）**

`worker/mod.rs:69` → `Runtime::run_actions`（`runtime.rs:507`）→ `PageContext::new → new_page → script_run`（`runtime.rs:770`，`ActionEngine::new` `:777`，含可选 `goto`）→ `page.close → context.close → release`（`runtime.rs:514-523`）。

**结论**：页面生命周期完全由单次请求决定，没有跨请求的「页面句柄」。`Page` 只被 worker 内部持有，服务进程不保存任何页标识。

### 2.2 Session / Worker 生命周期

- **Session（服务侧，`rust/src/session.rs`）**：`SessionManager` 单例持有当前会话（`Session` 结构 `session.rs:470`）。`acquire`（`:700`）检查过期（`needs_rebuild` `:510`，默认 TTL 2400s，`main.rs` `--session-ttl-seconds`）和生存预算；过期/被 burn 时 `retire`（`:690`）→ 后台 `engine.shutdown()`，并在 `create`（`:655`）重建整组身份（identity + proxy + TLS + canvas/audio 种子 + cookie jar）。`burn` / `burn_class`（`:724` / `:732`）在检测到拦截时烧掉会话。引擎的 `--storage-dir` 是每 worker 临时目录（`worker/engine.rs:53-90` `launch_obscura`），所以 cookie/localStorage **不跨 worker 重启**。
- **Worker（服务侧 `browser.rs` + worker 进程 `worker/runtime.rs`）**：
  - 服务进程通过 `Browser::start`（`browser.rs:328`）按需拉起 `fastink-engine worker` 子进程，`kill_on_drop(true)`；进程死了下次请求重启（`browser.rs:291-325`）。
  - worker 内 `Runtime` 有 `contexts` 个槽位（默认 `--workers 4`，`main.rs`），`acquire`（`runtime.rs:244`）取空槽并确保槽内有 `obscura serve` 实例（`spawn_instance` `:162`）；`release`（`:288`）归还槽位，空闲时按 `restart_contexts` / `restart_seconds` / idle 回收 `stop_slot`（`:226`）。
  - 后台 `monitor`（`runtime.rs:322`）每 250ms 采样 RSS，超阈值触发回收；worker 每 250ms 向 stdout 推一次 stats（`worker/mod.rs:111-119`）。
  - 引擎进程由 `launch_obscura`（`worker/engine.rs:53`）用临时目录 + `--ready-file` 拉起，CDP WebSocket 端口随机只监听 127.0.0.1（CAPY-431）。
- **没有**：显式页面池、显式会话 API、跨请求 worker 复用（每次请求都要一次 `context` 创建/销毁，fixture 路径除外：`fixture_pool_render` 有页池，`runtime.rs:427`）。

### 2.3 HTTP / MCP / CLI 三个入口现状

**HTTP（`rust/src/service.rs:802-860` `serve`）**

| 方法 | 路径 | 作用 | 证据 |
| --- | --- | --- | --- |
| GET | `/render` | 渲染并返回 aria `snapshot` + `refs`，可选 `settle_ms`（≤30000） | `service.rs:851` → `:706` |
| POST | `/dom/query` | 元素定位（static / live） | `service.rs:821` → `dom_query.rs:30` |
| GET | `/stats` | 运行状态 | `service.rs:834` |
| GET | `/api/health` | 健康检查 | `service.rs:828` |
| POST | `/cache/invalidate` | 清 L0 缓存 | `service.rs:809` |
| — | 其它 | 404 | `service.rs:855` |

**MCP（`rust/src/mcp.rs`，stdio，薄 HTTP 客户端）**

- `tools/list`（`mcp.rs:108`）只暴露两个工具：`render`（`:138`）、`dom_query`（`:155`）。
- `tools/call`（`:192`）转成对本地服务的 HTTP 调用，不直接起引擎/worker（文件头 `mcp.rs:1-4`）。

**CLI（`rust/src/main.rs`）**

- 子命令枚举 `Action`：`Record`（录制对照，基准用）、`Humanize`（只输出鼠标/键盘/滚动计划 JSON，不驱动页面）、`Worker`（内部 stdio 协议）、`Mcp`（stdio MCP）、`Render`（调 `/render`）、`Dom`（调 `/dom/query`，`main.rs:88-120` 参数）。见 `main.rs:51-70` 与分发 `:421-481`、`:648-700`。
- **没有** `navigate / click / fill / type / press / screenshot / session / pages` 之类的控制子命令。

**Rust SDK / 客户端（`clients/rust/fastink-client`）**：只有 `render`（`clients/rust/fastink-client/src/lib.rs:152-165`）与 markdown 转换；没有控制面类型。

---

## 3. mock / 桩 / 空接口清点

| 名称 | 位置 | 在生产路径？ | 说明 |
| --- | --- | --- | --- |
| `MockEngine` | `rust/src/service.rs:908` | **否**，`#[cfg(test)]`（`:890`） | 服务层单测用假引擎 |
| `MockSolver` | `rust/src/service.rs:988` | **否**，`#[cfg(test)]` | 挑战求解器测试桩 |
| `StubEngine` | `rust/src/session.rs:811` 之后 | **否**，`#[cfg(test)]` | 会话生命周期测试桩 |
| 测试 mock `PageDriver` | `rust/src/agent/tests.rs`（36 条单测） | **否**，`#[cfg(test)]` | 动作引擎测试用假页 |
| 真引擎集成测试 | `rust/src/control/real_engine.rs`（`#[cfg(test)] mod real_engine`） | **否**，`#[cfg(test)]`，无引擎二进制时跳过 | CAPY-439 的验证入口 |
| `Engine::dom_query` 默认实现 | `rust/src/browser.rs:45` | 接口默认，返回 501 | `Browser` 显式覆盖（`browser.rs:276`）；仅对别的 `Engine` 实现生效 |
| `Browser::new` 的 `engine` 标签 | `rust/src/browser.rs:203-207` | 生产传了 `--engine-executable`（`main.rs:505` 取 `find_path`/`find_obscura`）→ `fastink-engine` | 未传参时会标成 `chromium-bench-reference`（仅基准），实际引擎启动仍看 `worker/engine.rs` |
| `control` 模块整体 | `rust/src/control/{state,nav,wait,scroll,screenshot}.rs` | **否**（`main.rs:4` 声明了模块，但全仓无调用方） | 已实现、已通过自身单测与真引擎集成测试，但**未接到任何入口** = 事实上的空挂点 |
| worker `TargetSpec::Actions` | `rust/src/worker/mod.rs:69` | **仅内部协议可达** | 服务进程 `browser.rs:172` `JobTarget` 没有 `Actions` 变体，生产路径没有生产者 |
| `targets.rs` 预配置 `Action` | `rust/src/targets.rs:14-44` | 是（仅配置驱动的 `/render`） | 非 mock，但只能运营方写死在 targets.json |
| 旧 Python 集成脚本 | `rust/test_integration.py`、`measure_stats.py` 等 | **否** | CAPY-431/432 已确认是旧 mock/回放口径，import 已删模块 |

**结论**：生产路径（`fastink-engine` 服务 → worker → `obscura serve`）没有 mock 分支；需要清理/接线的是 §3 的两个「空挂点」：`control` 模块与 `TargetSpec::Actions`。

---

## 4. 缺口清单与建议后续任务（P1 → P5）

| 优先级 | 缺口 | 建议任务 |
| --- | --- | --- |
| **P1** | 没有「页面句柄」和可按请求传动作的入口：八项能力在外部只能用到 navigate(一次性) + snapshot | 新增 Rust 侧「一次性 BrowserPage API」：`POST /page/act`（或 `/pages:run`）接受 `{url, steps:[Action...]}`，服务端用现有 `agent::ActionEngine` + `control` 原语在新建页上顺序执行、返回最终 PageState；给 worker `TargetSpec::Actions` 补上服务端 `JobTarget::Actions` 通路（`browser.rs:172`） |
| **P2** | `control` 模块（PageState / wait / scroll / screenshot）未接线，screenshot 完全无入口 | 把 `control::{state,wait,scroll,screenshot}` 接到 worker 协议与服务入口：`GET /pages/{id}/state`（或一次性页的最终 state）、`screenshot` 字段/接口、`wait_until`/`wait_for_selector` 参数化 |
| **P3** | MCP 只有 `render` + `dom_query`；CLI 没有控制子命令 | MCP 增加 `page_action`（或 click/fill/type/press/scroll/screenshot 工具），与 HTTP 控制面共用同一 `Service` 方法；CLI 增加对应子命令；SDK 加类型 |
| **P4** | 没有持久会话/页池式交互（每个请求新建 context/page） | 设计可复用的页句柄（`session.rs` 已有会话复用，缺页级引用与超时回收）；补 `press_key` 到 `targets.rs`/对外协议（目前仅 agent 层） |
| **P5** | 验证与观测：快照缺完整 PageState（scroll/console_errors/inflight）对外字段、无会话/页级指标 | `/render` 或控制面返回 `PageState`；`/stats` 增页级计数；补控制面集成测试（真引擎 fixture，沿用 `control/real_engine.rs` 模式） |

**不建议做的事**：不要接入引擎自带 `obscura mcp`（39 个工具）当控制层——它不带 FastInk 身份档/会话策略/资源守卫，且违背纯 Rust 红线（CAPY-419 已结论；FastInk 目前也没有引用它）。

---

## 5. 已知成果可引用

| 记录 | 内容 | 状态 |
| --- | --- | --- |
| CAPY-419 | 交互能力审计 A：DOM 查询 / JS 执行 / 鼠标键盘事件在引擎 CDP 与 worker 层已具备；缺对外控制层；引擎自带 `obscura mcp` 39 工具未使用 | 只读报告 |
| CAPY-420 | 交互能力审计 B：滚动/等待/ Cookie-Storage/截图/页面状态；引擎层基本齐全，FastInk 服务层未暴露 | 只读报告 |
| CAPY-431 | 口径核实（PR #117）：生产 = `fastink-engine` + `obscura`；单个引擎两个可执行文件；旧 `acceptance.md` mock 段作废 | docs 已合 |
| CAPY-432 | 深度审阅：主链路真实、worker 全走真实 CDP、无生产 mock 分支；服务层两处并发/安全问题；单测近半用 MockEngine | 只读报告 |
| CAPY-438 | `browser-core` 类型层 + `LiveDom/StaticDom` 定位；`POST /dom/query`、CLI `dom`、MCP `dom_query`；PR #120 已合（`452c200`） | 已合 |
| CAPY-439 | `rust/src/control/`：PageState、navigate/reload/back、等待、滚动/懒加载、截图；PR #121 已合（`c7bbcc2`） | 已合（原语未接线） |
| CAPY-440 | `rust/src/agent/`：事件派发 + 13 动作引擎 + 校验 + 恢复；worker `TargetSpec::Actions`；PR #122 已合（`d695b63`） | 已合（服务端无入口） |

---

*本审计只读，未修改任何代码；所有结论以 `main` @ `0b1bc88` 的源码行号为准。*
