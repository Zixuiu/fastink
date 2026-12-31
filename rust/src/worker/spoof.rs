//! Per-context fingerprint spoofing for the L3 engine.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;

use super::page::Page;

const CAMOUFOX_JS: &str = include_str!("spoof_camoufox.js");

static SEED: AtomicU64 = AtomicU64::new(0);

fn seed() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos() as u64)
        .unwrap_or(0);
    let counter = SEED.fetch_add(1, Ordering::Relaxed);
    nanos ^ counter.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((std::process::id() as u64) << 32)
}

pub async fn install(page: &Page) -> Result<(), String> {
    let script = CAMOUFOX_JS.replace("__FP_SEED__", &seed().to_string());
    page.cdp
        .call(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({"source": script}),
            Some(&page.session),
        )
        .await
        .map_err(|error| error.to_string())?;
    Ok(())
}
