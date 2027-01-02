# Browser worker protocol and the Rust worker

> **Scope note**: this document is a historical record from before the single-engine consolidation (`fade478`, 2027-01-01). Everything below about the Python worker, Camoufox/Juggler, `--mode fast|stealth`, `--camoufox-executable` and the Playwright record path describes removed code and is kept only for history. Current implementation: `fastink-engine` spawns `fastink-engine worker` over stdin/stdout newline-delimited JSON (`rust/src/browser.rs`), the Rust worker launches the single engine `obscura serve` over CDP (`rust/src/worker/engine.rs`), and `--policy economy|stealth` selects a profile tier of that same engine. There is no `mode` request field and no Camoufox/Chromium production path.

The replay service never drives a browser in-process. Every browser tier (Obscura and
Camoufox) spawns a **worker subprocess** and talks to it over private stdin/stdout
pipes. This document pins down that contract, the lifecycle each worker owns,
and how the optional Rust worker (`--worker rust`) maps onto it.

## Process model

```
fastink-engine (HTTP service, Rust)
  └── worker subprocess (one per tier, restarted on crash)
        ├── Obscura (CDP)            | Chromium (CDP)      | Camoufox (Juggler)
        └── browser contexts / pages
```

* The worker is spawned lazily on the first job and killed when the service
  exits. A crashed worker (EOF on the pipes) makes the next job spawn a new one.
* The service keeps a semaphore of `contexts` concurrent jobs and only starts a
  worker when a slot is free. The worker additionally enforces the engine's
  own context limit (Obscura/Camoufox serialise to one context).
* The Python worker is `rust/browser_worker.py` (plus `browser_runtime.py` and
  `mvp.py` at the repository root). It is kept as the 渲染路径 and as the only
  implementation of the Camoufox/Juggler path.

## Worker command line

| Flag | Meaning |
| --- | --- |
| `--fixture-port <port>` | Loopback port of the service's built-in fixture site (`http://127.0.0.1:<port>/<fixture>`). |
| `--contexts <n>` | Maximum concurrent render jobs. |
| `--idle-seconds <s>` | Close the browser after this many seconds with no active job. |
| `--rss-mib <m>` | Recycle the browser once its process-tree RSS reaches this many MiB. |
| `--restart-contexts <n>` | Recycle the browser after `n` closed contexts (0 disables). |
| `--restart-seconds <s>` | Recycle the browser after `s` seconds of uptime (0 disables). |
| `--engine-executable <path>` (旧名 `--obscura-executable` 仍作为别名接受) | Engine: Obscura (`obscura serve`, CDP). |
| `--chromium-executable <path>` | Rust worker only: Chromium binary (CDP). |
| `--camoufox-executable <path>` | Engine: Camoufox. The Python worker drives it over Juggler; the Rust worker drives it over WebDriver BiDi. |
| `--reference` | Python worker only: render fixtures through Playwright's record path. |
| `--mode fast\|stealth` | Backend mode this worker must run in; requests asking for another mode get 400. |

The Obscura, Chromium and Camoufox flags are mutually exclusive. When none is
given the Python worker uses Playwright's bundled Chromium; the Rust worker
looks for `FASTINK_CHROMIUM_EXECUTABLE` and then `chrome`/`chromium` on `PATH`.

## Stdio protocol

Both directions are newline-delimited JSON (UTF-8, compact, `ensure_ascii`
style escaping is accepted).

### Request (service → worker, one per line)

```json
{"id": 7, "mode": "fast", "target": {"kind": "fixture", "fixture": "dynamic"}}
{"id": 8, "mode": "stealth", "target": {"kind": "target", "url": "https://example.test/page",
  "main_selector": "main", "token": null, "actions": [...], "allow_images": false}}
{"id": 9, "mode": "fast", "target": {"kind": "warmup"}}
```

`mode` is `fast` (Obscura) or `stealth` (Camoufox) and is fixed for the worker
process (`--mode`). A request whose `mode` differs from the worker's startup mode
gets `{"status": 400, "body": {"error": "Worker runs mode X, request asked for Y"}}`
instead of a silent backend switch.

The service also hands the session identity to the worker through environment
variables: `FASTINK_IDENTITY` (JSON of the browser-visible identity),
`FASTINK_IDENTITY_SEED`, `OBSCURA_FINGERPRINT_SEED`, and `FASTINK_PROXY` /
`HTTP_PROXY` / `HTTPS_PROXY` / `ALL_PROXY` when a proxy is configured. The Rust
worker's spoof script applies `FASTINK_IDENTITY` verbatim so every page in the
session reads exactly the identity reported by `identity_hash`.

`target.kind` is one of:

* `warmup` — make sure a browser is launched, then answer immediately with
  `{"snapshot": "", "refs": {}}`. Timeout 40 s.
* `fixture` — render a built-in fixture (`static`, `changed`, `dynamic`,
  `denied`, `challenge`, `busy`); unknown names return 502 `ValueError`.
* `target` — render an authorized target URL. Optional fields: `token` (an
  cfsolve-solved Turnstile token to inject), `actions` (post-token form actions),
  `allow_images` (allow same-origin images).

`actions` entries are the same schema as `targets.json`:
`{"fill": "<selector>", "value": "..."}` or `{"fill": "...", "value_env": "ENV"}`,
`{"click": "<selector>"}`, `{"wait_selector": "<selector>"}`,
`{"wait_ms": 1000}` and an optional `timeout_ms` (default 5000 ms).
`value_env` is resolved inside the worker; a missing variable returns 422.

The service sends at most `contexts` jobs concurrently and tracks a monotonic
`id` per worker process.

### Reply (worker → service)

```json
{"id": 7, "status": 200, "body": {"snapshot": "...", "refs": {"e1": {"role": "button", "name": "Refresh"}}}, "stats": { ... }}
{"id": 7, "status": 422, "body": {"error": "The origin denied access"}}
{"id": 7, "status": 504, "body": {"error": "Render timed out"}}
{"id": 7, "status": 502, "body": {"error": "ValueError"}}
```

| Status | When | Body |
| --- | --- | --- |
| 200 | Render succeeded (or warmup). Includes a `stats` snapshot. | `snapshot`, `refs`, and for targets `main_sha256` (may be `null`). |
| 422 | The origin denied access, a challenge stayed unsolved, or a token could not be injected / `value_env` was missing. | `{"error": "<message>"}` |
| 504 | The whole render exceeded 50 s, a warmup exceeded 40 s, or an Obscura target could not clear Turnstile. | `{"error": "Render timed out"}` |
| 502 | Any other failure; `error` is the Python exception class name (`ValueError`, `Error`, `TimeoutError`, `RuntimeError`). | `{"error": "<ClassName>"}` |

The service treats 502/504 on an Obscura target as a render failure, and 422 as a
refusal that cfsolve may retry once with a token.

### Unsolicited stats

Every 250 ms the worker prints `{"stats": { ... }}`. The service merges these
with its own counters (`append_history`).

```json
{"launches": 1, "running": true, "active_contexts": 1,
 "process_tree_rss_bytes": 123456789, "peak_rss_bytes": 150000000,
 "idle_closures": 0, "rss_closures": 0, "restart_closures": 0,
 "blocked_images": 3, "blocked_media": 0, "blocked_fonts": 0,
 "blocked_trackers": 5, "blocked_websockets": 0, "blocked_binary": 0,
 "blocked_external": 4, "blocked_redirect": 0}
```

* `launches` — browser process launches in this worker's lifetime.
* `running`, `active_contexts`, `process_tree_rss_bytes` — live state.
* `idle_closures`, `rss_closures`, `restart_closures` — recycle reasons.
* `blocked_*` — resource filter counters for target renders.

## Render semantics

### Fixture render

1. Navigate to `http://127.0.0.1:<fixture-port>/<fixture>` and wait for
   `DOMContentLoaded` (15 s navigation timeout).
2. Treat the navigation as refused (422) when the status is 401/403/407/429/451
   or the body contains `cf-browser-verification`, `just a moment`, `turnstile`
   or `captcha` (case-insensitive).
3. Any other non-200 status is `ValueError` (502).
4. Snapshot: the accessibility tree of the document rendered in Playwright's
   aria-snapshot YAML form, e.g.
   ```
   - main:
     - heading "Release notes" [level=1]
     - paragraph: Version 1 is ready.
     - link "Details":
       - /url: "#details"
   ```
5. `refs`: `e1..eN` for every `a[href], button` in DOM order with
   `{role: "link"|"button", name: innerText.trim()}`.
6. Named fixture renders reuse one browser context and warm pages: a page is
   handed out, returned to the idle list and only rebuilt after 4 renders
   (`PAGE_RENDERS`). Obscura instead creates a fresh context + page per render.

### Target render

1. Create a fresh browser context (an authorized target never shares cookies
   with another job).
2. Install the request guard: block trackers, cross-origin requests, images
   (unless `allow_images`), media, fonts, binary URLs / `Accept` types and
   redirects (`blocked_redirect`); allow `challenges.cloudflare.com` so an
   embedded widget can load.
3. Navigate (15 s), require an HTML 200 response. A `cf-mitigated: challenge`
   header without a token is 422.
4. With a `token`: inject it into `*_response` fields, submit the enclosing
   form (or click the submit button) and wait for `DOMContentLoaded`, then
   reject if a challenge marker remains.
5. Without a token: wait for an embedded Turnstile widget to issue a token
   (2 s on Obscura, 40 s on Camoufox), dismissing consent banners and clicking
   the widget. If the challenge remains, Obscura returns 504
   and Camoufox returns 422.
6. Run `actions` in order (fill / click / wait_selector / wait_ms).
7. Snapshot + refs as above; an empty snapshot is `ValueError`.
8. `main_sha256`: whitespace-normalised `textContent` of `main_selector` with
   `script/style/template/noscript` removed, SHA-256 hex, or `null`.

## Browser lifecycle

* One browser process per worker; contexts are cheap and disposable.
* A render holds a concurrency slot from `acquire` until `release`. When the
  last slot is released the worker samples the browser's process-tree RSS.
* Recycle rules (checked after each render and every 250 ms while idle):
  * `rss >= rss_mib` → close after active work drains, count `rss_closures`;
  * `contexts_closed >= restart_contexts` → count `restart_closures`;
  * uptime `>= restart_seconds` → count `restart_closures`;
  * idle for `idle_seconds` → count `idle_closures`.
* On stdin EOF the worker drains in-flight jobs, closes the browser and exits.

## Rust worker

`fastink-engine worker ...` (spawned automatically by `--worker rust`) is a
protocol-compatible reimplementation in `rust/src/worker/`.

| Module | Role |
| --- | --- |
| `mod.rs` | CLI mapping, stdin loop, request dispatch, 250 ms stats reporter. |
| `runtime.rs` | Slot limiting, launch/recycle rules, fixture pool, render flows, target logic. |
| `engine.rs` | Launch Obscura (`obscura serve ... --ready-file`) or Chromium and attach over CDP. |
| `cdp.rs` | Minimal CDP WebSocket client with sessions, events and timeouts. |
| `page.rs` | Context/page creation, navigation + main-response capture, snapshot, refs. |
| `snapshot.rs` | Accessibility tree → Playwright-style aria snapshot YAML. |
| `guard.rs` | CDP Fetch-domain request guard (trackers/origin/images/binary). |
| `bidi.rs` | Minimal WebDriver BiDi WebSocket client (request/response). |
| `firefox.rs` | Launches camoufox with `--remote-debugging-port` and manages BiDi tabs/user contexts. |
| `aria_js.rs` | In-page aria snapshot used on engines without an accessibility-tree API. |
| `turnstile.rs` | Embedded Turnstile wait and challenge detection. |
| `js.rs` | In-page JS snippets for token injection, actions, refs and challenge checks. |

### Coverage

| Capability | Python worker | Rust worker |
| --- | --- | --- |
| stdio protocol, status codes, stats cadence | yes | yes |
| Obscura (CDP) fixtures and targets | yes | yes |
| Chromium (CDP) fixtures and targets | yes | yes |
| Camoufox / Firefox (Camoufox) fixtures and targets | yes (Juggler) | yes (WebDriver BiDi; fixtures/targets, token injection, actions, Turnstile polling) |
| Slot limiting, idle/RSS/restart recycle, warmup | yes | yes |
| Fixture page reuse (4 renders per page) | yes | yes (Chromium); Obscura and Camoufox use one-shot contexts |
| Request guard | yes | CDP engines: Fetch interception at request **and response** stages (trackers, cross-origin, images/media/fonts, binary URL/Accept, 3xx redirects, binary/large response content types, challenge document bodies); Camoufox/BiDi: **not applied** (camoufox's BiDi emits no events) |
| Response-stage checks | Playwright | CDP: Fetch response stage + `Network` events; BiDi: `performance` navigation status, `document.contentType`, DOM challenge markers (no `cf-mitigated` header) |
| Turnstile iframe clicking | Playwright frame locators | CDP: clicks inside the `challenges.cloudflare.com` execution context (tracked via `Runtime.executionContextCreated`); BiDi: clicks the challenge child browsing context |
| WebSocket filtering | yes | CDP: `WebSocket` shim injected with `Page.addScriptToEvaluateOnNewDocument` blocks cross-origin/tracker sockets and feeds `blocked_websockets`; BiDi: not applied |

### Camoufox notes

The Rust Camoufox path launches the `camoufox`/`camoucat` executable with
`--headless --remote-debugging-port=<port> -no-remote -profile <tmp>` and connects
to `ws://127.0.0.1:<port>/session` (WebDriver BiDi, `session.new`) once per browser
instance. Tabs are created in fresh `browser.createUserContext` user contexts per
render, and the in-page `aria_js.rs` snapshot mirrors the Playwright YAML format
(headings, paragraphs, textbox values, links with `/url`, refs). Because this
camoufox build only answers BiDi commands and emits no BiDi events:

* request interception (tracker/origin/image/binary blocking) is skipped on the
  Rust Camoufox path, so `blocked_*` counters stay at 0 for Camoufox;
* the `cf-mitigated` response header is not visible; challenge detection relies
  on DOM markers (title/body text, unsolved token fields) and `performance`
  navigation status;
* the Python `camoufox` package's fingerprint env (`CAMOU_CONFIG`) is not applied;
  camoucat's built-in defaults are used.

### Backend selection (no switching, no rollback)

```sh
# policy=economy → fixed Obscura (default)
./fastink-engine --port 8795 --policy economy --engine-executable /path/to/obscura
# policy=stealth (a profile tier of the same engine, historically the Camoufox arm)
./fastink-engine --port 8798 --policy stealth --camoufox-executable /path/to/camoucat
```

The policy is fixed for the whole process: there is no automatic switch between
backends and no rollback path inside a process. When the origin keeps
challenging (3 consecutive burned renders) the service answers
`409 {"error": "BLOCKED_CHALLENGE"}` and the caller decides whether to run a
second process with the other policy.

### Remaining gaps / plan

1. **Camoufox request guard (BiDi)**: camoufox's BiDi endpoint emits no events,
   so interception/blocking cannot be wired up over BiDi; the Python worker
   (Juggler + Playwright routing) remains the reference for guarded Camoufox renders.
   `CAMOU_CONFIG_1` (fingerprint env) is inherited if the service exports it.
2. **Linux build**: the Rust worker is validated on Windows (Chromium CDP and
   Camoufox BiDi); a Linux binary still has to be built before the cloud
   instance (77bafd8cc1db) can be switched, because its 4 GB cgroup forbids a
   full cargo build there and no Linux cross-linker is installed on the build
   device.
