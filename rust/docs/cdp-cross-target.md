# CDP 跨 target 请求归属与 worker 注入

对应 2026-12-31 引擎加强清单第 1–3 条：

1. 跨 target 的请求归属追踪：脚本发起的 fetch / XHR 在 CDP
   Network.requestWillBeSent 里带上请求来源。
2. 跨域 iframe 的 CDP session 自动附加：FastInk Rust worker 对页面开启
   Target.setAutoAttach，收到 Target.attachedToTarget 后自动建立子 session，
   并把已注册的初始化脚本应用到被附加的 iframe。
3. worker 内代码注入一等能力：被附加的 worker target 在
   waitForDebuggerOnStart 暂停期间由 Runtime.evaluate 注入注册的初始化
   脚本，再 Runtime.runIfWaitingForDebugger 放行。

## Obscura 内核补丁（obscura-kernel/kernel_patch.py）

apply_cdp_attribution 在原有的 stealth / Web API 补丁之上追加：

- bootstrap.js：调用 fetch / 同步 XHR 前采集 new Error().stack 的调用栈、
  当前 frame id 与 worker URL，通过新 op op_set_fetch_meta 交给 Rust；
  worker 作用域在跑自身脚本前执行已注册的
  Page.addScriptToEvaluateOnNewDocument 脚本。
- ops.rs / sync_fetch.rs / module_loader.rs / obscura-browser：
  JsNetworkEvent / NetworkEvent 增加 attribution（frame、workerUrl、
  documentUrl、callFrames）。
- obscura-cdp：Network.requestWillBeSent 使用请求自己的 frameId
  （子 frame 形如 page-1-frame-1）和真实 documentURL；initiator 带
  stack.callFrames、url、targetType（page / iframe / worker）以及
  worker 请求的 workerUrl。

Obscura 的 iframe 与 worker 都在 page target 内执行，没有独立 target，因此
第 2 条的跨 target 自动附加针对 Chromium；在 Obscura 上通过上面的 frameId
与 initiator 归属覆盖同一信息。

## FastInk Rust worker

src/worker/page.rs：

- Page::new_page 启用 Target.setAutoAttach（flatten、
  waitForDebuggerOnStart，过滤 iframe 与 worker），监听
  Target.attachedToTarget 并在子 session 上启用 Runtime/Network/Page，
  递归开启子目标的自动附加。
- Page::add_init_script 记录初始化脚本；guard 的 WebSocket shim 与
  spoof 脚本都走这里。被附加的 iframe 走
  Page.addScriptToEvaluateOnNewDocument，worker 走 Runtime.evaluate，
  随后才放行等待调试器的目标。
- 所有 session 的 Network.requestWillBeSent 收集为 AttributedRequest
  （url、method、resource_type、frameId、target 信息、script_url、
  完整 initiator），Page::attributed_requests() 可取快照。

Worker 协议：{"kind":"target", ..., "trace": true} 时响应正文多出
trace.targets 和 trace.requests，用来确认跨域 iframe / worker 的附加和
请求归属。

## 验证

    # 1) Obscura 内核补丁对干净源码幂等
    python3 rust/obscura-kernel/kernel_patch.py /path/to/obscura
    python3 rust/obscura-kernel/build.sh --patch

    # 2) 跨域 iframe + worker 归属检查（两个本地源）
    python3 rust/obscura-kernel/cdp_attribution_check.py /path/to/obscura

检查脚本要求输出全部为 true：主页 / iframe / worker 均收到注入脚本，
/frame-fetch 的 frameId 指向子 frame 且 initiator 为 iframe 调用栈，
/worker-fetch 的 initiator 带 workerUrl 与 worker.js 调用栈。
