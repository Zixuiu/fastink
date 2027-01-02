use std::time::Duration;

use futures_util::StreamExt;

use axum::http::{header, HeaderValue, StatusCode};
use scraper::{Html, Selector};
use sha2::{Digest, Sha256};

pub const CONTENT_TYPE: &str = "text/html; charset=utf-8";
const MAX_HTML_BYTES: usize = 1_048_576;
const DENIED_BODY_LIMIT: usize = 65_536;
const DENIED_STATUSES: [u16; 5] = [401, 403, 407, 429, 451];
const CHALLENGE_MARKERS: [&[u8]; 11] = [
    b"cf-browser-verification",
    b"challenge-platform",
    b"just a moment",
    b"turnstile",
    b"captcha",
    b"datadome",
    b"geo.captcha-delivery",
    b"incapsula",
    b"perimeterx",
    b"px-captcha",
    b"access denied",
];

const CLOUDFLARE_MARKERS: [&[u8]; 5] = [
    b"cf-browser-verification",
    b"challenge-platform",
    b"just a moment",
    b"turnstile",
    b"cf-chl",
];

const CAPTCHA_MARKERS: [&[u8]; 8] = [
    b"cf-turnstile",
    b"turnstile",
    b"g-recaptcha",
    b"grecaptcha",
    b"recaptcha",
    b"h-captcha",
    b"hcaptcha",
    b"cf-chl-widget",
];

#[derive(Clone, Default)]
pub struct RequestOptions {
    pub cookie: Option<String>,
    pub user_agent: Option<String>,
    pub token: Option<String>,
    pub accept: Option<String>,
    pub accept_language: Option<String>,
}

impl RequestOptions {
    pub fn clearance(cookie: impl Into<String>, user_agent: Option<String>) -> Self {
        Self {
            cookie: Some(cookie.into()),
            user_agent,
            token: None,
            ..Self::default()
        }
    }

    pub fn token(token: impl Into<String>) -> Self {
        Self {
            token: Some(token.into()),
            ..Self::default()
        }
    }
}

#[derive(Clone, Default)]
pub struct Validators {
    pub etag: Option<HeaderValue>,
    pub last_modified: Option<HeaderValue>,
}

pub struct Reply {
    pub status: StatusCode,
    pub validators: Validators,
    pub body: Vec<u8>,
    content_type: Option<HeaderValue>,
    challenge: bool,
}

#[derive(Debug)]
pub enum FetchError {
    Transport,
    TooLarge,
}

pub type Client = wreq::Client;

pub fn client() -> Result<Client, wreq::Error> {
    Client::builder()
        .emulation(wreq_util::Emulation::Chrome147)
        .no_proxy()
        .redirect(wreq::redirect::Policy::none())
        .timeout(Duration::from_secs(3))
        .build()
}

pub fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

pub fn main_digest(body: &[u8], selector: &str) -> Option<String> {
    let document = Html::parse_document(std::str::from_utf8(body).ok()?);
    let selector = Selector::parse(selector).ok()?;
    let main = document.select(&selector).next()?;
    let mut text = String::new();
    for node in main.descendants() {
        if let Some(value) = node.value().as_text() {
            let omitted = node
                .ancestors()
                .take_while(|parent| parent.id() != main.id())
                .any(|parent| {
                    parent.value().as_element().is_some_and(|element| {
                        matches!(element.name(), "script" | "style" | "template" | "noscript")
                    })
                });
            if !omitted {
                text.push_str(value);
            }
        }
    }
    let normalized = text
        .split([' ', '\t', '\n', '\r', '\u{000c}'])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    (!normalized.is_empty()).then(|| digest(normalized.as_bytes()))
}

impl Reply {
    pub fn blocked(&self) -> bool {
        if self.challenge || DENIED_STATUSES.contains(&self.status.as_u16()) {
            return true;
        }
        let body = self.body.to_ascii_lowercase();
        CHALLENGE_MARKERS
            .iter()
            .any(|marker| body.windows(marker.len()).any(|window| window == *marker))
    }

    pub fn cloudflare_challenge(&self) -> bool {
        if self.challenge {
            return true;
        }
        let body = self.body.to_ascii_lowercase();
        CLOUDFLARE_MARKERS
            .iter()
            .any(|marker| body.windows(marker.len()).any(|window| window == *marker))
    }

    /// True when the HTTP reply is a challenge page that should stop the
    /// request before rendering: a denial status, a `cf-mitigated: challenge`
    /// header, or a vendor challenge marker in the body. A 200 page that only
    /// embeds a Turnstile widget is not a block: it reaches the renderer,
    /// which judges the widget from its live token field.
    pub fn blocked_page(&self) -> bool {
        if self.challenge || DENIED_STATUSES.contains(&self.status.as_u16()) {
            return true;
        }
        self.challenge_page()
    }

    /// True when the raw body carries a hard challenge marker (Cloudflare
    /// interstitial, PerimeterX, DataDome).
    pub fn challenge_page(&self) -> bool {
        !crate::challenge::hard_markers(&String::from_utf8_lossy(&self.body)).is_empty()
    }

    /// True when the body embeds a Turnstile or reCAPTCHA widget that a
    /// token from L2 can be injected into.
    pub fn captcha_challenge(&self) -> bool {
        let body = self.body.to_ascii_lowercase();
        CAPTCHA_MARKERS
            .iter()
            .any(|marker| body.windows(marker.len()).any(|window| window == *marker))
    }

    pub fn is_html(&self) -> bool {
        self.content_type
            .as_ref()
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("text/html"))
    }

    pub fn fingerprint(&self) -> Option<String> {
        let content_type = self.content_type.as_ref()?.to_str().ok()?;
        (self.status == StatusCode::OK
            && content_type.eq_ignore_ascii_case(CONTENT_TYPE)
            && !self.body.is_empty())
        .then(|| digest(&self.body))
    }
}

pub async fn fetch(
    client: &Client,
    url: &str,
    validators: Option<&Validators>,
) -> Result<Reply, FetchError> {
    fetch_with(client, url, validators, None).await
}

pub async fn fetch_with(
    client: &Client,
    url: &str,
    validators: Option<&Validators>,
    options: Option<&RequestOptions>,
) -> Result<Reply, FetchError> {
    let mut request = client.get(url);
    if let Some(validators) = validators {
        if let Some(etag) = &validators.etag {
            request = request.header(header::IF_NONE_MATCH, etag);
        }
        if let Some(last_modified) = &validators.last_modified {
            request = request.header(header::IF_MODIFIED_SINCE, last_modified);
        }
    }
    if let Some(options) = options {
        if let Some(cookie) = &options.cookie {
            request = request.header(header::COOKIE, cookie.as_str());
        }
        if let Some(user_agent) = &options.user_agent {
            request = request.header(header::USER_AGENT, user_agent.as_str());
        }
        if let Some(token) = &options.token {
            request = request.header("cf-turnstile-response", token.as_str());
        }
        if let Some(accept) = &options.accept {
            request = request.header(header::ACCEPT, accept.as_str());
        }
        if let Some(accept_language) = &options.accept_language {
            request = request.header(header::ACCEPT_LANGUAGE, accept_language.as_str());
        }
    }
    let mut response = request.send().await.map_err(|_| FetchError::Transport)?;
    let status = response.status();
    let challenge = response
        .headers()
        .get("cf-mitigated")
        .is_some_and(|value| value.as_bytes().eq_ignore_ascii_case(b"challenge"));
    let content_type = response.headers().get(header::CONTENT_TYPE).cloned();
    let validators = Validators {
        etag: response.headers().get(header::ETAG).cloned(),
        last_modified: response.headers().get(header::LAST_MODIFIED).cloned(),
    };

    // Denial is terminal even when the response body exceeds the HTML budget;
    // a denied page still gets a bounded read so its vendor challenge markers
    // (a DataDome 403 interstitial) can be told apart from a plain denial.
    let denied = DENIED_STATUSES.contains(&status.as_u16());
    let mut body = Vec::new();
    if !challenge {
        let limit = if denied { DENIED_BODY_LIMIT } else { MAX_HTML_BYTES };
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|_| FetchError::Transport)?;
            if chunk.len() > limit - body.len() {
                if denied {
                    break;
                }
                return Err(FetchError::TooLarge);
            }
            body.extend_from_slice(&chunk);
        }
    }
    Ok(Reply {
        status,
        validators,
        body,
        content_type,
        challenge,
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    fn reply(body: &[u8]) -> Reply {
        Reply {
            status: StatusCode::OK,
            validators: Validators {
                etag: None,
                last_modified: None,
            },
            body: body.to_vec(),
            content_type: Some(HeaderValue::from_static(CONTENT_TYPE)),
            challenge: false,
        }
    }

    #[test]
    fn detects_turnstile_and_recaptcha_widgets() {
        let turnstile = reply(b"<form><input name=\"cf-turnstile-response\"></form>");
        assert!(turnstile.captcha_challenge());
        assert!(turnstile.blocked());
        assert!(turnstile.cloudflare_challenge());

        let recaptcha = reply(b"<textarea name=\"g-recaptcha-response\"></textarea>");
        assert!(recaptcha.captcha_challenge());
        assert!(recaptcha.blocked());
        assert!(!recaptcha.cloudflare_challenge());

        let plain = reply(b"<main><h1>Release notes</h1></main>");
        assert!(!plain.captcha_challenge());
        assert!(!plain.blocked());
    }

    #[test]
    fn embedded_widget_page_is_not_blocked_but_challenge_pages_are() {
        let widget = reply(
            b"<html><head><script src=\"https://challenges.cloudflare.com/turnstile/v0/api.js\"></script></head><body><div class=\"cf-turnstile\"></div></body></html>",
        );
        assert!(widget.captcha_challenge());
        assert!(!widget.challenge_page());
        assert!(!widget.blocked_page());

        let cloudflare = reply(b"<html><head><title>Just a moment...</title></head></html>");
        assert!(cloudflare.challenge_page());
        assert!(cloudflare.blocked_page());

        let datadome = reply(
            b"<script src=\"https://ct.captcha-delivery.com/c.js\"></script>",
        );
        assert!(datadome.challenge_page());
        assert!(datadome.blocked_page());

        let denied = Reply {
            status: StatusCode::FORBIDDEN,
            validators: Validators::default(),
            body: b"<h1>Access denied</h1>".to_vec(),
            content_type: Some(HeaderValue::from_static(CONTENT_TYPE)),
            challenge: false,
        };
        assert!(denied.blocked_page());
        assert!(!denied.challenge_page());
    }
}
