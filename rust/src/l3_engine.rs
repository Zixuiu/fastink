//! L3 lightweight engine boundary.
//!
//! The current worker boundary is the single place where a future lightweight
//! engine can replace the Playwright call without changing the HTTP service.

#[allow(dead_code)]
pub const ENABLED: bool = true;
