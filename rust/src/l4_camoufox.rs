//! L4 Camoufox boundary.
//!
//! Camoufox is lazy and starts only after an L1 miss when the CLI selects the
//! Camoufox engine. Browser contexts are closed after every request and the
//! worker recycles after idle time or its configured RSS water mark.

#[allow(dead_code)]
pub const ENABLED: bool = true;
