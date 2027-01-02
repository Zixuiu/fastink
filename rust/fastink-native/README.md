# fastink-native

In-process render backend adapter for `fastink-engine`.

`fastink-native` embeds [`browser_oxide`](https://crates.io/crates/browser_oxide)
0.1.3 (MIT OR Apache-2.0) directly inside the `fastink-engine` process:

- no child browser process, no second binary, no CDP socket;
- `browser_oxide` ships its own V8 (`deno_core`), HTML/CSS/DOM, taffy layout,
  tiny-skia canvas, BoringSSL TLS and a native (not injected) fingerprint;
- the render threads are plain `std::thread`s with a current-thread tokio
  runtime + `LocalSet` (browser_oxide's `Page` is `!Send`), driven by the
  `NativeBackend` channel API.

## Device profile feed

`profile::stealth_profile(&device_profile::DeviceProfile, proxy)` maps the
session's device profile one-to-one onto browser_oxide's `StealthProfile`:
UA, platform, locale/languages/timezone, screen, CPU/RAM, WebGL vendor /
renderer / extensions / params, canvas and audio seeds, client hints and
connection fields all come from the single `device-profile` object. No second
random sampler runs in this adapter, so the same seed yields the same
`StealthProfile`.

## Backend selection

`fastink-engine` defaults to:

```
--engine-backend fastink-native     (also FASTINK_ENGINE_BACKEND)
```

`--engine-backend cdp` keeps the legacy external CDP worker available as an
explicit opt-in. The L2 `cfsolve` challenge solver stays available only when
`--cfsolve-bin` + `--cfsolve-profiles` are passed; it is not a default.
