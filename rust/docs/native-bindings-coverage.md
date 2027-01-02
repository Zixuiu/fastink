# 身份面原生 getter 覆盖表（wave 2）

阶段 1 的收尾：把 `navigator.plugins` / `navigator.mimeTypes`、`navigator.getBattery` +
`BatteryManager`、`speechSynthesis` + `SpeechSynthesisVoice`、`window.screenLeft` /
`screenTop` / `screenX` / `screenY`、`navigator.getGamepads` / `sendBeacon` /
`javaEnabled` 从 `bootstrap.js` 的 JS 实现搬进 V8 原生接口，和已有的
navigator / screen / `NavigatorUAData` / `connection` / viewport 原生 getter 合成一张
完整身份面。

实现只在两处：

- `rust/device-profile/src/native_bindings.rs`：新增 `SurfacesData` 与
  `install_surfaces()`，用 `v8::FunctionTemplate` + `Object.defineProperty` 装
  `PluginArray` / `Plugin` / `MimeTypeArray` / `MimeType` / `BatteryManager` /
  `SpeechSynthesis` / `SpeechSynthesisVoice` 的构造函数、原型 getter / 方法，以及
  window 位置 getter。所有方法用 `ConstructorBehavior::Throw` 创建，和 Chrome 一样
  没有 `.prototype` 属性、不能被 `class extends`。
- `rust/obscura-kernel/kernel_patch.py` 的 `DEVICE_PROFILE_RS`：`install()` 末尾
  `install_profile_surfaces()` 把 profile 的 plugins / mimeTypes / battery /
  speechVoices 交给 `native_bindings::install_surfaces()`。

## 原生面（原型成员 toString 全部为 `[native code]`）

`native_probe.py` 对下列原型的每一个 getter / 方法逐一取
`Function.prototype.toString.call(fn)`，非 native 成员数 **0**：

| 接口 | 成员 |
| --- | --- |
| `Navigator.prototype` | userAgent / appName / appVersion / appCodeName / platform / product / productSub / vendor / vendorSub / language / languages / hardwareConcurrency / deviceMemory / maxTouchPoints / webdriver / cookieEnabled / onLine / pdfViewerEnabled / doNotTrack / plugins / mimeTypes / userAgentData / connection / getBattery / getGamepads / sendBeacon / javaEnabled 等 |
| `NavigatorUAData.prototype` | brands / mobile / platform getter + `getHighEntropyValues` / `toJSON` |
| `NetworkInformation.prototype` | effectiveType / downlink / rtt / saveData / type / downlinkMax / onchange getter + add/removeEventListener / dispatchEvent |
| `PluginArray.prototype` | length getter + item / namedItem / refresh + entries / forEach / keys / values / `Symbol.iterator` |
| `Plugin.prototype` | name / filename / description / length getter + item / namedItem + 迭代器 |
| `MimeTypeArray.prototype` | length getter + item / namedItem + 迭代器 |
| `MimeType.prototype` | type / description / suffixes / enabledPlugin getter |
| `BatteryManager.prototype` | charging / chargingTime / dischargingTime / level getter + on*change + add/removeEventListener / dispatchEvent |
| `SpeechSynthesis.prototype` | pending / speaking / paused getter + onvoiceschanged + speak / cancel / pause / resume / getVoices |
| `SpeechSynthesisVoice.prototype` | voiceURI / name / lang / localService / default getter |
| `Screen.prototype` | width / height / availWidth / availHeight / availLeft / availTop / colorDepth / pixelDepth / isExtended / orientation |
| `window` | innerWidth / innerHeight / outerWidth / outerHeight / devicePixelRatio / screenLeft / screenTop / screenX / screenY getter + `speechSynthesis` getter |
| `Intl.*` | 全部构造函数保持 V8 / ICU 原生内建，不包 JS Proxy |

`navigator` 自身没有可枚举自有属性（`Object.getOwnPropertyNames(navigator)` 为空），
`Object.getPrototypeOf(navigator) === Navigator.prototype`，
`Object.prototype.toString.call(navigator) === "[object Navigator]"`。

伪造接收者（`Object.create(Navigator.prototype)` / `Object.create(Plugin.prototype)`）
调用这些 getter 一律抛 `TypeError: Illegal invocation`（`v8::Private` brand）。

## 实测值（en-US，`FASTINK_DEVICE_PROFILE=tools/device-profile-surface-sample.json`）

| API | 实测值 |
| --- | --- |
| `navigator.userAgent` | `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/147.0.0.0 Safari/537.36` |
| `navigator.platform` / `language` / `languages` | `Linux x86_64` / `en-US` / `["en-US","en"]` |
| `navigator.hardwareConcurrency` / `deviceMemory` / `maxTouchPoints` / `webdriver` | `8` / `8` / `0` / `false` |
| `navigator.cookieEnabled` / `onLine` / `pdfViewerEnabled` / `doNotTrack` | `true` / `true` / `true` / `null` |
| `navigator.plugins.length` / names | `5` / `PDF Viewer`, `Chrome PDF Viewer`, `Chromium PDF Viewer`, `Microsoft Edge PDF Viewer`, `WebKit built-in PDF` |
| `navigator.plugins[0]` | `name=PDF Viewer` `filename=internal-pdf-viewer` `description=Portable Document Format`，2 个 mimeType（`application/pdf`、`text/pdf`） |
| `navigator.mimeTypes` | `application/pdf`（`pdf`）、`text/pdf`（`pdf`），`enabledPlugin.name = PDF Viewer` |
| plugins 形状 | `Object.prototype.toString.call(plugins) = [object PluginArray]`、`plugins[0] = [object Plugin]`、`plugins[0] !== plugins[0]`（每次取都是新对象）、`Object.keys(plugins) = ["0".."4"]`、`Object.getOwnPropertyDescriptor(plugins,'PDF Viewer').enumerable = false`、`plugins['PDF Viewer'].name = "PDF Viewer"`、`Object.keys(plugins[0]) = ["0","1"]`、`Object.getPrototypeOf(plugin[0]).constructor.name = MimeType` |
| `navigator.connection` | `effectiveType=4g` `downlink=10` `rtt=50` `saveData=false` `type=wifi` `downlinkMax=Infinity` `[object NetworkInformation]` |
| `navigator.getBattery()` | `charging=true` `chargingTime=0` `dischargingTime=Infinity` `level=1` `[object BatteryManager]` |
| `speechSynthesis` | `[object SpeechSynthesis]` `pending=0` `speaking=false` `paused=false` |
| `speechSynthesis.getVoices()` | `[{name:"Google US English", lang:"en-US", localService:true, default:true, voiceURI:"Google US English"}]`，`[object SpeechSynthesisVoice]` |
| `screen` | `1920x1080`，`availLeft=0` `availTop=0`，`colorDepth=24` `pixelDepth=24`，`window.screenLeft/screenTop/screenX/screenY = 0` |
| `navigator.userAgentData` | `brands=[Chromium 147, Google Chrome 147, Not.A/Brand 8]` `mobile=false` `platform=Linux` `[object NavigatorUAData]` |
| `getHighEntropyValues([...])` | `architecture=x86` `bitness=64` `model=""` `platformVersion=6.5.0` `uaFullVersion=147.0.0.0` `wow64=false` `formFactors=["Desktop"]` `fullVersionList=[Chromium 147.0.0.0, Google Chrome 147.0.0.0, Not.A/Brand 8.0.0.0]` `mobile=false` |
| `Intl.DateTimeFormat().resolvedOptions()` | `locale=en-US` `timeZone=America/New_York` `calendar=gregory` `numberingSystem=latn` `hourCycle=h12` |
| `Intl.NumberFormat().resolvedOptions()` | `locale=en-US` `numberingSystem=latn`；`(1234567.89).toLocaleString() = "1,234,567.89"` |

## 非 en 身份实测（同一引擎二进制，只换 FASTINK_DEVICE_PROFILE + TZ）

| 项 | ja-JP | de-DE |
| --- | --- | --- |
| `navigator.language` / `languages` | `ja-JP` / `["ja-JP","ja"]` | `de-DE` / `["de-DE","de","en"]` |
| `Intl` locale / timeZone | `ja-JP` / `Asia/Tokyo` | `de-DE` / `Europe/Berlin` |
| `Intl` calendar / numberingSystem / hourCycle | `gregory` / `latn` / `h23` | `gregory` / `latn` / `h23` |
| `(1234567.89).toLocaleString()` | `1,234,567.89` | `1.234.567,89` |
| `new Date(1700000000000).toString()` | `Wed Nov 15 2023 07:13:20 GMT+0900 (日本標準時)` | `Tue Nov 14 2023 23:13:20 GMT+0100 (Mitteleuropäische Normalzeit)` |
| `speechSynthesis.getVoices()[0]` | `Google 日本語` / `ja-JP` | `Google Deutsch` / `de-DE` |
| `v8_behavior_probe.py` | 67/67 | 67/67 |

## 验收数字

- `tools/v8_behavior_probe.py --cdp <engine>`：en-US / ja-JP / de-DE 均 **67/67 pass, 0 fail**。
- CreepJS（本地镜像 `creepjs-local`）：en-US / ja-JP / de-DE 均 `chromium: false`、
  `headless 0%`、`stealth 0%`、`lies` 为空（0 个 lie 属性）。
- `native_probe.py`：原型非 native 成员 0；伪造接收者抛 `TypeError: Illegal invocation`。
- `rust/obscura-kernel/test_kernel_patch_idempotency.py`：PASS（首次 271 文件，二次 0 改动）。

## 复现命令

```sh
# 1) 补丁 + 编译（同一台临时机，一机一路）
cd /root/obscura
flock /tmp/cargo-build.lock -c '
  python3 <repo>/rust/obscura-kernel/kernel_patch.py /root/obscura &&
  cargo build --profile release-dist -p obscura-cli --bins --features render,stealth,native-webgl -j4'

# 2) 起 CDP 服务（带设备身份）
FASTINK_DEVICE_PROFILE="$(cat profile.json)" TZ=America/New_York \
  /root/obscura/target/release-dist/obscura --stealth --allow-private-network serve --port 9510 --host 127.0.0.1 &

# 3) 探针
python3 tools/v8_behavior_probe.py --cdp http://127.0.0.1:9510
python3 tools/device_profile_surface_probe.py --binary <obscura> --profile profile.json --stealth
```

## 已知缺口（本轮未处理）

- `navigator.mediaDevices` / `permissions` / `storage` / `geolocation` / `serviceWorker` /
  `clipboard` 仍是 bootstrap JS 对象（getter 已是原生，返回的对象内部方法为 JS），
  不在本轮清单里。
- `bootstrap.js` 的 `Function.prototype.toString` 覆盖仍在（给其它 JS 实现的 DOM 门面
  打 `[native code]` 标记）；要删它得把整个 DOM 搬进 Rust。
- CreepJS 的 `like headless` 在用 `tools/device-profile-surface-sample.json` 当
  `FASTINK_DEVICE_PROFILE` 时为 13%（`hasSwiftShader`、`noTaskbar` 两项），根因是这个
  验收样例本身像无头机（`availHeight == height`、SwiftShader 渲染串），不是引擎行为
  （CAPY-409：同一二进制用线上真实下发的档案跑为 0%）。样例已改为 `Mesa` /
  `llvmpipe (LLVM 18.1.8, 256 bits)` 与 `availHeight 1040`，`device_profile_surface_probe.py`
  载入档案时会校验这两点。
