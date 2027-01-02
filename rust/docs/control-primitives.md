# Control primitives: PageState, navigation/waiting, scrolling, screenshots

Module `rust/src/control/` adds the Rust page-control primitives used by the
Browser Control API (M1 of `docs/PURE_RUST_ARCHITECTURE.md`). Everything is
implemented over the existing worker `Page` CDP session (`Page.captureScreenshot`,
`Page.reload`, `Runtime.evaluate`, `Network.*` events); no external runtime,
no Playwright/Puppeteer/Selenium, no Python or Node control layer.

## PageState (`control/state.rs`)

```rust
pub struct Size { pub width: f64, pub height: f64 }
pub struct ScrollPosition { pub x: f64, pub y: f64, pub max_x: f64, pub max_y: f64 }
pub struct PageState {
    pub url: String,
    pub title: String,
    pub ready_state: String,
    pub viewport: Size,
    pub document: Size,
    pub scroll: ScrollPosition,
    pub console_errors: u32,
    pub inflight_requests: usize,
}
impl Page {
    pub async fn page_state(&self) -> Result<PageState, WorkerError>;
}
```

`console_errors` counts `Runtime.exceptionThrown` plus `Runtime.consoleAPICalled`
with `type == "error"`; `inflight_requests` is the set of `Network.requestWillBeSent`
requests not yet closed by `Network.loadingFinished` / `loadingFailed`. Both are
tracked by the existing CDP event listener on `Page`.

## Navigation and waiting (`control/nav.rs`, `control/wait.rs`)

```rust
pub enum WaitUntil { DomContentLoaded, Load, NetworkIdle }
pub enum SelectorState { Present, Absent, Visible, Hidden }
pub struct CancelToken { /* Arc<AtomicBool> */ }
pub enum WaitError { Timeout { condition: String, elapsed_ms: u64 }, Cancelled { condition: String }, Page(String) }

impl Page {
    pub async fn navigate(&self, url: &str, until: WaitUntil, timeout: Duration, cancel: &CancelToken) -> Result<NavResponse, WaitError>;
    pub async fn reload(&self, timeout: Duration, cancel: &CancelToken) -> Result<PageState, WaitError>;
    pub async fn back(&self, timeout: Duration, cancel: &CancelToken) -> Result<PageState, WaitError>;
    pub async fn wait_for_load(&self, timeout: Duration, cancel: &CancelToken) -> Result<(), WaitError>;
    pub async fn wait_for_network_idle(&self, quiet: Duration, timeout: Duration, cancel: &CancelToken) -> Result<(), WaitError>;
    pub async fn wait_until(&self, until: WaitUntil, timeout: Duration, cancel: &CancelToken) -> Result<(), WaitError>;
    pub async fn wait_for_selector(&self, selector: &str, state: SelectorState, timeout: Duration, cancel: &CancelToken) -> Result<(), WaitError>;
}
```

- `reload` marks the old document (`window.__fastinkControlMarker`) and settles
  when the new document is `complete` with the marker gone (or, for
  same-document history navigations, the URL changed).
- The engine's `Page.navigate` does not create `window.history` entries, so
  `Page` records every successful `goto` URL in a control-layer history stack;
  `back` navigates to the previous recorded entry and moves the stack index.
- Waits poll every 25 ms, honour the timeout, and return `Cancelled` within one
  poll interval after `CancelToken::cancel()`.

## Scrolling (`control/scroll.rs`)

```rust
pub enum ScrollBlock { Start, Center, End, Nearest }
pub struct LazyScrollOptions { pub max_steps: u32, pub pause: Duration, pub quiet: Duration, pub timeout: Duration }
pub struct LazyScrollReport { pub steps: u32, pub height_before: f64, pub height_after: f64, pub scroll_y: f64, pub reached_bottom: bool, pub cancelled: bool }

impl Page {
    pub async fn scroll_to(&self, x: f64, y: f64) -> Result<ScrollPosition, WorkerError>;
    pub async fn scroll_by(&self, dx: f64, dy: f64) -> Result<ScrollPosition, WorkerError>;
    pub async fn scroll_into_view(&self, selector: &str, block: ScrollBlock) -> Result<ScrollPosition, WorkerError>;
    pub async fn scroll_to_bottom(&self, options: LazyScrollOptions, cancel: &CancelToken) -> Result<LazyScrollReport, WorkerError>;
}
```

`scroll_to_bottom` scrolls to the document bottom repeatedly, waits for network
idle between steps and stops once the document height no longer grows.

## Screenshots (`control/screenshot.rs`)

```rust
pub struct Screenshot { pub bytes: Vec<u8>, pub width: u32, pub height: u32, pub full_page: bool }
pub fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)>;

impl Page {
    pub async fn screenshot_viewport(&self) -> Result<Screenshot, WorkerError>;
    pub async fn screenshot_full_page(&self) -> Result<Screenshot, WorkerError>;
    pub async fn screenshot_clip(&self, x: f64, y: f64, width: f64, height: f64) -> Result<Screenshot, WorkerError>;
}
```

Viewport capture is `Page.captureScreenshot {"format": "png"}`; full-page adds
`captureBeyondViewport: true` with a clip of the document extent. Width/height
are read back from the PNG IHDR.

## Tests

- Unit tests in each module cover pure logic (state parsing and max-scroll
  clamping, selector conditions, cancellation token, navigation settle rules,
  scroll parsing/clamping, PNG header parsing and base64 decoding).
- `control/real_engine.rs` is an integration test against a real Obscura
  engine binary (found via `FASTINK_OBSCURA_BIN`, `/root/bin/obscura`, or
  `/opt/obscura/obscura`; skipped when none is present). It drives a local
  fixture site through every primitive and prints measured numbers.
