#[derive(Debug)]
pub enum WorkerError {
    /// The origin refused access or a challenge could not be cleared (422).
    Access(String),
    /// The rendered page is an interactive challenge that was not cleared
    /// (409 CHALLENGE_DETECTED, reported as challenge_detected=true).
    Challenge,
    /// The render exceeded its budget (504).
    Timeout,
    /// Any other browser failure (502) carrying the Python error class name.
    Failure(String),
}

impl From<String> for WorkerError {
    fn from(_: String) -> Self {
        WorkerError::Failure("Error".into())
    }
}
