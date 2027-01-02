//! Waiting primitives: document load, network idle, element presence and
//! visibility, all bounded by a timeout and cooperatively cancellable.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::worker::page::Page;

const POLL_INTERVAL: Duration = Duration::from_millis(25);
const DEFAULT_NETWORK_QUIET: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitUntil {
    DomContentLoaded,
    Load,
    NetworkIdle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectorState {
    Present,
    Absent,
    Visible,
    Hidden,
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
            if inflight == 0 && last_activity.elapsed() >= quiet {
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
