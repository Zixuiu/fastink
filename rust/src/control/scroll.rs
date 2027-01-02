//! Scrolling: absolute, relative, element-into-view and a lazy-load loop that
//! keeps scrolling until the document stops growing.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::state::ScrollPosition;
use super::wait::{CancelToken, WaitUntil};
use crate::worker::error::WorkerError;
use crate::worker::page::Page;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollBlock {
    Start,
    Center,
    End,
    Nearest,
}

impl ScrollBlock {
    pub fn as_str(&self) -> &'static str {
        match self {
            ScrollBlock::Start => "start",
            ScrollBlock::Center => "center",
            ScrollBlock::End => "end",
            ScrollBlock::Nearest => "nearest",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LazyScrollOptions {
    pub max_steps: u32,
    pub pause: Duration,
    pub quiet: Duration,
    pub timeout: Duration,
}

impl Default for LazyScrollOptions {
    fn default() -> Self {
        Self {
            max_steps: 50,
            pause: Duration::from_millis(250),
            quiet: Duration::from_millis(400),
            timeout: Duration::from_secs(30),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LazyScrollReport {
    pub steps: u32,
    pub height_before: f64,
    pub height_after: f64,
    pub scroll_y: f64,
    pub reached_bottom: bool,
    pub cancelled: bool,
}

const POSITION_JS: &str = r#"(() => {
    const doc = document.documentElement || document.body;
    const vw = Number(window.innerWidth || 0);
    const vh = Number(window.innerHeight || 0);
    const dw = doc ? Number(doc.scrollWidth || 0) : 0;
    const dh = doc ? Number(doc.scrollHeight || 0) : 0;
    return {
        x: Number(window.scrollX || 0),
        y: Number(window.scrollY || 0),
        max_x: Math.max(0, dw - vw),
        max_y: Math.max(0, dh - vh),
    };
})()"#;

fn scroll_to_js(left: f64, top: f64) -> String {
    format!(
        r#"((left, top) => {{
    window.scrollTo(left, top);
    return {POSITION_JS};
}})({}, {})"#,
        json!(left),
        json!(top)
    )
}

fn scroll_by_js(dx: f64, dy: f64) -> String {
    format!(
        r#"((dx, dy) => {{
    window.scrollBy(dx, dy);
    return {POSITION_JS};
}})({}, {})"#,
        json!(dx),
        json!(dy)
    )
}

fn scroll_into_view_js(selector: &str, block: ScrollBlock) -> String {
    format!(
        r#"((selector, block) => {{
    const element = document.querySelector(selector);
    if (!element) return null;
    element.scrollIntoView({{ block: block, inline: 'nearest' }});
    return {POSITION_JS};
}})({}, {})"#,
        json!(selector),
        json!(block.as_str())
    )
}

/// Clamp a requested scroll offset into `[0, max]`.
pub fn clamp_scroll(value: f64, max: f64) -> f64 {
    if value.is_nan() {
        return 0.0;
    }
    value.clamp(0.0, max.max(0.0))
}

pub fn position_from_js(value: &Value) -> Result<ScrollPosition, String> {
    let field = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_f64)
            .ok_or_else(|| format!("scroll position missing field {key}"))
    };
    Ok(ScrollPosition {
        x: field("x")?,
        y: field("y")?,
        max_x: field("max_x")?,
        max_y: field("max_y")?,
    })
}

/// Whether a lazy-load pass should stop: the document height did not grow
/// after scrolling to the bottom.
pub fn lazy_load_settled(previous_height: f64, current_height: f64) -> bool {
    current_height <= previous_height + 0.5
}

impl Page {
    async fn scroll_position(&self) -> Result<ScrollPosition, WorkerError> {
        let value = self
            .evaluate(POSITION_JS)
            .await
            .map_err(|_| WorkerError::Failure("Error".into()))?;
        position_from_js(&value).map_err(|_| WorkerError::Failure("Error".into()))
    }

    /// Scroll the window to an absolute offset (clamped to the document).
    pub async fn scroll_to(&self, x: f64, y: f64) -> Result<ScrollPosition, WorkerError> {
        let value = self
            .evaluate(&scroll_to_js(x, y))
            .await
            .map_err(|_| WorkerError::Failure("Error".into()))?;
        position_from_js(&value).map_err(|_| WorkerError::Failure("Error".into()))
    }

    /// Scroll the window by a relative offset.
    pub async fn scroll_by(&self, dx: f64, dy: f64) -> Result<ScrollPosition, WorkerError> {
        let value = self
            .evaluate(&scroll_by_js(dx, dy))
            .await
            .map_err(|_| WorkerError::Failure("Error".into()))?;
        position_from_js(&value).map_err(|_| WorkerError::Failure("Error".into()))
    }

    /// Scroll a CSS-selected element into view and return the window scroll.
    pub async fn scroll_into_view(
        &self,
        selector: &str,
        block: ScrollBlock,
    ) -> Result<ScrollPosition, WorkerError> {
        let value = self
            .evaluate(&scroll_into_view_js(selector, block))
            .await
            .map_err(|_| WorkerError::Failure("Error".into()))?;
        if value.is_null() {
            return Err(WorkerError::Failure("ElementNotFound".into()));
        }
        position_from_js(&value).map_err(|_| WorkerError::Failure("Error".into()))
    }

    /// Scroll to the bottom repeatedly until the document height stops
    /// growing (lazy/intersection-observer feeds), waiting for network idle
    /// between steps.
    pub async fn scroll_to_bottom(
        &self,
        options: LazyScrollOptions,
        cancel: &CancelToken,
    ) -> Result<LazyScrollReport, WorkerError> {
        let deadline = Instant::now() + options.timeout;
        let initial_height = self.document_height().await?;
        let mut last_height = initial_height;
        let mut steps = 0u32;
        let mut reached_bottom = false;
        let mut cancelled = false;
        loop {
            if cancel.is_cancelled() {
                cancelled = true;
                break;
            }
            if steps >= options.max_steps || Instant::now() >= deadline {
                break;
            }
            let position = self.scroll_position().await?;
            let target = position.max_y;
            let _ = self
                .evaluate(&scroll_to_js(position.x, target))
                .await
                .map_err(|_| WorkerError::Failure("Error".into()))?;
            steps += 1;
            tokio::time::sleep(options.pause).await;
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let _ = self
                .wait_until(
                    WaitUntil::NetworkIdle,
                    remaining.min(options.quiet * 4),
                    cancel,
                )
                .await;
            if cancel.is_cancelled() {
                cancelled = true;
                break;
            }
            let height = self.document_height().await?;
            if lazy_load_settled(last_height, height) {
                // One confirmation pass: a lazy feed may start growing only
                // after the idle callback fired. Re-read the scroll position
                // after the wait instead of trusting the pre-scroll sample.
                let position = self.scroll_position().await?;
                if position.y >= position.max_y - 1.0 {
                    reached_bottom = true;
                    break;
                }
                let _ = self
                    .evaluate(&scroll_to_js(position.x, position.max_y))
                    .await;
                tokio::time::sleep(options.pause).await;
                let retry_height = self.document_height().await?;
                if !lazy_load_settled(height, retry_height) {
                    last_height = retry_height;
                    continue;
                }
                let retry_position = self.scroll_position().await?;
                if retry_position.y >= retry_position.max_y - 1.0 {
                    reached_bottom = true;
                    break;
                }
                last_height = retry_height;
                continue;
            }
            last_height = height;
        }
        let final_position = self.scroll_position().await?;
        let final_height = self.document_height().await?;
        Ok(LazyScrollReport {
            steps,
            height_before: initial_height,
            height_after: final_height,
            scroll_y: final_position.y,
            reached_bottom,
            cancelled,
        })
    }

    async fn document_height(&self) -> Result<f64, WorkerError> {
        let value = self
            .evaluate("(() => { const doc = document.documentElement || document.body; return doc ? Number(doc.scrollHeight || 0) : 0; })()")
            .await
            .map_err(|_| WorkerError::Failure("Error".into()))?;
        Ok(value.as_f64().unwrap_or(0.0))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn clamp_scroll_handles_bounds_and_nan() {
        assert_eq!(clamp_scroll(-10.0, 500.0), 0.0);
        assert_eq!(clamp_scroll(120.0, 500.0), 120.0);
        assert_eq!(clamp_scroll(900.0, 500.0), 500.0);
        assert_eq!(clamp_scroll(f64::NAN, 500.0), 0.0);
        assert_eq!(clamp_scroll(10.0, -5.0), 0.0);
    }

    #[test]
    fn position_parses_and_rejects_missing() {
        let value = json!({"x": 1.5, "y": 20.0, "max_x": 0.0, "max_y": 300.0});
        let position = position_from_js(&value).unwrap();
        assert_eq!(position.y, 20.0);
        assert_eq!(position.max_y, 300.0);
        assert!(position_from_js(&json!({"x": 1.0})).is_err());
    }

    #[test]
    fn lazy_load_settles_only_without_growth() {
        assert!(lazy_load_settled(1200.0, 1200.0));
        assert!(lazy_load_settled(1200.0, 1200.4));
        assert!(!lazy_load_settled(1200.0, 1800.0));
    }

    #[test]
    fn scroll_scripts_embed_values_safely() {
        let script = scroll_to_js(10.0, 200.0);
        assert!(script.contains("window.scrollTo"));
        assert!(script.contains("200"));
        let by = scroll_by_js(0.0, 150.0);
        assert!(by.contains("window.scrollBy"));
        let element = scroll_into_view_js("div\"x", ScrollBlock::Center);
        assert!(element.contains("\"div\\\"x\""));
        assert!(element.contains("\"center\""));
    }
}
