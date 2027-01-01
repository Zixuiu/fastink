# Cloudflare Turnstile `TypeError` 调用栈（Debugger 域实测）

日期：2027-01-01（线程 CAPY-271 续，临时机 ae685b55b550）。前置：`rust/docs/obscura-cf-typeerror.md`、
`rust/docs/obscura-debugger-domain.md`。

## 怎么跑

```
OBSCURA_BIN=<release-dist binary> \
  python3 rust/obscura-kernel/dbg_frames_probe.py
```

`dbg_frames_probe.py` 用 CDP `Debugger.enable` + `Debugger.setPauseOnExceptions {state:"all"}` 打开
`https://free.pirten.com/login`，记录每个 `Debugger.paused` 的 `reason`、异常描述与前 6 帧
`(functionName, line, col)`，并落盘 `/root/fiwork/dbg_frames.json`；`OBSCURA_DUMP_SCRIPTS=1` 时
把大脚本源码（挑战脚本）通过 `Debugger.getScriptSource` 存到 `/root/fiwork/script-<id>.js`。

配合 Debugger 自带的暂停策略（`crates/obscura-js/src/debugger.rs`）：

- `OBSCURA_DEBUG_PAUSE_SKIP=get` 跳过 bootstrap 的远程窗口代理 `get` 帧（它们只是噪声，见下）。
- `OBSCURA_DEBUG_PAUSE_SCOPE=1` 打暂停帧的局部/闭包变量（`OBSCURA_PAUSE_SCOPE`）。
- `OBSCURA_DEBUG_PAUSE_EXPR=<表达式>` 在栈顶帧求值（`OBSCURA_PAUSE_DUMP`），可在暂停点读
  `arguments.callee.caller` 链上的 VM 栈 & 寄存器。

## 实测结果（本次二进制：main kernel_patch + debugger-domain.patch，release-dist）

一次加载共 51 个 `Debugger.paused`：

| 种类 | 数量 | 栈顶 | 说明 |
| --- | --- | --- | --- |
| `SecurityError: Blocked cross-origin Window access` | 49 | bootstrap `_remoteAccessError` ← `Object.get` ← `bootstrap:311` | **不是 CF 的代码**：是 Obscura 自己 `Function.prototype.toString` 补丁里 `top.Function` 的跨源探测（`bootstrap.js` 那段 `try { const top = globalThis.top; … top.Function … } catch {}`），每次 CF 在 `challenges.cloudflare.com` iframe 里 `fn.toString()` 都会冒一次并被自己的 try/catch 吞掉。**与 TypeError 无关。** |
| `TypeError`（无 message） | 2 | `tT/xI/…`（每次加载名字随机） | CF 挑战脚本的 VM 自身 `if(!YS(Gz)) throw new TypeError` |

### TypeError 暂停帧的实测证据

- 抛错函数是 VM 的“调用包装器”：它检查 `typeof callee === 'function'`
  （`YS(x)` 解码出来就是 `typeof x === 'function'`），否则 `throw new TypeError`。
- 用 `OBSCURA_DEBUG_PAUSE_SCOPE=1` 抓到该帧局部变量：入参（被调对象）= `undefined`。
  用 `OBSCURA_DEBUG_PAUSE_EXPR` 走 `arguments.callee.caller` 拿到 VM 调用栈：
  `wrapper(undefined) ← callOpcode(vmState, … , u8(42812) 字节码, 27644, 176, 134, 47, undefined, hostBindings, …) ← dispatch …`，
  即 VM 的 CALL 指令从寄存器取到的 callee 确实是 `undefined`。
- VM 的字符串常量表（暂停时 `state.fa`，116 项）给出这一轮挑战脚本实际要做的事：
  - WebRTC：`RTCPeerConnection` / `createOffer` / `setLocalDescription` / `createDataChannel` /
    `iceServers` / `stun:stun.cloudflare.com:3478` / `offerToReceiveAudio|Video` / `iceCandidatePoolSize`
  - WebGPU：`gpu` / `navigator` / `requestAdapter`
  - `BroadcastChannel`
  - Angular 探测：`angular` / `getTestability` / `whenStable`
  - iframe 沙箱探测：`iframe` / `createElement` / `appendChild` / `sandbox` / `allow-same-origin` /
    `contentWindow` / `querySelector(All)`
  - 其他：`matchMedia` 尺寸（`width/height/border/position/absolute/visibility/hidden`）、
    `_cf_chl_opt`、`postMessage`/`message`/`ping`/`pong`、`Date.now`、`Proxy`、`Symbol` 等

### 已排除（都用新二进制实测，TypeError 仍在）

- **`navigator.gpu`**：Obscura 里存在（Chrome 专属；Firefox Linux 没有）。用 init script 删掉
  `navigator.gpu`（两个帧里确认已是 `undefined`）后 TypeError 不变。
- **WebRTC / WebGPU / BroadcastChannel 在 CF iframe 里都能正常调用**：`createDataChannel` 返回
  `connecting`、`createOffer()` 返回 Promise 并 resolve 出 SDP、`requestAdapter()` resolve `null`、
  `BroadcastChannel` 方法齐全。都在 `https://challenges.cloudflare.com/...` 帧里实测。
- **缺失属性探测器**：把 Firefox 有、Obscura 没有的 311 个 `window` 属性以及
  `document/navigator/screen/performance/crypto/Canvas2D/WebGL/…` 113 个对象上的缺项都定义成
  getter（记录读取、返回 undefined）后重新加载，只看到
  `MathMLElement`、`Location`、`BaseAudioContext`、`HTMLInputElement.prototype.required` 的常规
  特性探测读取，没有后续调用。
- **沙箱 iframe 语义正常**：`sandbox="allow-same-origin"` 可访问 `contentWindow.Function/document`，
  `sandbox="allow-scripts"` 正确抛 SecurityError；`about:blank` / `srcdoc` / 同源 `src` iframe 都可访问。

## 还没定位到的最后一步

VM 的 CALL 指令取到的 callee 是 `undefined`，但我们还没把“哪一次宿主对象属性读取返回了 undefined”
对到具体名字：VM 的字节码是每轮加载随机 XOR 加密的（同一次的 `fa` 字符串表也带随机名称），
`OBSCURA_DEBUG_PAUSE_EXPR` 在暂停帧里能读局部/闭包（`arguments.callee.caller` 链、`state.fa` 常量表、
`state.ha` 寄存器堆），但把“读属性”指令与宿主属性名对应起来还差对 VM 字节码解码的一步。

下一步可试：在 args 里的 host 绑定对象 `Y`（`Object.keys` 427 项，`self/document/location/origin/...`）
上，把它的属性读写包一层记录（只在 VM 桥对象上，页面看不到），或者把暂停策略里
`Debugger.evaluateOnCallFrame` 改成能改帧内变量的方式（当前对 `get` 这类帧求值会报
`ReferenceError`，对 exception 帧的 `arguments.callee.caller` 可用）。
