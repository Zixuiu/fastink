# Obscura 下 Cloudflare Turnstile（真 key）挑战脚本 TypeError 排查记录

日期：2027-01-01（线程 CAPY-267）。目标：定位 free.pirten.com/login 真 key
（`0x4AAAAAAG-DJZY6T59n0qI4`）挑战脚本在 Obscura 里抛出的 `TypeError`
（CF 自己的字节码解释器里类型断言收到 undefined）。

## 复现

```
python3 rust/obscura-kernel/turnstile_typeerror_probe.py <obscura-binary> 10
```

- 稳定复现（8/8 次运行都抛），与 `--stealth` 开/关、`spoof=camoufox` 开/关无关。
- 形式：`console.error('TypeError\n    at <fn> (<anonymous>:1:<col>)\n ...')`，
  异常没有 message（是脚本里显式 `throw new TypeError;`）。
- 报错脚本是 `challenges.cloudflare.com` iframe 里那张约 830 KB 的内联挑战脚本，
  不在主页面、也不在 worker。

## 已定位的部分

1. 报错点在 CF 虚拟机（约 830 KB 混淆脚本）的 opcode 分派里，形式是

   ```js
   case N: if (!<check>(<reg>)) throw new TypeError; continue;
   ```

   `<check>` 是形如 `function (v) { return typeof v === <常量> }` 的类型断言，
   `<reg>` 是虚拟机的寄存器值；该寄存器在这次运行里是 `undefined`。

2. 用 route 拦截把挑战脚本文本改写、在每个 `throw new TypeError;` 前打日志，
   实测到抛错时寄存器的值（`SCHK` 日志）：
   - 站点 A：`vn(jU)` 失败，`js`（另一寄存器）为 `undefined`；
   - 站点 B：`nr(IT)` 失败，`IT` 为 `undefined`、`rw(sA)` 的 `sA` 为 `undefined`。

   也就是说：虚拟机的某个寄存器拿到了一个宿主侧返回的 `undefined`，
   后面的类型断言就炸了。

3. 拦截 `Proxy` / 改写宿主对象来抓"undefined 属性读取"无效：
   一旦给 window / document / 元素加代理，CF 脚本就改走别的分支（不再抛这个
   TypeError），说明它有能力感知被包装的宿主对象；这类插桩会污染测量。

4. 挑战脚本在 iframe 里实际调用到的宿主 API（包装 document/navigator/
   performance/crypto/screen 后按 `<anonymous>` 栈过滤）：
   `document.createElement`(37)、`document.createElementNS`(145)、
   `document.querySelector`/`querySelectorAll`/`addEventListener`、
   `crypto.getRandomValues`、`crypto.randomUUID`、`performance.now`/
   `getEntries`、`document.dispatchEvent`——返回值都正常。

5. 逐项对照过、结论是"不是这些"：
   - Firefox 独有 API（window/document/navigator 上的 `InstallTrigger`、
     `document.all`、`navigator.buildID`/`oscpu`/`userActivation` 等）全补上，
     TypeError 不变；
   - 去掉 Chrome 独有项（`window.chrome`、`navigator.userAgentData`/
     `deviceMemory`/`connection`），TypeError 不变；
   - `performance.getEntries()` 在 Obscura 返回空数组、`getEntriesByType()
     [0]` 为 `undefined`——补上合成 entry 后 TypeError 不变；
   - WebGL `getParameter` 的若干 `*_BITS` 返回 `null`（真浏览器是数字）——
     补成数字后 TypeError 不变；
   - `--stealth` 关、`spoof` 关，TypeError 依旧（所以与伪装内核无关，是
     Obscura 自身的 JS/DOM 语义）。

## worker 侧 WebAssembly（已实测通过）

```
python3 rust/obscura-kernel/worker_wasm_probe.py <obscura-binary>
```

- 主 realm 与 blob worker 都有完整 `WebAssembly` 命名空间（`Memory`/`Module`/
  `Instance`/`instantiate`/`compile`/…）。
- worker 里 `new WebAssembly.Memory({initial:1})` 得到 65536 字节，并且真的
  实例化了一个 wasm 模块并调用导出函数拿到 42。
- 结论：当前构建的 worker WASM 支持是好的，之前的"worker 里没有
  WebAssembly.Memory（0 个）"不是引擎缺口。

## Debugger 域（未修，原因已定位）

- `crates/obscura-cdp/src/dispatch.rs` 把整条 `Debugger` 域当作 no-op
  （`"Debugger" => Ok(json!({}))`），`Debugger.enable` /
  `Debugger.setBreakpointByUrl` 都直接返回 `{}`，V8/deno_core 那边没有接
  inspector session，所以 `Debugger.scriptParsed` / `Debugger.paused` 永远
  不会来。要真支持需要接 deno_core 的 inspector，成本高，本次未做；
  `rust/obscura-kernel/cdp_breakpoints.py` 的 `capture_all` 回退路径继续用。

## kernel_patch 顺序修复

`rust/obscura-kernel/kernel_patch.py` 里 HOOKS_JS_PATCHES 中两个 worker eval
的补丁顺序写反了（"worker eval source record" 依赖 "worker bootstrap context"
先插入 `const _hookCtx`）。在干净源码（obscura `d7f03a4`）上跑
`build.sh --patch` 会直接 FAIL。已调换顺序，现在干净源码可一次打补丁成功。

## 还没做完的

虚拟机的寄存器是从哪个宿主调用拿到的 `undefined` 还没定位：
现在的插桩只能看到"断言时值为 undefined"，看不到这个值来自哪个宿主属性读取，
而给宿主对象加 Proxy 又会被 CF 检测到。下一步可以试：
- 在 Obscura 的 `<obscura:bootstrap>` 内部（引擎侧，不会被页面检测）给
  DOM wrapper 的原型链加一层记录 undefined 读取的 Proxy，只在
  `<anonymous>` 帧下记录；
- 或者把 830 KB 脚本的 opcode 表解出来，直接看失败 opcode 是"读属性"还是
  "调宿主函数"。
