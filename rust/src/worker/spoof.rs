//! Session fingerprint injection for the identity spoof (page-side overrides).
//!
//! The seed and the browser-visible identity come from the service session so
//! every page rendered by one session reads the same identity.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::page::Page;

const IDENTITY_JS: &str = include_str!("spoof_identity.js");

static SEED: AtomicU64 = AtomicU64::new(0);

fn seed() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos() as u64)
        .unwrap_or(0);
    let counter = SEED.fetch_add(1, Ordering::Relaxed);
    nanos ^ counter.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((std::process::id() as u64) << 32)
}

fn session_seed() -> Option<u64> {
    std::env::var("FASTINK_IDENTITY_SEED")
        .ok()
        .and_then(|value| value.parse().ok())
}

fn session_identity() -> String {
    std::env::var("FASTINK_IDENTITY").unwrap_or_else(|_| "null".into())
}

pub async fn install(page: &Page) -> Result<(), String> {
    let seed = session_seed().unwrap_or_else(seed);
    let script = IDENTITY_JS
        .replace("__FP_SEED__", &seed.to_string())
        .replace("__FP_IDENTITY__", &session_identity());
    page.add_init_script(&script).await?;
    Ok(())
}
