# Obscura CDP Debugger 域（V8 inspector 接入）

日期：2027-01-01（线程 CAPY-271）。目标：把 `crates/obscura-cdp/src/dispatch.rs` 里
被当成 no-op 的 `Debugger` 域接到真 V8 调试器上，让条件断点可用，并借此定位
Cloudflare 挑战脚本的 `TypeError`。

## 改了什么

- `crates/obscura-js/src/debugger.rs`（新）：`DebuggerBridge`，给一个 `ObscuraJsRuntime`
  建一个 `v8::inspector::V8Inspector`，开两个 session：
  - `front`：CDP 前端命令走这里（`Debugger.enable` / `setBreakpointByUrl` /
    `getScriptSource` / `setPauseOnExceptions` …），V8 的 `Debugger.scriptParsed`、
    `Debugger.paused` 通知从这里回流到 CDP 事件；
  - `pause`：只在暂停策略里用，负责 `Debugger.evaluateOnCallFrame`、
    `Runtime.getProperties`、`Debugger.resume`。
- `crates/obscura-js/src/runtime.rs`：`debugger_ensure` / `debugger_send` /
  `debugger_take_events`；新 realm（iframe）创建时 `context_created`；runtime 析构时
  先丢 inspector 再丢 isolate。
- `crates/obscura-cdp/src/domains/debugger.rs`（新）：`Debugger.*` 命令处理。
- `crates/obscura-cdp/src/dispatch.rs`：`"Debugger"` 路由到新模块，每次 dispatch 后
  `drain_debugger_events` 把 inspector 通知转成 `CdpEvent`（只发给 `Debugger.enable`
  过的 session）；`server.rs` 的 fast-path 里删掉 `Debugger.enable` 的 no-op。
- 调试器配置（断点、`setPauseOnExceptions`）记在进程级小表里，**新文档的 runtime 在
  第一条脚本编译前重放**：导航会换掉 runtime，不重放的话断点/暂停就会丢。

## 为什么不用 deno_core 自带的局部 inspector session

Obscura 的 CDP 连接是「一个连接一个线程」，页面脚本在这个线程上跑。deno_core 的
`run_message_loop_on_pause` 会在这个线程上 `thread::park()` 等前端发 `Debugger.resume`
——但前端消息也在这条线程上读，所以一暂停就死锁。因此这里直接建 V8 inspector，
自己实现 `V8InspectorClient`：暂停时**不阻塞**，而是执行「暂停策略」后立刻恢复。

## 暂停策略（env 控制）

| 变量 | 作用 |
| --- | --- |
| `OBSCURA_DEBUG_PAUSE_EXPR` | 暂停时在栈顶帧求值的表达式，结果打到 stderr（`OBSCURA_PAUSE_DUMP`） |
| `OBSCURA_DEBUG_PAUSE_SCOPE=1` | 暂停时把栈顶帧各作用域的局部变量（名字/类型/值）打到 stderr |
| `OBSCURA_DEBUG_PAUSE_MATCH=<子串>` | 只有栈顶帧的 url 含该子串，或 functionName 等于它，才导出 |
| `OBSCURA_DEBUG_PAUSE_SKIP=<函数名>` | 栈顶帧是这个函数名就跳过（bootstrap 的 `get` 会故意抛异常） |

暂停后一律 `Debugger.resume`，`Debugger.paused` 事件照常按序发给前端。

## 实测（2026-01-01，临时机 9e742fc0ee07，release-dist）

- `Debugger.enable` → `{"debuggerId":"obscura"}`，随后收到 `Debugger.scriptParsed`
  （bootstrap 和页面脚本都有）。
- `Debugger.setBreakpointByUrl {url, lineNumber, condition}` → 返回真 `breakpointId`
  和 `locations`；`condition` 由 V8 求值：
  `pick(2)` 不暂停，`pick(3)` 收到 `Debugger.paused`，页面继续跑完（自动恢复）。
- `Debugger.setPauseOnExceptions {state:"all"}` → 真 key 页面 8 次里每次都拿到
  CF 挑战脚本的 `TypeError` 暂停（`challenge.js` 帧），bootstrap 里被吞掉的异常也会暂停。
- 条件断点脚本：`rust/obscura-kernel/debugger_probe.py`（`--mode breakpoint|pause-on-exception`）。

## 已知限制

- 真暂停（停住等前端 `Debugger.evaluateOnCallFrame`）做不到：会死锁同一条 CDP 线程。
  需要「停下来看」请用上面的 env 暂停策略；前端发来的 `Debugger.resume` 是 no-op。
- `Debugger.paused` 事件里的 objectId / callFrameId 是 front session 的，暂停结束后失效。
- inspector 里的 realm 只在 `create_realm_context` 时登记，没有 `context_destroyed`。
