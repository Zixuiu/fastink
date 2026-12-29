//! L2 protocol challenge stage.
//!
//! Challenge solving and token injection are intentionally not part of this
//! build. The service reports the stage as zero and returns a safe error or
//! proceeds to the configured browser fallback.

#[allow(dead_code)]
pub const ENABLED: bool = false;
