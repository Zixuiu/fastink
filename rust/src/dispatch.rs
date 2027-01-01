//! Request decisions for the Cache + single-session renderer.
//!
//! The backend is chosen once at startup (`mode=fast` → Obscura,
//! `policy=stealth` → same fastink-engine, enterprise profile) and never changes for a request or a session.
//! There is no upgrade path and no downgrade path: a render that fails is
//! reported as a failure. The only automatic reaction left is burning the
//! session when the origin answers with a challenge, 403 or captcha, so the
//! next request runs on a fresh session of the same backend.

use axum::http::StatusCode;
use serde_json::Value;

/// HTTP probe steps before a page needs the renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpStep {
    /// Fetch the target directly (with any cached challenge clearance).
    Fetch,
    /// A challenge page was detected; ask the challenge solver for a clearance.
    Solve,
    /// Classify the HTTP reply and answer or move to the renderer.
    Classify,
    /// Terminal.
    Done,
}

/// Decide whether a fetched reply enters the challenge solver or classification.
pub fn after_fetch(blocked: bool, challenge: bool, solver: bool) -> HttpStep {
    if blocked && challenge && solver {
        HttpStep::Solve
    } else {
        HttpStep::Classify
    }
}

/// Statuses that mean the origin rejected this session's identity.
pub fn challenges_session(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS | StatusCode::UNPROCESSABLE_ENTITY
    )
}

/// The caller-facing signal that the chosen policy keeps getting challenged.
pub const BLOCKED_CHALLENGE: &str = "BLOCKED_CHALLENGE";

/// The worker's clean answer for a rendered page that is still a challenge.
pub const CHALLENGE_DETECTED: &str = crate::challenge::CHALLENGE_DETECTED;

fn conflict_challenge(body: &Value) -> bool {
    body.get("error")
        .and_then(Value::as_str)
        .is_some_and(|error| error == BLOCKED_CHALLENGE || error == CHALLENGE_DETECTED)
}

/// A render reply that should burn the session and be reported as an error.
pub fn burns_session(status: StatusCode, body: &Value) -> bool {
    if status == StatusCode::OK {
        return body
            .get("challenge")
            .and_then(Value::as_bool)
            .unwrap_or(false);
    }
    if status == StatusCode::CONFLICT && conflict_challenge(body) {
        return true;
    }
    challenges_session(status)
}

/// True when the worker already answered with the blocked-challenge signal.
pub fn is_blocked_challenge(status: StatusCode, body: &Value) -> bool {
    status == StatusCode::CONFLICT
        && body.get("error").and_then(Value::as_str) == Some(BLOCKED_CHALLENGE)
}

/// True when the worker answered with the per-render challenge signal.
pub fn is_challenge_detected(status: StatusCode, body: &Value) -> bool {
    status == StatusCode::CONFLICT
        && body.get("error").and_then(Value::as_str) == Some(CHALLENGE_DETECTED)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn fetch_challenge_requires_solver_and_markers() {
        assert_eq!(after_fetch(true, true, true), HttpStep::Solve);
        assert_eq!(after_fetch(true, true, false), HttpStep::Classify);
        assert_eq!(after_fetch(true, false, true), HttpStep::Classify);
        assert_eq!(after_fetch(false, true, true), HttpStep::Classify);
    }

    #[test]
    fn challenge_statuses_burn_the_session() {
        assert!(burns_session(StatusCode::FORBIDDEN, &json!({})));
        assert!(burns_session(StatusCode::UNPROCESSABLE_ENTITY, &json!({})));
        assert!(burns_session(StatusCode::TOO_MANY_REQUESTS, &json!({})));
        assert!(burns_session(
            StatusCode::CONFLICT,
            &json!({"error": "BLOCKED_CHALLENGE"})
        ));
        assert!(is_blocked_challenge(
            StatusCode::CONFLICT,
            &json!({"error": "BLOCKED_CHALLENGE"})
        ));
        assert!(burns_session(StatusCode::OK, &json!({"challenge": true})));
        assert!(!burns_session(StatusCode::OK, &json!({"snapshot": "ok"})));
        assert!(!burns_session(
            StatusCode::INTERNAL_SERVER_ERROR,
            &json!({})
        ));
    }

    #[test]
    fn worker_challenge_detected_is_a_burn_and_a_clean_pass_through() {
        let reply = json!({"error": "CHALLENGE_DETECTED", "challenge_detected": true});
        assert!(burns_session(StatusCode::CONFLICT, &reply));
        assert!(is_challenge_detected(StatusCode::CONFLICT, &reply));
        assert!(!is_blocked_challenge(StatusCode::CONFLICT, &reply));
        assert!(!is_challenge_detected(StatusCode::OK, &reply));
        assert!(!is_challenge_detected(
            StatusCode::CONFLICT,
            &json!({"error": "BLOCKED_CHALLENGE"})
        ));
    }
}
