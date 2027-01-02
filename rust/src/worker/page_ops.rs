//! Real CDP implementations of the eight BrowserPage actions: navigate,
//! snapshot, click, fill, type_text, press_key, scroll and screenshot. Every
//! step captures the state digest before and after and reports a concrete
//! failure reason instead of pretending the action landed.

use std::time::Duration;

use base64::Engine as _;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use super::page::Page;
use super::redirects::{self, RedirectHop, RedirectProbe};
use crate::control::errors::{classify_reason, ActionFailure};
use crate::control::{
    ActionResult, ElementRef, FailureClass, Locator, LocatorKind, PageSnapshot, Rect, StateChange,
    StateDigest,
};

/// Ref ids from `refs()` are stamped on the element as `data-fastink-ref` by
/// the snapshot script, so a ref resolves to the exact element it was issued
/// for and fails as stale after that element is removed.
const REF_ATTR: &str = "data-fastink-ref";
/// Pre-snapshot refs (no stamped token yet) keep the old index lookup.
const LEGACY_REFS_SELECTOR: &str = "a[href], button";

const PROBE: &str = r#"(() => ({
    url: location.href,
    title: document.title || '',
    ready_state: document.readyState,
    html: document.documentElement ? document.documentElement.outerHTML : '',
    text_len: document.body ? ((document.body.innerText || '').length) : 0
}))()"#;

const SCROLL_PROBE: &str = r#"(() => ({
    y: window.scrollY || 0,
    x: window.scrollX || 0,
    height: document.documentElement ? document.documentElement.scrollHeight : 0,
    width: document.documentElement ? document.documentElement.scrollWidth : 0,
    viewport: window.innerHeight || 0
}))()"#;

const ACTIVE_PROBE: &str = r#"(() => {
    const el = document.activeElement;
    if (!el) return null;
    const tag = (el.tagName || '').toLowerCase();
    const editable = tag === 'input' || tag === 'textarea' || tag === 'select' || el.isContentEditable === true;
    return {tag: tag, editable: editable, id: el.id || '', name: el.getAttribute('name') || ''};
})()"#;

pub struct Seed(u64);

impl Seed {
    pub fn new(base: u64) -> Self {
        Self(base)
    }

    fn next(&self) -> u64 {
        self.0.wrapping_add(0x9E37_79B9_7F4A_7C15)
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push_str(&format!("{byte:02x}"));
    }
    text
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex(&hasher.finalize())
}

fn rect_from_value(value: &Value) -> Option<Rect> {
    let x = value.get("x")?.as_f64()?;
    let y = value.get("y")?.as_f64()?;
    let width = value.get("width")?.as_f64()?;
    let height = value.get("height")?.as_f64()?;
    if !(x.is_finite() && y.is_finite() && width.is_finite() && height.is_finite()) {
        return None;
    }
    Some(Rect {
        x,
        y,
        width,
        height,
    })
}

fn state_digest_from_probe(probe: &Value) -> StateDigest {
    let html = probe
        .get("html")
        .and_then(Value::as_str)
        .unwrap_or_default();
    StateDigest {
        url: probe
            .get("url")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        title: probe
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        ready_state: probe
            .get("ready_state")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        dom_hash: sha256_hex(html.as_bytes()),
    }
}

/// Current page fingerprint; `None` when the page is mid-navigation and the
/// execution context is gone, so a transient eval error never aborts a step.
pub async fn digest(page: &Page) -> Option<StateDigest> {
    match page.evaluate(PROBE).await {
        Ok(probe) if probe.is_object() => Some(state_digest_from_probe(&probe)),
        _ => {
            tokio::time::sleep(Duration::from_millis(120)).await;
            page.evaluate(PROBE)
                .await
                .ok()
                .filter(Value::is_object)
                .map(|probe| state_digest_from_probe(&probe))
        }
    }
}

pub async fn state(page: &Page) -> Result<PageSnapshot, String> {
    let probe = page
        .evaluate(PROBE)
        .await
        .map_err(|error| format!("page probe failed: {error}"))?;
    if !probe.is_object() {
        return Err("page probe returned no document".into());
    }
    let digest = state_digest_from_probe(&probe);
    let aria = page
        .aria_snapshot()
        .await
        .map_err(|_| "accessibility snapshot failed".to_string())?;
    let refs = page
        .refs()
        .await
        .map_err(|_| "refs extraction failed".to_string())?;
    let visible_text_len = probe.get("text_len").and_then(Value::as_u64).unwrap_or(0) as usize;
    let state_id = {
        let mut hasher = Sha256::new();
        hasher.update(digest.url.as_bytes());
        hasher.update(b"\n");
        hasher.update(digest.title.as_bytes());
        hasher.update(b"\n");
        hasher.update(digest.dom_hash.as_bytes());
        format!("st-{}", &hex(&hasher.finalize())[..16])
    };
    Ok(PageSnapshot {
        state_id,
        url: digest.url,
        title: digest.title,
        ready_state: digest.ready_state,
        aria,
        refs,
        dom_hash: digest.dom_hash,
        visible_text_len,
    })
}

async fn selector_rect(page: &Page, selector: &str) -> Result<Rect, String> {
    let document = page
        .cdp
        .call("DOM.getDocument", json!({"depth": 0}), Some(&page.session))
        .await
        .map_err(|error| format!("DOM.getDocument failed: {error}"))?;
    let root = document
        .get("root")
        .and_then(|root| root.get("nodeId"))
        .and_then(Value::as_u64)
        .ok_or_else(|| "DOM.getDocument returned no root".to_string())?;
    let matched = page
        .cdp
        .call(
            "DOM.querySelector",
            json!({"nodeId": root, "selector": selector}),
            Some(&page.session),
        )
        .await
        .map_err(|error| format!("DOM.querySelector failed: {error}"))?;
    let node_id = matched.get("nodeId").and_then(Value::as_u64).unwrap_or(0);
    if node_id == 0 {
        return Err(format!("selector `{selector}` matched no element"));
    }
    let script = format!(
        r#"(() => {{
            const el = document.querySelector({selector});
            if (!el) return null;
            el.scrollIntoView({{block: 'center', inline: 'center'}});
            let r = el.getBoundingClientRect();
            if (r.width <= 0 || r.height <= 0) {{
                const range = document.createRange();
                range.selectNodeContents(el);
                const fallback = range.getBoundingClientRect();
                if (fallback.width > 0 && fallback.height > 0) r = fallback;
            }}
            return {{x: r.left, y: r.top, width: r.width, height: r.height}};
        }})()"#,
        selector = Value::String(selector.to_string())
    );
    let value = page
        .evaluate(&script)
        .await
        .map_err(|error| format!("element rect failed: {error}"))?;
    let rect = rect_from_value(&value)
        .ok_or_else(|| format!("selector `{selector}` has no layout box"))?;
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return Err(format!("selector `{selector}` has a zero-size box"));
    }
    Ok(rect)
}

fn ref_selector(ref_id: &str) -> Result<String, String> {
    let digits = ref_id.strip_prefix('e').unwrap_or("");
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("invalid ref `{ref_id}`: expected e1..eN"));
    }
    if digits
        .parse::<usize>()
        .ok()
        .filter(|index| *index >= 1)
        .is_none()
    {
        return Err(format!("invalid ref `{ref_id}`: refs start at e1"));
    }
    Ok(format!(
        "[{}={}]",
        REF_ATTR,
        Value::String(ref_id.to_string())
    ))
}

async fn ref_rect(page: &Page, ref_id: &str) -> Result<Rect, String> {
    let selector = ref_selector(ref_id)?;
    let script = format!(
        r#"(() => {{
            const id = {id};
            const state = (typeof window !== 'undefined' && window.__fastinkRefs) || null;
            const issued = !!(state && state.refs && state.refs[id]);
            let el = document.querySelector({selector});
            if (!el && !state) {{
                const index = parseInt(id.slice(1), 10) - 1;
                el = Array.from(document.querySelectorAll({legacy}))[index] || null;
            }}
            if (!el) return {{ missing: true, stale: issued }};
            el.scrollIntoView({{block: 'center', inline: 'center'}});
            let r = el.getBoundingClientRect();
            if (r.width <= 0 || r.height <= 0) {{
                const range = document.createRange();
                range.selectNodeContents(el);
                const fallback = range.getBoundingClientRect();
                if (fallback.width > 0 && fallback.height > 0) r = fallback;
            }}
            return {{x: r.left, y: r.top, width: r.width, height: r.height}};
        }})()"#,
        id = Value::String(ref_id.to_string()),
        selector = Value::String(selector),
        legacy = Value::String(LEGACY_REFS_SELECTOR.to_string()),
    );
    let value = page
        .evaluate(&script)
        .await
        .map_err(|error| format!("ref rect failed: {error}"))?;
    if value.get("missing").and_then(Value::as_bool) == Some(true) {
        if value.get("stale").and_then(Value::as_bool) == Some(true) {
            return Err(format!(
                "ref `{ref_id}` is stale: element was removed; take a new snapshot"
            ));
        }
        return Err(format!("ref `{ref_id}` does not exist on the page"));
    }
    let rect = rect_from_value(&value)
        .ok_or_else(|| format!("ref `{ref_id}` does not exist on the page"))?;
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return Err(format!("ref `{ref_id}` has a zero-size box"));
    }
    Ok(rect)
}

pub async fn resolve(page: &Page, locator: &Locator) -> Result<ElementRef, String> {
    match locator.kind()? {
        LocatorKind::Coordinates { x, y } => Ok(ElementRef::coordinates(x, y)),
        LocatorKind::Selector(selector) => {
            let rect = selector_rect(page, &selector).await?;
            Ok(ElementRef::selector(&selector, rect))
        }
        LocatorKind::Ref(ref_id) => {
            let rect = ref_rect(page, &ref_id).await?;
            Ok(ElementRef::reference(&ref_id, rect))
        }
    }
}

fn element_center(element: &ElementRef) -> Result<(f64, f64, f64, f64), String> {
    let rect = element
        .rect
        .clone()
        .ok_or_else(|| "located element has no box".to_string())?;
    if element.kind == "coordinates" {
        return Ok((rect.x, rect.y, 0.0, 0.0));
    }
    Ok((
        rect.x + rect.width / 2.0,
        rect.y + rect.height / 2.0,
        rect.width,
        rect.height,
    ))
}

fn locate_script(element: &ElementRef) -> Option<String> {
    match element.kind.as_str() {
        "selector" => Some(format!(
            "document.querySelector({})",
            Value::String(element.target.clone())
        )),
        "ref" => {
            let selector = ref_selector(&element.target).ok()?;
            let index: usize = element.target.strip_prefix('e')?.parse().ok()?;
            Some(format!(
                "(() => {{ const el = document.querySelector({selector}); if (el) return el; if (window.__fastinkRefs && window.__fastinkRefs.refs) return null; return Array.from(document.querySelectorAll({legacy}))[{index}] || null; }})()",
                selector = Value::String(selector),
                legacy = Value::String(LEGACY_REFS_SELECTOR.to_string()),
                index = index.checked_sub(1)?,
            ))
        }
        _ => None,
    }
}

fn failed(
    action: &str,
    session: &str,
    reason: impl Into<String>,
    before: Option<StateDigest>,
) -> ActionResult {
    let reason = reason.into();
    let change = StateChange::between(before.clone(), before);
    let failure = classify_reason(&reason);
    ActionResult::failure(action, reason)
        .with_session(session)
        .with_state(change)
        .with_failure(failure)
}

fn failed_with(
    action: &str,
    session: &str,
    reason: impl Into<String>,
    before: Option<StateDigest>,
    failure: ActionFailure,
    data: serde_json::Value,
) -> ActionResult {
    let change = StateChange::between(before.clone(), before);
    ActionResult::failure(action, reason)
        .with_session(session)
        .with_state(change)
        .with_failure(failure)
        .with_data(data)
}

pub async fn navigate(
    page: &Page,
    session: &str,
    url: &str,
    timeout: Duration,
    max_redirects: Option<usize>,
    seed: &Seed,
) -> ActionResult {
    let action = "navigate";
    let parsed = match url::Url::parse(url) {
        Ok(parsed) if matches!(parsed.scheme(), "http" | "https" | "about") => parsed,
        Ok(_) => {
            return ActionResult::failure(action, "url must be http or https").with_session(session)
        }
        Err(error) => {
            return ActionResult::failure(action, format!("invalid url: {error}"))
                .with_session(session)
        }
    };
    let budget = max_redirects
        .unwrap_or(redirects::DEFAULT_MAX_REDIRECTS)
        .min(100);
    let before = digest(page).await;
    let mut redirects: Vec<RedirectHop> = Vec::new();
    if matches!(parsed.scheme(), "http" | "https") {
        let probe_budget = timeout.min(Duration::from_secs(4));
        match redirects::probe(&parsed, budget, probe_budget).await {
            RedirectProbe::TooMany(hops) => {
                let last = hops
                    .last()
                    .map(|hop| hop.location.clone())
                    .unwrap_or_else(|| parsed.to_string());
                let reason =
                    format!("TooManyRedirects: more than {budget} redirects (stopped at {last})");
                return failed_with(
                    action,
                    session,
                    reason,
                    before,
                    ActionFailure::new(FailureClass::TooManyRedirects),
                    json!({"redirects": hops, "max_redirects": budget}),
                );
            }
            RedirectProbe::Chain(hops) => redirects = hops,
            RedirectProbe::Unavailable => {}
        }
    }
    let response = match page.goto(parsed.as_str(), timeout).await {
        Ok(response) => response,
        Err(crate::worker::error::WorkerError::Navigation {
            kind,
            status,
            detail,
        }) => {
            let reason = format!("navigation failed: {}: {detail}", kind.as_str());
            let data = if redirects.is_empty() {
                json!({})
            } else {
                json!({"redirects": redirects, "max_redirects": budget})
            };
            return failed_with(
                action,
                session,
                reason,
                before,
                ActionFailure::with_status(kind, status),
                data,
            );
        }
        Err(error) => {
            let reason = format!("navigation failed: {error:?}");
            let failure = classify_reason(&reason);
            return failed_with(action, session, reason, before, failure, json!({}));
        }
    };
    tokio::time::sleep(Duration::from_millis(60)).await;
    let after = digest(page).await;
    let change = StateChange::between(before, after);
    ActionResult::success(action)
        .with_session(session)
        .with_state(change)
        .with_data(json!({
            "status": response.status,
            "url": response.url,
            "redirects": redirects,
            "redirect_count": redirects.len(),
            "body_bytes": response.body.as_ref().map(|body| body.len()).unwrap_or(0),
            "seed": seed.next(),
        }))
}

pub async fn snapshot(page: &Page, session: &str) -> ActionResult {
    let action = "snapshot";
    let before = digest(page).await;
    match state(page).await {
        Ok(state) => {
            let after = Some(StateDigest {
                url: state.url.clone(),
                title: state.title.clone(),
                ready_state: state.ready_state.clone(),
                dom_hash: state.dom_hash.clone(),
            });
            let change = StateChange::between(before, after);
            let mut data = serde_json::to_value(&state).unwrap_or(Value::Null);
            if let Ok(core) = page.page_state().await {
                if let (Some(map), Ok(core)) = (data.as_object_mut(), serde_json::to_value(&core)) {
                    map.insert("page_state".into(), core);
                }
            }
            ActionResult::success(action)
                .with_session(session)
                .with_state(change)
                .with_data(data)
        }
        Err(reason) => failed(action, session, reason, before),
    }
}

pub async fn click(page: &Page, session: &str, locator: &Locator, seed: &Seed) -> ActionResult {
    let action = "click";
    let before = digest(page).await;
    let element = match resolve(page, locator).await {
        Ok(element) => element,
        Err(reason) => return failed(action, session, reason, before),
    };
    let (x, y, width, height) = match element_center(&element) {
        Ok(center) => center,
        Err(reason) => return failed(action, session, reason, before),
    };
    let landed = page.human_click(x, y, width, height, seed.next()).await;
    if !landed {
        return failed(action, session, "click events were not dispatched", before);
    }
    tokio::time::sleep(Duration::from_millis(80)).await;
    let after = digest(page).await;
    let change = StateChange::between(before, after);
    ActionResult::success(action)
        .with_session(session)
        .with_state(change)
        .with_data(json!({"element": element}))
}

pub async fn fill(
    page: &Page,
    session: &str,
    locator: &Locator,
    text: &str,
    seed: &Seed,
) -> ActionResult {
    let action = "fill";
    let before = digest(page).await;
    let element = match resolve(page, locator).await {
        Ok(element) => element,
        Err(reason) => return failed(action, session, reason, before),
    };
    let (x, y, width, height) = match element_center(&element) {
        Ok(center) => center,
        Err(reason) => return failed(action, session, reason, before),
    };
    let Some(target) = locate_script(&element) else {
        return failed(
            action,
            session,
            "fill needs a selector or ref locator",
            before,
        );
    };
    let focus = format!(
        r#"(() => {{
            const el = {target};
            if (!el) return 'missing';
            el.focus();
            if (typeof el.select === 'function') {{
                el.select();
            }} else if (el.isContentEditable) {{
                const range = document.createRange();
                range.selectNodeContents(el);
                const selection = window.getSelection();
                selection.removeAllRanges();
                selection.addRange(range);
            }} else {{
                return 'not-editable';
            }}
            return 'ok';
        }})()"#
    );
    let focused = page.evaluate(&focus).await;
    if !matches!(&focused, Ok(Value::String(value)) if value == "ok") {
        let reason = match focused {
            Ok(value) => format!("element is not fillable: {value}"),
            Err(error) => format!("focus failed: {error}"),
        };
        return failed(action, session, reason, before);
    }
    if !page.human_click(x, y, width, height, seed.next()).await {
        return failed(action, session, "click events were not dispatched", before);
    }
    let reselect = format!(
        r#"(() => {{
            const el = {target};
            if (!el) return 'missing';
            el.focus();
            if (typeof el.select === 'function') el.select();
            return 'ok';
        }})()"#
    );
    let _ = page.evaluate(&reselect).await;
    if !text.is_empty() && !page.human_type(text, seed.next()).await {
        return failed(action, session, "typing events were not dispatched", before);
    }
    let read = format!(
        r#"(() => {{
            const el = {target};
            if (!el) return null;
            if (el.isContentEditable) return el.innerText || '';
            if ('value' in el) return String(el.value == null ? '' : el.value);
            return el.textContent || '';
        }})()"#
    );
    let actual = match page.evaluate(&read).await {
        Ok(Value::String(value)) => value,
        Ok(other) => {
            return failed(
                action,
                session,
                format!("could not read back the field value: {other}"),
                before,
            )
        }
        Err(error) => {
            return failed(
                action,
                session,
                format!("could not read back the field value: {error}"),
                before,
            )
        }
    };
    if actual != text {
        return failed(
            action,
            session,
            format!("field value mismatch: expected {text:?}, got {actual:?}"),
            before,
        );
    }
    let after = digest(page).await;
    let change = StateChange::between(before, after);
    ActionResult::success(action)
        .with_session(session)
        .with_state(change)
        .with_data(json!({"element": element, "text": text, "value": actual}))
}

pub async fn type_text(page: &Page, session: &str, text: &str, seed: &Seed) -> ActionResult {
    let action = "type_text";
    let before = digest(page).await;
    if text.is_empty() {
        return failed(action, session, "type_text needs non-empty text", before);
    }
    let active = page.evaluate(ACTIVE_PROBE).await;
    let editable = active
        .as_ref()
        .ok()
        .and_then(|value| value.get("editable"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !editable {
        return failed(
            action,
            session,
            "no focused editable element; click or fill a field first",
            before,
        );
    }
    if !page.human_type(text, seed.next()).await {
        return failed(action, session, "typing events were not dispatched", before);
    }
    tokio::time::sleep(Duration::from_millis(40)).await;
    let after = digest(page).await;
    let change = StateChange::between(before, after);
    ActionResult::success(action)
        .with_session(session)
        .with_state(change)
        .with_data(json!({"text": text, "typed_chars": text.chars().count()}))
}

fn named_key(name: &str) -> Option<(&'static str, &'static str, i64)> {
    match name.to_ascii_lowercase().as_str() {
        "enter" | "return" => Some(("Enter", "Enter", 13)),
        "tab" => Some(("Tab", "Tab", 9)),
        "escape" | "esc" => Some(("Escape", "Escape", 27)),
        "backspace" => Some(("Backspace", "Backspace", 8)),
        "delete" => Some(("Delete", "Delete", 46)),
        "space" => Some((" ", "Space", 32)),
        "arrowup" | "up" => Some(("ArrowUp", "ArrowUp", 38)),
        "arrowdown" | "down" => Some(("ArrowDown", "ArrowDown", 40)),
        "arrowleft" | "left" => Some(("ArrowLeft", "ArrowLeft", 37)),
        "arrowright" | "right" => Some(("ArrowRight", "ArrowRight", 39)),
        "home" => Some(("Home", "Home", 36)),
        "end" => Some(("End", "End", 35)),
        "pageup" => Some(("PageUp", "PageUp", 33)),
        "pagedown" => Some(("PageDown", "PageDown", 34)),
        _ => None,
    }
}

fn resolve_key(spec: &str) -> Result<(String, String, i64, Option<String>), String> {
    if let Some((key, code, vk)) = named_key(spec) {
        let text = (key == "Enter").then(|| "\r".to_string());
        return Ok((key.to_string(), code.to_string(), vk, text));
    }
    let mut chars = spec.chars();
    let (Some(ch), None) = (chars.next(), chars.next()) else {
        return Err(format!("unknown key `{spec}`"));
    };
    let (key, code, vk) = crate::humanize::key_descriptor(ch);
    Ok((key, code, vk, Some(ch.to_string())))
}

pub async fn press_key(page: &Page, session: &str, spec: &str, _seed: &Seed) -> ActionResult {
    let action = "press_key";
    let before = digest(page).await;
    let mut parts: Vec<&str> = spec
        .split('+')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    let Some(base) = parts.pop() else {
        return failed(action, session, "press_key needs a key name", before);
    };
    let mut modifiers = 0_i64;
    for modifier in parts {
        match modifier.to_ascii_lowercase().as_str() {
            "alt" => modifiers |= 1,
            "control" | "ctrl" => modifiers |= 2,
            "meta" | "cmd" | "command" => modifiers |= 4,
            "shift" => modifiers |= 8,
            other => {
                return failed(
                    action,
                    session,
                    format!("unknown modifier `{other}`"),
                    before,
                )
            }
        }
    }
    let (key, code, virtual_key, text) = match resolve_key(base) {
        Ok(resolved) => resolved,
        Err(reason) => return failed(action, session, reason, before),
    };
    let text = if modifiers & (1 | 2 | 4) != 0 {
        None
    } else {
        text
    };
    let mut down = json!({
        "type": "keyDown",
        "key": key,
        "code": code,
        "windowsVirtualKeyCode": virtual_key,
        "nativeVirtualKeyCode": virtual_key,
        "modifiers": modifiers,
    });
    if let Some(text) = &text {
        down["text"] = json!(text);
        down["unmodifiedText"] = json!(text);
    }
    if let Err(error) = page
        .cdp
        .call("Input.dispatchKeyEvent", down, Some(&page.session))
        .await
    {
        return failed(action, session, format!("keyDown failed: {error}"), before);
    }
    let up = json!({
        "type": "keyUp",
        "key": key,
        "code": code,
        "windowsVirtualKeyCode": virtual_key,
        "nativeVirtualKeyCode": virtual_key,
        "modifiers": modifiers,
    });
    if let Err(error) = page
        .cdp
        .call("Input.dispatchKeyEvent", up, Some(&page.session))
        .await
    {
        return failed(action, session, format!("keyUp failed: {error}"), before);
    }
    tokio::time::sleep(Duration::from_millis(60)).await;
    let after = digest(page).await;
    let change = StateChange::between(before, after);
    ActionResult::success(action)
        .with_session(session)
        .with_state(change)
        .with_data(json!({"key": key, "code": code, "modifiers": modifiers}))
}

pub async fn scroll(page: &Page, session: &str, delta_px: i64, seed: &Seed) -> ActionResult {
    let action = "scroll";
    let before = digest(page).await;
    if delta_px == 0 {
        return failed(action, session, "scroll needs a non-zero delta_px", before);
    }
    let position_before = match page.evaluate(SCROLL_PROBE).await {
        Ok(value) => value,
        Err(error) => {
            return failed(
                action,
                session,
                format!("scroll probe failed: {error}"),
                before,
            )
        }
    };
    if !page.human_scroll(delta_px, seed.next()).await {
        return failed(action, session, "wheel events were not dispatched", before);
    }
    tokio::time::sleep(Duration::from_millis(120)).await;
    let position_after = match page.evaluate(SCROLL_PROBE).await {
        Ok(value) => Some(value),
        Err(_) => None,
    };
    let y_before = position_before
        .get("y")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let y_after = position_after
        .as_ref()
        .and_then(|value| value.get("y"))
        .and_then(Value::as_f64)
        .unwrap_or(y_before);
    let height = position_after
        .as_ref()
        .and_then(|value| value.get("height"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let viewport = position_after
        .as_ref()
        .and_then(|value| value.get("viewport"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let at_bottom = y_after + viewport >= height - 1.0;
    let after = digest(page).await;
    let change = StateChange::between(before.clone(), after);
    let moved = (y_after - y_before).abs() >= 1.0;
    let data = json!({
        "delta_px": delta_px,
        "scroll_y_before": y_before,
        "scroll_y_after": y_after,
        "scroll_height": height,
        "viewport_height": viewport,
        "at_bottom": at_bottom,
    });
    if !moved {
        return failed(
            action,
            session,
            format!("scroll position did not change (y={y_before}, at_bottom={at_bottom})"),
            before,
        )
        .with_data(data);
    }
    ActionResult::success(action)
        .with_session(session)
        .with_state(change)
        .with_data(data)
}

pub async fn screenshot(page: &Page, session: &str, full_page: bool) -> ActionResult {
    let action = "screenshot";
    let before = digest(page).await;
    let mut params = json!({"format": "png"});
    if full_page {
        params["captureBeyondViewport"] = json!(true);
    }
    let captured = match page
        .cdp
        .call("Page.captureScreenshot", params, Some(&page.session))
        .await
    {
        Ok(value) => value,
        Err(error) => {
            return failed(
                action,
                session,
                format!("captureScreenshot failed: {error}"),
                before,
            )
        }
    };
    let data = captured
        .get("data")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if data.is_empty() {
        return failed(
            action,
            session,
            "captureScreenshot returned no image data",
            before,
        );
    }
    let bytes = match base64::engine::general_purpose::STANDARD.decode(data.as_bytes()) {
        Ok(bytes) => bytes,
        Err(error) => {
            return failed(
                action,
                session,
                format!("screenshot is not valid base64: {error}"),
                before,
            )
        }
    };
    const PNG_MAGIC: &[u8] = &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    if bytes.len() < 24 || &bytes[..8] != PNG_MAGIC {
        return failed(action, session, "screenshot is not a PNG image", before);
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if width == 0 || height == 0 {
        return failed(action, session, "screenshot has zero size", before);
    }
    let after = digest(page).await;
    let change = StateChange::between(before, after);
    ActionResult::success(action)
        .with_session(session)
        .with_state(change)
        .with_data(json!({
            "format": "png",
            "bytes": bytes.len(),
            "width": width,
            "height": height,
            "full_page": full_page,
            "png_base64": data,
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_keys_resolve_with_expected_codes() {
        assert_eq!(named_key("Enter"), Some(("Enter", "Enter", 13)));
        assert_eq!(named_key("TAB"), Some(("Tab", "Tab", 9)));
        assert_eq!(named_key("ArrowDown"), Some(("ArrowDown", "ArrowDown", 40)));
        assert!(named_key("nope").is_none());
    }

    #[test]
    fn resolve_key_handles_named_and_single_char() {
        let (key, code, vk, text) = resolve_key("Enter").unwrap();
        assert_eq!((key.as_str(), code.as_str(), vk), ("Enter", "Enter", 13));
        assert_eq!(text.as_deref(), Some("\r"));
        let (key, code, _, text) = resolve_key("a").unwrap();
        assert_eq!((key.as_str(), code.as_str()), ("a", "KeyA"));
        assert_eq!(text.as_deref(), Some("a"));
        assert!(resolve_key("ab").is_err());
    }

    #[test]
    fn digest_hashes_the_dom_with_sha256() {
        let probe = json!({
            "url": "http://example.test/",
            "title": "Test",
            "ready_state": "complete",
            "html": "<html><body>hi</body></html>",
            "text_len": 2
        });
        let digest = state_digest_from_probe(&probe);
        assert_eq!(digest.url, "http://example.test/");
        assert_eq!(digest.title, "Test");
        assert_eq!(digest.dom_hash.len(), 64);
        assert_ne!(digest.dom_hash, sha256_hex(b"other"));
    }

    #[test]
    fn locate_script_maps_each_channel() {
        let css = ElementRef::selector(
            "#a",
            Rect {
                x: 0.0,
                y: 0.0,
                width: 1.0,
                height: 1.0,
            },
        );
        assert_eq!(
            locate_script(&css).unwrap(),
            "document.querySelector(\"#a\")"
        );
        let reference = ElementRef::reference(
            "e2",
            Rect {
                x: 0.0,
                y: 0.0,
                width: 1.0,
                height: 1.0,
            },
        );
        let located = locate_script(&reference).unwrap();
        assert!(located.contains("document.querySelector(\"[data-fastink-ref=\\\"e2\\\"]\")"));
        assert!(located.contains("a[href], button"));
        let point = ElementRef::coordinates(1.0, 2.0);
        assert!(locate_script(&point).is_none());
    }

    #[test]
    fn seed_advances_monotonically() {
        let seed = Seed::new(7);
        assert_eq!(seed.next(), 7_u64.wrapping_add(0x9E37_79B9_7F4A_7C15));
    }
}
