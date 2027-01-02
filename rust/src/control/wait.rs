//! Waiting primitives: document load, network idle, element presence and
//! visibility, all bounded by a timeout and cooperatively cancellable.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::worker::page::Page;

const POLL_INTERVAL: Duration = Duration::from_millis(25);
const DEFAULT_NETWORK_QUIET: Duration = Duration::from_millis(500);

/// Default and maximum timeout for a `wait_for` condition.
pub const DEFAULT_WAIT_TIMEOUT_MS: u64 = 10_000;
pub const MAX_WAIT_TIMEOUT_MS: u64 = 120_000;
/// Default quiet window for a `network_idle` wait condition.
pub const DEFAULT_IDLE_MS: u64 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitUntil {
    DomContentLoaded,
    Load,
    NetworkIdle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectorState {
    #[serde(alias = "appear")]
    Present,
    #[serde(alias = "disappear")]
    Absent,
    Visible,
    Hidden,
}

impl Default for SelectorState {
    fn default() -> Self {
        SelectorState::Present
    }
}

impl SelectorState {
    pub fn as_str(&self) -> &'static str {
        match self {
            SelectorState::Present => "present",
            SelectorState::Absent => "absent",
            SelectorState::Visible => "visible",
            SelectorState::Hidden => "hidden",
        }
    }

    fn is_appearance(&self) -> bool {
        matches!(self, SelectorState::Present | SelectorState::Visible)
    }
}

fn default_idle_ms() -> u64 {
    DEFAULT_IDLE_MS
}

/// One `wait_for` condition: a CSS selector appearing/disappearing, text
/// appearing/disappearing, the network going quiet for N ms, or a JS
/// expression becoming truthy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WaitCondition {
    Selector {
        selector: String,
        #[serde(default)]
        state: SelectorState,
    },
    Text {
        text: String,
        #[serde(default)]
        state: SelectorState,
    },
    NetworkIdle {
        #[serde(default = "default_idle_ms")]
        idle_ms: u64,
    },
    Js {
        expression: String,
    },
}

impl WaitCondition {
    /// Human readable condition, used in timeout reasons.
    pub fn label(&self) -> String {
        match self {
            WaitCondition::Selector { selector, state } => {
                format!("selector `{selector}` to be {}", state.as_str())
            }
            WaitCondition::Text { text, state } => {
                format!("text {text:?} to be {}", state.as_str())
            }
            WaitCondition::NetworkIdle { idle_ms } => {
                format!("network idle for {idle_ms}ms")
            }
            WaitCondition::Js { expression } => {
                format!("js expression `{expression}` to be truthy")
            }
        }
    }

    /// Failure classification reused from the L2 contract: waiting for an
    /// element or text that never showed up is `Missing`; every other
    /// condition that ran out of time is `TimeoutError`.
    pub fn timeout_kind(&self) -> &'static str {
        match self {
            WaitCondition::Selector { state, .. } | WaitCondition::Text { state, .. }
                if state.is_appearance() =>
            {
                "Missing"
            }
            _ => "TimeoutError",
        }
    }

    /// Reject conditions that could never succeed before polling starts.
    pub fn validate(&self) -> Result<(), String> {
        match self {
            WaitCondition::Selector { selector, .. } => {
                if selector.trim().is_empty() {
                    return Err("selector wait needs a non-empty `selector`".into());
                }
            }
            WaitCondition::Text { text, state } => {
                if text.is_empty() {
                    return Err("text wait needs a non-empty `text`".into());
                }
                if matches!(state, SelectorState::Visible | SelectorState::Hidden) {
                    return Err(
                        "text wait supports only `present` (appear) or `absent` (disappear)".into(),
                    );
                }
            }
            WaitCondition::NetworkIdle { idle_ms } => {
                if *idle_ms == 0 || *idle_ms > 60_000 {
                    return Err("network_idle `idle_ms` must be between 1 and 60000".into());
                }
            }
            WaitCondition::Js { expression } => {
                if expression.trim().is_empty() {
                    return Err("js wait needs a non-empty `expression`".into());
                }
            }
        }
        Ok(())
    }

    /// Parse either the JSON object form or the CLI shorthand:
    /// `selector:#id`, `selector-gone:#id`, `selector-visible:#id`,
    /// `selector-hidden:#id`, `text:ready`, `text-gone:ready`,
    /// `network-idle[:500]`, `js:window.ready === true`.
    pub fn parse_shorthand(spec: &str) -> Result<Self, String> {
        let spec = spec.trim();
        let (prefix, value) = spec
            .split_once(':')
            .map(|(prefix, value)| (prefix.trim().to_ascii_lowercase(), value.to_string()))
            .unwrap_or((spec.to_ascii_lowercase(), String::new()));
        let condition = match prefix.as_str() {
            "selector" => WaitCondition::Selector {
                selector: value,
                state: SelectorState::Present,
            },
            "selector-gone" | "selector-absent" => WaitCondition::Selector {
                selector: value,
                state: SelectorState::Absent,
            },
            "selector-visible" => WaitCondition::Selector {
                selector: value,
                state: SelectorState::Visible,
            },
            "selector-hidden" => WaitCondition::Selector {
                selector: value,
                state: SelectorState::Hidden,
            },
            "text" => WaitCondition::Text {
                text: value,
                state: SelectorState::Present,
            },
            "text-gone" | "text-absent" => WaitCondition::Text {
                text: value,
                state: SelectorState::Absent,
            },
            "network-idle" | "network_idle" => {
                let idle_ms = if value.trim().is_empty() {
                    DEFAULT_IDLE_MS
                } else {
                    value
                        .trim()
                        .parse::<u64>()
                        .map_err(|_| format!("invalid network-idle quiet window `{value}`"))?
                };
                WaitCondition::NetworkIdle { idle_ms }
            }
            "js" => WaitCondition::Js { expression: value },
            other => {
                return Err(format!(
                    "unknown wait_for shorthand `{other}`; expected selector, selector-gone, text, network-idle or js"
                ))
            }
        };
        condition.validate()?;
        Ok(condition)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WaitError {
    Timeout { condition: String, elapsed_ms: u64 },
    Cancelled { condition: String },
    Page(String),
}

impl fmt::Display for WaitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WaitError::Timeout {
                condition,
                elapsed_ms,
            } => write!(f, "timed out after {elapsed_ms}ms waiting for {condition}"),
            WaitError::Cancelled { condition } => {
                write!(f, "cancelled while waiting for {condition}")
            }
            WaitError::Page(message) => write!(f, "page error while waiting: {message}"),
        }
    }
}

impl std::error::Error for WaitError {}

/// Cooperative cancellation shared by the control surface and wait loops.
#[derive(Debug, Clone, Default)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

fn selector_probe(selector: &str) -> String {
    let selector = Value::String(selector.to_string());
    format!(
        r#"((selector) => {{
    const element = document.querySelector(selector);
    if (!element) return {{ exists: false, visible: false }};
    let visible = true;
    try {{
        const rect = element.getBoundingClientRect();
        const style = window.getComputedStyle(element);
        visible = rect.width > 0 && rect.height > 0 && style.visibility !== 'hidden' && style.display !== 'none';
    }} catch (error) {{ visible = false; }}
    return {{ exists: true, visible: visible }};
}})({selector})"#
    )
}

/// Pure condition evaluation for a `SelectorState`, kept separate from the
/// polling loop so it is unit-testable without a browser.
pub fn selector_condition_met(state: SelectorState, exists: bool, visible: bool) -> bool {
    match state {
        SelectorState::Present => exists,
        SelectorState::Absent => !exists,
        SelectorState::Visible => exists && visible,
        SelectorState::Hidden => !exists || !visible,
    }
}

impl Page {
    /// Wait until the document reaches `Load` or `DomContentLoaded`.
    pub async fn wait_for_load(
        &self,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> Result<(), WaitError> {
        let condition = "document load";
        let deadline = Instant::now() + timeout;
        loop {
            if cancel.is_cancelled() {
                return Err(WaitError::Cancelled {
                    condition: condition.to_string(),
                });
            }
            let ready = self
                .evaluate("document.readyState")
                .await
                .map_err(WaitError::Page)?;
            if ready.as_str() == Some("complete") {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(WaitError::Timeout {
                    condition: condition.to_string(),
                    elapsed_ms: timeout.as_millis() as u64,
                });
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
    }

    /// Wait until no network request has been in flight for `quiet`.
    pub async fn wait_for_network_idle(
        &self,
        quiet: Duration,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> Result<(), WaitError> {
        let condition = "network idle";
        let started = Instant::now();
        let deadline = started + timeout;
        loop {
            if cancel.is_cancelled() {
                return Err(WaitError::Cancelled {
                    condition: condition.to_string(),
                });
            }
            let (inflight, last_activity) = self.network_activity().await;
            if inflight == 0 && last_activity.elapsed() >= quiet && started.elapsed() >= quiet {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(WaitError::Timeout {
                    condition: condition.to_string(),
                    elapsed_ms: timeout.as_millis() as u64,
                });
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
    }

    /// Wait for `until` with the default network-idle quiet window.
    pub async fn wait_until(
        &self,
        until: WaitUntil,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> Result<(), WaitError> {
        match until {
            WaitUntil::DomContentLoaded => {
                let condition = "DOMContentLoaded";
                let deadline = Instant::now() + timeout;
                loop {
                    if cancel.is_cancelled() {
                        return Err(WaitError::Cancelled {
                            condition: condition.to_string(),
                        });
                    }
                    let ready = self
                        .evaluate("document.readyState")
                        .await
                        .map_err(WaitError::Page)?;
                    if matches!(ready.as_str(), Some("interactive") | Some("complete")) {
                        return Ok(());
                    }
                    if Instant::now() >= deadline {
                        return Err(WaitError::Timeout {
                            condition: condition.to_string(),
                            elapsed_ms: timeout.as_millis() as u64,
                        });
                    }
                    tokio::time::sleep(POLL_INTERVAL).await;
                }
            }
            WaitUntil::Load => self.wait_for_load(timeout, cancel).await,
            WaitUntil::NetworkIdle => {
                self.wait_for_load(timeout, cancel).await?;
                self.wait_for_network_idle(DEFAULT_NETWORK_QUIET, timeout, cancel)
                    .await
            }
        }
    }

    /// Wait for a CSS selector to become present/absent/visible/hidden.
    pub async fn wait_for_selector(
        &self,
        selector: &str,
        state: SelectorState,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> Result<(), WaitError> {
        if selector.trim().is_empty() {
            return Err(WaitError::Page("empty selector".into()));
        }
        let condition = format!("selector {selector} to be {}", state.as_str());
        let started = Instant::now();
        let deadline = started + timeout;
        let probe = selector_probe(selector);
        loop {
            if cancel.is_cancelled() {
                return Err(WaitError::Cancelled { condition });
            }
            let value = self.evaluate(&probe).await.map_err(WaitError::Page)?;
            let exists = value
                .get("exists")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let visible = value
                .get("visible")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if selector_condition_met(state, exists, visible) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(WaitError::Timeout {
                    condition,
                    elapsed_ms: timeout.as_millis() as u64,
                });
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
    }

    /// Wait for `text` to appear in (or disappear from) the page body text.
    pub async fn wait_for_text(
        &self,
        text: &str,
        state: SelectorState,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> Result<(), WaitError> {
        let condition = format!("text {text:?} to be {}", state.as_str());
        let probe = format!(
            r#"(() => {{
    const haystack = document.body ? String(document.body.innerText || document.body.textContent || '') : '';
    return haystack.includes({text});
}})()"#,
            text = Value::String(text.to_string())
        );
        let started = Instant::now();
        let deadline = started + timeout;
        loop {
            if cancel.is_cancelled() {
                return Err(WaitError::Cancelled { condition });
            }
            let found = self
                .evaluate(&probe)
                .await
                .map_err(WaitError::Page)?
                .as_bool()
                .unwrap_or(false);
            let met = match state {
                SelectorState::Absent | SelectorState::Hidden => !found,
                _ => found,
            };
            if met {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(WaitError::Timeout {
                    condition,
                    elapsed_ms: timeout.as_millis() as u64,
                });
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
    }

    /// Wait until a JS expression evaluates truthy.
    pub async fn wait_for_js(
        &self,
        expression: &str,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> Result<(), WaitError> {
        let condition = format!("js expression `{expression}` to be truthy");
        let probe = format!("Boolean({expression})");
        let started = Instant::now();
        let deadline = started + timeout;
        loop {
            if cancel.is_cancelled() {
                return Err(WaitError::Cancelled { condition });
            }
            let met = self
                .evaluate(&probe)
                .await
                .map(|value| match value {
                    Value::Bool(flag) => flag,
                    Value::Number(number) => number.as_f64().unwrap_or(0.0) != 0.0,
                    Value::String(text) => !text.is_empty(),
                    Value::Null => false,
                    other => !other.is_null(),
                })
                .unwrap_or(false);
            if met {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(WaitError::Timeout {
                    condition,
                    elapsed_ms: timeout.as_millis() as u64,
                });
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
    }

    /// Wait for any `WaitCondition` within `timeout`.
    pub async fn wait_for_condition(
        &self,
        condition: &WaitCondition,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> Result<(), WaitError> {
        match condition {
            WaitCondition::Selector { selector, state } => {
                self.wait_for_selector(selector, *state, timeout, cancel)
                    .await
            }
            WaitCondition::Text { text, state } => {
                self.wait_for_text(text, *state, timeout, cancel).await
            }
            WaitCondition::NetworkIdle { idle_ms } => {
                self.wait_for_network_idle(Duration::from_millis(*idle_ms), timeout, cancel)
                    .await
            }
            WaitCondition::Js { expression } => self.wait_for_js(expression, timeout, cancel).await,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selector_conditions_cover_all_states() {
        assert!(selector_condition_met(SelectorState::Present, true, false));
        assert!(!selector_condition_met(
            SelectorState::Present,
            false,
            false
        ));
        assert!(selector_condition_met(SelectorState::Absent, false, false));
        assert!(!selector_condition_met(SelectorState::Absent, true, false));
        assert!(selector_condition_met(SelectorState::Visible, true, true));
        assert!(!selector_condition_met(SelectorState::Visible, true, false));
        assert!(selector_condition_met(SelectorState::Hidden, false, false));
        assert!(selector_condition_met(SelectorState::Hidden, true, false));
        assert!(!selector_condition_met(SelectorState::Hidden, true, true));
    }

    #[test]
    fn selector_probe_escapes_selector() {
        let probe = selector_probe("a\"b");
        assert!(probe.contains("\"a\\\"b\""));
    }

    #[test]
    fn cancel_token_is_sticky() {
        let token = CancelToken::new();
        assert!(!token.is_cancelled());
        token.cancel();
        assert!(token.is_cancelled());
        assert!(token.clone().is_cancelled());
    }

    #[test]
    fn wait_conditions_parse_json_and_shorthand() {
        let selector: WaitCondition =
            serde_json::from_value(serde_json::json!({"kind": "selector", "selector": "#app"}))
                .unwrap();
        assert_eq!(
            selector,
            WaitCondition::Selector {
                selector: "#app".into(),
                state: SelectorState::Present,
            }
        );
        assert_eq!(selector.timeout_kind(), "Missing");
        assert_eq!(selector.label(), "selector `#app` to be present");

        let disappear: WaitCondition = serde_json::from_value(serde_json::json!({
            "kind": "selector",
            "selector": "#load",
            "state": "disappear"
        }))
        .unwrap();
        assert_eq!(
            disappear,
            WaitCondition::Selector {
                selector: "#load".into(),
                state: SelectorState::Absent,
            }
        );
        assert_eq!(disappear.timeout_kind(), "TimeoutError");

        let text: WaitCondition = serde_json::from_value(serde_json::json!({
            "kind": "text",
            "text": "Done"
        }))
        .unwrap();
        assert_eq!(text.timeout_kind(), "Missing");

        let idle: WaitCondition = serde_json::from_value(serde_json::json!({
            "kind": "network_idle"
        }))
        .unwrap();
        assert_eq!(idle, WaitCondition::NetworkIdle { idle_ms: 500 });
        assert_eq!(idle.timeout_kind(), "TimeoutError");

        let js: WaitCondition = serde_json::from_value(serde_json::json!({
            "kind": "js",
            "expression": "window.ready === true"
        }))
        .unwrap();
        assert_eq!(js.timeout_kind(), "TimeoutError");

        assert_eq!(
            WaitCondition::parse_shorthand("selector:#done").unwrap(),
            WaitCondition::Selector {
                selector: "#done".into(),
                state: SelectorState::Present,
            }
        );
        assert_eq!(
            WaitCondition::parse_shorthand("selector-gone:.spinner").unwrap(),
            WaitCondition::Selector {
                selector: ".spinner".into(),
                state: SelectorState::Absent,
            }
        );
        assert_eq!(
            WaitCondition::parse_shorthand("text:ready").unwrap(),
            WaitCondition::Text {
                text: "ready".into(),
                state: SelectorState::Present,
            }
        );
        assert_eq!(
            WaitCondition::parse_shorthand("network-idle:250").unwrap(),
            WaitCondition::NetworkIdle { idle_ms: 250 }
        );
        assert_eq!(
            WaitCondition::parse_shorthand("js:window.ready").unwrap(),
            WaitCondition::Js {
                expression: "window.ready".into()
            }
        );
        assert!(WaitCondition::parse_shorthand("bogus:x").is_err());
        assert!(WaitCondition::parse_shorthand("selector:").is_err());
        assert!(WaitCondition::parse_shorthand("network-idle:0").is_err());
        assert!(WaitCondition::parse_shorthand("text:").is_err());
        assert!(WaitCondition::parse_shorthand("js:").is_err());
    }

    #[test]
    fn wait_conditions_validate_bad_shapes() {
        let empty_selector = WaitCondition::Selector {
            selector: "  ".into(),
            state: SelectorState::Present,
        };
        assert!(empty_selector.validate().is_err());
        let hidden_text = WaitCondition::Text {
            text: "x".into(),
            state: SelectorState::Hidden,
        };
        assert!(hidden_text.validate().is_err());
        let huge_idle = WaitCondition::NetworkIdle { idle_ms: 60_001 };
        assert!(huge_idle.validate().is_err());
        let empty_js = WaitCondition::Js {
            expression: "".into(),
        };
        assert!(empty_js.validate().is_err());
    }

    #[test]
    fn wait_errors_render_condition() {
        let timeout = WaitError::Timeout {
            condition: "document load".into(),
            elapsed_ms: 250,
        };
        assert_eq!(
            timeout.to_string(),
            "timed out after 250ms waiting for document load"
        );
        let cancelled = WaitError::Cancelled {
            condition: "network idle".into(),
        };
        assert_eq!(
            cancelled.to_string(),
            "cancelled while waiting for network idle"
        );
    }
}
