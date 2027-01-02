//! Failure classification and retry policy for tool execution.

use std::time::Duration;

use super::browser::{BrowserError, BrowserErrorKind};

#[derive(Clone, Copy, Debug)]
pub struct RetryPolicy {
    pub attempts: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
}

impl RetryPolicy {
    pub fn new(attempts: u32) -> Self {
        Self {
            attempts: attempts.max(1),
            base_delay_ms: 10,
            max_delay_ms: 250,
        }
    }

    pub fn delay(&self, attempt: u32) -> Duration {
        let shift = attempt.saturating_sub(1).min(6);
        let millis = self
            .base_delay_ms
            .saturating_mul(1u64 << shift)
            .min(self.max_delay_ms);
        Duration::from_millis(millis)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoveryAction {
    Retry,
    AlternateLocator,
    Replan,
    Escalate,
}

/// Decide what to do after a browser error:
/// - missing element → try the next locator strategy (text, role, ref);
/// - transient/interaction errors → retry the same action;
/// - unsupported capability or repeated failure → replan or escalate.
pub fn browser_recovery(error: &BrowserError) -> RecoveryAction {
    match error.kind {
        BrowserErrorKind::NotFound | BrowserErrorKind::NotInteractable => {
            RecoveryAction::AlternateLocator
        }
        BrowserErrorKind::Timeout | BrowserErrorKind::Navigation | BrowserErrorKind::Backend => {
            RecoveryAction::Retry
        }
        BrowserErrorKind::Unsupported => RecoveryAction::Replan,
    }
}
