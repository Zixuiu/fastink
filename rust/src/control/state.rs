//! PageState: one snapshot of the page the control layer acts on.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::worker::error::WorkerError;
use crate::worker::page::Page;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default, Serialize, Deserialize)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default, Serialize, Deserialize)]
pub struct ScrollPosition {
    pub x: f64,
    pub y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

impl PageState {
    pub fn is_loaded(&self) -> bool {
        self.ready_state == "complete"
    }
}

/// One round trip reading every field of `PageState` except the worker-side
/// counters (console errors, in-flight requests).
pub const STATE_PROBE: &str = r#"(() => {
    const doc = document.documentElement || document.body;
    return {
        url: String(location.href || ''),
        title: String(document.title || ''),
        ready_state: String(document.readyState || ''),
        viewport_width: Number(window.innerWidth || 0),
        viewport_height: Number(window.innerHeight || 0),
        document_width: doc ? Number(doc.scrollWidth || 0) : 0,
        document_height: doc ? Number(doc.scrollHeight || 0) : 0,
        scroll_x: Number(window.scrollX || 0),
        scroll_y: Number(window.scrollY || 0),
    };
})()"#;

fn number(value: &Value, key: &str) -> Result<f64, String> {
    value
        .get(key)
        .and_then(Value::as_f64)
        .ok_or_else(|| format!("page state missing numeric field {key}"))
}

fn text(value: &Value, key: &str) -> Result<String, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or_else(|| format!("page state missing text field {key}"))
}

/// Build a `PageState` from the `STATE_PROBE` result plus the counters the
/// worker tracks on the CDP event stream.
pub fn state_from_js(
    value: &Value,
    console_errors: u32,
    inflight_requests: usize,
) -> Result<PageState, String> {
    let viewport = Size {
        width: number(value, "viewport_width")?,
        height: number(value, "viewport_height")?,
    };
    let document = Size {
        width: number(value, "document_width")?,
        height: number(value, "document_height")?,
    };
    let scroll = ScrollPosition {
        x: number(value, "scroll_x")?,
        y: number(value, "scroll_y")?,
        max_x: (document.width - viewport.width).max(0.0),
        max_y: (document.height - viewport.height).max(0.0),
    };
    Ok(PageState {
        url: text(value, "url")?,
        title: text(value, "title")?,
        ready_state: text(value, "ready_state")?,
        viewport,
        document,
        scroll,
        console_errors,
        inflight_requests,
    })
}

impl Page {
    /// Snapshot the page: URL, title, readyState, viewport/document sizes,
    /// scroll position and the worker-side console-error and in-flight
    /// request counters.
    pub async fn page_state(&self) -> Result<PageState, WorkerError> {
        let value = self
            .evaluate(STATE_PROBE)
            .await
            .map_err(|_| WorkerError::Failure("Error".into()))?;
        let (inflight, _) = self.network_activity().await;
        state_from_js(&value, self.console_error_count(), inflight)
            .map_err(|_| WorkerError::Failure("Error".into()))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn state_computes_scroll_bounds() {
        let probe = json!({
            "url": "https://example.test/a",
            "title": "Example",
            "ready_state": "complete",
            "viewport_width": 800.0,
            "viewport_height": 600.0,
            "document_width": 800.0,
            "document_height": 2400.0,
            "scroll_x": 0.0,
            "scroll_y": 900.0,
        });
        let state = state_from_js(&probe, 2, 3).unwrap();
        assert_eq!(state.url, "https://example.test/a");
        assert_eq!(state.title, "Example");
        assert!(state.is_loaded());
        assert_eq!(
            state.viewport,
            Size {
                width: 800.0,
                height: 600.0
            }
        );
        assert_eq!(
            state.document,
            Size {
                width: 800.0,
                height: 2400.0
            }
        );
        assert_eq!(state.scroll.max_x, 0.0);
        assert_eq!(state.scroll.max_y, 1800.0);
        assert_eq!(state.console_errors, 2);
        assert_eq!(state.inflight_requests, 3);
    }

    #[test]
    fn state_clamps_max_scroll_when_document_fits() {
        let probe = json!({
            "url": "about:blank",
            "title": "",
            "ready_state": "loading",
            "viewport_width": 1024.0,
            "viewport_height": 768.0,
            "document_width": 400.0,
            "document_height": 300.0,
            "scroll_x": 0.0,
            "scroll_y": 0.0,
        });
        let state = state_from_js(&probe, 0, 0).unwrap();
        assert!(!state.is_loaded());
        assert_eq!(state.scroll.max_x, 0.0);
        assert_eq!(state.scroll.max_y, 0.0);
    }

    #[test]
    fn state_rejects_missing_fields() {
        let probe = json!({"url": "https://example.test/"});
        assert!(state_from_js(&probe, 0, 0).is_err());
    }
}
