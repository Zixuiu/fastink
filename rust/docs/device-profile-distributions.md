# Device-profile distributions, coherence gate and session invariant

This document describes the deepened `rust/device-profile` identity system: the
embedded sampling tables, the weighted/Bayesian sampler with its coherence
score, the expanded API surface, and the session invariant that keeps one
session on one fingerprint.

## 1. Embedded sampling tables (`include_bytes!`)

All three tables are generated from data already in the repository by
`rust/device-profile/tools/generate_tables.py`; nothing is hand-written.

| File | Size | Source | Used for |
| --- | --- | --- | --- |
| `data/browserforge.json.gz` | 145 KB | BrowserForge 2.0.1 network (existing) | UA / OS / GPU / screen / locale / fonts CPTs |
| `data/webgl_samples.json.gz` | 9.9 KB | `browserforge` `webgl` node + 20 000 top-down draws | WebGL GPU table (182 entries: vendor, renderer, version, 66 extensions, 78 params) with marginal weight |
| `data/font_frequencies.json.gz` | 8.4 KB | `browserforge` `fonts` node + 20 000 draws | per-OS font frequency (windows 330, macos 537, linux 329 fonts at 1.0 — the network models one full OS font list) plus measured `deviceMemory` / `hardwareConcurrency` marginals |
| `data/audio_context.json.gz` | 0.6 KB | `tools/fingerprint-baseline/results/**/*.json` (9 result files) | measured AudioContext fingerprint values (windows: 124.04…, linux: 35.749972) and speechSynthesis voice lists per OS |

Regenerate:

```sh
cd rust/device-profile
python3 tools/generate_tables.py --draws 20000 \
  --baseline-root ../../tools/fingerprint-baseline/results --out-dir data
```

All four files are compiled into the binary with `include_bytes!`
(`dataset.rs`, `tables.rs`), so the profile never reads from disk at runtime.

## 2. Weighted / Bayesian sampling and the coherence gate

`DeviceProfile::from_seed` samples the BrowserForge network top-down: the
desktop-Chrome user agent root is chosen by its real prior, then every node is
drawn from its conditional probability table conditioned on the already
sampled parents (weighted sampling). The API-surface tables are then drawn
conditioned on the same OS (font frequencies, WebGL table, AudioContext table,
speech voices, device memory / hardware concurrency marginals).

`coherence_score()` starts at `1.0` and subtracts a penalty for each
cross-assembled detail: OS/UA/platform/hint mismatch (−0.2 … −0.45), a GPU
family that cannot exist on the OS (macOS + NVIDIA/AMD −0.4, Windows/Linux +
Apple or Metal −0.4/−0.25), Direct3D renderer outside Windows (−0.3), a
locale/timezone contradiction (−0.35), fonts from another OS (−0.25),
`deviceMemory` outside 4/8/16 (−0.2), plugin/mime count mismatch (−0.15/−0.05),
empty speech voices (−0.1), non-desktop battery (−0.08) and so on. A profile
with `coherence_score < 0.9` is rejected.

`DeviceProfile::from_seed` advances the seed deterministically (up to 64
redraws) until a profile with `coherence_score >= 0.9` is produced; the
accepted profile carries the score in its `coherence_score` field.
`DeviceProfile::raw_sample` is the naive weighted sampler used to measure the
rejection rate: it draws UA, GPU, screen, locale, timezone, fonts and memory
independently so cross-assembled machines (macOS UA + NVIDIA GPU, Windows UA +
Apple font list, …) really occur, and then scores them.

### Acceptance numbers

Generated with `device-profile --stats 10000`:

- raw naive sampler: rejection rate **99.82%** (9 982 / 10 000 below 0.9),
  mean coherence score **0.196**; buckets `0.0–0.5`: 9 237, `0.5–0.7`: 648,
  `0.7–0.9`: 97, `0.9–1.0`: 18
- accepted sampler (`from_seed`): 10 000 / 10 000 accepted (rejection rate
  **0.0%**), min coherence score **0.94**, p50 **1.00**, p95 **1.00**
- accepted OS split: windows 6 713, macos 2 930, linux 357
- accepted `deviceMemory`: 16 → 9 181, 8 → 784, 4 → 35 (real 4/8/16 pool)
- `hardwareConcurrency`: measured marginal (8 → 3 255, 12 → 1 885, 16 → 1 797,
  10 → 971, 4 → 483, …)
- plugins: exactly 5 on 10 000 / 10 000; battery `charging: true` on 10 000 /
  10 000; speech voices: 5 on Windows (6 713), 1 on macOS/Linux (3 287)

### Regression (engine code untouched by this change)

- `cargo test --release` (fastink-engine): **63 passed, 0 failed**
- `cargo test --release` (device-profile): **13 passed, 0 failed**
- `tools/v8_behavior_probe.py` (en-US session): **50/50 pass, 0 fail**
- CreepJS (local instrumented copy, economy profile seed 12): `chromium: false`,
  `headless: 0%`, `stealth: 0%`, LIE SECTIONS `[]`

### Tests (`cargo test --release`, crate `device-profile`)

- same seed idempotent; 1 000 seeds valid, distinct, all three OSes represented
- **every** accepted profile has `coherence_score >= 0.9`
- naive sampler: >25% of draws are rejected (cross-assembly really happens)
- API surface: 5 plugins, 2 MIME types, `deviceMemory` ∈ {4, 8, 16},
  connection, permissions, mediaDevices, storage, Intl, battery, speech voices
- the three distribution tables are embedded and non-empty

## 3. API surface coverage

Every field below is part of `DeviceProfile` (so it is hashed into
`identity_hash`) and is emitted by `DeviceProfile::to_json`, the `compat` JSON
and the engine JSON (`FASTINK_DEVICE_PROFILE` built by
`Identity::device_profile_json`).

| API | Field | Value |
| --- | --- | --- |
| `navigator.hardwareConcurrency` | `hw_concurrency` | measured marginal (2…36), e.g. 4/8/12/16 |
| `navigator.deviceMemory` | `device_memory` | measured marginal clamped to **4 / 8 / 16** |
| `navigator.connection` | `connection` | `{effective_type: "4g", downlink: 10, rtt: 50, save_data: false}` (measured) |
| `navigator.permissions.query` | `permissions` | geolocation / notifications / camera / microphone / clipboard-read = `"prompt"` |
| `navigator.mediaDevices` | `media_devices` | 2 audioinput, 1 audiooutput, 1 videoinput, labels hidden |
| `navigator.storage.estimate` | `storage` | `quota_mb: 10240`, `usage: 0`, `persisted: false` |
| `screen` | `screen` | `w/h/avail_w/avail_h`, **`avail_left/avail_top`**, **`left/top`**, depth, pixel_depth, dpr |
| `window` | derived | `screenLeft = left`, `screenTop = top`, `outerWidth = screen.w`, `outerHeight = avail_h` |
| `Intl` | `intl` | `locale`, `calendar: gregory`, `numbering_system: latn`, `hour_cycle` (`h12` US/CA/AU/NZ/PH/IN, else `h23`), `collation: default`, `time_zone` |
| `navigator.plugins` | `plugins` | Chrome 5: PDF Viewer, Chrome PDF Viewer, Chromium PDF Viewer, Microsoft Edge PDF Viewer, WebKit built-in PDF |
| `navigator.mimeTypes` | `mime_types` | 2: `application/pdf`, `text/pdf` |
| `navigator.getBattery()` | `battery` | desktop: `charging: true, charging_time: 0, discharging_time: null (= Infinity), level: 1.0` |
| `speechSynthesis.getVoices()` | `speech_voices` | measured per OS (Windows: Microsoft David/Hazel/Mark/Susan/Zira; Linux/macOS: Google US English:en-US) |
| AudioContext base | `audio_fingerprint` | measured per OS (windows 124.042…–124.044…, linux 35.749972) |

## 4. Session invariant

One session is one identity group:

| Component | Where |
| --- | --- |
| seed | `Session.identity.seed` |
| proxy exit | `Session.proxy` |
| cookie jar | `Session.cookies` |
| TLS profile | `SESSION_TLS_PROFILE = "chrome-147"` (`l1_http.rs` `Emulation::Chrome147`) |
| canvas/audio seeds | `identity.canvas_seed` / `identity.audio_seed` |

`Session::components()` exposes the group, `Session.report()` exposes it plus
`coherence_score`, and `Session.identity_hash` is the SHA-256 over the whole
`Identity` (which now embeds the complete `DeviceProfile`). A session expires
after 40 minutes or when burned; rebuild replaces **every** component
together — there is no partial re-roll.

### Verification

`tools/session-invariant-check.py --requests 100` draws the same seed 100
times from the compiled `device-profile` binary and hashes the full fingerprint
JSON, and the Rust test
`hundred_requests_share_one_fingerprint_hash` drives 100 acquires of one
session.

- offline 100 draws (seed 12345): **1** distinct fingerprint hash
  `bf48429f53467aa539d6140f7a1a39ba3a564a2e881fa0d7828d7e27922cacdf`
  (all 100 identical), `coherence_score` 1.0 on all 100
- Rust test `hundred_requests_share_one_fingerprint_hash`: 100 requests →
  1 session id, 1 identity hash; after burn the seed, canvas seed and audio
  seed all change
- optional live check: `--service http://127.0.0.1:8793 --requests 100`

## 5. Page-level getters consume the profile (2027-01-02)

`FASTINK_DEVICE_PROFILE` carried the new fields since CAPY-382, but the page
getters still read the old seeded pools / fixed stubs. Now the engine feeds
each field into the real page surface:

| API | Source | Page shape |
| --- | --- | --- |
| `navigator.connection` | `connection.effective_type/downlink/rtt/save_data` | native V8 getters on `NetworkInformation.prototype` (fallback pools only when the profile field is missing) |
| `navigator.permissions.query` | `permissions.*` (5 entries) | `Permissions.prototype.query` returns `PermissionStatus` with `prompt` per profile |
| `navigator.mediaDevices.enumerateDevices` | `media_devices.audioinput/audiooutput/videoinput/labels_hidden` | counts and hidden labels; `MediaDeviceInfo` / `InputDeviceInfo` instances |
| `navigator.storage.estimate/persisted` | `storage.quota_mb/usage/persisted` | quota `quota_mb * 1024 * 1024`, usage, persisted flag |
| `Intl` defaults | `intl.locale/time_zone/calendar/numbering_system/hour_cycle/collation` | isolate default locale + `TZ`; `DateTimeFormat` / `NumberFormat` resolved options |
| `navigator.plugins` / `navigator.mimeTypes` | `plugins` (5), `mimeTypes` (2) | `Plugin` / `MimeType` fields on prototypes, plugin/mime named properties non-enumerable, `plugins[0] !== plugins[0]` (fresh wrapper per access) |
| `navigator.getBattery()` | `battery.charging/charging_time/discharging_time/level` | `BatteryManager` instance (`null` discharging time = `Infinity`) |
| `speechSynthesis.getVoices()` | `speechVoices` | `SpeechSynthesisVoice` entries from the profile's per-OS list |
| `screen.availLeft/availTop` | `screen.availLeft/availTop` | native `Screen.prototype` getters read the profile directly (no longer forced to 0 by `_applyScreenSize`) |
| `navigator.deviceMemory` | `deviceMemory` | native getter (4/8/16 distribution) |

Engine changes live in `rust/obscura-kernel/kernel_patch.py`:
`device_profile.rs` parses the nested JSON (with a same-seed
`device-profile::DeviceProfile::from_seed` fallback for missing fields),
publishes the shape as a non-enumerable `__obscura_device_profile` object,
and keeps `install()` idempotent (the runtime calls
`op_install_device_profile` twice per realm; the second call used to replace
the Web API instances with stubs). `bootstrap.js` reads that object in the
existing native-marked getters and rebuilds `plugins` / `mimeTypes` from the
profile.

Self-check probe:
`python3 tools/device_profile_surface_probe.py --binary <obscura> --profile <FASTINK_DEVICE_PROFILE.json>`
prints every measured value next to the profile value (47 checks) and exits
non-zero on mismatch. Sample profile:
`tools/device-profile-surface-sample.json`.

Measured on the temp machine e043b9 rebuild (2027-01-02,
`release-dist`, `--stealth`):

- sample profile: **47/47** checks match (including native getter
  `[native code]` for connection / screen / deviceMemory / plugins, fresh
  `plugins[0]`, non-enumerable plugin named properties);
- variant profile (screen.availLeft 40, availTop 25, geolocation denied, 3
  audio inputs, quota 2048 MB, battery not charging): **47/47** — every value
  follows the profile instead of the old constants;
- old-format profile without the new fields (fallback test): engine fills
  `connection 4g/10/50/false`, permissions `prompt`, media devices 2/1/1,
  storage 10240 MB, 5 plugins / 2 MIME types, battery charging 100%, and
  speech voices for the profile OS via the same-seed `from_seed` fallback;
  `en-GB / Europe/London` stay from the profile.
- regressions: V8 behavior probe **67/67**, CreepJS economy **chromium:
  false / headless 0% / stealth 0% / lies 0** (direct run with the sample
  profile: `headless 0% / stealth 0% / lies 0`, `like headless` 13% due to
  the sample's SwiftShader renderer; via the economy service profile it was
  0%), `cargo test --locked --release`: see CAPY-389 report.
