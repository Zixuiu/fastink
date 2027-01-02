//! Redirect-chain probe for `navigate`: follows Location hops with redirects
//! disabled so the BrowserPage result can report every hop (status, url,
//! method, resolved location) and enforce the hop budget before the engine
//! loads the page. The engine follows redirects internally and only exposes
//! the final document, so the chain is collected here and then the page is
//! navigated to the same URL (the browser sees the real redirect as usual).

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use url::Url;

pub const DEFAULT_MAX_REDIRECTS: usize = 10;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RedirectHop {
    pub status: u16,
    pub url: String,
    pub method: String,
    pub location: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RedirectProbe {
    /// Redirect hops followed before the final (non-redirect) response.
    Chain(Vec<RedirectHop>),
    /// The chain was longer than the configured budget.
    TooMany(Vec<RedirectHop>),
    /// The probe could not finish (network error, timeout, blocked host); the
    /// engine navigation decides the outcome in that case.
    Unavailable,
}

fn probe_client() -> Option<wreq::Client> {
    wreq::Client::builder()
        .emulation(wreq_util::Emulation::Chrome147)
        .redirect(wreq::redirect::Policy::none())
        .timeout(Duration::from_secs(8))
        .build()
        .ok()
}

pub async fn probe(start: &Url, max_redirects: usize, budget: Duration) -> RedirectProbe {
    let Some(client) = probe_client() else {
        return RedirectProbe::Unavailable;
    };
    let started = Instant::now();
    let mut current = start.clone();
    let mut hops: Vec<RedirectHop> = Vec::new();
    loop {
        if hops.len() > max_redirects {
            return RedirectProbe::TooMany(hops);
        }
        if crate::ssrf::check_url_async(&current).await.is_err() {
            return RedirectProbe::Unavailable;
        }
        let elapsed = started.elapsed();
        if elapsed >= budget {
            return RedirectProbe::Unavailable;
        }
        let per_hop = budget.saturating_sub(elapsed).min(Duration::from_secs(5));
        let response =
            match tokio::time::timeout(per_hop, client.get(current.as_str()).send()).await {
                Ok(Ok(response)) => response,
                _ => return RedirectProbe::Unavailable,
            };
        let status = response.status().as_u16();
        let location = response
            .headers()
            .get("location")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        drop(response);
        if (300..400).contains(&status) {
            let Some(location) = location else {
                return RedirectProbe::Chain(hops);
            };
            let next = match current.join(&location) {
                Ok(next) if matches!(next.scheme(), "http" | "https") => next,
                _ => return RedirectProbe::Chain(hops),
            };
            hops.push(RedirectHop {
                status,
                url: current.to_string(),
                method: "GET".into(),
                location: next.to_string(),
            });
            if hops.len() > max_redirects {
                return RedirectProbe::TooMany(hops);
            }
            current = next;
            continue;
        }
        return RedirectProbe::Chain(hops);
    }
}
