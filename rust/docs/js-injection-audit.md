# kernel_patch.py 对 bootstrap.js 的注入盘点（2027-01-02）

阶段 1 的目标是把身份伪装从 page-side JavaScript 下沉到 Rust 原生 op / V8 `FunctionTemplate` getter。这份文档记录 `rust/obscura-kernel/kernel_patch.py` 里仍然写进 `crates/obscura-js/js/bootstrap.js` 的每一块注入，逐项分类：**已原生化**、**op 背书的 DOM 门面（保留）**、**仍为 JS 的伪装（遗留）**。

生产路径只有一个：FastInk 服务把会话的 DeviceProfile 通过 `FASTINK_DEVICE_PROFILE` + `TZ` 交给引擎（`__obscura_native_profile === true`），所有身份值必须来自 Rust 的 V8 getter。下表以这条路径为准。

## 1. 已原生化（本轮）

| 项目 | 旧位置（bootstrap.js） | 现在 | 三重检查 |
| --- | --- | --- | --- |
| `navigator.userAgent / platform / language / languages / hardwareConcurrency / deviceMemory / maxTouchPoints / webdriver / ...` | JS getter (`_obscuraPersona` / `_obscuraInstallTimezone`) | `crates/obscura-js/src/device_profile.rs` 的 V8 `FunctionTemplate` getter（`install()`） | toString / descriptor / Proxy 均有探针 |
| `screen.width / height / avail* / colorDepth / pixelDepth / orientation` | JS `Screen` 类 | 同上 | 同上 |
| `navigator.userAgentData` / `NavigatorUAData` | bootstrap 的 JS 对象字面量 | `device-profile/src/native_bindings.rs` 的 V8 getter + `getHighEntropyValues` / `toJSON` | 新增 `[object NavigatorUAData]` 与伪造 receiver 探针 |
| window `innerWidth/innerHeight/outerWidth/outerHeight/devicePixelRatio` | JS 对象 | `native_bindings.rs` 原生读写 accessor | 既有探针 |
| `navigator.connection` / `NetworkInformation` | bootstrap 的 `class NetworkInformation`（JS getter，`[object Object]`、`enumerable:false`） | **本轮新增**：`device_profile.rs` 用 V8 原生构造函数 + 原型 getter / 方法重装，`__obscura_connection` 指向实例 | descriptor/getter/native toString/tag/伪造 receiver 5 条探针 |
| Intl / Date 时区 | `_obscuraInstallTimezone` 的 JS Proxy + Date 重写 | 原生 profile 模式下 `runtime.rs` 在 isolate 创建前设置 `TZ` + `v8::icu::set_default_locale`；`_obscuraInstallTimezone` 只在 `!__obscura_native_profile` 时执行 | `date.epoch-to-string`、`intl.*` |
| canvas / audio 噪点 | JS 噪点循环 | `device-profile/src/noise.rs` + `op_obscura_canvas_noise` / `op_obscura_audio_noise`；bootstrap 只剩调用 op 的薄包装 | 既有 noise 探针 |
| 字体可用性 | JS 字体池 | `op_obscura_font_available` + profile 字体表；bootstrap 的 `_obscuraFontAvailable` 只做 op 调用 | browserleaks fonts |
| WebGL vendor / renderer 值 | JS Firefox 表（已删） | profile globals → WebGL helper；bootstrap 的 `getParameter` 只做转发 | WebGL params 78 / exts 66 |
| `spoof_identity.js` 页面 init script | 1328 行 JS | 已删除（`rust/src/worker/spoof.rs` 一并删除） | — |

## 2. 伪装 / 身份相关但仍然在 JS（逐项判断）

| 块 | 现状 | 能否原生化 | 本轮处置 |
| --- | --- | --- | --- |
| `navigator.plugins` / `mimeTypes`（`PluginArray` / `Plugin` / `MimeTypeArray` / `MimeType`） | bootstrap 里的 JS 类，实例由 `__obscura_plugins` 全局交给原生 getter；getter 靠 JS 的 `Function.prototype.toString` 覆盖伪装成 native | 可以：用 V8 构造函数 + 原生 getter 重做四个接口（索引属性 + 命名属性 + `length`），工作量和风险中等 | **遗留**（CreepJS lies 0 保持；列入下一轮） |
| `navigator.getBattery()` 返回的 `BatteryManager` | JS 对象字面量，`_fp` 种子值 | 可以：Rust 造实例 + 原生 getter | 遗留 |
| `navigator.mediaDevices` / `permissions` / `storage` / `geolocation` / `serviceWorker` / `clipboard` / `credentials` | bootstrap JS 对象（方法用 `_markNative` 标记） | 可以但要逐接口搬 V8 方法，收益低于 plugins/connection | 遗留 |
| `navigator.share` / `canShare` | JS 方法；原生 profile 安装时 `device_profile::install` 会把它们从 `Navigator.prototype` 删除（桌面 Chrome 没有） | — | 已由原生安装步骤清理 |
| `Function.prototype.toString` 覆盖（`_nativeFns` / `_nativeStr` / `_functionToString`） | 仍存在，用来给仍由 JS 实现的 DOM 成员打 `[native code]` 标记 | 只有把全部 DOM 搬进 Rust 才能删；本轮保留（探针 `native.function-toString` 绿） | 保留（属 DOM 门面） |
| `_obscuraFamilySurface` 的 Firefox 分支（`oscpu` / `buildID` / `doNotTrack` / `serial`） | `_obscuraIsFirefox()` 下的死代码（引擎只发 Chrome UA），但仍在 bootstrap 源里 | 可删；`kernel_patch` 的 `FIREFOX_IDENTITY_PATCHES` 被后续 device-profile 锚点串联，删除需要同时改锚点 | 遗留（不可达） |
| `_obscuraPersona` 的屏幕/硬件/GPU 池 | 原生 profile 下已被 `__obscura_profile_*` / `__obscura_hw` / `__obscura_mem` 覆盖；仅非 profile 兜底 | — | 保留（fallback） |
| `Intl.DateTimeFormat` Proxy、`Date.prototype.*` 重写 | 只在非 profile 模式启用 | 原生模式已跳过 | 保留（fallback） |

## 3. 非伪装（DOM 门面 / 引擎功能，保留）

这些块不提供「身份值」，而是 Obscura 用 JS 实现的 DOM/引擎语义，本轮的「原生化」不适用于它们：

- `_obscuraReapplyNativeMarks` 与 `_markBuiltinsNative`：snapshot 恢复后重新给内建函数打标记（DOM 类仍是 JS 实现）。
- `_hideInternalsFromReflection`：把 `__obscura_*` 内部全局从反射 API 里过滤掉。
- `innerText` 表格/`<pre>` 排版（`RESIDUAL_BOOTSTRAP_PATCHES`）、存储子系统、暗色模式、hooks、Web API surface 补齐（`WEBAPI_PATCHES`）、Service Worker sandbox scope / Plugin 原型修正（`apply_creepjs_navigator_lies`）。
- `_obscuraFontAvailable` / `_obscuraNoise*`：调用 Rust op 的薄包装，不含身份数据。

## 4. 三重检查约定（新增探针）

`tools/v8_behavior_probe.py` 从 50 项扩到 **67 项**，新增：

- `triple.navigator-getter-descriptor` / `triple.screen-getter-descriptor`：`Function.prototype.toString` 为 `[native code]`、无 setter、`enumerable: true`、`configurable: true`；
- `triple.navigator-getter-object-create` / `triple.screen-getter-object-create`：在 `Object.create(Navigator.prototype)` 上调用 getter 必须抛 `TypeError: Illegal invocation`（Rust 侧的私有 brand）；
- `triple.navigator-getter-proxy-receiver` / `triple.navigator-proxy-read`：Proxy 接收者必须抛 `Illegal invocation`（`Value::is_proxy()` 显式拒绝）；
- `triple.networkinfo-*`：原生 `NetworkInformation` 的 tag、descriptor、伪造接收者；
- `triple.uadata-*`：`NavigatorUAData` 的 tag 与伪造接收者；
- `triple.define-getter-native` / `triple.define-getter-roundtrip` / `triple.navigator-lookup-getter` / `triple.navigator-constructor-name`：`__defineGetter__` / `__lookupGetter__`、构造函数 `name`；
- `error-stack.async-frame` / `error-stack.async-top-frame`：`await` 传播后的 `at async <fn>` 栈帧。
