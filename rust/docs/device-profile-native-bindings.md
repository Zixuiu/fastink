# Session DeviceProfile as native V8 bindings (navigator / screen / timezone)

Moves the navigator / screen / timezone surfaces Obscura used to stub in the
JavaScript bootstrap down into the V8 binding layer, so every value comes from
the one DeviceProfile FastInk hands the engine.

## Why

CreepJS's prototype tab treats a JS getter as a lie: `Navigator.prototype.userAgent`
returns a value when read on the prototype itself (a real Chrome getter throws
`TypeError: Illegal invocation`), and `Function.prototype.toString` on the getter
goes through a JS override. The old bootstrap also put the spoofed getters on a
thin `Object.create(Navigator.prototype)` hop, so `Object.getPrototypeOf(navigator)`
was not `Navigator.prototype` and `Object.prototype.toString.call(navigator)` was
`[object Object]`.

## What changed

FastInk (`obscura_runner.py` + `fingerprint.native_profile`) starts the engine
with:

- `FASTINK_DEVICE_PROFILE` — compact JSON of the profile's navigator / screen /
  locale / timezone values, derived from the session DeviceProfile
  (`profile_to_identity` -> `native_profile`, no randomness per page),
- `TZ` and `OBSCURA_TIMEZONE` — the profile's IANA zone,
- `OBSCURA_FINGERPRINT_SEED` — the profile's canvas seed, so the stealth noise
  identity is fixed too.

`kernel_patch.py` (`apply_device_profile`) adds:

| Layer | Change |
| --- | --- |
| `crates/obscura-js/src/device_profile.rs` | New module: parses `FASTINK_DEVICE_PROFILE` once, builds V8 `FunctionTemplate` getters and installs them on `Navigator.prototype` / `Screen.prototype` through the realm's own `Object.defineProperty`. Getters check the receiver walks the constructor prototype chain and otherwise throw `TypeError: Illegal invocation`, like Chrome. Getter names are `get <prop>`, so `descriptor.get.toString()` is `function get userAgent() { [native code] }`. |
| `crates/obscura-js/src/ops.rs` | `op_install_device_profile` (op called from `__obscura_init`, so main and frame realms both get the bindings). |
| `crates/obscura-js/src/runtime.rs` | `v8::icu::set_default_locale(<profile locale>)` at isolate creation instead of hardcoded `en-US`; sets `__obscura_native_profile` so the JS bootstrap skips its own timezone patch. |
| `crates/obscura-browser/src/context.rs` | `identity_profile(seed)` returns the profile's locale / timezone / languages when a profile is present, so `Accept-Language`, `navigator.language`, `Intl` and `Date` all agree with it. |
| `crates/obscura-js/js/bootstrap.js` | Navigator no longer has own fingerprint props, the `_navProto` hop is gone (`navigator` is a plain `Navigator` instance, `Navigator.prototype` inherits `EventTarget.prototype`, `[Symbol.toStringTag] = "Navigator"`), the Screen class keeps no getters (values read `__obscura_screen_state`), and `__obscura_init` installs the native bindings and skips `_obscuraInstallTimezone` when the engine is profile-driven. |

`fingerprint.py`'s document-start init script skips its navigator / screen
sections when `__obscura_native_profile` is set, so nothing overrides the
native getters.

## Second pass: window viewport, NavigatorUAData, Intl zone, Rust noise

| Layer | Change |
| --- | --- |
| `device-profile/src/native_bindings.rs` | New V8 accessor module (feature `v8-bindings`). Registers `window.innerWidth/innerHeight/outerWidth/outerHeight/devicePixelRatio` as native read/write accessors over the realm's `__obscura_viewport` state object, and builds `NavigatorUAData` (`brands`/`mobile`/`platform` getters, `getHighEntropyValues` returning a Promise, `toJSON`) with `Object.prototype.toString.call(navigator.userAgentData) === "[object NavigatorUAData]"`. Everything is a `FunctionTemplate` getter; no JavaScript is evaluated. |
| `device-profile/src/noise.rs` | Canvas alpha ±1 rectangle noise, read-back pixel noise and OfflineAudioContext sample noise as pure functions of `(seed, x, y, channel)`. Same seed → byte-identical output. |
| `obscura-js/src/ops.rs` | `op_obscura_canvas_noise`, `op_obscura_canvas_pixel_noise`, `op_obscura_audio_noise` — the ops write straight into the JS pixel/sample buffers; the seed comes from the profile (`OBSCURA_FINGERPRINT_SEED` fallback). |
| `obscura-js/src/runtime.rs` | At isolate creation the profile's zone is exported as `TZ` before ICU resolves the default time zone, so `Intl.DateTimeFormat().resolvedOptions().timeZone` is the profile zone natively. |
| `obscura-js/js/bootstrap.js` | The JS noise helpers (`_obNoiseSeed`, `_obNoiseUnit`, the alpha loop, the sample loop, the read-back pixel loop) are gone; the paint hooks call the ops. |
| `rust/src/browser.rs` / `session.rs` | The service hands the engine `FASTINK_DEVICE_PROFILE` (and `TZ`) from the session identity, so the native getters are the only identity on the page. |
| `rust/src/worker/spoof.rs` + `spoof_identity.js` | Removed. The page-side JS identity init script is gone; `navigator` / `screen` / window / `Intl` come only from the native V8 getters. `--spoof identity` stays accepted as a compatibility no-op. The bootstrap Firefox-only WebGL/navigator JS spoof blocks were dropped too (the engine identity is Chrome-only). |

## Verification

CreepJS prototype tab (`https://abrahamjuliot.github.io/creepjs/tests/prototype.html`),
same probe script before / after, Obscura `release-dist` build with
`--features render,stealth,native-webgl`:

| | before | after |
| --- | --- | --- |
| lies detected | 896 in 635 of 2567 properties | see report |
| Navigator.* lies | 14 | 0 |
| Screen.* lies | 10 | 0 |
| `Object.getPrototypeOf(navigator) === Navigator.prototype` | false | true |
| `Object.prototype.toString.call(navigator)` | `[object Object]` | `[object Navigator]` |

Probe scripts: `progress` notes in the thread report; the probe used by this
change lives outside the repository (`~/.capy/work/creep_probe.py`).

## Third pass: brand checks + native NetworkInformation (2027-01-02)

Two holes left after the first two passes:

1. **Forged receivers passed the getter.** `check_receiver` only walked the
   prototype chain, so `Object.getOwnPropertyDescriptor(Navigator.prototype,
   'userAgent').get.call(Object.create(Navigator.prototype))` returned the UA
   instead of throwing `TypeError: Illegal invocation` like Chrome's WebIDL
   brand check. Fixed by branding the realm's real `navigator` / `screen`
   objects with a `v8::Private` symbol in `device_profile::install`, rejecting
   `Value::is_proxy()` outright and requiring the brand in `check_receiver`.
   `native_bindings.rs` does the same for its `NavigatorUAData` instance.
2. **`navigator.connection` was still a JS class.** `NetworkInformation` lived in
   `bootstrap.js` (JS getters marked native via the `Function.prototype.toString`
   override; descriptor `enumerable: false`; `[object Object]` instead of
   `[object NetworkInformation]`; getter on a forged receiver did not throw).
   Replaced in profile mode by a V8 constructor + prototype accessors/methods
   installed from `device_profile.rs`; values are deterministic from the
   profile seed (`downlink`, `rtt`, `effectiveType: "4g"`, `saveData: false`,
   `type: "wifi"`, `downlinkMax: Infinity`). The JS class stays in bootstrap
   only as the non-profile fallback.

Verified with the extended V8 probe (`tools/v8_behavior_probe.py`, 67/67 on
20270101 `en-US` profile) and CreepJS (`chromium: false`, `lies 0`).
