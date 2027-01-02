//! Layer 2 of interactive-challenge handling: a lightweight in-page solve for
//! Cloudflare Turnstile, attempted only on the stealth policy tier.
//!
//! Everything runs inside the existing engine process and the existing
//! session: the widget is hit with a real pointer event sequence
//! (`elementFromPoint` -> pointerdown/mousedown/pointerup/mouseup/click), the
//! clearance cookie is polled for 5-15 s, and when `cf_clearance` lands the
//! caller reruns the original request with the same profile and cookie jar.
//! On failure the render reports `challenge_detected` and a clean 409
//! `CHALLENGE_DETECTED`; it never switches identity, tier or engine.
//!
//! Kasada, DataDome, Shape and PerimeterX are deliberately not attempted:
//! they need a human or a commercial solving service and stay out of scope.
//!
//! Layout dependency: `elementFromPoint` hit testing needs real box geometry
//! (element layout, CAPY-317). When layout is missing it returns `null` and
//! the click falls back to the DOM/shadow-DOM lookup, so the solve simply
//! fails honestly instead of inventing a target.

use std::time::{Duration, Instant};

use serde_json::Value;

use super::error::WorkerError;
use super::js;
use super::runtime::TargetPage;
use crate::challenge::{self, ChallengeState};

/// Total wait for the widget to answer after the click.
pub const SOLVE_WINDOW: Duration = Duration::from_secs(15);
/// Economy gives an embedded widget time to fill its own token without a click.
pub const ECONOMY_WAIT_WINDOW: Duration = Duration::from_secs(10);
const POLL_EVERY: Duration = Duration::from_millis(500);

pub async fn probe(page: &TargetPage) -> Result<ChallengeState, WorkerError> {
    let value = page
        .evaluate(js::CHALLENGE_PROBE)
        .await
        .map_err(|_| WorkerError::Failure("Error".into()))?;
    Ok(state_from(&value))
}

pub fn state_from(value: &Value) -> ChallengeState {
    let html = value.get("html").and_then(Value::as_str).unwrap_or("");
    let title = value.get("title").and_then(Value::as_str).unwrap_or("");
    let token_length = value
        .get("token_length")
        .and_then(Value::as_i64)
        .unwrap_or(-1);
    let mut markers = challenge::html_markers(html);
    if token_length == 0 && !markers.contains(&"turnstile") {
        markers.insert(0, "turnstile");
    }
    ChallengeState {
        markers,
        token_length,
        title_challenge: challenge::title_challenge(title),
    }
}

/// True when the page is a challenge that may be attempted, i.e. a Turnstile
/// widget or a Cloudflare challenge page. Kasada / DataDome / PerimeterX are
/// reported but never self-solved.
pub fn self_solvable(state: &ChallengeState) -> bool {
    state.turnstile()
}

/// Returns `Ok(false)` when the page is clean or cleared in place (token
/// issued), `Ok(true)` when a `cf_clearance` cookie landed and the caller
/// should rerun the original request with it, and `Err(Challenge)` when the
/// challenge is still standing.
pub async fn settle(page: &TargetPage, stealth: bool) -> Result<bool, WorkerError> {
    let state = probe(page).await?;
    if !state.detected() {
        return Ok(false);
    }
    if !self_solvable(&state) {
        eprintln!(
            "challenge detected markers={:?} title={} self_solve=no",
            state.markers, state.title_challenge
        );
        return Err(WorkerError::Challenge);
    }
    if !stealth {
        // Economy never clicks or swaps identity: it only gives the embedded
        // widget a window to issue its own token (the blob Worker path), then
        // reports the challenge honestly.
        eprintln!(
            "challenge detected markers={:?} title={} self_solve=economy-wait",
            state.markers, state.title_challenge
        );
        let deadline = Instant::now() + ECONOMY_WAIT_WINDOW;
        loop {
            tokio::time::sleep(POLL_EVERY).await;
            let state = probe(page).await?;
            if !state.detected() {
                return Ok(false);
            }
            if Instant::now() >= deadline {
                return Err(WorkerError::Challenge);
            }
        }
    }
    let click = page.click_turnstile().await;
    eprintln!(
        "challenge turnstile markers={:?} click={}",
        state.markers, click
    );
    let deadline = Instant::now() + SOLVE_WINDOW;
    loop {
        if page.clearance_cookie().await {
            return Ok(true);
        }
        let state = probe(page).await?;
        if !state.detected() {
            return Ok(false);
        }
        if Instant::now() >= deadline {
            return Err(WorkerError::Challenge);
        }
        tokio::time::sleep(POLL_EVERY).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn probe_state_marks_empty_turnstile_and_clean_pages() {
        let clean = state_from(&json!({
            "html": "<html><body>Example Domain</body></html>",
            "title": "Example Domain",
            "token_length": -1,
        }));
        assert!(!clean.detected());

        let widget = state_from(&json!({
            "html": "<html><body><div class=\"cf-turnstile\"></div></body></html>",
            "title": "Demo",
            "token_length": 0,
        }));
        assert!(widget.detected());
        assert!(widget.markers.contains(&"turnstile"));
        assert!(self_solvable(&widget));

        let solved = state_from(&json!({
            "html": "<html><body><script src=\"https://challenges.cloudflare.com/turnstile/v0/api.js\"></script></body></html>",
            "title": "Demo",
            "token_length": 320,
        }));
        assert!(!solved.detected());

        let datadome = state_from(&json!({
            "html": "<html><body><script src=\"https://geo.captcha-delivery.com/captcha/\"></script></body></html>",
            "title": "Access Denied",
            "token_length": -1,
        }));
        assert!(datadome.detected());
        assert!(!self_solvable(&datadome));
    }
}
