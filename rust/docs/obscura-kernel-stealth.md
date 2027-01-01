# Obscura kernel stealth patch (canvas / audio / WebGL / timezone / fonts / speech)

> **口径说明**：本文是历史记录，写于单二进制单引擎合入之前。文中的「Camoufox」/「Obscura」是当时并排跑的对照臂（用来量差距和抄算法与分布数据），不是现在的交付物。现在的 fastink 只有一个可执行文件 `fastink-engine`、一个引擎；`policy=economy|stealth` 是同一引擎的两档 profile 难度（`economy` 普通消费者设备 / `stealth` 企业无 GPU、软件渲染的高匿名设备），不是两个后端。

> 本轮交付不再以 Camoufox 进程存在为前提，Camoufox 只贡献 profile 分布数据。

Moves the fingerprint surfaces that FastInk's `--spoof camoufox` init script
used to inject at page level down into Obscura's own V8 bootstrap and native
WebGL layer, so a `--stealth` build answers those probes without any
per-context JS injection. Everything is keyed by a per-context fingerprint
seed: every context draws its own seed, stable across pages, frames, workers
and reloads inside that context, while another context in the same browser
process (or a new process) gets a different identity. An explicit
`OBSCURA_FINGERPRINT_SEED` (or identity `fingerprint_seed`) still pins every
context to that seed.

Repo under test: `h4ckf0r0day/obscura` @ `d7f03a4` (Debian 13 container,
8 GB / 4 vCPU cgroup limit, `--features render,stealth,native-webgl`,
rustup stable 1.101).

## What the patch changes

`rust/obscura-kernel/kernel_patch.py` patches four files, idempotently, with
checked anchors:

`crates/obscura-js/js/bootstrap.js`

| Surface | Behaviour when `globalThis.__obscura_stealth` is set | Seed |
| --- | --- | --- |
| `getImageData` | perturbs up to 16 seeded pixels (`_fpRand`, `_fpSeed`) by ±1 after copying rows — covers canvases without text | `9100..9300` |
| `toDataURL` / `toBlob` | applies the same seeded noise to the 2D pixel buffer once per canvas (WeakSet guarded) before PNG encode | same |
| `OfflineAudioContext.startRendering` | adds ±2e-5 seeded noise to the first 4096 samples of each channel after offline render — changes the standard audio fingerprint sum deterministically | `12000+` |
| `Intl.DateTimeFormat` | proxies the constructor/call so an omitted `timeZone`/locale defaults to the seeded profile (explicit values win) | `8100` |
| `navigator.language` / `languages` | the locale/language list of the 15-entry locale/timezone profile chosen from the context seed | `8100` |
| `Date` (`getTimezoneOffset`, `toString`, `toTimeString`, `toDateString`, `toLocale*`) | derived from the same seeded zone, so `Date` and `Intl` agree | `8100` |
| `speechSynthesis.getVoices()` | 5-voice OS table (Windows / macOS / Linux) matching `__obscura_ua_platform` | — |
| `FontFaceSet.check()` / legacy `Document.fonts.check` | answers from a seeded subset (~half) of a per-platform font pool | `7000+` |

Already seeded by upstream stealth: `hardwareConcurrency`, `deviceMemory`,
screen pool, GPU pool, `AudioContext` sampleRate/baseLatency and compressor
parameters. The patch also changes `op_fingerprint_seed` in
`crates/obscura-webgl/src/process.rs` (only the `native-webgl` build)

The sandboxed software helper normally runs through `bubblewrap`, which needs
unprivileged user namespaces. When `OBSCURA_WEBGL_UNSANDBOXED=1` is set and the
software backend is selected, `sandbox_for` spawns the helper directly with the
runtime directory path (the helper still clears its environment and installs
its own seccomp filter). This makes WebGL usable in containers that deny
`unshare -U` (EPERM). Runtime download and test results: see
[webgl-software-rendering.md](webgl-software-rendering.md).

Locale, timezone and language are resolved in one place (`identity_profile` in
`crates/obscura-browser/src/context.rs`) from the same per-context seed used by
the JS bootstrap. `page.rs` passes the resolved locale and timezone into
`InitialNavigator` (`__obscura_language`, `__obscura_identity_timezone`), so
`navigator.language`/`languages`, `Intl`, `Date` and `document` all agree, and
the context's `ObscuraHttpClient` is seeded with the matching `Accept-Language`
header (`en-US,en;q=0.9`, `de-DE,de;q=0.9,en;q=0.8`, ...). A CDP
`Emulation.setLocaleOverride` updates both the JS locale and the header. When
stealth is off (the default), these surfaces are untouched and keep the host
timezone and default `en-US` header; an explicit locale override also takes
precedence over the seeded profile.

`crates/obscura-js/src/ops.rs`: when `OBSCURA_FINGERPRINT_SEED` is unset it
draws one random seed per browser process instead of returning `-1` (which
made `bootstrap.js` re-randomize all of the above on every navigation). That
op is now only the 渲染路径: `crates/obscura-browser/src/context.rs` gives every
`BrowserContext` its own seed (a fresh draw per incognito/CDP context, shared
with its persistent copies), and `page.rs` / `runtime.rs` publish it as
`__obscura_fingerprint_seed`, which `bootstrap.js` prefers. A context reload
keeps the same values; another context or a new process gets a new identity.

`crates/obscura-js/js/webgl.js` (compiled only with `native-webgl`)

| Surface | Behaviour |
| --- | --- |
| `getParameter(UNMASKED_VENDOR/RENDERER_WEBGL)` | returns the seeded per-platform GPU vendor/renderer from `_getFp` (matches `google inc.` style ANGLE strings) |
| `getParameter(VENDOR/RENDERER)` | Chrome-style `WebKit` / `WebKit WebGL` (only the UNMASKED parameters expose the GPU) |
| `getParameter(VERSION/SHADING_LANGUAGE_VERSION)` | Chrome-style `WebGL 1.0 (OpenGL ES 2.0 Chromium)` / `WebGL GLSL ES 1.0 ...` strings |

Non-stealth builds are untouched: every branch is gated on `__obscura_stealth`.

Two non-stealth fixes in the same patch keep the `Function.prototype.toString`
override from leaking across realms and into stack traces:

- CreepJS's phantom-iframe lie detector calls `scope.Function.prototype.toString`
  on the main-realm replacement. The native-function marks live in a per-realm
  WeakSet, so the iframe's replacement returned the replacement's source
  (`failed toString`) and tripped `hasToStringProxy`; `_functionToString` now
  delegates to the top realm's replacement when called from a same-origin
  iframe on a function this realm does not know.
- the replacement's own `name` is blanked so V8's
  `Function.prototype[Symbol.hasInstance]` stack frame reads
  `at Function.[Symbol.hasInstance]` instead of `at toString.[Symbol.hasInstance]`
  (CreepJS's `failed at instanceof check error`).

## Web API surface patch

In addition to the fingerprint surfaces above, `kernel_patch.py` appends an
`_obscuraWebApiSurface` block to `bootstrap.js` (before the final
`_markBuiltinsNative()` pass) so ordinary page probes see Chrome's Web API
surface. The block is not gated on `__obscura_stealth`: it applies to every
build.

| Surface | Behaviour |
| --- | --- |
| `window.isSecureContext` | getter computed from `location` (`https:` / `wss:` / `file:` and `localhost` / `127.0.0.1` / `::1` are potentially trustworthy) |
| `window.crossOriginIsolated` | getter returning `false` |
| `Permissions` / `PermissionStatus` | `navigator.permissions instanceof Permissions`; `query()` resolves a `PermissionStatus` (`state: 'prompt'`, `name` echoed, `instanceof EventTarget`, `addEventListener`/`onchange`) for Chrome's accepted permission names, rejects `TypeError` for unknown names; `notifications` mirrors `Notification.permission` |
| `CacheStorage` / `Cache` / `caches` | `caches` only exists in secure contexts (Chrome behaviour); in-memory per-realm stores allocated on first use; `open`/`has`/`delete`/`keys`/`match` and `Cache.put`/`match`/`matchAll`/`delete`/`keys`/`add`/`addAll` |
| `trustedTypes` + `TrustedTypePolicyFactory` / `TrustedTypePolicy` / `TrustedHTML` / `TrustedScript` / `TrustedScriptURL` / `TrustedURL` | secure-context only; `createPolicy(name, rules)` rejects duplicate names and runs the rule callbacks; `emptyHTML`, `emptyScript`, `defaultPolicy`, `getPolicyNames()`, `is*()`, `getPropertyType()` / `getAttributeType()` |
| `ServiceWorkerContainer` / `ServiceWorker` / `ServiceWorkerRegistration` / `PushManager` | `navigator.serviceWorker instanceof ServiceWorkerContainer`; `ready` stays pending, `getRegistrations()` resolves `[]`, `register()` rejects `AbortError` (`SecurityError` on insecure origins); a `ServiceWorkerRegistration` exposes `pushManager` |
| `MediaDevices` / `MediaDeviceInfo` / `InputDeviceInfo` / `MediaStream` / `MediaStreamTrack` | `navigator.mediaDevices instanceof MediaDevices`; `enumerateDevices()` resolves four `MediaDeviceInfo` instances, `getUserMedia()` / `getDisplayMedia()` reject `NotAllowedError` |
| `Notification` | class extending `EventTarget` with `title`/`body`/`icon`/`badge`/`tag`/`data`/`actions` getters, `close()`, `maxActions`, callback-aware `requestPermission()` |
| `BatteryManager` / `Gamepad` / `GamepadButton` / `GamepadEvent` / `GamepadHapticActuator` | `getBattery()` resolves a stable `BatteryManager` instance; `getGamepads()` returns four nulls |
| `CredentialsContainer` / `PublicKeyCredential` / `Credential` / `AuthenticatorResponse` / `AuthenticatorAssertionResponse` / `AuthenticatorAttestationResponse` | `credentials.get()` / `create()` reject `NotAllowedError`, `store()` / `preventSilentAccess()` resolve; `PublicKeyCredential.isUserVerifyingPlatformAuthenticatorAvailable()` resolves false |
| `StorageManager` / `Clipboard` / `ClipboardItem` / `SpeechSynthesis` / `SpeechSynthesisVoice` | `navigator.storage`, `navigator.clipboard` and `speechSynthesis` are instances of their interface classes; `getVoices()` returns `SpeechSynthesisVoice` instances (still seeded by `__obscura_stealth`) |

All new interface methods and accessors are marked through `_markNative` /
`_markNativeGetter` / `_markNativeSetter`, so `Function.prototype.toString`
reports `[native code]`; the existing `_markBuiltinsNative()` pass then
enumerates prototype methods like Chrome does.

Probe: `rust/obscura-kernel/webapi_probe.js` and `webapi_probe.py` (see
`webapi_probe.py --binary <obscura> --stealth`) compare the API surface before
and after the patch on a local HTTP page.

Verified on a temp machine (`d7f03a4` + full `kernel_patch.py`, `--stealth`,
`OBSCURA_FINGERPRINT_SEED=123`, release-dist):

| Check | Before | After |
| --- | --- | --- |
| `Permissions` / `PermissionStatus` | `undefined` | `navigator.permissions instanceof Permissions`, valid names resolve `PermissionStatus` (`prompt`), unknown name rejects `TypeError` |
| `caches` / `CacheStorage` / `Cache` | `undefined` | `instanceof CacheStorage`; `open`/`put`/`match`/`delete` work (secure contexts only) |
| `trustedTypes` | `undefined` | factory + policy (`createHTML` -> `[object TrustedHTML]`, `emptyHTML`) |
| `isSecureContext` | `undefined` | `true` on `http://127.0.0.1` and HTTPS, `false` on `http://<lan-ip>` (with `caches`/`trustedTypes` hidden there, like Chrome) |
| `indexedDB` | throws `SecurityError` on `data:` (opaque origin) | works on HTTP(S) origins (`open` succeeds); opaque origins still throw like Chrome |
| ServiceWorker / MediaDevices / Battery / Gamepad / WebAuthn / Storage / Clipboard / Speech | constructors missing | interface classes present, `navigator.*` are instances, `getUserMedia` rejects `NotAllowedError`, `getBattery` returns stable `BatteryManager` |

Regression: CreepJS stays at `headless 0% / like headless 6% / stealth 0%`
(peak RSS 164.4 MiB, steady 73.2 MiB); the nopecha Cloudflare challenge still
stops at `Just a moment...` with an empty `cf-turnstile-response` token, so
this patch closes the API-surface gap but does not make the interactive
challenge pass by itself.

### Known API gaps

These are rare in normal page probes and remain unimplemented on purpose (so
that no extra per-page memory is allocated):

- Worker realm (`DedicatedWorkerGlobalScope`) does not receive the additions
  above; `caches`/`indexedDB`/`Notification` inside workers still differ from
  window.
- No real service worker registration / PushManager subscription; `register()`
  and `subscribe()` always reject.
- `WebAuthn` real ceremonies (`credentials.get/create` always reject
  `NotAllowedError`); `PublicKeyCredential` is a surface-only implementation.
- `WebTransport`, `Serial`, `HID`, `USB`, `Bluetooth`, `EyeDropper`,
  `PaymentRequest`, file-system access (`navigator.storage.getDirectory`),
  `MediaRecorder`, `MediaStreamAudioDestinationNode`, `AudioWorklet`,
  `WebGPU` (adapter is null), `WakeLock` (request rejects `NotAllowedError`)
  and `ScreenOrientation.lock()` are missing.
- `navigator.permissions.query()` always answers `prompt` except for
  `notifications`, which follows `Notification.permission`.

Apply + build:

```bash
SRC=/root/obscura rust/obscura-kernel/build.sh --patch
# == python3 kernel_patch.py $SRC
#    (bootstrap.js, webgl.js, ops.rs, obscura-webgl/src/process.rs,
#     context.rs, page.rs, runtime.rs, obscura-cli/src/main.rs; bootstrap.js also
#     gets the Web API block)
#    cargo build --profile release-dist -p obscura-cli --bins --features render,stealth,native-webgl -j 4
```

The patch also makes `serve` default to the memory-lean V8 profile
(`--max-old-space-size=1024 --max-semi-space-size=1 --min-semi-space-size=1
--optimize-for-size`) instead of the 4 MiB young-generation profile, and the
`release-dist` profile (`opt-level="s"` + LTO + strip) trims code-page RSS.
Together they keep the `--stealth` build under the RSS gates without needing
extra flags in `tools/fingerprint-baseline`.

## Fingerprint probe

`rust/obscura-kernel/fingerprint_probe.py <obscura-binary>` embeds
`fp_probe.js` in a data URL and reads the async result after settle. It covers
navigator/UA, hardware, timezone/date/Intl, screen/window, canvas text + rect
hashes, fonts, voices, offline audio sum, and WebGL strings.

Per-context seed check (one `obscura serve --stealth` process, CDP
`Target.createBrowserContext` twice): two tabs in context A and an A reload
returned the same overall fingerprint id (`113145c0b49def`), while context B
(`088fa269aeb22e`) and the default context (`04481848698c5a`) each got their
own id; `navigator`, `screen`, `canvas`, `fonts` and `storage` groups all
changed between A and B. With `OBSCURA_FINGERPRINT_SEED=123` every context
returned the same pinned id.

Probe results on the same source checkout (`d7f03a4`), Debian 13 container,
8 GB memory / 4 vCPU, release binary with `--stealth`, `OBSCURA_FINGERPRINT_SEED`
set per run:

| Probe | seed 123 | seed 456 | seed 123 again |
| --- | --- | --- | --- |
| canvas text `getImageData` hash (unpatched) | `d0d02480` | `d0d02480` | `d0d02480` |
| canvas text `getImageData` hash (patched) | `1a63d7c5` | `a7834252` | `1a63d7c5` |
| canvas rect `toDataURL` hash (unpatched) | `1de22223` | `1de22223` | `1de22223` |
| canvas rect `toDataURL` hash (patched) | `a6181a3c` | `4748925d` | `a6181a3c` |
| offline audio sum (unpatched) | 318.352424 | 318.352424 | 318.352424 |
| offline audio sum (patched) | 318.352347 | 318.352516 | 318.352347 |
| timezone / locale (unpatched) | Europe/Berlin / en-US | Europe/Berlin / en-US | Europe/Berlin / en-US |
| timezone / locale (patched) | America/Los_Angeles / en-US | Europe/Berlin / de-DE | America/Los_Angeles / en-US |
| `Date.toString()` offset (patched) | `GMT-0800 (Pacific Standard Time)` | `GMT+0100 (Central European Standard Time)` | same as seed 123 |
| `document.fonts.check` (16 probes, unpatched) | 16 | 16 | 16 |
| `document.fonts.check` (16 probes, patched) | 9 | 7 | 9 |
| `speechSynthesis.getVoices()` | 1 (`Google US English`) | 1 | 1 |
| `speechSynthesis.getVoices()` (patched) | 5 Windows voices | 5 Windows voices | 5 Windows voices |
| `hardwareConcurrency` / `deviceMemory` (already seeded upstream) | 16 / 4 | 12 / 4 | 16 / 4 |
| WebGL | null | null | null |

WebGL is null in this container because the `native-webgl` helper's sandbox
fails (`bwrap: Creating new namespace failed: Operation not permitted`); the
WebGL vendor/renderer override is compiled into the same build and follows the
seeded GPU pool (`_getFp`), but could not be exercised here.

Stability: the same seed reproduces every row exactly (3rd column), while a
different seed changes canvas, audio, timezone/locale, font subset, voices and
hardware. The FastInk Obscura launcher leaves `OBSCURA_FINGERPRINT_SEED` unset when
`--obscura-stealth` is used, so each browser context draws its own seed: pages
and reloads in one context stay coherent, and another context or the next
process gets a new identity.

## Cost of the kernel path

Measured on the same temp machine (8 GB / 4 vCPU cgroup, shared host),
`rust/obscura-kernel/ibench.py --n 8`, same `fp_probe.js` page for all rows
(CPU includes the probe page; wall includes the 1 s settle wait):

| Variant | CPU p50 | RSS p50 | RSS max |
| --- | --- | --- | --- |
| base plain | 263.2 ms | 62.4 MB | 64.9 MB |
| patched plain | 267.1 ms | 61.5 MB | 64.8 MB |
| base `--stealth` | 288.0 ms | 67.0 MB | 69.4 MB |
| patched `--stealth` | 301.3 ms | 64.2 MB | 66.9 MB |

- Patch cost over unpatched stealth: +13.3 ms CPU p50 (~+4.6 %) and -2.3 MB RSS
  p50 on this probe page (canvas noise touches <=16 pixels, audio noise <=8192
  samples, timezone/font lookups are lazy). The gain is within run-to-run noise
  of a slower run and does not grow with page scripts that never call these
  probes.
- No measurable memory growth; the bootstrap adds a few KB of source.

Caveats: WebGL requires the Linux `native-webgl` build and its sandboxed
SwiftShader helper (`bwrap` + unprivileged user namespaces); the probe host
reports `bwrap: Creating new namespace failed: Operation not permitted`, so the
WebGL row is verified by build/probe on hosts that allow namespaces. Raw
`toDataURL` unavailable for WebGL-only canvases; WebGL strings come from
`_getFp`, the same seeded pool the rest of the identity uses.

## Audio / speech / media devices / battery / screen details

The kernel patch also closes the remaining AV and display-surfaces gaps so a
`--stealth` build answers the same probes a real Firefox-on-Linux (Camoufox
reference) does without throwing or leaking JS wrappers:

| Surface | Patched behaviour |
| --- | --- |
| `AudioContext` | Full node factory (`createOscillator`, `createDynamicsCompressor`, `createGain`, `createBiquadFilter`, `createConvolver`, `createDelay`, `createPanner`, `createStereoPanner`, `createPeriodicWave`, `createConstantSource`, `createChannelSplitter/Merger`, `createWaveShaper`, `createIIRFilter`, `createMediaElement/StreamSource`, `createMediaStreamDestination`, `createAnalyser`), Chrome-style `destination` (`channelCountMode: 'explicit'`, `maxChannelCount`), `outputLatency`, and an `AudioListener` with `positionX/Y/Z`, `forwardX/Y/Z`, `upX/Y/Z`. Initial `state` is `suspended` (autoplay policy, matches Firefox/Camoufox). Default compressor parameters are the spec values (-24 dB / 30 dB / 12:1 / 3 ms / 250 ms). |
| `OfflineAudioContext` | Adds `createDynamicsCompressor()` backed by a real `DynamicsCompressorNode` evaluated inside `_renderOffline` (threshold / knee soft-knee curve, attack / release envelope), so the standard browserleaks / CreepJS oscillator-plus-compressor fingerprint renders a realistic, non-error value. `startRendering` still adds per-context seeded noise per channel, which makes the fingerprint stable inside one context and distinct across contexts. A fixed makeup gain brings the standard oscillator+compressor sum into the ~35.75 range sampled from Firefox/Camoufox on Linux (instead of an order-of-magnitude smaller value). |
| `speechSynthesis` | Native-marked `getVoices/speak/cancel/pause/resume`, proper event listener registry, `[object SpeechSynthesis]`, voices table keyed by platform. Linux returns no voices (same as Camoufox on Linux, and Chromium without speech-dispatcher); Windows/macOS keep the platform voice lists. |
| `navigator.mediaDevices` | Native-marked `enumerateDevices/getUserMedia/getDisplayMedia/getSupportedConstraints`, `[object MediaDevices]`. Linux returns `[]` (matches Camoufox on Linux headless); Windows/macOS return the empty-label desktop list (no permission granted). `getUserMedia`/`getDisplayMedia` reject with `NotAllowedError`. |
| `navigator.getBattery()` | Desktop-without-battery values (`charging: true`, `chargingTime: 0`, `dischargingTime: Infinity`, `level: 1`, `BatteryManager` tag) instead of per-page random level. |
| `screen` | `colorDepth`, `pixelDepth`, `availTop`, `availLeft`, `isExtended`, `orientation` are prototype getters, internal fields are private (no `_w/_h` own keys), `[object Screen]` / `[object ScreenOrientation]`, and Linux reports `availHeight === height` (no taskbar reserve) like Camoufox on Linux; Windows/macOS keep the 40 px taskbar reserve. |

Reference values sampled from Camoufox 159 on Linux (`/root/.cache/camoucat/...`):
`AudioContext.sampleRate = 44100`, `state = suspended`,
`destination.maxChannelCount = 0`, `speechSynthesis.getVoices() = []`,
`navigator.mediaDevices.enumerateDevices() = []` (secure context),
`navigator.getBattery` absent (Firefox), `screen` 1366x768 with
`availHeight = height` and `[object Screen]` tag.

## Font metrics: real glyphs aligned with the Linux/Camoufox font set

`rust/obscura-kernel/font_patch.py` patches `crates/obscura-render/src/inline.rs`
and `paint.rs` (applied by `build.sh --patch` after `kernel_patch.py`):

- Lazy host font catalog: configured `--font-dir` directories (fastink passes
  the Camoufox Linux font pack `L/LM/LW/LMW`, 渲染路径 `/usr/share/fonts`) are
  indexed by reading only each sfnt `name`/`OS/2`/`fvar` table. Font bytes are
  read on first use, shared through an `Arc` cache bounded at 48 MiB, and never
  keep the full pack resident.
- Generic families follow Camoufox on Linux: `sans-serif` -> Noto Sans,
  `serif` / `system-ui` / default -> Noto Serif, `monospace` -> DejaVu Sans
  Mono; Arial/Times New Roman/Courier New use Liberation, Helvetica uses Nimbus
  Sans when available. Default font 渲染路径 is serif (Gecko behaviour).
- Per-document preloading reads only the families referenced by the cascade;
  CJK text triggers a single regular Noto CJK face on demand.
- `build.sh --patch` applies both patches; `browser_runtime.py` passes the
  Camoufox font directories (override with `OBSCURA_FONT_DIRS`).

Verified on a temp devbox (release-dist build of d7f03a4 + both patches,
16px, same probe page; Camoufox Linux pack as reference):

| Font (16px) | Obscura canvas | Camoufox canvas | Delta | Obscura DOM | Camoufox DOM |
| --- | --- | --- | --- | --- | --- |
| Noto Sans (sans-serif) | 334.880 | 333.875 | +1.005 (+0.30%) | 335.0 | 334.933 |
| Noto Serif (serif/system-ui) | 344.144 | 343.100 | +1.044 (+0.30%) | 345.0 | 344.200 |
| DejaVu Sans | 359.867 | 358.800 | +1.067 (+0.30%) | 360.0 | 359.783 |
| DejaVu Sans Mono (monospace) | 414.211 | 412.800 | +1.411 (+0.34%) | 415.0 | 414.233 |
| Liberation Sans (Arial) | 316.602 | 315.700 | +0.902 (+0.29%) | 317.0 | 316.667 |
| Liberation Serif (Times New Roman) | 292.375 | 291.550 | +0.825 (+0.28%) | 293.0 | 292.400 |

- Wrapping at 220px matched line count and every line width (for example
  sans-serif 202/210/202, serif 210/211/205, monospace 183/183/202/173,
  Arial 190/200/183; CJK 3 lines of 208/208/96).
- Range.getClientRects now returns one rect per visual line; getBoundingClientRect
  and canvas measureText use the same shaped glyph advances.
- Memory on the same runner/page (`--stealth`, one run): no system fonts
  73.2 MiB peak/steady; with lazy Noto/DejaVu fonts 78.0 / 78.0 MiB (+4.8 MiB),
  still under the 80 MiB steady gate. CreepJS scroll run peaked 190.1 MiB.
- Regression: CreepJS `headless 0%`, `like headless 6%`, `stealth 0%` (same as
  baseline); local probe 12/12 groups stable and reload same identity;
  FingerprintJS confidence 0.6. BrowserLeaks canvas signature changed from
  `eb43c562...` to `c220ce8e...` (26498 PNG bytes unchanged) because canvas text
  is now drawn from real glyph outlines instead of the old placeholder boxes.

## Debug hooks: WASM instance tracking + eval / Function source capture

`kernel_patch.py` injects an opt-in diagnostic layer into `bootstrap.js`
(`globalThis.__obscura_hooks`). It is installed at `__obscura_init()` time and
reads its mode from `OBSCURA_JS_HOOKS` (injected into the page realm as
`__obscura_hooks_config` by `runtime.rs`; frames and workers share the page
registry).

| Hook | Default | What it records |
| --- | --- | --- |
| WASM | on | Every `WebAssembly.instantiate` / `instantiateStreaming` result, `WebAssembly.compile` / `compileStreaming`, `new WebAssembly.Module` and `new WebAssembly.Instance`: byte length + FNV-1a hash, module link, exports list, and a strong reference to every exported `WebAssembly.Memory` (`instance.memories[i].memory`, plus `byteLength`) |
| eval / Function | off (`eval` / `all` enables) | Source text, length + hash, params, call stack, and whether it ran in the main thread or a worker (including eval inside `worker.onmessage`, tagged `context.onmessage: true` and `context.workerUrl`) |

Modes: `OBSCURA_JS_HOOKS=wasm` (default), `eval`, `all` (both), `off`.
Records live in a bounded ring buffer (`limits` on the registry: 64 eval
entries, 128 WASM events/instances, 4 MiB per eval source, 16 stack lines).
Read them from the page with `__obscura_hooks.dump({sources:true})` (plain JSON,
no memory refs) or reach the live memory objects through
`__obscura_hooks.wasm.instances[i].memories[j].memory.buffer`. `clear()`,
`enable('eval')` and `disable('eval')` are available at runtime.

Caveats:
- Replacing `globalThis.eval` turns direct eval into global-scope (indirect)
  eval on the main thread, so eval capture is opt-in. Worker scopes get a
  wrapper that re-creates `with (workerScope)` direct eval, so worker code
  keeps resolving `self`, `postMessage` and `fetch` against the worker scope.
- The wrappers are marked native for `Function.prototype.toString`, but
  `WebAssembly.Module`/`Instance`/`Function` are Proxy wrappers when hooks are
  on; use them for diagnostics, not as a stealth default.
- WASM tracking is on by default because it only wraps constructors/entry
  points and keeps metadata.

## Identity persona: one seed = one coherent Firefox-on-claimed-OS identity (backfill B)

The stealth wire profile is Firefox (`wreq` Firefox emulation, Firefox 159 UA,
no `sec-ch-ua`), so the JS surfaces have to answer like Firefox on the claimed
OS, not like Chrome. `kernel_patch.py`'s `apply_identity` group (marker
`_obscuraPersona`) derives a single persona from the context seed and drives
every surface from it.

| Surface | Behaviour under `--stealth` |
| --- | --- |
| `_obscuraPersona()` | one seeded persona: platform screen pool entry `[w, h, availH, dpr]`, `hardwareConcurrency` (`4/6/8/12/16`), memory tied to core count, connection downlink/rtt, window chrome per OS |
| window geometry | the screen is chosen so the real layout viewport fits inside it; `outerWidth = innerWidth + border` (16 Windows / 0 macOS-Linux), `outerHeight = innerHeight + chrome` (87 / 28 / 74), `devicePixelRatio` from the screen pool, `availHeight` from the pool (`h - 40` Windows 渲染路径) |
| `window.chrome` | deleted under a Firefox UA (`typeof window.chrome === 'undefined'`) |
| Chrome-only navigator APIs | `navigator.deviceMemory`, `connection`, `userAgentData`, `getBattery` removed under a Firefox UA |
| Firefox navigator APIs | `oscpu` from the claimed OS, `buildID` `20181001000000`, `doNotTrack` `unspecified`, `globalPrivacyControl` `false`, `vendorSub` `''`, Firefox-form `appVersion` (`5.0 (Windows)` / `5.0 (X11; Ubuntu)` / `5.0 (Macintosh)`), `navigator.serial` |
| WebGL parameters | `VENDOR`/`RENDERER` `Mozilla` (Firefox) or `WebKit`/`WebKit WebGL` (Chrome), Firefox `WebGL 1.0` / `WebGL GLSL ES 1.0` version strings, `UNMASKED_*` still the seeded per-platform ANGLE GPU, `MAX_TEXTURE_SIZE`/`MAX_RENDERBUFFER_SIZE` 16384, `MAX_VIEWPORT_DIMS` 32767x32767, `ALIASED_POINT_SIZE_RANGE` 1-1024 |
| WebGL extensions | Firefox 159 list (32 WebGL1 / 20 WebGL2 names, hash-identical to Camoufox's Firefox) for a Firefox UA, the Chrome list otherwise; extension objects come from the same table |
| `mediaDevices.enumerateDevices()` | Firefox: one `audioinput`; Chrome: the per-platform device table |
| battery / connection / permissions | battery level and charging state, connection downlink/rtt seeded; unknown permission names now answer `prompt` (only accelerometer/gyro/magnetometer/ALS/clipboard-write/local-fonts stay `granted`) |
| AudioContext | compressor threshold/knee/ratio come from the seed in both the realtime and the `OfflineAudioContext` compressor |
| fonts | `document.fonts.check` answers the full per-platform font pool (Windows core fonts Arial/Tahoma/Verdana/Segoe UI/Times New Roman always present) |

Seed behaviour (matrix probe, `OBSCURA_FINGERPRINT_SEED`): two runs with seed
123 produce identical values on all 98 stable items; seed 456 changes 20 items
(screen, hardwareConcurrency, locale/timezone, canvas, audio, WebGL GPU).

Measured with the CAPY-270 comparison harness (`matrix_run.py`, same probe and
rules as `out/report.md`), `--stealth` Windows before → after:

| Rule | Before | After |
| --- | --- | --- |
| R03 window.chrome vs UA family | 矛盾 (`object`) | 通过 (`undefined`) |
| R04 Chrome-only APIs under Firefox UA | 矛盾 (`deviceMemory=8`, `connection=4g…`) | 通过 (none) |
| R11 WebGL vendor vs UA family | 矛盾 (`WebKit`) | 通过 (`Mozilla`) |
| R12 claimed-OS core fonts | 矛盾 (7/60 fonts, no Arial/Segoe UI/Times New Roman) | 通过 (16/16 pool, core all present) |
| R05 Firefox-only APIs | 通过 (none) | 通过 (`oscpu`, `buildID`) |
| R01/R02/R09/R13/R17/R18/R20 | 通过 | 通过 |
| R14/R15 | 矛盾 | 矛盾 (HTTP/1.1 header layer, not JS) |

## WebGL2 + WebRTC mDNS candidates (backfill B2)

`apply_identity` left two holes in the Firefox persona: `getContext('webgl2')`
returned `null` and `RTCPeerConnection` never produced an ICE candidate. The
`apply_webgl2` group (marker `_obscuraWebGLFFParams`) closes both.

### WebGL2

The WebGL2 gap was in the helper, not in the engine: the helper shipped in the
published `obscura-x86_64-linux-webgl-preview` bundle predates WebGL2 support.
`build.sh` already builds `obscura-webgl-helper` from source, so
`webgl_runtime.sh` now installs that locally built helper over the downloaded
one; `getContext('webgl2')` then works and SwiftShader renders through the same
helper.

With the context available, the rest of the WebGL2 surface was patched:

| Surface | Behaviour under `--stealth` (Firefox UA) |
| --- | --- |
| `WebGL2RenderingContext` constants | adds the 140 WebGL2-only enum constants that were missing (553 total, same as Firefox); `RGB8`/`RGBA8` removed from `WebGLRenderingContext` |
| `getParameter()` | Firefox limits for the implementation-defined parameters (`MAX_COMBINED_TEXTURE_IMAGE_UNITS` 192, `MAX_VERTEX_TEXTURE_IMAGE_UNITS` 32, `MAX_VARYING_VECTORS` 32, `MAX_CUBE_MAP_TEXTURE_SIZE` 16384, `MAX_DRAW_BUFFERS`/`MAX_COLOR_ATTACHMENTS` 8, `SAMPLES`/`SAMPLE_BUFFERS` 4/1, `DEPTH_BITS` 24, `SUBPIXEL_BITS` 8, stencil masks 255, `STENCIL_FAIL` 7680, `IMPLEMENTATION_COLOR_READ_*` RGBA/UNSIGNED_BYTE, `MAX_VIEWPORT_DIMS` 16384x16384, `ALIASED_POINT_SIZE_RANGE` 1-256) and the WebGL2-only queries the helper never answers (`MAX_3D_TEXTURE_SIZE` 2048, `MAX_ARRAY_TEXTURE_LAYERS` 2048, `MAX_ELEMENT_INDEX` 4294967295, `MAX_SERVER_WAIT_TIMEOUT` 2^63-1, uniform block limits, pack/unpack row lengths 0, `DRAW_BUFFER6/7` 0, `READ_BUFFER` BACK, `MAX_CLIENT_WAIT_TIMEOUT_WEBGL` 1e9) |
| `getShaderPrecisionFormat()` | Firefox numbers: float 127/127/23, int 24/24/0 for both shader stages |
| `getContextAttributes()` | Firefox default dictionary (`alpha/depth/antialias/premultipliedAlpha` true, `stencil/preserveDrawingBuffer/failIfMajorPerformanceCaveat` false, `powerPreference` `default`, no `desynchronized`) |
| `drawingBufferColorSpace` / `unpackColorSpace` | present on `WebGL2RenderingContext`, default `srgb` |
| extension objects | `Symbol.toStringTag` is the extension's own spec name (`[object EXT_texture_norm16]`) like Firefox instead of the Chrome class name; extensions without a def entry still get the tag; `EXT_texture_filter_anisotropic.getParameter(MAX_TEXTURE_MAX_ANISOTROPY_EXT)` returns 16 |

### WebRTC

`RTCPeerConnection` was a bare stub: `createOffer()` returned an empty SDP, so
`pc.localDescription.sdp` had no `a=candidate` line at all. It now behaves like
Firefox with mDNS obfuscation (the default there):

- `createOffer()`/`createAnswer()` return a Firefox SDP skeleton
  (`o=mozilla...THIS_IS_SDPARTA-99.0`, `a=group:BUNDLE 0`,
  `a=ice-options:trickle`, `m=application 9 UDP/DTLS/SCTP webrtc-datachannel`,
  `setup:actpass`, `sctp-port:5000`, `max-message-size:1073741823`), with the
  session id, ice-ufrag/pwd and DTLS fingerprint drawn from the context seed.
- `setLocalDescription()` gathers two `.local` mDNS host candidates in the same
  order Firefox emits them: `candidate:0 1 UDP 2122252543 <uuid>.local <port>
  typ host` and `candidate:1 1 TCP 2105524479 <uuid>.local 9 typ host tcptype
  active`, then the end-of-candidates candidate (`candidate: ""`) and finally
  `candidate === null`; `iceGatheringState` moves `new → gathering → complete`
  with the matching events. No IPv4/IPv6 address ever appears.
- `RTCIceCandidate` parses the candidate string (foundation, component,
  priority, address, protocol, port, type, `tcpType`, `toJSON()`),
  `RTCSessionDescription` exposes `type`/`sdp`, and the peer connection
  implements the Firefox prototype surface (`getConfiguration`,
  `addTransceiver`, `getStats`, …).

The UUID, port, ufrag, pwd, fingerprint and session id are derived from
`_fpRand`, so the same `OBSCURA_FINGERPRINT_SEED` reproduces the same WebRTC
identity.

## Forged policy additions: raster-path canvas noise, audio noise, profile fonts

`kernel_patch.py` (`apply_forged_noise`) extends the stealth kernel for the
`policy=economy` engine. All three additions read globals the FastInk identity
init script sets on the page (`fingerprint.init_script`, also embedded in
`spoof_camoufox.js`):

- `__obscura_canvas_noise_seed` — profile `canvas_noise_seed`
- `__obscura_audio_noise_seed` — profile `audio_noise_seed`
- `__obscura_identity_fonts` — profile `fonts` list

Without those globals the kernel falls back to the per-context fingerprint seed
and the per-OS font pool, so plain `--stealth` builds keep working.

### Canvas 2D (rasterizer path)

`fillText` / `strokeText` (glyph mask paint), `arc` fills and strokes, and
`drawImage` now dither the alpha channel by ±1/255 on the pixels they touched,
using a hash PRNG keyed by `canvas_noise_seed` and the pixel coordinate
(`_obNoiseUnit`). The noise happens at draw time, inside the 2D raster path,
so `getImageData` and `toDataURL` both observe it without a separate pass.
The same profile seed reproduces the same bytes for the same draw sequence;
a different profile seed produces different bytes. Canvases never come back
blank or all-zero.

### OfflineAudioContext

The post-render perturbation of `OfflineAudioContext.startRendering` now uses
the profile `audio_noise_seed` (`_obNoiseSeed('audio')`) with the same hash
PRNG instead of the context fingerprint seed.

### Fonts

- `document.fonts.check()` / `FontFaceSet.check()` answer from the profile
  `fonts` list when it is present (previously the fixed per-OS pool).
- `measureText()` and glyph painting substitute a requested family that is not
  in the profile list with the generic default, so an unavailable font measures
  like the fallback it would really get. Widths still come from FreeType/cosmic
  text (`font_patch.py`), never a hardcoded table.

Probe: `rust/obscura-kernel/forged_noise_probe.py --obscura <binary>` prints
canvas (`toDataURL`, `getImageData`), audio and font hashes for two profile
seeds and checks that the same seed is stable and a different seed differs.
