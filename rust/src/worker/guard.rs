//! Request filtering for authorized targets, implemented with the CDP Fetch domain.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;

use serde_json::{json, Value};
use std::collections::HashMap;

use tokio::sync::broadcast;
use tokio::task::JoinHandle;
use url::Url;

use super::page::Page;

const CHALLENGE_HOSTS: &[&str] = &["challenges.cloudflare.com", "challenge.cloudflare.com"];

const WS_SHIM: &str = r#"(() => {
    const Native = window.WebSocket;
    if (!Native) return;
    window.__fastink_ws_blocked = 0;
    function Guarded(url, protocols) {
        let parsed;
        try { parsed = new URL(String(url), location.href); } catch (error) { return new Native(url, protocols); }
        const scheme = parsed.protocol;
        if (scheme !== 'ws:' && scheme !== 'wss:') return new Native(url, protocols);
        const host = parsed.host.toLowerCase();
        const expected = location.protocol === 'https:' ? 'wss:' : 'ws:';
        const sameOrigin = parsed.host === location.host.toLowerCase()
            && (parsed.protocol === expected || (location.protocol === 'http:' && scheme === 'ws:') || (location.protocol === 'https:' && scheme === 'wss:'));
        const challenge = host === 'challenges.cloudflare.com' || host === 'challenge.cloudflare.com';
        if (!sameOrigin && !challenge) {
            window.__fastink_ws_blocked += 1;
            throw new DOMException('blocked by fastink', 'SecurityError');
        }
        return new Native(url, protocols);
    }
    Guarded.prototype = Native.prototype;
    Guarded.CONNECTING = Native.CONNECTING;
    Guarded.OPEN = Native.OPEN;
    Guarded.CLOSING = Native.CLOSING;
    Guarded.CLOSED = Native.CLOSED;
    window.WebSocket = Guarded;
})()"#;

async fn handle_response_stage(
    cdp: &super::cdp::Cdp,
    session: &str,
    params: &Value,
    inspect_document: bool,
    counters: &Counters,
) {
    let request_id = params
        .get("requestId")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let resource = params
        .get("resourceType")
        .and_then(Value::as_str)
        .unwrap_or("Other");
    let status = params
        .get("responseStatusCode")
        .and_then(Value::as_u64)
        .unwrap_or(0) as u16;
    let headers = response_headers(params.get("responseHeaders"));
    if (300..400).contains(&status) && status != 304 {
        counters.blocked_redirect.fetch_add(1, Ordering::Relaxed);
        let _ = cdp
            .call(
                "Fetch.failRequest",
                json!({"requestId": request_id, "errorReason": "BlockedByClient"}),
                Some(session),
            )
            .await;
        return;
    }
    let content_type = headers
        .get("content-type")
        .cloned()
        .unwrap_or_default();
    let content_length = headers
        .get("content-length")
        .and_then(|value| value.trim().parse::<u64>().ok());
    if is_binary_content_type(&content_type) || is_large_binary(&content_type, content_length) {
        counters.blocked_binary.fetch_add(1, Ordering::Relaxed);
        let _ = cdp
            .call(
                "Fetch.failRequest",
                json!({"requestId": request_id, "errorReason": "BlockedByClient"}),
                Some(session),
            )
            .await;
        return;
    }
    if inspect_document && resource == "Document" {
        if let Ok(result) = cdp
            .call_timeout(
                "Fetch.getResponseBody",
                json!({"requestId": request_id}),
                Some(session),
                Duration::from_secs(5),
            )
            .await
        {
            let bytes = match result.get("body").and_then(Value::as_str) {
                Some(body) if result.get("base64Encoded").and_then(Value::as_bool).unwrap_or(false) => {
                    base64::engine::general_purpose::STANDARD
                        .decode(body)
                        .unwrap_or_default()
                }
                Some(body) => body.as_bytes().to_vec(),
                None => Vec::new(),
            };
            let lowered = String::from_utf8_lossy(&bytes).to_lowercase();
            if CHALLENGE_DOCUMENT_MARKERS
                .iter()
                .any(|marker| lowered.contains(marker))
            {
                let _ = cdp
                    .call(
                        "Fetch.fulfillRequest",
                        json!({
                            "requestId": request_id,
                            "responseCode": status,
                            "responseHeaders": [{"name": "cf-mitigated", "value": "challenge"}],
                            "body": ""
                        }),
                        Some(session),
                    )
                    .await;
                return;
            }
        }
    }
    if cdp
        .call(
            "Fetch.continueResponse",
            json!({"requestId": request_id}),
            Some(session),
        )
        .await
        .is_err()
    {
        let _ = cdp
            .call(
                "Fetch.continueRequest",
                json!({"requestId": request_id}),
                Some(session),
            )
            .await;
    }
}

fn response_headers(value: Option<&Value>) -> HashMap<String, String> {
    let mut headers = HashMap::new();
    if let Some(Value::Array(items)) = value {
        for item in items {
            if let (Some(name), Some(value)) = (
                item.get("name").and_then(Value::as_str),
                item.get("value").and_then(Value::as_str),
            ) {
                headers.insert(name.to_lowercase(), value.to_string());
            }
        }
    }
    headers
}

fn is_binary_content_type(value: &str) -> bool {
    let media = value
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    if media.is_empty() {
        return false;
    }
    if media.starts_with("video/") || media.starts_with("audio/") || media.starts_with("image/") {
        return true;
    }
    BINARY_CONTENT_TYPES.contains(&media.as_str())
}

fn is_large_binary(content_type: &str, content_length: Option<u64>) -> bool {
    let media = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    if TEXTUAL_CONTENT_TYPES.iter().any(|prefix| media.starts_with(prefix)) {
        return false;
    }
    content_length.is_some_and(|length| length > BINARY_SIZE_LIMIT)
}

const TRACKER_DOMAINS: &[&str] = &[
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "doubleclick.net",
    "googleadservices.com",
    "googlesyndication.com",
    "adservice.google.com",
    "connect.facebook.net",
    "facebook.net",
    "analytics.twitter.com",
    "ads-twitter.com",
    "static.ads-twitter.com",
    "hotjar.com",
    "mixpanel.com",
    "segment.com",
    "segment.io",
    "amplitude.com",
    "sentry.io",
    "newrelic.com",
    "nr-data.net",
    "clarity.ms",
    "hm.baidu.com",
    "eclick.baidu.com",
    "pos.baidu.com",
    "cpro.baidu.com",
    "cnzz.com",
    "umeng.com",
    "plausible.io",
    "matomo.cloud",
    "statcounter.com",
    "quantserve.com",
    "scorecardresearch.com",
    "mc.yandex.ru",
    "top-fwz1.mail.ru",
    "branch.io",
    "appsflyer.com",
    "adjust.com",
    "kochava.com",
    "flurry.com",
    "criteo.com",
    "criteo.net",
    "taboola.com",
    "outbrain.com",
    "adnxs.com",
    "adsafeprotected.com",
    "cloudflareinsights.com",
    "bugsnag.com",
    "rollbar.com",
    "logrocket.com",
    "fullstory.com",
    "mouseflow.com",
    "crazyegg.com",
    "luckyorange.com",
    "hs-analytics.net",
    "hsforms.com",
    "hubspot.com",
    "marketo.net",
    "pardot.com",
    "onesignal.com",
    "intercom.io",
    "gdt.qq.com",
    "e.qq.com",
    "log.snssdk.com",
    "mcs.zijieapi.com",
    "mon.snssdk.com",
    "51.la",
    "aldwx.com",
];

const TRACKER_LABELS: &[&str] = &[
    "analytics",
    "telemetry",
    "tracking",
    "tracker",
    "adservice",
    "adserver",
    "advertising",
    "beacon",
];

const BINARY_EXTENSIONS: &[&str] = &[
    ".pdf", ".zip", ".gz", ".tgz", ".tar", ".rar", ".7z", ".bz2", ".xz", ".exe", ".msi", ".dmg",
    ".pkg", ".iso", ".bin", ".apk", ".deb", ".rpm", ".mp4", ".m4v", ".webm", ".mkv", ".mov",
    ".avi", ".wmv", ".flv", ".mp3", ".wav", ".flac", ".ogg", ".m4a", ".aac", ".woff", ".woff2",
    ".ttf", ".otf", ".eot", ".doc", ".docx", ".xls", ".xlsx", ".ppt", ".pptx",
];

const BINARY_ACCEPT: &[&str] = &[
    "application/pdf",
    "application/octet-stream",
    "video/",
    "audio/",
];

const BINARY_CONTENT_TYPES: &[&str] = &[
    "application/pdf",
    "application/octet-stream",
    "application/zip",
    "application/x-zip-compressed",
    "application/gzip",
    "application/x-gzip",
    "application/x-tar",
    "application/x-7z-compressed",
    "application/x-rar-compressed",
    "application/vnd.rar",
    "application/x-bzip2",
    "application/x-xz",
    "application/x-msdownload",
    "application/x-msdos-program",
    "application/x-apple-diskimage",
    "application/x-iso9660-image",
    "application/vnd.android.package-archive",
    "application/epub+zip",
    "application/msword",
    "application/vnd.ms-excel",
    "application/vnd.ms-powerpoint",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    "font/woff",
    "font/woff2",
    "font/ttf",
    "font/otf",
];

const TEXTUAL_CONTENT_TYPES: &[&str] = &[
    "text/",
    "application/json",
    "application/javascript",
    "application/x-javascript",
    "application/xml",
    "application/xhtml+xml",
    "application/rss+xml",
    "application/atom+xml",
];

const CHALLENGE_DOCUMENT_MARKERS: &[&str] = &[
    "just a moment",
    "cf-browser-verification",
    "checking your browser",
    "verify you are human",
    "verifying you are human",
    "attention required",
    "enable javascript and cookies to continue",
];

const BINARY_SIZE_LIMIT: u64 = 1_048_576;

#[derive(Default)]
pub struct Counters {
    pub blocked_images: AtomicU64,
    pub blocked_media: AtomicU64,
    pub blocked_fonts: AtomicU64,
    pub blocked_trackers: AtomicU64,
    pub blocked_websockets: AtomicU64,
    pub blocked_binary: AtomicU64,
    pub blocked_external: AtomicU64,
    pub blocked_redirect: AtomicU64,
}

impl Counters {
    pub fn merge_into(&self, target: &mut serde_json::Map<String, Value>) {
        for (name, counter) in [
            ("blocked_images", &self.blocked_images),
            ("blocked_media", &self.blocked_media),
            ("blocked_fonts", &self.blocked_fonts),
            ("blocked_trackers", &self.blocked_trackers),
            ("blocked_websockets", &self.blocked_websockets),
            ("blocked_binary", &self.blocked_binary),
            ("blocked_external", &self.blocked_external),
            ("blocked_redirect", &self.blocked_redirect),
        ] {
            target.insert(name.to_string(), json!(counter.load(Ordering::Relaxed)));
        }
    }
}

pub struct Guard {
    task: JoinHandle<()>,
}

impl Drop for Guard {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Guard {
    pub async fn stop(self, page: &Page) {
        self.task.abort();
        let _ = page
            .cdp
            .call("Fetch.disable", json!({}), Some(&page.session))
            .await;
    }
}

#[derive(Clone)]
pub struct Origin {
    pub scheme: String,
    pub netloc: String,
}

impl Origin {
    pub fn parse(url: &str) -> Result<Origin, String> {
        let parsed = Url::parse(url).map_err(|error| error.to_string())?;
        Ok(Origin {
            scheme: parsed.scheme().to_string(),
            netloc: netloc(&parsed),
        })
    }
}

enum Action {
    Continue,
    Fail(&'static str),
}

pub async fn install(
    page: &Page,
    origin: &Origin,
    allow_challenge: bool,
    allow_images: bool,
    counters: Arc<Counters>,
) -> Result<Guard, String> {
    page.cdp
        .call(
            "Fetch.enable",
            json!({"patterns": [
                {"urlPattern": "*", "requestStage": "Request"},
                {"urlPattern": "*", "requestStage": "Response"}
            ]}),
            Some(&page.session),
        )
        .await
        .map_err(|error| format!("Fetch.enable failed: {error}"))?;
    let _ = page
        .cdp
        .call(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({"source": WS_SHIM}),
            Some(&page.session),
        )
        .await;
    let mut events = page.cdp.subscribe();
    let cdp = page.cdp.clone();
    let session = page.session.clone();
    let expected_origin = Origin {
        scheme: origin.scheme.clone(),
        netloc: origin.netloc.clone(),
    };
    let task = tokio::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => {
                    if event.session.as_deref() != Some(session.as_str())
                        || event.method != "Fetch.requestPaused"
                    {
                        continue;
                    }
                    let cdp = cdp.clone();
                    let session = session.clone();
                    let counters = Arc::clone(&counters);
                    let expected_origin = Origin {
                        scheme: expected_origin.scheme.clone(),
                        netloc: expected_origin.netloc.clone(),
                    };
                    let params = event.params.clone();
                    tokio::spawn(async move {
                        if params
                            .get("responseStatusCode")
                            .and_then(Value::as_u64)
                            .is_some()
                        {
                            handle_response_stage(
                                &cdp,
                                &session,
                                &params,
                                allow_challenge,
                                &counters,
                            )
                            .await;
                            return;
                        }
                        let request = &params["request"];
                        let url = request
                            .get("url")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let resource = params
                            .get("resourceType")
                            .and_then(Value::as_str)
                            .unwrap_or("Other")
                            .to_string();
                        let request_id = params
                            .get("requestId")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let action = decide(
                            &url,
                            &resource,
                            request.get("headers"),
                            &expected_origin,
                            allow_challenge,
                            allow_images,
                            &counters,
                        );
                        match action {
                            Action::Continue => {
                                let _ = cdp
                                    .call(
                                        "Fetch.continueRequest",
                                        json!({"requestId": request_id}),
                                        Some(&session),
                                    )
                                    .await;
                            }
                            Action::Fail(_) => {
                                let _ = cdp
                                    .call(
                                        "Fetch.failRequest",
                                        json!({"requestId": request_id, "errorReason": "BlockedByClient"}),
                                        Some(&session),
                                    )
                                    .await;
                            }
                        }
                    });
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => break,
            }
        }
    });
    Ok(Guard { task })
}

fn decide(
    url: &str,
    resource: &str,
    headers: Option<&Value>,
    origin: &Origin,
    allow_challenge: bool,
    allow_images: bool,
    counters: &Counters,
) -> Action {
    let Ok(parsed) = Url::parse(url) else {
        return Action::Fail("blocked_external");
    };
    let host = parsed.host_str().unwrap_or("").to_lowercase();
    if allow_challenge && CHALLENGE_HOSTS.contains(&host.as_str()) {
        return Action::Continue;
    }
    if is_tracker_url(&parsed) {
        counters.blocked_trackers.fetch_add(1, Ordering::Relaxed);
        return Action::Fail("blocked_trackers");
    }
    if parsed.scheme() != origin.scheme || netloc(&parsed) != origin.netloc {
        counters.blocked_external.fetch_add(1, Ordering::Relaxed);
        return Action::Fail("blocked_external");
    }
    if resource == "Image" && allow_images {
        return Action::Continue;
    }
    match resource {
        "Image" => {
            counters.blocked_images.fetch_add(1, Ordering::Relaxed);
            return Action::Fail("blocked_images");
        }
        "Media" => {
            counters.blocked_media.fetch_add(1, Ordering::Relaxed);
            return Action::Fail("blocked_media");
        }
        "Font" => {
            counters.blocked_fonts.fetch_add(1, Ordering::Relaxed);
            return Action::Fail("blocked_fonts");
        }
        _ => {}
    }
    if is_binary_url(&parsed) || wants_binary(headers) {
        counters.blocked_binary.fetch_add(1, Ordering::Relaxed);
        return Action::Fail("blocked_binary");
    }
    Action::Continue
}

fn netloc(url: &Url) -> String {
    let host = url.host_str().unwrap_or("").to_lowercase();
    match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host,
    }
}

fn is_tracker_url(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    let host = host.to_lowercase();
    let host = host.trim_end_matches('.');
    if host.is_empty() {
        return false;
    }
    if TRACKER_DOMAINS
        .iter()
        .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
    {
        return true;
    }
    host.split('.')
        .any(|label| TRACKER_LABELS.contains(&label))
}

fn wants_binary(headers: Option<&Value>) -> bool {
    let Some(Value::Object(map)) = headers else {
        return false;
    };
    let accept = map
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("accept"))
        .and_then(|(_, value)| value.as_str())
        .unwrap_or("")
        .to_lowercase();
    BINARY_ACCEPT.iter().any(|marker| accept.contains(marker))
}

fn is_binary_url(url: &Url) -> bool {
    let path = url.path().to_lowercase();
    let name = path.rsplit('/').next().unwrap_or("");
    match name.rfind('.') {
        Some(index) => BINARY_EXTENSIONS.contains(&&name[index..]),
        None => false,
    }
}
