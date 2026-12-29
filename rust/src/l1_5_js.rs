//! L1.5 in-process JavaScript stage.
//!
//! The replay service keeps this stage disabled until a reviewed, in-process
//! JavaScript runtime is selected. Requests fall through to the browser worker
//! when the L1 fingerprint does not match.

#[allow(dead_code)]
pub const ENABLED: bool = false;
