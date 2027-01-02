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

// Anti-bot signatures on a denial status (401/403/407/429/451) whose body is
// not one of the challenge pages above: the Kasada script/kpsdk family and a
// literal refusal from an edge in front of the origin. They are only read on
// denied replies so a normal page that merely mentions the vendor is not
// mistaken for a refusal.
const DENIED_MARKERS: [&[u8]; 4] = [b"kpsdk", b"x-kpsdk", b"kasada", b"the origin denied access"];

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

impl Reply {
    /// True when the origin answered with a challenge response header.
    pub fn challenged(&self) -> bool {
        self.challenge
    }
}

#[derive(Debug)]
pub enum FetchError {
    Transport,
    Blocked,
}

pub type Client = wreq::Client;

/// Build the L1 HTTP client. wreq's default system proxy reads HTTPS_PROXY,
/// HTTP_PROXY, ALL_PROXY and NO_PROXY (and their lowercase forms) from the
/// environment at build time, so the client follows the egress proxy.
pub fn client() -> Result<Client, wreq::Error> {
    let redirect = wreq::redirect::Policy::custom(|attempt| {
        if attempt.previous.len() >= 10 {
            return attempt.error("too many redirects");
        }
        match reqwest::Url::parse(attempt.uri.to_string().as_str()) {
            Ok(url) => match crate::ssrf::Policy::from_env().check_url(&url) {
                Ok(()) => attempt.follow(),
                Err(blocked) => attempt.error(format!("SSRF blocked redirect: {blocked}")),
            },
            Err(error) => attempt.error(format!("SSRF blocked redirect: {error}")),
        }
    });
    Client::builder()
        .emulation(wreq_util::Emulation::Chrome147)
        .redirect(redirect)
        .timeout(Duration::from_secs(8))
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
    /// interstitial, PerimeterX, DataDome, Vercel checkpoint).
    pub fn challenge_page(&self) -> bool {
        !crate::challenge::hard_markers(&String::from_utf8_lossy(&self.body)).is_empty()
    }

    /// True when a denial status carries an anti-bot refusal body: a vendor
    /// challenge page (Cloudflare, DataDome, Vercel checkpoint) or a Kasada
    /// signature. A plain "access denied" with none of those stays a 422.
    pub fn denied_challenge(&self) -> bool {
        if !DENIED_STATUSES.contains(&self.status.as_u16()) {
            return false;
        }
        if self.challenge_page() {
            return true;
        }
        let body = self.body.to_ascii_lowercase();
        DENIED_MARKERS
            .iter()
            .any(|marker| body.windows(marker.len()).any(|window| window == *marker))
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
    let parsed = reqwest::Url::parse(url).map_err(|_| FetchError::Transport)?;
    crate::ssrf::check_url_async(&parsed)
        .await
        .map_err(|_| FetchError::Blocked)?;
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
    let encoding = response
        .headers()
        .get(header::CONTENT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.to_ascii_lowercase());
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
        let limit = if denied {
            DENIED_BODY_LIMIT
        } else {
            MAX_HTML_BYTES
        };
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|_| FetchError::Transport)?;
            let remaining = limit.saturating_sub(body.len());
            if chunk.len() >= remaining {
                body.extend_from_slice(&chunk[..remaining]);
                break;
            }
            body.extend_from_slice(&chunk);
        }
    }
    let body = decode_body(body, encoding.as_deref());
    Ok(Reply {
        status,
        validators,
        body,
        content_type,
        challenge,
    })
}

/// Decompress a bounded raw body so vendor markers inside a compressed denial
/// page (a gzip/brotli Vercel checkpoint) are still readable. Falls back to
/// the raw bytes on an unknown encoding or a decode error.
fn decode_body(body: Vec<u8>, encoding: Option<&str>) -> Vec<u8> {
    use std::io::Read;

    let limit = (MAX_HTML_BYTES + 1) as u64;
    let decoded = match encoding.map(str::trim) {
        Some("gzip" | "x-gzip") if body.starts_with(&[0x1f, 0x8b]) => {
            let mut out = Vec::new();
            flate2::read::GzDecoder::new(&body[..])
                .take(limit)
                .read_to_end(&mut out)
                .ok()
                .map(|_| out)
        }
        Some("br") => {
            let mut out = Vec::new();
            brotli::Decompressor::new(&body[..], 4096)
                .take(limit)
                .read_to_end(&mut out)
                .ok()
                .map(|_| out)
        }
        Some("deflate") => {
            let mut out = Vec::new();
            flate2::read::ZlibDecoder::new(&body[..])
                .take(limit)
                .read_to_end(&mut out)
                .ok()
                .map(|_| out)
        }
        _ => None,
    };
    match decoded {
        Some(out) if !out.is_empty() => out,
        _ => body,
    }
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

        let datadome = reply(b"<script src=\"https://ct.captcha-delivery.com/c.js\"></script>");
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
        assert!(!denied.denied_challenge());
    }

    fn denied(body: &[u8]) -> Reply {
        Reply {
            status: StatusCode::FORBIDDEN,
            validators: Validators::default(),
            body: body.to_vec(),
            content_type: Some(HeaderValue::from_static(CONTENT_TYPE)),
            challenge: false,
        }
    }

    #[test]
    fn denied_vendor_checkpoints_are_challenges_but_plain_denials_are_not() {
        let checkpoint = denied(b"<title>Vercel Security Checkpoint</title>");
        assert!(checkpoint.challenge_page());
        assert!(checkpoint.denied_challenge());

        let kasada = denied(b"<script src=\"/kpsdk/v1/init.js\"></script>");
        assert!(!kasada.challenge_page());
        assert!(kasada.denied_challenge());

        let refusal = denied(b"The origin denied access");
        assert!(refusal.denied_challenge());

        assert!(!denied(b"<h1>Access denied</h1>").denied_challenge());
    }

    #[test]
    fn kasada_markers_only_count_on_a_denial_status() {
        let ok = Reply {
            status: StatusCode::OK,
            validators: Validators::default(),
            body: b"<h1>Kasada</h1>".to_vec(),
            content_type: Some(HeaderValue::from_static(CONTENT_TYPE)),
            challenge: false,
        };
        assert!(!ok.denied_challenge());
        assert!(!ok.challenge_page());
    }

    #[test]
    fn compressed_denial_body_is_decoded_for_markers() {
        use flate2::write::GzEncoder;
        use flate2::Compression;
        use std::io::Write;

        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(b"<title>Vercel Security Checkpoint</title>")
            .unwrap();
        let compressed = encoder.finish().unwrap();

        let decoded = decode_body(compressed.clone(), Some("gzip"));
        let page = Reply {
            status: StatusCode::FORBIDDEN,
            validators: Validators::default(),
            body: decoded,
            content_type: Some(HeaderValue::from_static(CONTENT_TYPE)),
            challenge: false,
        };
        assert!(page.denied_challenge());

        let unknown = decode_body(compressed.clone(), Some("identity"));
        assert_eq!(unknown, compressed);
        let garbage = decode_body(b"not compressed".to_vec(), Some("gzip"));
        assert_eq!(garbage, b"not compressed");
    }

    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    const PROXY_ENV_KEYS: [&str; 9] = [
        "REQUEST_METHOD",
        "HTTP_PROXY",
        "http_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "ALL_PROXY",
        "all_proxy",
        "NO_PROXY",
        "no_proxy",
    ];

    struct EnvGuard {
        saved: Vec<(&'static str, Option<std::ffi::OsString>)>,
    }

    impl EnvGuard {
        fn new() -> Self {
            Self {
                saved: PROXY_ENV_KEYS
                    .iter()
                    .map(|key| (*key, std::env::var_os(key)))
                    .collect(),
            }
        }

        fn clear_all(&self) {
            for key in PROXY_ENV_KEYS {
                std::env::remove_var(key);
            }
        }

        fn set(&self, key: &str, value: &str) {
            std::env::set_var(key, value);
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            for (key, value) in &self.saved {
                match value {
                    Some(value) => std::env::set_var(key, value),
                    None => std::env::remove_var(key),
                }
            }
        }
    }

    fn spawn_http_server(
        body: &'static str,
    ) -> (
        String,
        std::sync::mpsc::Receiver<String>,
        std::thread::JoinHandle<()>,
    ) {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::mpsc;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = mpsc::channel();
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut buf = Vec::new();
            let mut chunk = [0u8; 1024];
            loop {
                let read = stream.read(&mut chunk).unwrap();
                if read == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..read]);
                if buf.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
            let head = String::from_utf8_lossy(&buf).to_string();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).unwrap();
            stream.flush().unwrap();
            let _ = tx.send(head);
        });
        (format!("http://{addr}"), rx, handle)
    }

    fn fetch_on_current_thread(client: &Client, url: &str) -> Result<Reply, FetchError> {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(fetch(client, url, None))
    }

    #[test]
    fn client_routes_requests_through_http_proxy_env() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let _ssrf_guard = crate::ssrf::ENV_LOCK
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        let env = EnvGuard::new();
        env.clear_all();
        let (proxy_url, proxy_requests, proxy_thread) =
            spawn_http_server("<html><body>via proxy</body></html>");
        env.set("HTTP_PROXY", &proxy_url);
        let client = client().unwrap();
        drop(env);
        let previous_allowlist = std::env::var(crate::ssrf::ALLOWLIST_ENV).ok();
        std::env::set_var(
            crate::ssrf::ALLOWLIST_ENV,
            "127.0.0.1,proxy-check.invalid",
        );

        let reply = fetch_on_current_thread(&client, "http://proxy-check.invalid/hello").unwrap();
        let head = proxy_requests
            .recv_timeout(Duration::from_secs(5))
            .expect("proxy should receive the request");
        proxy_thread.join().unwrap();

        assert!(
            head.starts_with("GET http://proxy-check.invalid/hello HTTP/1.1"),
            "unexpected proxy request head: {head}"
        );
        assert_eq!(reply.status, StatusCode::OK);
        assert!(String::from_utf8_lossy(&reply.body).contains("via proxy"));
        match previous_allowlist {
            Some(value) => std::env::set_var(crate::ssrf::ALLOWLIST_ENV, value),
            None => std::env::remove_var(crate::ssrf::ALLOWLIST_ENV),
        }
    }

    #[test]
    fn no_proxy_env_bypasses_the_configured_proxy() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let _ssrf_guard = crate::ssrf::ENV_LOCK
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        let env = EnvGuard::new();
        env.clear_all();
        let (origin_url, origin_requests, origin_thread) =
            spawn_http_server("<html><body>direct origin</body></html>");
        let (proxy_url, proxy_requests, proxy_thread) =
            spawn_http_server("<html><body>via proxy</body></html>");
        env.set("HTTP_PROXY", &proxy_url);
        env.set("NO_PROXY", "127.0.0.1");
        let client = client().unwrap();
        drop(env);
        let previous_allowlist = std::env::var(crate::ssrf::ALLOWLIST_ENV).ok();
        std::env::set_var(crate::ssrf::ALLOWLIST_ENV, "127.0.0.1");

        let url = format!("{origin_url}/direct");
        let reply = fetch_on_current_thread(&client, &url).unwrap();
        let head = origin_requests
            .recv_timeout(Duration::from_secs(5))
            .expect("origin should receive the direct request");
        assert!(proxy_requests.try_recv().is_err());
        origin_thread.join().unwrap();
        drop(proxy_thread);

        assert!(
            head.starts_with("GET /direct HTTP/1.1"),
            "unexpected origin request head: {head}"
        );
        assert!(String::from_utf8_lossy(&reply.body).contains("direct origin"));
        match previous_allowlist {
            Some(value) => std::env::set_var(crate::ssrf::ALLOWLIST_ENV, value),
            None => std::env::remove_var(crate::ssrf::ALLOWLIST_ENV),
        }
    }

    #[tokio::test]
    async fn private_and_metadata_targets_are_blocked_before_any_request() {
        let client = client().unwrap();
        let blocked = fetch_with(
            &client,
            "http://169.254.169.254/latest/meta-data/",
            None,
            None,
        )
        .await;
        assert!(matches!(blocked, Err(FetchError::Blocked)));
        if !crate::ssrf::Policy::from_env().allows_ip("127.0.0.1".parse().unwrap()) {
            let loopback = fetch_with(&client, "http://127.0.0.1:1/", None, None).await;
            assert!(matches!(loopback, Err(FetchError::Blocked)));
        }
    }

    #[tokio::test]
    async fn allowlisted_private_target_passes_the_client_check() {
        let _guard = crate::ssrf::ENV_LOCK.lock().unwrap();
        let previous = std::env::var(crate::ssrf::ALLOWLIST_ENV).ok();
        std::env::set_var(crate::ssrf::ALLOWLIST_ENV, "127.0.0.1");
        let client = client().unwrap();
        let attempted = fetch_with(&client, "http://127.0.0.1:1/", None, None).await;
        assert!(matches!(attempted, Err(FetchError::Transport)));
        let metadata = fetch_with(&client, "http://169.254.169.254/", None, None).await;
        assert!(matches!(metadata, Err(FetchError::Blocked)));
        match previous {
            Some(value) => std::env::set_var(crate::ssrf::ALLOWLIST_ENV, value),
            None => std::env::remove_var(crate::ssrf::ALLOWLIST_ENV),
        }
    }
}
