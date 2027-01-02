//! Error recovery for page actions: re-locate, scroll into view, wait for
//! navigation to settle, retry with backoff and the DOM fallback path.

use std::fmt;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;

use super::locator::{self, Locator, Resolved};
use super::PageDriver;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureKind {
    Missing,
    Hidden,
    Occluded,
    Disabled,
    Timeout,
    Transport,
    Verification,
    Unsupported,
    Stale,
}

#[derive(Clone, Debug, Serialize)]
pub struct RecoveryStep {
    pub strategy: String,
    pub detail: String,
}

impl RecoveryStep {
    pub fn new(strategy: &str, detail: impl Into<String>) -> RecoveryStep {
        RecoveryStep {
            strategy: strategy.to_string(),
            detail: detail.into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ActionError {
    pub kind: FailureKind,
    pub message: String,
    pub attempts: u32,
    pub steps: Vec<RecoveryStep>,
}

impl ActionError {
    pub fn new(kind: FailureKind, message: impl Into<String>) -> ActionError {
        ActionError {
            kind,
            message: message.into(),
            attempts: 1,
            steps: Vec::new(),
        }
    }

    pub fn with_attempts(mut self, attempts: u32, steps: &[RecoveryStep]) -> ActionError {
        self.attempts = attempts;
        self.steps = steps.to_vec();
        self
    }

    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "kind": self.kind,
            "message": self.message,
            "attempts": self.attempts,
            "recovered": self.steps,
        })
    }
}

impl fmt::Display for ActionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?}: {}", self.kind, self.message)
    }
}

impl std::error::Error for ActionError {}

#[derive(Clone, Debug)]
pub struct RecoveryPolicy {
    /// Scroll-into-view / retry rounds allowed for hidden and occluded targets.
    pub max_attempts: u32,
    pub retry_delay: Duration,
    pub scroll_into_view: bool,
    pub wait_navigation: bool,
    pub navigation_grace: Duration,
    /// Degraded path: dispatch the click / form submit in the DOM when the hit
    /// test stays blocked after recovery.
    pub dom_fallback: bool,
}

impl Default for RecoveryPolicy {
    fn default() -> Self {
        RecoveryPolicy {
            max_attempts: 3,
            retry_delay: Duration::from_millis(120),
            scroll_into_view: true,
            wait_navigation: true,
            navigation_grace: Duration::from_secs(3),
            dom_fallback: true,
        }
    }
}

fn remaining(deadline: Instant) -> Duration {
    deadline.saturating_duration_since(Instant::now())
}

async fn sleep_retry(policy: &RecoveryPolicy, deadline: Instant) -> bool {
    let left = remaining(deadline);
    if left.is_zero() {
        return false;
    }
    tokio::time::sleep(policy.retry_delay.min(left)).await;
    true
}

/// Wait for an in-flight navigation to reach a usable document. Returns true
/// when the document is ready; `steps` records a wait when one was needed.
pub async fn settle_navigation(
    driver: &dyn PageDriver,
    grace: Duration,
    steps: &mut Vec<RecoveryStep>,
) -> bool {
    let deadline = Instant::now() + grace;
    let mut saw_loading = false;
    loop {
        let ready = matches!(
            driver.evaluate("document.readyState").await,
            Ok(Value::String(state)) if state != "loading"
        );
        if ready {
            if saw_loading {
                steps.push(RecoveryStep::new(
                    "wait_navigation",
                    "waited for the document to finish loading",
                ));
            }
            return true;
        }
        saw_loading = true;
        if Instant::now() >= deadline {
            steps.push(RecoveryStep::new(
                "wait_navigation",
                "navigation did not settle within the grace period",
            ));
            return false;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

/// Resolve a locator with recovery: wait out navigations, re-locate missing
/// elements, scroll hidden/occluded elements into view, wait for disabled
/// elements and retry until `deadline`.
pub async fn locate(
    driver: &dyn PageDriver,
    locator: &Locator,
    policy: &RecoveryPolicy,
    deadline: Instant,
    steps: &mut Vec<RecoveryStep>,
) -> Result<(Resolved, u32), ActionError> {
    let mut attempts = 0u32;
    let mut recoveries = 0u32;
    let mut last_kind: FailureKind;
    let mut last_detail: String;
    loop {
        attempts += 1;
        if policy.wait_navigation {
            settle_navigation(
                driver,
                policy.navigation_grace.min(remaining(deadline)),
                steps,
            )
            .await;
        }
        let resolved = match locator::resolve(driver, locator).await {
            Ok(resolved) => resolved,
            Err(error) => {
                last_kind = FailureKind::Transport;
                last_detail = format!("evaluate failed: {error}");
                if !sleep_retry(policy, deadline).await {
                    return Err(
                        ActionError::new(last_kind, last_detail).with_attempts(attempts, steps)
                    );
                }
                continue;
            }
        };
        if !resolved.found {
            if let Some(reason) = resolved.stale {
                return Err(ActionError::new(
                    FailureKind::Stale,
                    format!(
                        "{} is stale: element was {reason}; take a new snapshot",
                        locator.describe()
                    ),
                )
                .with_attempts(attempts, steps));
            }
            last_kind = FailureKind::Missing;
            last_detail = format!("{} not found", locator.describe());
            if !sleep_retry(policy, deadline).await {
                return Err(ActionError::new(last_kind, last_detail).with_attempts(attempts, steps));
            }
            continue;
        }
        if let Locator::Point { x, y } = locator {
            let _ = (x, y);
            return Ok((resolved, attempts));
        }
        if resolved.visible && !resolved.occluded && resolved.enabled {
            if resolved.in_viewport || !policy.scroll_into_view {
                return Ok((resolved, attempts));
            }
            // Off-screen target: scroll it into view before aiming input at it.
            if let Ok(true) = locator::scroll_into_view(driver, locator).await {
                steps.push(RecoveryStep::new(
                    "scroll_into_view",
                    format!("scrolled {} into the viewport", locator.describe()),
                ));
                if let Ok(again) = locator::resolve(driver, locator).await {
                    if again.found && again.visible && !again.occluded && again.enabled {
                        return Ok((again, attempts));
                    }
                }
            }
            return Ok((resolved, attempts));
        }
        last_kind = if !resolved.visible {
            FailureKind::Hidden
        } else if resolved.occluded {
            FailureKind::Occluded
        } else {
            FailureKind::Disabled
        };
        last_detail = match last_kind {
            FailureKind::Hidden => format!("{} is not visible", locator.describe()),
            FailureKind::Occluded => {
                format!("{} is covered by another element", locator.describe())
            }
            _ => format!("{} is disabled", locator.describe()),
        };
        if recoveries < policy.max_attempts {
            recoveries += 1;
            if policy.scroll_into_view
                && matches!(last_kind, FailureKind::Hidden | FailureKind::Occluded)
            {
                if let Ok(true) = locator::scroll_into_view(driver, locator).await {
                    steps.push(RecoveryStep::new(
                        "scroll_into_view",
                        format!("scrolled {} into view", locator.describe()),
                    ));
                    if let Ok(again) = locator::resolve(driver, locator).await {
                        if again.found && again.visible && !again.occluded && again.enabled {
                            return Ok((again, attempts));
                        }
                    }
                }
            }
            if sleep_retry(policy, deadline).await {
                continue;
            }
            return Err(ActionError::new(last_kind, last_detail).with_attempts(attempts, steps));
        }
        return Err(ActionError::new(last_kind, last_detail).with_attempts(attempts, steps));
    }
}
