//! Navigation: goto with a wait mode, reload and history back. Each one
//! returns once the new document is loaded, and every wait honours a timeout
//! and a `CancelToken`.

use std::time::{Duration, Instant};

use serde_json::Value;

use super::state::PageState;
use super::wait::{CancelToken, WaitError, WaitUntil};
use crate::worker::page::{NavResponse, Page};

const POLL_INTERVAL: Duration = Duration::from_millis(25);

/// A per-page marker that disappears when the document is replaced, so
/// reload/back can tell the new document from the old one.
const SET_MARKER: &str = "window.__fastinkControlMarker = 'fastink-control'; true";
const MARKER_JS: &str = "({ marker: typeof window.__fastinkControlMarker, url: String(location.href), ready: String(document.readyState) })";
const HISTORY_LENGTH: &str = "Number(window.history.length || 0)";
const HISTORY_BACK: &str = "window.history.back(); true";

/// Whether a reload/back wait is satisfied by the probe result.
pub fn navigation_settled(value: &Value, previous_url: &str, same_document_ok: bool) -> bool {
    if value.get("ready").and_then(Value::as_str) != Some("complete") {
        return false;
    }
    let marker_gone = value.get("marker").and_then(Value::as_str) == Some("undefined");
    let url_changed = value
        .get("url")
        .and_then(Value::as_str)
        .is_some_and(|url| url != previous_url);
    marker_gone || (same_document_ok && url_changed)
}

impl Page {
    /// Navigate to `url` and wait for `until` (load, DOMContentLoaded or
    /// network idle) within `timeout`.
    pub async fn navigate(
        &self,
        url: &str,
        until: WaitUntil,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> Result<NavResponse, WaitError> {
        if cancel.is_cancelled() {
            return Err(WaitError::Cancelled {
                condition: "navigate".into(),
            });
        }
        let response = self
            .goto(url, timeout)
            .await
            .map_err(|error| WaitError::Page(format!("{error:?}")))?;
        if until != WaitUntil::Load {
            self.wait_until(until, timeout, cancel).await?;
        }
        Ok(response)
    }

    async fn wait_for_replacement(
        &self,
        previous_url: &str,
        timeout: Duration,
        cancel: &CancelToken,
        condition: &str,
    ) -> Result<(), WaitError> {
        let started = Instant::now();
        let deadline = started + timeout;
        loop {
            if cancel.is_cancelled() {
                return Err(WaitError::Cancelled {
                    condition: condition.to_string(),
                });
            }
            let settled = self
                .evaluate(MARKER_JS)
                .await
                .map(|value| navigation_settled(&value, previous_url, true))
                .unwrap_or(false);
            if settled {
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

    /// Reload the current document and return its state once loaded.
    pub async fn reload(
        &self,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> Result<PageState, WaitError> {
        if cancel.is_cancelled() {
            return Err(WaitError::Cancelled {
                condition: "reload".into(),
            });
        }
        let previous_url = self
            .evaluate("String(location.href)")
            .await
            .map_err(WaitError::Page)?
            .as_str()
            .unwrap_or("")
            .to_string();
        let _ = self.evaluate(SET_MARKER).await;
        self.cdp
            .call_timeout(
                "Page.reload",
                serde_json::json!({}),
                Some(&self.session),
                timeout,
            )
            .await
            .map_err(WaitError::Page)?;
        self.wait_for_replacement(&previous_url, timeout, cancel, "reload")
            .await?;
        self.page_state()
            .await
            .map_err(|error| WaitError::Page(format!("{error:?}")))
    }

    /// Go back one entry in session history and return the resulting state.
    pub async fn back(
        &self,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> Result<PageState, WaitError> {
        if cancel.is_cancelled() {
            return Err(WaitError::Cancelled {
                condition: "back".into(),
            });
        }
        let length = self
            .evaluate(HISTORY_LENGTH)
            .await
            .map_err(WaitError::Page)?
            .as_u64()
            .unwrap_or(0);
        if length <= 1 {
            return Err(WaitError::Page("no history entry to go back to".into()));
        }
        let previous_url = self
            .evaluate("String(location.href)")
            .await
            .map_err(WaitError::Page)?
            .as_str()
            .unwrap_or("")
            .to_string();
        let _ = self.evaluate(SET_MARKER).await;
        self.evaluate(HISTORY_BACK).await.map_err(WaitError::Page)?;
        self.wait_for_replacement(&previous_url, timeout, cancel, "history back")
            .await?;
        self.page_state()
            .await
            .map_err(|error| WaitError::Page(format!("{error:?}")))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn settled_after_document_replaced() {
        let value =
            json!({"marker": "undefined", "url": "https://example.test/", "ready": "complete"});
        assert!(navigation_settled(&value, "https://example.test/", true));
    }

    #[test]
    fn not_settled_while_old_document_loading() {
        let value =
            json!({"marker": "string", "url": "https://example.test/a", "ready": "loading"});
        assert!(!navigation_settled(&value, "https://example.test/a", true));
    }

    #[test]
    fn url_change_settles_same_document_navigation() {
        let value =
            json!({"marker": "string", "url": "https://example.test/b", "ready": "complete"});
        assert!(navigation_settled(&value, "https://example.test/a", true));
        assert!(!navigation_settled(&value, "https://example.test/a", false));
    }

    #[test]
    fn unchanged_document_is_not_settled() {
        let value =
            json!({"marker": "string", "url": "https://example.test/a", "ready": "complete"});
        assert!(!navigation_settled(&value, "https://example.test/a", true));
    }
}
