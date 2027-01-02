mod agent;
mod browser;
mod challenge;
mod control;
mod dispatch;
mod dom_query;
mod extract;
mod fixtures;
mod humanize;
mod l0_cache;
mod l1_http;
mod l2_cfsolve;
#[cfg(test)]
mod locator_live;
mod mcp;
mod metrics;
mod platform;
mod pool;
mod recorder;
mod resilience;
mod scheduler;
mod service;
mod session;
mod ssrf;
mod stats;
mod targets;
mod worker;

use std::error::Error;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use clap::{Parser, Subcommand, ValueEnum};
use tokio::net::TcpListener;
#[cfg(unix)]
use tokio::signal::unix::{signal, SignalKind};

use browser::{Browser, Config, Engine};
use service::Service;
use session::{Backend, Policy, SessionManager};

const CHROMIUM_BASELINE: &str = include_str!("../../baseline.chromium.json");

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Spoof {
    None,
    Identity,
}

#[derive(Subcommand)]
enum Action {
    /// Compare fixtures or a configured target with a browser reference.
    Record {
        /// Select one configured target by name.
        #[arg(long)]
        target: Option<String>,
    },
    /// Dump human behavior plans (mouse / keys / scroll) as JSON traces.
    Humanize {
        #[arg(long, value_enum, default_value = "mouse")]
        kind: HumanizeKind,
        #[arg(long, default_value_t = 1)]
        count: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Run the browser worker process over private stdio.
    Worker(WorkerArgs),
    /// Serve one `render(url)` MCP tool over stdio against a running service.
    Mcp(McpArgs),
    /// Render one URL through a running service and print the snapshot text.
    Render(RenderArgs),
    /// Locate DOM elements on a page through a running service.
    Dom(DomArgs),
    /// Drive an interactive browser page session through a running service.
    Page(PageArgs),
}

#[derive(clap::Args)]
struct PageArgs {
    /// Action: open, navigate, snapshot, click, fill, type_text, press_key, scroll, wait, screenshot, cookies, state, upload, download, task, recover, close.
    op: String,
    /// Session id returned by `page open`.
    #[arg(long)]
    session: Option<String>,
    /// Absolute http(s) URL for `navigate`.
    #[arg(long)]
    url: Option<String>,
    /// CSS selector locator for `click` / `fill`.
    #[arg(long)]
    selector: Option<String>,
    /// Aria ref locator ("e1".."eN") for `click` / `fill`.
    #[arg(long = "ref")]
    ref_id: Option<String>,
    /// Viewport x coordinate locator for `click` / `fill`.
    #[arg(long)]
    x: Option<f64>,
    /// Viewport y coordinate locator for `click` / `fill`.
    #[arg(long)]
    y: Option<f64>,
    /// ARIA role locator channel for `click` / `fill`.
    #[arg(long)]
    role: Option<String>,
    /// Text locator channel (not the fill value; use --text for that).
    #[arg(long = "match-text")]
    match_text: Option<String>,
    /// Require an exact role-name or text match.
    #[arg(long)]
    exact: bool,
    /// Restrict the text locator channel to this tag name.
    #[arg(long)]
    tag: Option<String>,
    /// XPath locator channel for `click` / `fill`.
    #[arg(long)]
    xpath: Option<String>,
    /// Multi-match policy: error (default) or first.
    #[arg(long)]
    ambiguity: Option<String>,
    /// Text for `fill` / `type_text`.
    #[arg(long)]
    text: Option<String>,
    /// Key spec for `press_key` (e.g. Enter, Control+a).
    #[arg(long)]
    key: Option<String>,
    /// Scroll delta in pixels for `scroll`.
    #[arg(long)]
    delta_px: Option<i64>,
    /// Scroll the document to the bottom, waiting for lazy-loaded content.
    #[arg(long)]
    to_bottom: bool,
    /// Maximum steps for `scroll --to-bottom` (default 10) or `task` (default 12, max 50).
    #[arg(long)]
    max_steps: Option<u32>,
    /// scrollIntoView block for a locator scroll: start, center (default), end or nearest.
    #[arg(long)]
    block: Option<String>,
    /// Wait condition met after the action (or for the `wait` op): JSON object,
    /// or shorthand selector:<css>, selector-gone:<css>, selector-visible:<css>,
    /// selector-hidden:<css>, text:<text>, text-gone:<text>, network-idle[:<ms>], js:<expr>.
    #[arg(long = "wait-for")]
    wait_for: Option<String>,
    /// Time limit in milliseconds: `--wait-for` / `--to-bottom` (default 10000, max 120000),
    /// task total limit (default 30000) or locator poll timeout.
    #[arg(long = "timeout-ms")]
    timeout_ms: Option<u64>,
    /// Capture the whole scrollable document for `screenshot`.
    #[arg(long)]
    full_page: bool,
    /// Natural-language task for `task` (e.g. 点击登录按钮，在搜索框输入 Rust，然后截图).
    #[arg(long)]
    task: Option<String>,
    /// Sub-action for `cookies` (get/set/clear) and `state` (save/load/clear).
    #[arg(long)]
    action: Option<String>,
    /// Cookie/state name, or the accessible name narrowing a role locator.
    #[arg(long)]
    name: Option<String>,
    /// Cookie value for `cookies --action set`.
    #[arg(long)]
    value: Option<String>,
    /// Cookie domain for `cookies --action set`.
    #[arg(long)]
    domain: Option<String>,
    /// Cookie path for `cookies --action set`.
    #[arg(long)]
    path: Option<String>,
    /// Cookie expiry in unix seconds for `cookies --action set`.
    #[arg(long)]
    expires: Option<f64>,
    /// Mark the cookie httpOnly for `cookies --action set`.
    #[arg(long)]
    http_only: bool,
    /// Mark the cookie secure for `cookies --action set`.
    #[arg(long)]
    secure: bool,
    /// Cookie sameSite (Lax, Strict, None) for `cookies --action set`.
    #[arg(long)]
    same_site: Option<String>,
    /// Server-side file paths for `upload` (repeat the flag for several files).
    #[arg(long = "file")]
    files: Vec<String>,
    /// Relative subdirectory inside OBSCURA_DOWNLOAD_DIR for `download`.
    #[arg(long)]
    save_dir: Option<String>,
    /// On `recover`, rebuild the page without reopening the last URL.
    #[arg(long)]
    no_reopen: bool,
    /// Max automatic retries for retryable failures (timeout / crashed); default 1.
    #[arg(long)]
    max_retries: Option<u32>,
    /// fastink-engine address (default $FASTINK_ENDPOINT or http://127.0.0.1:8793).
    #[arg(short = 'e', long)]
    endpoint: Option<String>,
    /// Print the raw ActionResult JSON.
    #[arg(long)]
    json: bool,
}

fn page_payload(args: &PageArgs) -> serde_json::Value {
    let mut payload = serde_json::json!({});
    if let Some(session) = &args.session {
        payload["session_id"] = serde_json::json!(session);
    }
    if let Some(url) = &args.url {
        payload["url"] = serde_json::json!(url);
    }
    let locator_given = args.selector.is_some()
        || args.ref_id.is_some()
        || args.x.is_some()
        || args.y.is_some()
        || args.role.is_some()
        || args.match_text.is_some()
        || args.xpath.is_some();
    if locator_given {
        let mut locator = serde_json::json!({});
        if let Some(selector) = &args.selector {
            locator["selector"] = serde_json::json!(selector);
        }
        if let Some(ref_id) = &args.ref_id {
            locator["ref"] = serde_json::json!(ref_id);
        }
        if let Some(x) = args.x {
            locator["x"] = serde_json::json!(x);
        }
        if let Some(y) = args.y {
            locator["y"] = serde_json::json!(y);
        }
        if let Some(role) = &args.role {
            locator["role"] = serde_json::json!(role);
        }
        if let Some(name) = &args.name {
            locator["name"] = serde_json::json!(name);
        }
        if let Some(text) = &args.match_text {
            locator["text"] = serde_json::json!(text);
        }
        if args.exact {
            locator["exact"] = serde_json::json!(true);
        }
        if let Some(tag) = &args.tag {
            locator["tag"] = serde_json::json!(tag);
        }
        if let Some(xpath) = &args.xpath {
            locator["xpath"] = serde_json::json!(xpath);
        }
        if let Some(ambiguity) = &args.ambiguity {
            locator["ambiguity"] = serde_json::json!(ambiguity);
        }
        if let Some(timeout_ms) = args.timeout_ms {
            locator["timeout_ms"] = serde_json::json!(timeout_ms);
        }
        payload["locator"] = locator;
    }
    if let Some(text) = &args.text {
        payload["text"] = serde_json::json!(text);
    }
    if let Some(key) = &args.key {
        payload["key"] = serde_json::json!(key);
    }
    if let Some(delta_px) = args.delta_px {
        payload["delta_px"] = serde_json::json!(delta_px);
    }
    if args.to_bottom {
        payload["to_bottom"] = serde_json::json!(true);
    }
    if let Some(max_steps) = args.max_steps {
        payload["max_steps"] = serde_json::json!(max_steps);
    }
    if let Some(block) = &args.block {
        payload["block"] = serde_json::json!(block);
    }
    if let Some(wait_for) = &args.wait_for {
        payload["wait_for"] = serde_json::from_str::<serde_json::Value>(wait_for)
            .unwrap_or_else(|_| serde_json::json!(wait_for));
    }
    if let Some(timeout_ms) = args.timeout_ms {
        payload["timeout_ms"] = serde_json::json!(timeout_ms);
    }
    if args.full_page {
        payload["full_page"] = serde_json::json!(true);
    }
    if args.no_reopen {
        payload["reopen"] = serde_json::json!(false);
    }
    if let Some(max_retries) = args.max_retries {
        payload["max_retries"] = serde_json::json!(max_retries);
    }
    if let Some(timeout_ms) = args.timeout_ms {
        payload["timeout_ms"] = serde_json::json!(timeout_ms);
    }
    if let Some(task) = &args.task {
        payload["task"] = serde_json::json!(task);
    }
    if args.max_steps.is_some() || args.timeout_ms.is_some() {
        let mut limits = serde_json::json!({});
        if let Some(max_steps) = args.max_steps {
            limits["max_steps"] = serde_json::json!(max_steps);
        }
        if let Some(timeout_ms) = args.timeout_ms {
            limits["timeout_ms"] = serde_json::json!(timeout_ms);
        }
        payload["limits"] = limits;
    }
    if let Some(action) = &args.action {
        payload["action"] = serde_json::json!(action);
    }
    if let Some(name) = &args.name {
        payload["name"] = serde_json::json!(name);
    }
    if let Some(value) = &args.value {
        payload["value"] = serde_json::json!(value);
    }
    if let Some(domain) = &args.domain {
        payload["domain"] = serde_json::json!(domain);
    }
    if let Some(path) = &args.path {
        payload["path"] = serde_json::json!(path);
    }
    if let Some(expires) = args.expires {
        payload["expires"] = serde_json::json!(expires);
    }
    if args.http_only {
        payload["httpOnly"] = serde_json::json!(true);
    }
    if args.secure {
        payload["secure"] = serde_json::json!(true);
    }
    if let Some(same_site) = &args.same_site {
        payload["sameSite"] = serde_json::json!(same_site);
    }
    if !args.files.is_empty() {
        payload["files"] = serde_json::json!(args.files);
    }
    if let Some(save_dir) = &args.save_dir {
        payload["save_dir"] = serde_json::json!(save_dir);
    }
    payload
}

#[derive(clap::Args)]
struct DomArgs {
    /// Absolute http(s) URL of the page to inspect.
    url: Option<String>,
    /// Inspect this HTML string instead of fetching a URL.
    #[arg(long)]
    html: Option<String>,
    /// CSS selector, first match (`querySelector`).
    #[arg(long)]
    selector: Option<String>,
    /// CSS selector, every match (`querySelectorAll`).
    #[arg(long)]
    selector_all: Option<String>,
    /// Element id (`getElementById`).
    #[arg(long)]
    id: Option<String>,
    /// Visible text to find.
    #[arg(long)]
    text: Option<String>,
    /// Require the whole element text to match --text.
    #[arg(long)]
    exact: bool,
    /// Restrict --text to this tag name.
    #[arg(long)]
    tag: Option<String>,
    /// XPath expression to evaluate (live backend uses document.evaluate; static backend a Rust subset).
    #[arg(long)]
    xpath: Option<String>,
    /// ARIA role to match; combine with --name and --exact.
    #[arg(long)]
    role: Option<String>,
    /// Accessible name narrowing --role.
    #[arg(long)]
    name: Option<String>,
    /// Snapshot ref id ("e1".."eN") stored on the element as data-fastink-ref.
    #[arg(long = "ref")]
    ref_id: Option<String>,
    /// Viewport point "x,y" for elementFromPoint hit-testing (live backend).
    #[arg(long)]
    point: Option<String>,
    /// CSS selector whose first match's layout box is returned (live backend).
    #[arg(long = "box")]
    bounding_box: Option<String>,
    /// Query backend: static (pure Rust over the HTML) or live (rendered page).
    #[arg(long)]
    backend: Option<String>,
    /// fastink-engine address (default $FASTINK_ENDPOINT or http://127.0.0.1:8793).
    #[arg(short = 'e', long)]
    endpoint: Option<String>,
    /// Print the raw /dom/query JSON body instead of element lines.
    #[arg(long)]
    json: bool,
}

fn dom_args_query(args: &DomArgs) -> Result<serde_json::Value, String> {
    let parse_point = |point: &str| -> Result<(f64, f64), String> {
        let (x, y) = point
            .split_once(',')
            .ok_or_else(|| "point must be x,y".to_string())?;
        let x = x.trim().parse::<f64>().map_err(|_| "bad x".to_string())?;
        let y = y.trim().parse::<f64>().map_err(|_| "bad y".to_string())?;
        Ok((x, y))
    };
    let mut chosen = Vec::new();
    if let Some(selector) = &args.selector {
        chosen.push(serde_json::json!({"kind": "css", "selector": selector}));
    }
    if let Some(selector) = &args.selector_all {
        chosen.push(serde_json::json!({"kind": "css", "selector": selector, "all": true}));
    }
    if let Some(id) = &args.id {
        chosen.push(serde_json::json!({"kind": "id", "id": id}));
    }
    if let Some(text) = &args.text {
        let mut query = serde_json::json!({"kind": "text", "text": text, "exact": args.exact});
        if let Some(tag) = &args.tag {
            query["tag"] = serde_json::json!(tag);
        }
        chosen.push(query);
    }
    if let Some(xpath) = &args.xpath {
        chosen.push(serde_json::json!({"kind": "xpath", "expression": xpath}));
    }
    if let Some(role) = &args.role {
        let mut query = serde_json::json!({"kind": "role", "role": role, "exact": args.exact});
        if let Some(name) = &args.name {
            query["name"] = serde_json::json!(name);
        }
        chosen.push(query);
    }
    if let Some(ref_id) = &args.ref_id {
        chosen.push(serde_json::json!({"kind": "ref", "ref_id": ref_id}));
    }
    if let Some(point) = &args.point {
        let (x, y) = parse_point(point)?;
        chosen.push(serde_json::json!({"kind": "point", "x": x, "y": y}));
    }
    if let Some(selector) = &args.bounding_box {
        chosen.push(serde_json::json!({"kind": "box", "selector": selector}));
    }
    if chosen.len() != 1 {
        return Err(
            "give exactly one of --selector, --selector-all, --id, --text, --xpath, --role, --ref, --point, --box"
                .into(),
        );
    }
    Ok(chosen.remove(0))
}

#[derive(clap::Args)]
struct McpArgs {
    /// fastink-engine address (default $FASTINK_ENDPOINT or http://127.0.0.1:8793).
    #[arg(short = 'e', long)]
    endpoint: Option<String>,
}

#[derive(clap::Args)]
struct RenderArgs {
    /// Absolute http(s) URL to render.
    url: String,
    /// fastink-engine address (default $FASTINK_ENDPOINT or http://127.0.0.1:8793).
    #[arg(short = 'e', long)]
    endpoint: Option<String>,
    /// Print the raw /render JSON body instead of the snapshot text.
    #[arg(long)]
    json: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum HumanizeKind {
    Mouse,
    Keys,
    Scroll,
}

fn print_dom_elements(body: &serde_json::Value) {
    let Some(elements) = body.get("elements").and_then(|value| value.as_array()) else {
        return;
    };
    for (index, element) in elements.iter().enumerate() {
        let tag = element.get("tag").and_then(|v| v.as_str()).unwrap_or("");
        let id = element.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let id = if id.is_empty() {
            String::new()
        } else {
            format!("#{id}")
        };
        let classes = element
            .get("classes")
            .and_then(|v| v.as_array())
            .map(|list| {
                list.iter()
                    .filter_map(|v| v.as_str())
                    .map(|class| format!(".{class}"))
                    .collect::<String>()
            })
            .unwrap_or_default();
        let text = element.get("text").and_then(|v| v.as_str()).unwrap_or("");
        let rect = element
            .get("rect")
            .map(|rect| {
                format!(
                    " [{},{},{}x{}]",
                    rect["x"], rect["y"], rect["width"], rect["height"]
                )
            })
            .unwrap_or_default();
        println!("{index}: {tag}{id}{classes} \"{text}\"{rect}");
    }
}

fn humanize_traces(kind: HumanizeKind, count: usize, seed: u64) -> Vec<serde_json::Value> {
    use humanize::{mouse_path, Rng};
    use serde_json::json;
    let text = "please enter your shipping address and then continue to checkout and add a short delivery note before you finish now okay";
    let mut traces = Vec::with_capacity(count);
    for index in 0..count {
        let trace_seed = seed.wrapping_mul(1_000_003).wrapping_add(index as u64);
        let mut rng = Rng::new(trace_seed);
        match kind {
            HumanizeKind::Mouse => {
                let distance = rng.lognormal(250.0, 0.45).clamp(100.0, 600.0);
                let angle = rng.range(0.0, std::f64::consts::TAU);
                let width = rng.range(24.0, 64.0);
                let from = (rng.range(0.0, 900.0), rng.range(0.0, 600.0));
                let to = (
                    from.0 + distance * angle.cos(),
                    from.1 + distance * angle.sin(),
                );
                let samples = mouse_path(from, to, width, trace_seed);
                let gaps: Vec<f64> = samples
                    .iter()
                    .skip(1)
                    .map(|sample| (sample.gap_ms * 1000.0).round() / 1000.0)
                    .collect();
                let points: Vec<[f64; 2]> = samples
                    .iter()
                    .map(|sample| {
                        [
                            (sample.x * 100.0).round() / 100.0,
                            (sample.y * 100.0).round() / 100.0,
                        ]
                    })
                    .collect();
                traces.push(json!({
                    "seed": trace_seed,
                    "distance": (distance * 100.0).round() / 100.0,
                    "target_width": (width * 100.0).round() / 100.0,
                    "points": points,
                    "gaps": gaps,
                }));
            }
            HumanizeKind::Keys => {
                let events = humanize::key_events(text, trace_seed);
                let latencies: Vec<f64> = events
                    .iter()
                    .skip(1)
                    .map(|event| (event.gap_ms * 1000.0).round() / 1000.0)
                    .collect();
                let holds: Vec<f64> = events
                    .iter()
                    .map(|event| (event.hold_ms * 1000.0).round() / 1000.0)
                    .collect();
                traces.push(json!({
                    "seed": trace_seed,
                    "text": text,
                    "latencies": latencies,
                    "holds": holds,
                }));
            }
            HumanizeKind::Scroll => {
                let magnitude = rng.range(150.0, 1500.0);
                let direction = if rng.chance(0.85) { 1.0 } else { -1.0 };
                let events = humanize::wheel_sequence(direction * magnitude, trace_seed);
                let gaps: Vec<f64> = events
                    .iter()
                    .skip(1)
                    .map(|event| (event.gap_ms * 1000.0).round() / 1000.0)
                    .collect();
                let deltas: Vec<f64> = events
                    .iter()
                    .map(|event| (event.delta_y * 100.0).round() / 100.0)
                    .collect();
                let directions: Vec<f64> = deltas
                    .iter()
                    .map(|delta| if *delta < 0.0 { -1.0 } else { 1.0 })
                    .collect();
                traces.push(json!({
                    "seed": trace_seed,
                    "distance": (direction * magnitude * 100.0).round() / 100.0,
                    "deltas": deltas,
                    "gaps": gaps,
                    "directions": directions,
                }));
            }
        }
    }
    traces
}

#[derive(clap::Args)]
struct WorkerArgs {
    #[arg(long)]
    fixture_port: u16,
    #[arg(long)]
    contexts: usize,
    #[arg(long)]
    idle_seconds: u64,
    #[arg(long)]
    rss_mib: u64,
    #[arg(long, default_value_t = 0)]
    restart_contexts: usize,
    #[arg(long, default_value_t = 0)]
    restart_seconds: u64,
    #[arg(long = "engine-executable", alias = "obscura-executable")]
    engine_executable: Option<PathBuf>,
    /// Chromium executable for the recording reference (benchmark only).
    #[arg(long)]
    chromium_executable: Option<PathBuf>,
    #[arg(long, default_value_t = 0)]
    worker_idle_seconds: u64,
    #[arg(long)]
    storage_dir: Option<PathBuf>,
}

#[derive(Parser)]
#[command(about = "Local single-session renderer: L0 cache in front of one fixed backend")]
struct Args {
    #[arg(long, default_value_t = 8792)]
    port: u16,
    /// Profile difficulty tier for the whole process: economy = consumer
    /// device profile, stealth = enterprise no-GPU software-rendering profile
    /// with a stronger proxy tier. Both run the same fastink-engine binary.
    #[arg(long, value_enum, default_value = "economy", global = true)]
    policy: Policy,
    #[arg(
        long = "engine-executable",
        alias = "obscura-executable",
        global = true
    )]
    engine_executable: Option<PathBuf>,
    /// Chromium executable used only as the benchmark/recording reference.
    #[arg(long, global = true)]
    chromium_executable: Option<PathBuf>,
    /// Start Obscura with its stealth feature enabled.
    #[arg(long = "engine-stealth", alias = "obscura-stealth", global = true)]
    engine_stealth: bool,
    /// Legacy compatibility flag (no-op): the page identity comes from the
    /// engine's native device-profile getters, not a JS init script.
    #[arg(long, value_enum, default_value = "none", global = true)]
    spoof: Spoof,
    /// L0 result cache TTL in seconds (default 5 minutes); 0 disables the L0 cache.
    #[arg(long, default_value_t = 300)]
    cache_ttl_seconds: u64,
    /// L0 result cache memory budget in MiB (oldest entries evicted past it).
    #[arg(long, default_value_t = 16)]
    cache_max_mib: u64,
    #[arg(long, default_value_t = 200)]
    thin_bytes: usize,
    #[arg(long, default_value_t = 120, global = true)]
    idle_seconds: u64,
    /// Main RSS recycle threshold and, when delegated, the main memory ceiling.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..=1_048_576), global = true)]
    rss_mib: Option<u64>,
    /// Concurrent fastink-engine worker slots; each reserves 110 MiB. Capped
    /// at startup by the cgroup v2 (or system) memory limit.
    #[arg(long = "workers", alias = "obscura-workers", value_parser = clap::value_parser!(u64).range(1..=64), default_value_t = 4, global = true)]
    workers: u64,
    /// Restart the backend browser after this many closed contexts (0 disables).
    #[arg(long, default_value_t = 50, global = true)]
    restart_contexts: usize,
    /// Restart the backend browser after this many seconds (0 disables).
    #[arg(long, default_value_t = 600, global = true)]
    restart_seconds: u64,
    /// Session lifetime in seconds; the whole session (identity, proxy,
    /// context) is rebuilt when it expires.
    #[arg(long, default_value_t = 2400, global = true)]
    session_ttl_seconds: u64,
    /// Root directory for per-session engine storage (`--storage-dir`); each
    /// named session gets its own subdirectory. Unset keeps private temp dirs.
    #[arg(long)]
    session_storage_root: Option<PathBuf>,
    /// Maximum live named sessions; the least recently used one is retired.
    #[arg(long, default_value_t = 16)]
    max_sessions: usize,
    /// Named session idle window in seconds before it is retired.
    #[arg(long, default_value_t = 600)]
    session_idle_seconds: u64,
    /// Requests allowed to wait for a worker slot before new ones are rejected
    /// with 503 (backpressure).
    #[arg(long, default_value_t = 64)]
    queue_capacity: usize,
    /// Proxy URL for the session. May be repeated; new sessions rotate
    /// through the list.
    #[arg(long, global = true)]
    proxy_url: Vec<String>,
    /// JSON mapping of authorized target names to URLs and optional transforms.
    #[arg(long, global = true)]
    targets: Option<PathBuf>,
    /// Dedicated cgroup v2 leaf already containing the FastInk process.
    #[arg(long, global = true)]
    main_cgroup: Option<PathBuf>,
    /// Writable cgroup v2 parent for the engine worker.
    #[arg(long, global = true)]
    cgroup_root: Option<PathBuf>,
    /// Engine worker RSS recycle threshold and, when delegated, its cgroup
    /// memory ceiling.
    #[arg(long, default_value_t = 1536, value_parser = clap::value_parser!(u64).range(1..=1_048_576), global = true)]
    backend_memory_mib: u64,
    /// Proxy URLs for the stealth policy (stronger proxy tier). Repeated.
    #[arg(long, global = true)]
    stealth_proxy_url: Vec<String>,
    /// Skip warming the backend browser when the HTTP service starts.
    #[arg(long, global = true)]
    no_prewarm: bool,
    /// cfsolve `challenge` binary used to solve challenges before rendering.
    #[arg(long, global = true)]
    cfsolve_bin: Option<PathBuf>,
    /// Directory or file with cfsolve browser profiles.
    #[arg(long, global = true)]
    cfsolve_profiles: Option<PathBuf>,
    #[arg(long, default_value_t = 45, global = true)]
    cfsolve_timeout_seconds: u64,
    #[arg(long, default_value_t = 1200, global = true)]
    cfsolve_clearance_ttl_seconds: u64,
    #[arg(long, default_value_t = 3, global = true)]
    cfsolve_unsolved_limit: u32,
    #[arg(long, default_value_t = 2, global = true)]
    cfsolve_concurrency: usize,
    #[command(subcommand)]
    action: Option<Action>,
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    if let Some(Action::Mcp(mcp_args)) = &args.action {
        let config = mcp::Config {
            endpoint: client_endpoint(mcp_args.endpoint.as_deref()),
            policy: args.policy.as_str().to_owned(),
        };
        return mcp::serve(&config).await;
    }
    if let Some(Action::Render(render_args)) = &args.action {
        let config = mcp::Config {
            endpoint: client_endpoint(render_args.endpoint.as_deref()),
            policy: args.policy.as_str().to_owned(),
        };
        return mcp::render(&config, &render_args.url, render_args.json).await;
    }
    if let Some(Action::Dom(dom_args)) = &args.action {
        let config = mcp::Config {
            endpoint: client_endpoint(dom_args.endpoint.as_deref()),
            policy: args.policy.as_str().to_owned(),
        };
        let mut payload = serde_json::json!({"query": dom_args_query(dom_args)?});
        if let Some(html) = &dom_args.html {
            payload["html"] = serde_json::json!(html);
        }
        if let Some(url) = &dom_args.url {
            payload["url"] = serde_json::json!(url);
        }
        if let Some(backend) = &dom_args.backend {
            payload["backend"] = serde_json::json!(backend);
        }
        let (status, body) = mcp::post_dom_query(&config, &payload).await?;
        if dom_args.json {
            println!("{}", serde_json::to_string_pretty(&body)?);
        }
        if !status.is_success() {
            let detail = body
                .get("error")
                .and_then(|value| value.as_str())
                .unwrap_or("dom query failed");
            return Err(format!("service returned {status}: {detail}").into());
        }
        if !dom_args.json {
            print_dom_elements(&body);
        }
        return Ok(());
    }

    if let Some(Action::Page(page_args)) = &args.action {
        let config = mcp::Config {
            endpoint: client_endpoint(page_args.endpoint.as_deref()),
            policy: args.policy.as_str().to_owned(),
        };
        let payload = page_payload(page_args);
        let (status, body) = mcp::post_page(&config, &page_args.op, &payload).await?;
        if page_args.json {
            println!("{}", serde_json::to_string_pretty(&body)?);
        } else if body.get("ok").and_then(serde_json::Value::as_bool) == Some(true) {
            println!("{}", serde_json::to_string(&body)?);
        } else {
            println!("{}", serde_json::to_string(&body)?);
        }
        if !status.is_success() || body.get("ok").and_then(serde_json::Value::as_bool) != Some(true)
        {
            let reason = body
                .get("reason")
                .and_then(serde_json::Value::as_str)
                .or_else(|| body.get("error").and_then(serde_json::Value::as_str))
                .unwrap_or("page action failed");
            let detail = match body.get("kind").and_then(serde_json::Value::as_str) {
                Some(kind) => format!("{kind}: {reason}"),
                None => reason.to_string(),
            };
            return Err(format!("page {} failed ({status}): {detail}", page_args.op).into());
        }
        return Ok(());
    }
    if let Some(Action::Humanize {
        kind,
        count,
        seed,
        out,
    }) = &args.action
    {
        let traces = humanize_traces(*kind, (*count).min(10_000), *seed);
        let body = serde_json::to_string_pretty(&traces)?;
        match out {
            Some(path) => std::fs::write(path, body)?,
            None => println!("{body}"),
        }
        return Ok(());
    }
    if let Some(Action::Worker(worker_args)) = &args.action {
        return worker::run(worker::WorkerConfig {
            fixture_port: worker_args.fixture_port,
            contexts: worker_args.contexts,
            idle_seconds: worker_args.idle_seconds,
            rss_mib: worker_args.rss_mib,
            restart_contexts: worker_args.restart_contexts,
            restart_seconds: worker_args.restart_seconds,
            engine_executable: worker_args.engine_executable.clone(),
            chromium_executable: worker_args.chromium_executable.clone(),
            engine_stealth: args.engine_stealth,
            spoof: (args.spoof == Spoof::Identity).then(|| "identity".to_string()),
            policy: args.policy,
            storage_dir: worker_args.storage_dir.clone(),
        })
        .await;
    }
    let backend = args.policy.backend();
    let rss_mib = args
        .rss_mib
        .unwrap_or(if cfg!(windows) { 512 } else { 256 });
    let engine_executable = match args.engine_executable {
        Some(path) if executable(&path) => Some(path.canonicalize()?),
        Some(_) => return Err("--engine-executable must point to an executable file".into()),
        None => Some(
            find_obscura()
                .ok_or("fastink-engine requires Obscura in PATH or --engine-executable")?,
        ),
    };
    let baseline = serde_json::from_str(CHROMIUM_BASELINE)?;
    let fixtures = Arc::new(fixtures::load()?);
    let site = TcpListener::bind(("127.0.0.1", 0)).await?;
    let fixture_port = site.local_addr()?.port();
    let targets = args
        .targets
        .as_deref()
        .map(targets::load)
        .transpose()?
        .unwrap_or_default();
    if targets.keys().any(|name| fixtures.contains_key(name)) {
        return Err("Configured target names cannot override built-in fixtures".into());
    }
    #[cfg(unix)]
    let cgroup = {
        let main_cgroup = args
            .main_cgroup
            .as_deref()
            .map(Path::canonicalize)
            .transpose()?;
        let parent = args
            .cgroup_root
            .or_else(|| main_cgroup.as_deref()?.parent().map(Path::to_path_buf));
        match parent {
            Some(root) => {
                let root = root.canonicalize()?;
                if let Some(main) = &main_cgroup {
                    if main.parent() != Some(root.as_path()) {
                        return Err(
                            "The worker cgroup parent must be the parent of --main-cgroup".into(),
                        );
                    }
                }
                let limit = platform::Limit {
                    root,
                    bytes: args.backend_memory_mib * 1024 * 1024,
                };
                platform::Group::probe(&limit)
                    .await
                    .map_err(|error| format!("Cannot configure the worker cgroup: {error}"))?;
                Some(limit)
            }
            None => None,
        }
    };
    #[cfg(unix)]
    if let Some(main) = args
        .main_cgroup
        .as_deref()
        .map(Path::canonicalize)
        .transpose()?
    {
        platform::configure_memory_cap(&main, rss_mib * 1024 * 1024)
            .map_err(|error| format!("Cannot configure the main cgroup: {error}"))?;
    }
    #[cfg(not(unix))]
    let cgroup = {
        if args.cgroup_root.is_some() || args.main_cgroup.is_some() {
            return Err("cgroup v2 options are only available on Linux".into());
        }
        None
    };
    let memory_bytes = platform::memory_limit_bytes();
    let slots = session::slot_limit(Some(args.workers as usize), memory_bytes);
    println!(
        "policy={} backend={} worker_slots={} slot_bytes={} memory_limit_mib={} session_ttl_seconds={}",
        args.policy.as_str(),
        backend.as_str(),
        slots,
        Backend::Fastink.slot_bytes(),
        memory_bytes.map_or(0, |bytes| bytes / (1024 * 1024)),
        args.session_ttl_seconds
    );
    let base_config = Config {
        fixture_port,
        contexts: slots,
        idle_seconds: args.idle_seconds,
        worker_idle_seconds: 0,
        rss_mib,
        restart_contexts: args.restart_contexts,
        restart_seconds: args.restart_seconds,
        engine_executable: engine_executable.clone(),
        reference: false,
        engine_stealth: args.engine_stealth,
        policy: args.policy,
        spoof: (args.spoof == Spoof::Identity).then(|| "identity".to_string()),
        cgroup,
        chromium_executable: args
            .chromium_executable
            .as_deref()
            .map(Path::canonicalize)
            .transpose()?,
        identity: None,
        proxy: None,
        storage_dir: None,
    };
    let launches = base_config.clone();
    let mut sessions = SessionManager::new(
        args.policy,
        Duration::from_secs(args.session_ttl_seconds),
        args.proxy_url.clone(),
        args.stealth_proxy_url.clone(),
        Box::new(move |seed| {
            let config = Config {
                identity: Some(seed.identity.clone()),
                proxy: seed.proxy.clone(),
                storage_dir: seed.storage_dir.clone(),
                ..launches.clone()
            };
            Ok(Arc::new(Browser::new(config)) as Arc<dyn Engine>)
        }),
    )
    .with_session_limits(
        args.max_sessions,
        Duration::from_secs(args.session_idle_seconds),
    );
    if let Some(root) = &args.session_storage_root {
        std::fs::create_dir_all(root)?;
        sessions = sessions.with_storage_root(root.clone());
    }
    let l2: Option<Arc<dyn l2_cfsolve::Solver>> = match (args.cfsolve_bin, args.cfsolve_profiles) {
        (Some(binary), Some(profiles)) => {
            if !executable(&binary) {
                return Err("--cfsolve-bin must point to an executable file".into());
            }
            let stage = l2_cfsolve::Stage::new(l2_cfsolve::Config {
                binary: binary.canonicalize()?,
                profiles: profiles.canonicalize()?,
                timeout: Duration::from_secs(args.cfsolve_timeout_seconds),
                clearance_ttl: Duration::from_secs(args.cfsolve_clearance_ttl_seconds),
                unsolved_limit: args.cfsolve_unsolved_limit,
                concurrency: args.cfsolve_concurrency,
            })
            .map_err(|error| format!("Cannot configure the challenge solver: {error}"))?;
            Some(Arc::new(stage))
        }
        (None, None) => None,
        _ => return Err("--cfsolve-bin and --cfsolve-profiles must be supplied together".into()),
    };
    let service = Arc::new(Service::new(
        sessions,
        Arc::clone(&fixtures),
        targets,
        l1_http::client()?,
        l2,
        service::Settings {
            origin: format!("http://127.0.0.1:{fixture_port}"),
            cache_ttl: Duration::from_secs(args.cache_ttl_seconds),
            cache_max_bytes: usize::try_from(args.cache_max_mib.saturating_mul(1024 * 1024))
                .unwrap_or(usize::MAX),
            baseline,
            thin_bytes: args.thin_bytes,
            worker_slots: slots,
            queue_capacity: args.queue_capacity,
        },
    ));
    let fixture_router = Router::new().fallback(fixtures::serve).with_state(fixtures);
    let fixture_server = tokio::spawn(async move { axum::serve(site, fixture_router).await });
    let result = match args.action {
        Some(Action::Record { target: Some(name) }) => {
            if let Some(target) = service.targets.get(&name) {
                let chromium_reference = Some(Browser::new(Config {
                    engine_executable: None,
                    identity: None,
                    proxy: None,
                    ..base_config.clone()
                }));
                let matched =
                    recorder::record_target(&service, &name, target, chromium_reference.as_ref())
                        .await;
                if let Some(reference) = chromium_reference {
                    reference.shutdown().await;
                }
                if matched {
                    Ok(())
                } else {
                    Err("Target recording differs from the browser reference".into())
                }
            } else {
                Err("Unknown configured target".into())
            }
        }
        Some(Action::Record { target: None }) => {
            let reference = Browser::new(Config {
                reference: true,
                engine_executable: None,
                identity: None,
                proxy: None,
                ..base_config
            });
            let matched = recorder::compare(&service, &reference).await;
            reference.shutdown().await;
            if matched {
                Ok(())
            } else {
                Err("Replay differs from the reference".into())
            }
        }
        None => {
            if !args.no_prewarm {
                let warm = Arc::clone(&service);
                tokio::spawn(async move {
                    warm.warmup().await;
                });
            }
            web_server(args.port, Arc::clone(&service)).await
        }
        Some(Action::Worker(_))
        | Some(Action::Mcp(_))
        | Some(Action::Render(_))
        | Some(Action::Page(_))
        | Some(Action::Dom(_)) => Ok(()),
        Some(Action::Humanize { .. }) => Ok(()),
    };
    service.shutdown().await;
    fixture_server.abort();
    result
}

fn client_endpoint(flag: Option<&str>) -> String {
    flag.map(str::to_owned)
        .or_else(|| std::env::var("FASTINK_ENDPOINT").ok())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "http://127.0.0.1:8793".to_owned())
}

fn executable(path: &Path) -> bool {
    path.metadata().is_ok_and(|info| {
        info.is_file() && {
            #[cfg(unix)]
            {
                info.permissions().mode() & 0o111 != 0
            }
            #[cfg(not(unix))]
            {
                true
            }
        }
    })
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|directory| directory.join(name))
        .filter(|candidate| executable(candidate))
        .find_map(|candidate| candidate.canonicalize().ok())
}

fn find_obscura() -> Option<PathBuf> {
    find_in_path("obscura")
}

async fn web_server(port: u16, service: Arc<Service>) -> Result<(), Box<dyn Error>> {
    #[cfg(unix)]
    let mut interrupt = signal(SignalKind::interrupt())?;
    #[cfg(unix)]
    let mut terminate = signal(SignalKind::terminate())?;
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    service.sample_memory();
    let sampler = {
        let service = Arc::clone(&service);
        tokio::spawn(async move {
            let mut cadence = tokio::time::interval(Duration::from_millis(250));
            loop {
                cadence.tick().await;
                service.tick().await;
            }
        })
    };
    println!("Serving local replay at http://{}", listener.local_addr()?);
    let api = Router::new().fallback(service::serve).with_state(service);
    let result = axum::serve(listener, api)
        .with_graceful_shutdown(async move {
            #[cfg(unix)]
            {
                tokio::select! {
                    _ = interrupt.recv() => {}
                    _ = terminate.recv() => {}
                }
            }
            #[cfg(not(unix))]
            {
                let _ = tokio::signal::ctrl_c().await;
            }
        })
        .await;
    sampler.abort();
    result.map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dom_args() -> DomArgs {
        DomArgs {
            url: None,
            html: None,
            selector: None,
            selector_all: None,
            id: None,
            text: None,
            exact: false,
            tag: None,
            xpath: None,
            role: None,
            name: None,
            ref_id: None,
            point: None,
            bounding_box: None,
            backend: None,
            endpoint: None,
            json: false,
        }
    }

    #[test]
    fn dom_command_builds_one_locator_query() {
        let mut args = dom_args();
        args.selector = Some("h1.title".into());
        assert_eq!(
            dom_args_query(&args).unwrap(),
            serde_json::json!({"kind": "css", "selector": "h1.title"})
        );

        let mut args = dom_args();
        args.point = Some("12, 34.5".into());
        assert_eq!(
            dom_args_query(&args).unwrap(),
            serde_json::json!({"kind": "point", "x": 12.0, "y": 34.5})
        );

        let mut args = dom_args();
        args.text = Some("Sign in".into());
        args.exact = true;
        args.tag = Some("button".into());
        assert_eq!(
            dom_args_query(&args).unwrap(),
            serde_json::json!({"kind": "text", "text": "Sign in", "exact": true, "tag": "button"})
        );

        let mut args = dom_args();
        args.bounding_box = Some("main".into());
        assert_eq!(
            dom_args_query(&args).unwrap(),
            serde_json::json!({"kind": "box", "selector": "main"})
        );

        let mut args = dom_args();
        args.xpath = Some("//li[@data-kind='b']".into());
        assert_eq!(
            dom_args_query(&args).unwrap(),
            serde_json::json!({"kind": "xpath", "expression": "//li[@data-kind='b']"})
        );

        let mut args = dom_args();
        args.role = Some("button".into());
        args.name = Some("Submit order".into());
        args.exact = true;
        assert_eq!(
            dom_args_query(&args).unwrap(),
            serde_json::json!({"kind": "role", "role": "button", "name": "Submit order", "exact": true})
        );

        let mut args = dom_args();
        args.ref_id = Some("e1".into());
        assert_eq!(
            dom_args_query(&args).unwrap(),
            serde_json::json!({"kind": "ref", "ref_id": "e1"})
        );
    }

    #[test]
    fn dom_command_rejects_missing_or_conflicting_queries() {
        assert!(dom_args_query(&dom_args()).is_err());
        let mut args = dom_args();
        args.selector = Some("h1".into());
        args.id = Some("go".into());
        assert!(dom_args_query(&args).is_err());
        let mut args = dom_args();
        args.point = Some("nope".into());
        assert!(dom_args_query(&args).is_err());
    }

    #[test]
    fn page_cookie_and_state_args_map_to_the_http_payload() {
        let parsed = Args::parse_from([
            "fastink-engine",
            "page",
            "cookies",
            "--session",
            "p-1",
            "--action",
            "set",
            "--name",
            "session",
            "--value",
            "abc",
            "--domain",
            "127.0.0.1",
            "--path",
            "/",
            "--expires",
            "1900000000",
            "--http-only",
            "--secure",
            "--same-site",
            "Lax",
        ]);
        let Some(Action::Page(args)) = parsed.action else {
            panic!("expected page subcommand");
        };
        assert_eq!(args.op, "cookies");
        let payload = page_payload(&args);
        assert_eq!(payload["session_id"], "p-1");
        assert_eq!(payload["action"], "set");
        assert_eq!(payload["name"], "session");
        assert_eq!(payload["value"], "abc");
        assert_eq!(payload["domain"], "127.0.0.1");
        assert_eq!(payload["path"], "/");
        assert_eq!(payload["expires"], 1900000000.0);
        assert_eq!(payload["httpOnly"], true);
        assert_eq!(payload["secure"], true);
        assert_eq!(payload["sameSite"], "Lax");

        let parsed = Args::parse_from([
            "fastink-engine",
            "page",
            "state",
            "--session",
            "p-1",
            "--action",
            "save",
            "--name",
            "alice",
        ]);
        let Some(Action::Page(args)) = parsed.action else {
            panic!("expected page subcommand");
        };
        let payload = page_payload(&args);
        assert_eq!(payload["action"], "save");
        assert_eq!(payload["name"], "alice");
        assert_eq!(payload["session_id"], "p-1");
    }

    #[test]
    fn page_wait_scroll_args_map_to_the_http_payload() {
        let parsed = Args::parse_from([
            "fastink-engine",
            "page",
            "navigate",
            "--session",
            "p-1",
            "--url",
            "http://127.0.0.1:9/spa",
            "--wait-for",
            "selector:#about-only",
            "--timeout-ms",
            "2500",
        ]);
        let Some(Action::Page(args)) = parsed.action else {
            panic!("expected page subcommand");
        };
        let payload = page_payload(&args);
        assert_eq!(payload["wait_for"], "selector:#about-only");
        assert_eq!(payload["timeout_ms"], 2500);

        let parsed = Args::parse_from([
            "fastink-engine",
            "page",
            "wait",
            "--session",
            "p-1",
            "--wait-for",
            r#"{"kind":"js","expression":"window.ready"}"#,
        ]);
        let Some(Action::Page(args)) = parsed.action else {
            panic!("expected page subcommand");
        };
        assert_eq!(args.op, "wait");
        let payload = page_payload(&args);
        assert_eq!(payload["wait_for"]["kind"], "js");
        assert_eq!(payload["wait_for"]["expression"], "window.ready");

        let parsed = Args::parse_from([
            "fastink-engine",
            "page",
            "scroll",
            "--session",
            "p-1",
            "--to-bottom",
            "--max-steps",
            "6",
            "--timeout-ms",
            "4000",
        ]);
        let Some(Action::Page(args)) = parsed.action else {
            panic!("expected page subcommand");
        };
        let payload = page_payload(&args);
        assert_eq!(payload["to_bottom"], true);
        assert_eq!(payload["max_steps"], 6);
        assert_eq!(payload["timeout_ms"], 4000);
    }

    #[test]
    fn dom_subcommand_parses_from_the_command_line() {
        let parsed = Args::parse_from([
            "fastink-engine",
            "dom",
            "https://example.com/page",
            "--selector",
            "h1",
            "--json",
        ]);
        let Some(Action::Dom(args)) = parsed.action else {
            panic!("expected dom subcommand");
        };
        assert_eq!(args.url.as_deref(), Some("https://example.com/page"));
        assert_eq!(args.selector.as_deref(), Some("h1"));
        assert!(args.json);
    }
}
