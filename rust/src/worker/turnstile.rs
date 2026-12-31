//! Embedded Turnstile waiting shared by CDP targets.

use std::time::{Duration, Instant};

use serde_json::Value;

use super::error::WorkerError;
use super::js;
use super::runtime::TargetPage;

pub async fn challenge_remaining(page: &TargetPage) -> Result<bool, WorkerError> {
    match page.evaluate(js::CHALLENGE_REMAINING).await {
        Ok(Value::Bool(value)) => Ok(value),
        Ok(_) => Ok(false),
        Err(_) => Err(WorkerError::Failure("Error".into())),
    }
}

pub async fn solve(page: &TargetPage, timeout_seconds: f64) -> bool {
    let started = Instant::now();
    let deadline = started + Duration::from_secs_f64(timeout_seconds);
    let mut consent_dismissed = false;
    let mut next_click = started + Duration::from_millis(2200);
    let mut absent_since: Option<Instant> = None;
    while Instant::now() < deadline {
        let length = page
            .evaluate(js::TURNSTILE_TOKEN_LENGTH)
            .await
            .ok()
            .and_then(|value| value.as_i64());
        if length.is_some_and(|length| length > 0) {
            return true;
        }
        let frame = page
            .evaluate(js::CHALLENGE_FRAME)
            .await
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        let challenge_title = page
            .evaluate(js::CHALLENGE_TITLE)
            .await
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        if length.is_some_and(|length| length >= 0) || frame || challenge_title {
            absent_since = None;
        } else {
            match absent_since {
                None => absent_since = Some(Instant::now()),
                Some(since) if since.elapsed() >= Duration::from_millis(1500) => return false,
                _ => {}
            }
        }
        if !consent_dismissed && started.elapsed() >= Duration::from_millis(2500) {
            consent_dismissed = page
                .evaluate(js::DISMISS_CONSENT)
                .await
                .ok()
                .and_then(|value| value.as_str().map(|text| !text.is_empty()))
                .unwrap_or(false);
            if consent_dismissed {
                let candidate = Instant::now() + Duration::from_millis(800);
                if candidate > next_click {
                    next_click = candidate;
                }
            }
        }
        if frame && Instant::now() >= next_click {
            page.click_challenge_frame().await;
            next_click = Instant::now() + Duration::from_millis(2500);
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    false
}
