# V8 行为对照测试台（67 项）

`tools/v8_behavior_probe.py` 在页面里跑 67 项行为检查，每项都拿**真 Chrome 151 的返回值**当期望值，逐项输出 `{id, what, expect, actual, pass}`。跑出来的红项就是引擎要修的清单（"红一项修一项"），测试台本身不改引擎、不做容差放水。

## 怎么跑

只需要系统自带的 `python3`（标准库 + 仓库里的 `tools/fingerprint-baseline/wsclient.py`，不需要 Playwright、不需要编译）。

```sh
# 1) 连任意 DevTools 端点（真 Chrome / fastink-engine / browser_runtime.py --cdp-port）
python3 tools/v8_behavior_probe.py --cdp http://127.0.0.1:9222

# 2) 走 FastInk 的 /render 端点
python3 tools/v8_behavior_probe.py --base-url http://127.0.0.1:8793 --policy economy

# 其它开关
python3 tools/v8_behavior_probe.py --list                  # 列出 67 项
python3 tools/v8_behavior_probe.py --cdp http://127.0.0.1:9222 --json result.json
python3 tools/v8_behavior_probe.py --cdp http://127.0.0.1:9222 --only error-stack   # 只跑某组
python3 tools/v8_behavior_probe.py --cdp http://127.0.0.1:9222 --json -             # JSON 打到 stdout
```

判定结果看两处：

- 终端：按分组打 `PASS` / `FAIL`，失败项打印 `what / expect / actual`，最后一行 `V8 behaviour parity: N/67 pass, M fail` 加失败清单。
- `--json`：`{"total": 67, "pass": N, "fail": M, "results": [...]}`，每项含 `id`、`group`、`what`、`expect`、`actual`、`pass`（页面抛异常时多一个 `error`，取到 `undefined` 时多一个 `missing`）。

退出码：`0` 全绿，`1` 有失败项，`2` 测试台自身出错（端点连不上、页面里找不到结果）。

### 两种取数方式

- `--cdp`：连 `/json/version` 拿到浏览器 WS，`Target.createTarget` 新建页面并 `Target.attachToTarget(flatten)`；连不上时退回到 `/json/list` 的第一个 page target，`Page.navigate` 过去再 `Runtime.evaluate`。测试台自带一个只监听 `127.0.0.1` 的小 HTTP 服务，探针页面从那里加载——**必须是 `127.0.0.1` 或 https**，`crypto.subtle` 只在安全上下文里存在，`about:blank` 会得到 `undefined`。
- `--base-url`：同一个探针页面自己执行 67 项，把结果 `btoa` 成一行 `V8PROBE:<base64>` 写进 `<pre>`，测试台请求 `/render?url=<本地页面>&policy=...`，再把快照里的这段 base64 抠出来解码。所以引擎要能访问 `127.0.0.1` 上的这个临时端口（服务端自己起在 `127.0.0.1:0`）。

探针页只做两件事：定义一个真·页面脚本函数 `__v8ProbeStackFrame()`（用来验证栈帧里的源链接），以及逐项 `eval` 表达式。每个表达式用 try/catch 包住，抛异常就把异常信息记到 `error` 并判红。

## 期望值怎么定的

期望值不是引擎当前返回值，而是**真 Chrome 151（Linux x86_64、headless、`en-US`、`TZ=UTC`、`http://127.0.0.1` 安全上下文页面）** 上逐项实测出来的：

```sh
python3 tools/v8_behavior_probe.py --cdp http://127.0.0.1:<真 Chrome 的 CDP 端口>
# → V8 behaviour parity: 50/50 pass, 0 fail
```

也就是说，这份测试台在真 Chrome 上必须 50/50 全绿；在引擎上跑出红项，就是引擎跟 Chrome 不一样的地方。

比较规则：

- 期望值是字面量（字符串 / 数字 / 布尔 / 数组）时做严格 JSON 相等（布尔和数字不混比、数组逐项比）。数字按 IEEE-754 双精度全值比，`0.1+0.2`、`Float32Array` 这类必须是 Chrome 那一串具体数字。
- 期望值含"天然会变"的部分（时区名、栈帧行号、`Date#toString` 的时区名）时，改判**形状**：正则匹配（输出里写作 `~ /^.../`）。
- `date.epoch-to-string` 除时区名外，本地日期时间本身也随时区平移（`TZ=America/Los_Angeles` 时 `new Date(0).toString()` 是 `Wed Dec 31 1969 16:00:00 GMT-0800 (...)`，不是 `Thu Jan 01 1970 00:00:00`）。所以这项在页面里先校验 Chrome 的 `Www Mmm DD YYYY HH:MM:SS GMT±HHMM (Zone)` 形状，再核对字符串里的本地时间按它自己声明的 GMT 偏移换算回 UTC 恰好等于 0（并和 `getTimezoneOffset()` 一致）。这样无论会话时区是 UTC 还是任意 IANA 时区都是同一条判定；期望值仍钉的是 Chrome 151 的格式，并没有放水。
- 页面抛异常或表达式返回 `undefined` 一律判红，哪怕期望值也是 falsy。

版本钉死的地方（换 Chrome 大版本要重新实测再改期望）：

| 项 | 钉的值 | 为什么会变 |
| --- | --- | --- |
| `prototype.navigator-own-count` | 81 | Chrome 每版都会增减 Navigator.prototype 的属性；headless 与带界面版本、以及 `about:blank` 不安全上下文上的数字都不同（实测 about:blank 只有 36） |
| `prototype.screen-own-count` | 12 | 同上（about:blank 上实测 10） |
| `error-stack.first-line` | `TypeError: Cannot read properties of null (reading 'x')` | 这是 V8 自己的报错文案，换 V8 版本会变 |
| `intl.number-de-DE` | `1.234.567,89` | 依赖 ICU/CLDR 的 locale 数据；`en-US` 分组规则最稳定 |
| `intl.dtf-calendar` / `numbering-system` | `gregory` / `latn` | 默认 locale 为 `en-US` 时的解析结果 |

## 67 项分别测什么

| # | id | 分组 | 测什么 | 期望（真 Chrome 151） |
| --- | --- | --- | --- | --- |
| 1 | `error-stack.first-line` | error-stack | TypeError stack starts with `TypeError: <message>` | `"TypeError: Cannot read properties of null (reading 'x')"` |
| 2 | `error-stack.frame-shape` | error-stack | stack frame line has Chrome's `    at <fn> (<file>:<line>:<col>)` shape | `true` |
| 3 | `error-stack.source-url` | error-stack | stack frame from a page script carries the page URL as source link | `true` |
| 4 | `error-stack.empty-message` | error-stack | `new Error()` first line is just `Error` (no trailing colon) | `"Error"` |
| 5 | `error-stack.custom-name` | error-stack | setting `name` on an Error changes the stack first line | `"CustomError: m"` |
| 6 | `native.navigator-getter` | native-toString | Navigator.prototype.userAgent getter stringifies as native code | `"function get userAgent() { [native code] }"` |
| 7 | `native.navigator-ctor` | native-toString | Navigator constructor stringifies as native code | `"function Navigator() { [native code] }"` |
| 8 | `native.fetch` | native-toString | fetch stringifies as native code | `"function fetch() { [native code] }"` |
| 9 | `native.performance-now` | native-toString | performance.now stringifies as native code | `"function now() { [native code] }"` |
| 10 | `native.alert` | native-toString | window.alert stringifies as native code | `"function alert() { [native code] }"` |
| 11 | `native.function-toString` | native-toString | Function.prototype.toString itself stringifies as native code | `"function toString() { [native code] }"` |
| 12 | `tag.navigator` | object-toString | navigator tag is [object Navigator] | `"[object Navigator]"` |
| 13 | `tag.screen` | object-toString | screen tag is [object Screen] | `"[object Screen]"` |
| 14 | `tag.window` | object-toString | window tag is [object Window] | `"[object Window]"` |
| 15 | `tag.crypto` | object-toString | crypto tag is [object Crypto] | `"[object Crypto]"` |
| 16 | `tag.subtle-crypto` | object-toString | crypto.subtle tag is [object SubtleCrypto] (needs a secure context) | `"[object SubtleCrypto]"` |
| 17 | `tag.offline-audio-context` | object-toString | OfflineAudioContext instance tag is [object OfflineAudioContext] | `"[object OfflineAudioContext]"` |
| 18 | `tag.html-canvas-element` | object-toString | canvas element tag is [object HTMLCanvasElement] | `"[object HTMLCanvasElement]"` |
| 19 | `tag.css-style-declaration` | object-toString | element.style tag is [object CSSStyleDeclaration] | `"[object CSSStyleDeclaration]"` |
| 20 | `prototype.navigator-chain` | prototype-chain | navigator -> Navigator.prototype -> Object.prototype | `["Navigator", "Navigator", "Object"]` |
| 21 | `prototype.screen-chain` | prototype-chain | screen -> Screen.prototype -> EventTarget.prototype -> Object.prototype | `["Screen", "Screen", "EventTarget", "Object"]` |
| 22 | `prototype.navigator-own-count` | prototype-chain | own property count of Navigator.prototype (Chrome 151: 81) | `81` |
| 23 | `prototype.screen-own-count` | prototype-chain | own property count of Screen.prototype (Chrome 151: 12) | `12` |
| 24 | `prototype.window-chain` | prototype-chain | window -> Window.prototype -> WindowProperties.prototype -> EventTarget.prototype | `["[object Window]", "[object Window]", "[object WindowProperties]", "[object EventTarget]"]` |
| 25 | `intl.dtf-locale` | intl | Intl.DateTimeFormat().resolvedOptions().locale is en-US | `"en-US"` |
| 26 | `intl.dtf-calendar` | intl | resolvedOptions().calendar is gregory | `"gregory"` |
| 27 | `intl.dtf-numbering-system` | intl | resolvedOptions().numberingSystem is latn | `"latn"` |
| 28 | `intl.dtf-timezone` | intl | resolvedOptions().timeZone is an IANA zone name | `~ /^(UTC\|Etc/UTC\|[A-Za-z_]+(\/[A-Za-z0-9_+\-]+)+)$/` |
| 29 | `intl.number-en-US` | intl | Intl.NumberFormat('en-US') groups with commas and a dot | `"1,234,567.89"` |
| 30 | `intl.number-de-DE` | intl | Intl.NumberFormat('de-DE') groups with dots and a comma | `"1.234.567,89"` |
| 31 | `intl.date-fixed-format` | intl | Intl.DateTimeFormat en-US UTC numeric date formats as MM/DD/YYYY | `"01/01/2027"` |
| 32 | `date.parse-iso-date` | date | Date.parse('2027-01-01') is UTC midnight in ms | `1798761600000` |
| 33 | `date.parse-invalid` | date | invalid date strings parse to NaN, not a guess | `true` |
| 34 | `date.epoch-to-string` | date | `new Date(0).toString()` has Chrome's `Www Mmm DD YYYY HH:MM:SS GMT±HHMM (Zone)` shape for the session timezone | `true`（形状 + 与本地偏移自洽，见下） |
| 35 | `date.epoch-to-iso` | date | new Date(0).toISOString() is the exact ISO epoch | `"1970-01-01T00:00:00.000Z"` |
| 36 | `json.double-precision` | json-number | JSON.stringify(0.1+0.2) keeps full IEEE-754 precision | `"0.30000000000000004"` |
| 37 | `json.negative-zero` | json-number | JSON.stringify(-0) is '0' | `"0"` |
| 38 | `json.non-finite` | json-number | NaN / Infinity serialize as null | `"{\"a\":null,\"b\":null,\"c\":null}"` |
| 39 | `json.number-format` | json-number | number-to-string uses V8's shortest round-trip and exponent rules | `"[1e+21,1e-7,100000000000000000000]"` |
| 40 | `performance.time-origin-integer` | performance | performance.timeOrigin is a high-resolution float, not an integer | `false` |
| 41 | `performance.time-origin-epoch` | performance | performance.timeOrigin is a wall-clock epoch close to Date.now() | `true` |
| 42 | `performance.now-precision` | performance | performance.now() advances with sub-millisecond resolution | `true` |
| 43 | `structured-clone.roundtrip` | collections | structuredClone preserves nested objects, Map, Date and TypedArray | `[3, "x", "1970-01-01T00:00:00.000Z", 2, true]` |
| 44 | `structured-clone.function-throws` | collections | structuredClone rejects functions with DataCloneError | `"DataCloneError"` |
| 45 | `weakref.deref` | collections | WeakRef.deref returns the live target | `true` |
| 46 | `typedarray.float32-rounding` | collections | Float32Array rounds 0.1 to single precision | `0.10000000149011612` |
| 47 | `typedarray.uint8-wrap-and-clamp` | collections | Uint8Array wraps modulo 256 while Uint8ClampedArray clamps | `[0, 255, 255, 0, 2]` |
| 48 | `array.sort-lexicographic` | collections | Array.prototype.sort without a comparator sorts as strings | `[1, 10, 9]` |
| 49 | `event.synthetic-click-is-trusted` | events | el.click() dispatches an event with isTrusted === false | `false` |
| 50 | `event.constructed-is-trusted` | events | new Event('x').isTrusted is false | `false` |
| 51 | `error-stack.async-frame` | error-stack | stack propagated through `await` carries Chrome's `at async <fn> (url:line:col)` frame | `true` |
| 52 | `error-stack.async-top-frame` | error-stack | the throwing async function itself is a normal `at <fn>` frame | `true` |
| 53 | `triple.navigator-getter-descriptor` | triple-check | Navigator.prototype.userAgent: native getter, no setter, enumerable, configurable | `["function get userAgent() { [native code] }","undefined",true,true]` |
| 54 | `triple.screen-getter-descriptor` | triple-check | Screen.prototype.width descriptor | `["function get width() { [native code] }","undefined",true,true]` |
| 55 | `triple.navigator-getter-object-create` | triple-check | getter on Object.create(Navigator.prototype) throws Illegal invocation | `"TypeError: Illegal invocation"` |
| 56 | `triple.screen-getter-object-create` | triple-check | getter on Object.create(Screen.prototype) throws Illegal invocation | `"TypeError: Illegal invocation"` |
| 57 | `triple.navigator-getter-proxy-receiver` | triple-check | getter with a Proxy receiver throws Illegal invocation | `"TypeError: Illegal invocation"` |
| 58 | `triple.navigator-proxy-read` | triple-check | navigator.userAgent read through a Proxy throws Illegal invocation | `"TypeError: Illegal invocation"` |
| 59 | `triple.networkinfo-tag` | triple-check | navigator.connection tag | `"[object NetworkInformation]"` |
| 60 | `triple.networkinfo-getter-descriptor` | triple-check | NetworkInformation.prototype.downlink descriptor | `["function get downlink() { [native code] }","undefined",true,true]` |
| 61 | `triple.networkinfo-getter-forged-receiver` | triple-check | NetworkInformation getter on a forged receiver throws Illegal invocation | `"TypeError: Illegal invocation"` |
| 62 | `triple.define-getter-native` | triple-check | Object.prototype.__defineGetter__ stringifies as native | `"function __defineGetter__() { [native code] }"` |
| 63 | `triple.define-getter-roundtrip` | triple-check | __defineGetter__ / __lookupGetter__ still work | `[7,true,true]` |
| 64 | `triple.navigator-lookup-getter` | triple-check | Navigator.prototype.__lookupGetter__ equals the descriptor getter | `true` |
| 65 | `triple.navigator-constructor-name` | triple-check | Navigator / Screen constructor names | `["Navigator","Navigator",true,"Screen"]` |
| 66 | `triple.uadata-tag` | triple-check | navigator.userAgentData tag | `"[object NavigatorUAData]"` |
| 67 | `triple.uadata-getter-forged-receiver` | triple-check | NavigatorUAData getter on a forged receiver throws Illegal invocation | `"TypeError: Illegal invocation"` |

## 怎么判定 / 怎么用来修

1. 先让 `--cdp` 真 Chrome 跑成 50/50，确认测试台本身没写错期望。
2. 同样 50 项打到 `fastink-engine`（`--cdp` 或 `--base-url`），失败清单按分组看：
   - `error-stack` 红：栈格式/行号/源链接不对，通常是 Error.stack 生成逻辑不是 V8 的形状。
   - `native-toString` 红：伪装是真 JS 函数而不是原生 getter/函数（`[native code]` 缺失）。
   - `object-toString` 红：内置对象缺少 `Symbol.toStringTag` 或接口名（`Navigator` / `Screen` / `OfflineAudioContext` / `SubtleCrypto` 等）。
   - `prototype-chain` 红：原型链缺层（`Screen -> EventTarget`、`Window -> WindowProperties -> EventTarget`）或原型上自身属性数量对不上。
   - `intl` 红：ICU 数据缺失或默认 locale/时区不是 `en-US` / IANA 名。
   - `date` 红：`Date.parse` 边界处理或 `toString` 格式不是 Chrome 的形状。
   - `json-number` 红：数字转字符串不是最短往返算法（`1e21` 会变 `1000000000000000000000` 之类）。
   - `performance` 红：`timeOrigin` 整数化（Chrome 是带小数的高精度浮点）或 `now()` 只有毫秒精度。
   - `collections` 红：`structuredClone` 语义（`DataCloneError`、Map/Date/TypedArray 保留）、`WeakRef`、TypedArray 截断/回绕、`Array#sort` 默认按字符串比较。
   - `events` 红：合成事件的 `isTrusted` 被写成 `true` 或缺失。
3. 每修完一项重跑对应分组（`--only <分组前缀>`），直到 50/50。

## 不在本测试台范围内的

布局几何（`tools/layout_diff.py`）、Canvas/WebGL/音频指纹、TLS/JA4/Client Hints、字体度量、以及 CreepJS 这类整站检测，各有自己的脚本；本文件只管"JS 语义与浏览器对象表面"这 50 项。

## 引擎实测（CAPY-330）

最新 main + kernel_patch 编出的引擎，`fastink-engine --policy economy --obscura-stealth --spoof identity` 起服务后跑 `--base-url`：**48/50**，红项 2 条，属于「已知差异、不影响 CreepJS 判定」：

| id | 引擎实际 | 期望 | 原因 |
| --- | --- | --- | --- |
| `prototype.navigator-own-count` | 17 | 81 | Obscura 没有 Chrome 那 60 多个 Navigator 成员（hid/serial/bluetooth/ink/…）；CreepJS 不按属性个数判 lie，凑假属性反而制造新的 lie。 |
| `date.epoch-to-string` | `Thu Jan 01 1970 00:00:00 GMT-0500 (Eastern Standard Time)` | `... GMT+0000 (…)` | 期望值钉的是 TZ=UTC 的 Chrome；引擎按会话身份输出真实时区。格式本身一致，只差偏移。 |

另外 `intl.dtf-locale` 用 `en-US` 身份时是绿的，身份 locale 换成别的语言（随机 seed）会跟着变红，同属「身份决定」的差异。

修掉的 18 条（详见报告 CAPY-330）：Gecko surface 只在 Firefox UA 下启用、native source / getter 标记、Crypto 等 `Symbol.toStringTag`、Window/Screen 原型链、`performance.now()` 换成引擎亚毫秒秒表 + 浮点 `timeOrigin`。

## 引擎实测（CAPY-341）：带 / 不带原生 device profile 对照

2027-01-01 在最新 main（`6b8848f`）+ kernel_patch 上编出服务与引擎，同一台机上跑 `--base-url`，两组只差一个变量：

- **带 profile**：服务把 `FASTINK_DEVICE_PROFILE` + `TZ` 交给引擎，页面里 `globalThis.__obscura_native_profile === true`，`navigator` / `screen` / `Intl` 读引擎的原生 V8 getter。
- **不带 profile**：启动引擎前 unset 这两个环境变量（引擎仍是同一份二进制）。注：该轮之后 `spoof_identity.js` 已整份删除（阶段 1 残留清理），「不带 profile」的 JS 伪装层不再存在。

| 运行 | 通过 | 红项 |
| --- | --- | --- |
| 带 profile（4 个随机会话身份） | 47/50 × 4 | 每次都含 `prototype.navigator-own-count`（实际 29）与 `date.epoch-to-string`；会话 locale 不是 `en-US` 时再加 `intl.dtf-locale`（4 次分别是 pt-BR / en-IN / de-DE / fr-FR） |
| 不带 profile（4 个随机会话身份） | 47/50 × 3、48/50 × 1 | 同上（`prototype.navigator-own-count` 实际 17；那 1 次 48/50 正好抽到 `en-US` 身份） |

- 两组的红项集合完全一致（只差随机 locale 那条），`3037ddb` 的 profile 透传没有改变 50 项得分。历史上记录的 32/50 → 48/50（红项 18 → 2）来自 CAPY-330 的 V8 修复（见上一节），不是 profile 传递带来的。
- 原生 getter 把 `Navigator.prototype` 自有属性数从 17 提到 29（仍不是 Chrome 151 的 81，缺的是引擎没实现的 Web API）。
- `native.navigator-getter`、`native.navigator-ctor`、`prototype.screen-chain` 两条路径都是绿的：原生路径是 V8 `FunctionTemplate` getter，JS 路径是 `spoof_identity.js` 的 `_markNativeGetter`。
- 带 profile 时页面读到的就是会话身份本身：实测 `navigator.userAgent` = 会话的 Mac Chrome 144、`navigator.platform` = `MacIntel`、`screen.width` = 会话的 2560、`Intl.DateTimeFormat().resolvedOptions().timeZone` = 会话的 `America/Chicago`；同一请求 `/render` 返回 `backend_used` / `session_id` / `identity_hash` / `challenge_detected` 四个字段齐全。

## 引擎实测（CAPY-356）：50/50

2027-01-02 在最新 main（`6d03062`）+ kernel_patch 上编出 release-dist，用 20270101 身份（Linux Chrome 147、`en-US`、`TZ=America/Los_Angeles`）起 `obscura --stealth --allow-private-network serve --port 9333`，`--cdp` 跑探针：**50/50 pass, 0 fail**。

- `prototype.navigator-own-count`：29 → 81。`Navigator.prototype` 的自有属性名称集合与真 Chromium（本机 156 实测，同为 81 项）**完全一致**（无多余、无缺失）；原型上每个 getter / 方法 `toString()` 都是 `[native code]`，`Object.getOwnPropertyNames(navigator)` 为 `[]`（原来散落在实例上的 14 个自有属性搬到了原型）。实现：`device_profile.rs` 的 `install()` 收割实例自有属性、按 Chrome 名单补原生 getter / 方法，并在原生 profile 模式下不再注册桌面 Chrome 没有的 `globalPrivacyControl` / `share` / `canShare`。
- `date.epoch-to-string`：**探针期望值问题**，不是引擎问题。旧正则把 `Thu Jan 01 1970 00:00:00` 写死在 UTC；会话时区不是 UTC 时 `new Date(0).toString()` 的日期时间会整体平移（`America/Los_Angeles` 下实测 `Wed Dec 31 1969 16:00:00 GMT-0800 (Pacific Standard Time)`，格式与 Chrome 完全一致）。现在这项校验 Chrome 的完整格式形状，并用字符串里声明的 GMT 偏移反推 UTC 必须等于 0（和 `getTimezoneOffset()` 一致），在 UTC 与非 UTC 时区下判定一致。


## 2027-01-02：67 项 + 原生化复核

新增 17 项（`error-stack.async-*` 2 项、`triple-check` 15 项），把「每个被伪装属性过三重检查」（`Function.prototype.toString`、`Object.getOwnPropertyDescriptor`、Proxy / 伪造 receiver）和 Error.stack 的 async 帧纳入门线。跑法不变；`--json` 的 `total` 现在是 67。

本轮实测（2027-01-02，临时机 f6b864，obscura release-dist，20270101 身份 `en-US` / `America/Los_Angeles`）：
- 50 项旧探针 + 17 项新探针：**67/67 pass, 0 fail**。
- 修复前基线（同一构建前）：62/67，红的是 `triple.navigator-getter-object-create`、`triple.screen-getter-object-create`、`triple.networkinfo-*` 3 项。
