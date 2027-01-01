//! Embedded Turnstile waiting shared by CDP targets.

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
