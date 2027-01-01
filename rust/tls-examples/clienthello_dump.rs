//! Emit obscura-net's own TLS ClientHello so the byte-level regression tool
//! (`tools/tls_fixture_diff.py` in the FastInk repo) can diff it against a
//! fixture captured from real Chrome.
//!
//! The example only speaks the stealth transport: it builds a
//! `StealthHttpClient` (the same wreq + Chrome emulation profile the engine
//! uses), points it at the throwaway listener and lets the handshake start.
//!
//! ```text
//! cargo run -p obscura-net --features stealth --example clienthello_dump -- \
//!     --url https://localhost:4443/ --ua "Mozilla/5.0 ... Chrome/145.0.0.0 ..."
//! ```
use std::sync::Arc;

use obscura_net::{CookieJar, StealthHttpClient};

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let url = arg(&args, "--url").unwrap_or_else(|| "https://localhost:443/".to_string());
    let ua = arg(&args, "--ua");

    let client = StealthHttpClient::new(Arc::new(CookieJar::new()))
        .with_proxy(Arc::new(CookieJar::new()), None, true)
        .with_user_agent(ua);
    let parsed = url::Url::parse(&url).expect("valid url");
    // The listener closes the socket right after reading the ClientHello, so
    // the handshake fails afterwards; the bytes we care about are already out.
    let _ = client.fetch(&parsed).await;
}
