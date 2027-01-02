//! Action verification: poll URL / DOM / element state / text / scroll
//! position until the expected condition holds or the timeout expires.

use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::Value;

use super::locator::{self, Locator};
use super::PageDriver;

const POLL_INTERVAL: Duration = Duration::from_millis(40);

pub const SIGNATURE_SCRIPT: &str = r#"(() => {
  const html = document.documentElement ? document.documentElement.outerHTML : '';
  let hash = 5381;
  for (let i = 0; i < html.length; i++) hash = ((hash * 33) ^ html.charCodeAt(i)) >>> 0;
  return {
    url: String(location.href || ''),
    title: String(document.title || ''),
    scroll_x: Number(window.scrollX || 0),
    scroll_y: Number(window.scrollY || 0),
    dom_hash: String(hash) + ':' + html.length,
  };
})()"#;

/// Page state captured right before an action, for change-based checks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Baseline {
    pub url: String,
    pub title: String,
    pub scroll_x: f64,
    pub scroll_y: f64,
    pub dom_hash: String,
}

impl Baseline {
    pub async fn capture(driver: &dyn PageDriver) -> Result<Baseline, String> {
        let value = driver.evaluate(SIGNATURE_SCRIPT).await?;
        Ok(Baseline::from_value(&value))
    }

    fn from_value(value: &Value) -> Baseline {
        Baseline {
            url: value
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            title: value
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            scroll_x: value.get("scroll_x").and_then(Value::as_f64).unwrap_or(0.0),
            scroll_y: value.get("scroll_y").and_then(Value::as_f64).unwrap_or(0.0),
            dom_hash: value
                .get("dom_hash")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
        }
    }
}

/// A declarative post-action expectation. Every present field must hold.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub url_contains: Option<String>,
    pub url_equals: Option<String>,
    pub title_contains: Option<String>,
    /// Element scope for the element-level fields below (defaults to `body`).
    pub selector: Option<String>,
    pub text: Option<String>,
    pub text_equals: Option<String>,
    pub value: Option<String>,
    pub value_contains: Option<String>,
    pub visible: Option<bool>,
    pub enabled: Option<bool>,
    pub checked: Option<bool>,
    pub focused: Option<bool>,
    /// A selector that must be absent or invisible.
    pub hidden: Option<String>,
    /// DOM signature changed (or stayed equal) relative to the pre-action baseline.
    pub dom_changed: Option<bool>,
    /// Scroll position changed (or stayed equal) relative to the baseline.
    pub scroll_changed: Option<bool>,
    pub timeout_ms: Option<u64>,
}

impl Check {
    fn uses_signature(&self) -> bool {
        self.url_contains.is_some()
            || self.url_equals.is_some()
            || self.title_contains.is_some()
            || self.dom_changed.is_some()
            || self.scroll_changed.is_some()
    }

    fn uses_element(&self) -> bool {
        self.selector.is_some()
            || self.text.is_some()
            || self.text_equals.is_some()
            || self.value.is_some()
            || self.value_contains.is_some()
            || self.visible.is_some()
            || self.enabled.is_some()
            || self.checked.is_some()
            || self.focused.is_some()
            || self.hidden.is_some()
    }
}

#[derive(Clone, Debug)]
pub struct Verdict {
    pub passed: bool,
    pub detail: String,
    pub attempts: u32,
    pub elapsed_ms: u64,
}

pub struct Verifier;

impl Verifier {
    /// Poll `check` until it holds or `default_timeout` (or `check.timeout_ms`)
    /// expires.
    pub async fn wait(
        driver: &dyn PageDriver,
        check: &Check,
        baseline: &Baseline,
        default_timeout: Duration,
    ) -> Verdict {
        let timeout = check
            .timeout_ms
            .map(Duration::from_millis)
            .unwrap_or(default_timeout);
        let started = Instant::now();
        let deadline = started + timeout;
        let mut attempts = 0;
        loop {
            attempts += 1;
            match assess(driver, check, baseline).await {
                Ok(()) => {
                    return Verdict {
                        passed: true,
                        detail: "ok".to_string(),
                        attempts,
                        elapsed_ms: started.elapsed().as_millis() as u64,
                    }
                }
                Err(reason) => {
                    if Instant::now() >= deadline {
                        return Verdict {
                            passed: false,
                            detail: reason,
                            attempts,
                            elapsed_ms: started.elapsed().as_millis() as u64,
                        };
                    }
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    tokio::time::sleep(POLL_INTERVAL.min(remaining)).await;
                }
            }
        }
    }

    pub async fn check_once(
        driver: &dyn PageDriver,
        check: &Check,
        baseline: &Baseline,
    ) -> Result<(), String> {
        assess(driver, check, baseline).await
    }
}

pub async fn assess(
    driver: &dyn PageDriver,
    check: &Check,
    baseline: &Baseline,
) -> Result<(), String> {
    if check.uses_signature() {
        let value = driver.evaluate(SIGNATURE_SCRIPT).await?;
        let current = Baseline::from_value(&value);
        if let Some(expected) = &check.url_contains {
            if !current.url.contains(expected.as_str()) {
                return Err(format!("url {} does not contain {expected}", current.url));
            }
        }
        if let Some(expected) = &check.url_equals {
            if current.url != *expected {
                return Err(format!("url {} is not {expected}", current.url));
            }
        }
        if let Some(expected) = &check.title_contains {
            if !current.title.contains(expected.as_str()) {
                return Err(format!(
                    "title {} does not contain {expected}",
                    current.title
                ));
            }
        }
        if let Some(changed) = check.dom_changed {
            let is_changed = current.dom_hash != baseline.dom_hash;
            if is_changed != changed {
                return Err(format!("dom_changed={is_changed} (expected {changed})"));
            }
        }
        if let Some(changed) = check.scroll_changed {
            let is_changed =
                current.scroll_x != baseline.scroll_x || current.scroll_y != baseline.scroll_y;
            if is_changed != changed {
                return Err(format!(
                    "scroll_changed={is_changed} at ({}, {}) (expected {changed})",
                    current.scroll_x, current.scroll_y
                ));
            }
        }
    }

    if let Some(hidden_selector) = &check.hidden {
        let locator = Locator::Selector(hidden_selector.clone());
        let resolved = locator::resolve(driver, &locator).await?;
        if resolved.found && resolved.visible {
            return Err(format!("{hidden_selector} is still visible"));
        }
    }

    if check.uses_element() {
        let selector = check.selector.clone().unwrap_or_else(|| "body".into());
        let locator = Locator::Selector(selector.clone());
        let resolved = locator::resolve(driver, &locator).await?;
        if let Some(expected) = check.visible {
            if resolved.visible != expected {
                return Err(format!(
                    "{selector} visible={} (expected {expected})",
                    resolved.visible
                ));
            }
        }
        if let Some(expected) = check.enabled {
            if !resolved.found {
                return Err(format!("{selector} not found"));
            }
            if resolved.enabled != expected {
                return Err(format!(
                    "{selector} enabled={} (expected {expected})",
                    resolved.enabled
                ));
            }
        }
        if let Some(expected) = check.checked {
            match resolved.checked {
                Some(actual) if actual == expected => {}
                other => {
                    return Err(format!(
                        "{selector} checked={other:?} (expected {expected})"
                    ))
                }
            }
        }
        if let Some(expected) = check.focused {
            if !resolved.found {
                return Err(format!("{selector} not found"));
            }
            if resolved.focused != expected {
                return Err(format!(
                    "{selector} focused={} (expected {expected})",
                    resolved.focused
                ));
            }
        }
        if let Some(expected) = &check.text {
            if !resolved.found {
                return Err(format!("{selector} not found"));
            }
            if !resolved.text.contains(expected.as_str()) {
                return Err(format!(
                    "{selector} text {:?} does not contain {expected:?}",
                    truncate(&resolved.text)
                ));
            }
        }
        if let Some(expected) = &check.text_equals {
            if !resolved.found {
                return Err(format!("{selector} not found"));
            }
            if resolved.text != *expected {
                return Err(format!(
                    "{selector} text {:?} is not {expected:?}",
                    truncate(&resolved.text)
                ));
            }
        }
        if let Some(expected) = &check.value {
            if !resolved.found {
                return Err(format!("{selector} not found"));
            }
            let actual = resolved.value.clone().unwrap_or_default();
            if actual != *expected {
                return Err(format!("{selector} value {actual:?} is not {expected:?}"));
            }
        }
        if let Some(expected) = &check.value_contains {
            if !resolved.found {
                return Err(format!("{selector} not found"));
            }
            let actual = resolved.value.clone().unwrap_or_default();
            if !actual.contains(expected.as_str()) {
                return Err(format!(
                    "{selector} value {actual:?} does not contain {expected:?}"
                ));
            }
        }
    }

    Ok(())
}

fn truncate(text: &str) -> String {
    if text.chars().count() <= 120 {
        return text.to_string();
    }
    let mut out: String = text.chars().take(120).collect();
    out.push('…');
    out
}
