//! Explicit degradation state machine for target renders.
//!
//! A target request walks through three tiers: HTTP (L1, optionally preceded
//! by an L2 clearance), the primary browser (L3, optionally retried with an L2
//! Turnstile token), and the fallback browser (L4). Transitions are pure
//! functions over the last outcome so every branch is testable without a
//! browser process.

use axum::http::StatusCode;

/// Tiers that are configured for this service instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Terms {
    pub l2: bool,
    pub l4: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpStep {
    /// Fetch the target directly (with any cached L2 clearance).
    Fetch,
    /// A challenge page was detected; ask L2 for a clearance or token.
    Solve,
    /// Classify the HTTP reply and answer or move to the browser tier.
    Classify,
    /// Terminal.
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserStep {
    /// First L3 attempt.
    Primary,
    /// L3 answered 422; ask L2 for a Turnstile token and retry L3 once.
    SolveToken,
    /// Retry L3 with the token from `SolveToken`.
    RetryPrimary,
    /// L3 failed with 502/504; escalate to L4 when configured.
    Escalate,
    /// Terminal.
    Done,
}

/// Decide whether a fetched reply enters L2 solving or classification.
pub fn after_fetch(blocked: bool, challenge: bool, terms: Terms) -> HttpStep {
    if blocked && challenge && terms.l2 {
        HttpStep::Solve
    } else {
        HttpStep::Classify
    }
}

/// Advance the browser tier after an L3 (or L4) reply.
///
/// `l2_tried` is true when the HTTP tier already consulted L2 for this
/// request; the browser tier then does not ask L2 a second time.
pub fn after_browser(
    step: BrowserStep,
    status: StatusCode,
    token: bool,
    terms: Terms,
    l2_tried: bool,
) -> BrowserStep {
    match step {
        BrowserStep::Primary => {
            if status == StatusCode::UNPROCESSABLE_ENTITY && !token && terms.l2 && !l2_tried {
                BrowserStep::SolveToken
            } else if render_failed(status) && terms.l4 {
                BrowserStep::Escalate
            } else {
                BrowserStep::Done
            }
        }
        BrowserStep::RetryPrimary => {
            if render_failed(status) && terms.l4 {
                BrowserStep::Escalate
            } else {
                BrowserStep::Done
            }
        }
        BrowserStep::SolveToken | BrowserStep::Escalate | BrowserStep::Done => BrowserStep::Done,
    }
}

/// Advance after an L2 token request from the browser tier.
pub fn after_token(token: Option<String>) -> BrowserStep {
    if token.is_some() {
        BrowserStep::RetryPrimary
    } else {
        BrowserStep::Done
    }
}

/// Only upstream gateway failures escalate from L3 to L4.
pub fn render_failed(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::BAD_GATEWAY | StatusCode::GATEWAY_TIMEOUT
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Terms = Terms {
        l2: false,
        l4: false,
    };
    const ALL: Terms = Terms { l2: true, l4: true };

    #[test]
    fn fetch_challenge_requires_l2_and_markers() {
        assert_eq!(after_fetch(true, true, ALL), HttpStep::Solve);
        assert_eq!(after_fetch(true, true, NONE), HttpStep::Classify);
        assert_eq!(after_fetch(true, false, ALL), HttpStep::Classify);
        assert_eq!(after_fetch(false, true, ALL), HttpStep::Classify);
    }

    #[test]
    fn primary_422_asks_l2_once_for_a_token() {
        let status = StatusCode::UNPROCESSABLE_ENTITY;
        assert_eq!(
            after_browser(BrowserStep::Primary, status, false, ALL, false),
            BrowserStep::SolveToken
        );
        // The HTTP tier already consulted L2: do not ask twice.
        assert_eq!(
            after_browser(BrowserStep::Primary, status, false, ALL, true),
            BrowserStep::Done
        );
        // A token was already injected: do not loop.
        assert_eq!(
            after_browser(BrowserStep::Primary, status, true, ALL, false),
            BrowserStep::Done
        );
        // No L2 configured: finish with the 422.
        assert_eq!(
            after_browser(BrowserStep::Primary, status, false, NONE, false),
            BrowserStep::Done
        );
    }

    #[test]
    fn primary_gateway_failure_escalates_only_when_l4_exists() {
        for status in [StatusCode::BAD_GATEWAY, StatusCode::GATEWAY_TIMEOUT] {
            assert_eq!(
                after_browser(BrowserStep::Primary, status, false, ALL, false),
                BrowserStep::Escalate
            );
            assert_eq!(
                after_browser(BrowserStep::RetryPrimary, status, true, ALL, false),
                BrowserStep::Escalate
            );
            assert_eq!(
                after_browser(BrowserStep::Primary, status, false, NONE, false),
                BrowserStep::Done
            );
        }
    }

    #[test]
    fn other_statuses_finish_without_escalation() {
        for status in [StatusCode::OK, StatusCode::INTERNAL_SERVER_ERROR] {
            assert_eq!(
                after_browser(BrowserStep::Primary, status, false, ALL, false),
                BrowserStep::Done
            );
        }
        assert_eq!(
            after_browser(BrowserStep::Primary, StatusCode::OK, false, ALL, false),
            BrowserStep::Done
        );
    }

    #[test]
    fn token_result_retries_or_finishes() {
        assert_eq!(after_token(Some("t".into())), BrowserStep::RetryPrimary);
        assert_eq!(after_token(None), BrowserStep::Done);
    }
}
