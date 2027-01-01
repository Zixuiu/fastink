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

## CAPY-281 追加：VM 内部结构 + 已排除的宿主面（仍未定死属性名）

这一轮把 `OBSCURA_DEBUG_PAUSE_EXPR` 用到极限（暂停在 TypeError 的 wrapper 帧，沿
`arguments.callee.caller` 读每一帧的 arguments），拿到的 VM 内部结构：

- 抛错的 wrapper 形如 `_0xXXXX(checkFn, value)`，`checkFn` 是 VM 自带的类型断言函数
  （如 `function II(Ht, Hi, HC){ switch (Ht ^ k) { ... return Hi(HC) } }`，即 `Hi(值)`）。
  失败时 `value === undefined`。
- 调用链：`checkFn(value=undefined)` ← `qib(opcodeId, state, scope, [undefined], bytecodeUint8Array)`
  ← `aM(state, [undefined], 0, regs[68])` ← `qib(...)` … 递归；`bytecode` 是 42817 字节的
  Uint8Array（每轮随机），`operands` 数组里就是 `[undefined]`。
- `state`（26 个字段）里的关键：`fa`=116 项字符串表、`ha`=15 项数值数组、`l`=43 个 opcode handler 函数、
  `i`={H,D,U,T,m,N,C,G,I,P,R,v,A,$,aa}（H=`Array/257` 的局部槽、D=`Int32Array/257`、C=`Object`…），
  `Y` 就是 `window` 本体（`st.Y === window === self`，`Object.keys` 427 项）。
- 暂停时 `regs[68]` 里的对象全是 `{B: ...}` 包装盒，B 基本是 undefined，一个 `{B: fn}`。

> 注意：`state.Y`（=window）上加 getter 陷阱、或者给宿主对象/原型装 Proxy 记录读取，
> 要么被 CF 检测到改走别的分支，要么只观察到 Obscura 自己的 bootstrap 枚举噪声
> （`location.proto.*`），拿不到“读成 undefined 的宿主属性”。这条路实测走不通。

### 这一轮实测排除的宿主面（都在 CF iframe 里用暂停帧求值）

- **Firefox 有而 Obscura 是 undefined 的函数：0 个**（把 CAPY-275 的 `obscura-stealth.json`
  与 `camoufox.json` 全量对照，`=>function` 而 obscura 端 undefined 的条目为 0）。
- 沙箱 iframe：`document.createElement('iframe')` + `sandbox=allow-same-origin` +
  `documentElement/body.appendChild` 后 `contentWindow.{Document,Element,Function,eval,document,
  navigator,matchMedia,top,self,Object,Proxy}` 全是 function/object；`querySelector('iframe')`
  返回同一个元素、`querySelectorAll('iframe').length===1`、`getElementById` 正常、`remove()` 后消失、
  `document.documentElement.appendChild` 后 `document.querySelectorAll('iframe')===1`、
  `window.length/frames` 都对。
- WebRTC：`new RTCPeerConnection({iceServers:[{urls:'stun:stun.cloudflare.com:3478'}]})`、
  `createDataChannel('x').readyState==='connecting'`、`createOffer({...})` 是 Promise、
  `setLocalDescription({type:'offer',sdp:'v=0'})` 是 Promise 且 `localDescription.sdp` 可读、
  `signalingState==='have-local-offer'`、`iceGatheringState==='new'`、`addEventListener` 是 fn。
- `navigator.gpu.requestAdapter()` 是 Promise；`BroadcastChannel` 构造/`postMessage`/`close` 正常。
- `element.style`（position/visibility/left/width/height）写入回读一致；
  `document.styleSheets.length===2`、`document.all === undefined`（Firefox 有 `document.all`，记录备查）。
- Trusted Types：`trustedTypes.emptyScript` 是 `[object TrustedScript]`（VM 局部槽里亲眼见过这个对象）、
  `emptyHTML` `[object TrustedHTML]`、`createPolicy` 正常，`new TrustedScript()` 报 Illegal constructor（同 Chrome）。

### 还没解开的

VM 的 CALL 操作数就是 `undefined`，但它来自哪条 GETPROP、哪个宿主名字仍然没对上：
- 给 window/宿主对象加陷阱在暂停后安装（异常已抛出，后续代码大概率不再走这条路径），
  且 CF 对 Proxy/描述符变化敏感；
- 给 `state.l`（43 个 opcode handler）或 `state.i.H` 外面套 Proxy 也没有观测到后续调用；
- 可行的下一招：在 `run_message_loop_on_pause` 里不只求值，而是能改帧变量 / 单步（step over），
  或者在 V8 层给 `Runtime.getProperties` 用的对象加“记录 undefined 读取”的钩子（引擎侧，
  页面看不到），再就是硬解码 42817 字节的 VM 字节码。

## CAPY-283 追加：document.all + 单步 + 引擎侧 undefined 读取钩子

- **document.all 已补上**（`Document.prototype.all` / iframe 文档 / inert XML 文档，配
  `HTMLAllCollection` 集合；`Document.prototype.all` 是 getter、`'all' in document` 为 true、
  `document.all.length` 等于元素数、`item/namedItem/iterable` 都有）。真 key 页面实测
  `document.all` 已是 `[object HTMLAllCollection]`（len 117），**TypeError 不变、仍无 Token**。
  注意 V8 嵌入层没有暴露 HTMLDDA exotic（v8-150.4.0 头文件里没有 `SetIsHTMLDDA`），
  所以 `typeof document.all` 还是 `object`，做不到 Firefox 的 `undefined`。
- **暂停策略新增单步**（`OBSCURA_DEBUG_STEP=<n>` / `OBSCURA_DEBUG_STEP_EXPR=<expr>`，
  `Debugger.evaluateOnCallFrame` 本来就能写帧变量，赋值表达式即可）：
  命中暂停后不恢复，改为 `Debugger.stepInto` n 步，每步打印
  `OBSCURA_PAUSE_STEP <n> <fn>@<line>:<col> <expr 值>`。补丁在
  `rust/obscura-kernel/patches/debugger-pause-step.patch`（叠加在 debugger-domain.patch 之后）。
  实测在 TypeError 帧上能逐语句走、逐帧读参数（`Pw(undefined, undefined)` → 调用者 `Qnb` → `pob(5, state)`）。
- **引擎侧 undefined 读取钩子**（`OBSCURA_DEBUG_UNDEF=1`，bootstrap 内装、页面看不到，
  挂在 runtime.rs 的 `__obscura_debug_undef` 上）：自动遍历 globalThis 上 419 个宿主原型 +
  navigator/document/performance 等实例，包了 3106 个 getter/方法，返回 undefined 就记录名字和调用栈。
  真 key 页面上**没有一条 getter 返回 undefined**；只有 `Storage.setItem`、
  `Element.setAttribute`、`addEventListener`、`replaceChildren`、`URLSearchParams.forEach`
  这类本来就返回 undefined 的方法调用（其中 `URLSearchParams.forEach` 来自挑战脚本
  `<anonymous>:2:89158`）。所以「某个宿主 getter 读成 undefined」这条也基本排除。
- **把 VM 的 116 项字符串表 dump 出来试过**：其中 11 项是随机 base64 密文
  （`xxx$yyy` 形式，运行时用 `(s)=>(k)=>k[i]^s.charCodeAt(i%s.length)` 解密），
  所以真正的宿主属性名不在明文表里，捞不到；明文部分就是 WebRTC/WebGPU/BroadcastChannel/
  Angular/iframe/matchMedia/`_cf_chl_opt` 这些探测名。
- **新现象（重要）**：TypeError 暂停帧的作用域里有 `[1:catch]` —— CF 自己的代码**捕获**了这个
  TypeError；同一次加载里 Turnstile 的 iframe 根本没创建（`document.querySelectorAll('iframe')`
  为空、`window._cf_chl_opt` 为 undefined），网络上是 api.js + challenge html 两个 200 响应之后就断了，
  控制台里那条 TypeError 是挑战脚本自己 `console.error` 打出来的。也就是说这个 TypeError 是
  api.js 初始化里的致命异常（被自己的 catch 记录），但未必等价于「读到一个不存在的宿主函数」。
