//! Failure classification shared by the BrowserPage HTTP/MCP/CLI surface and
//! the worker: one stable set of error kinds on top of the existing `reason`
//! strings, so callers can branch on the cause without parsing text.

use serde::{Deserialize, Serialize};

/// Stable error classes for a failed page action. Missing and Stale keep the
/// names the locator failure kinds already use so existing callers work.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FailureClass {
    DnsError,
    ConnectionRefused,
    TlsError,
    TimeoutError,
    TooManyRedirects,
    HttpError,
    Crashed,
    Missing,
    Stale,
    BlockedBySSRF,
    Other,
}

impl FailureClass {
    pub fn as_str(&self) -> &'static str {
        match self {
            FailureClass::DnsError => "DnsError",
            FailureClass::ConnectionRefused => "ConnectionRefused",
            FailureClass::TlsError => "TlsError",
            FailureClass::TimeoutError => "TimeoutError",
            FailureClass::TooManyRedirects => "TooManyRedirects",
            FailureClass::HttpError => "HttpError",
            FailureClass::Crashed => "Crashed",
            FailureClass::Missing => "Missing",
            FailureClass::Stale => "Stale",
            FailureClass::BlockedBySSRF => "BlockedBySSRF",
            FailureClass::Other => "Other",
        }
    }

    pub fn from_name(name: &str) -> Option<FailureClass> {
        let trimmed = name.trim();
        let (head, _) = trimmed.split_once(':').unwrap_or((trimmed, ""));
        match head {
            "DnsError" => Some(FailureClass::DnsError),
            "ConnectionRefused" => Some(FailureClass::ConnectionRefused),
            "TlsError" => Some(FailureClass::TlsError),
            "Timeout" | "TimeoutError" => Some(FailureClass::TimeoutError),
            "TooManyRedirects" => Some(FailureClass::TooManyRedirects),
            "HttpError" => Some(FailureClass::HttpError),
            "Crashed" => Some(FailureClass::Crashed),
            "Missing" => Some(FailureClass::Missing),
            "Stale" => Some(FailureClass::Stale),
            "BlockedBySSRF" => Some(FailureClass::BlockedBySSRF),
            "Error" | "Other" => Some(FailureClass::Other),
            _ => None,
        }
    }
}

/// Structured failure carried on `ActionResult.error` (additive: the existing
/// `ok` / `reason` / `data` fields are unchanged).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActionFailure {
    pub kind: FailureClass,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
}

impl ActionFailure {
    pub fn new(kind: FailureClass) -> Self {
        Self { kind, status: None }
    }

    pub fn with_status(kind: FailureClass, status: Option<u16>) -> Self {
        Self { kind, status }
    }
}

/// Pull the HTTP status out of an engine error such as
/// `net::ERR_HTTP_RESPONSE_CODE_FAILURE: HTTP 429 with an empty body for ...`
/// or a plain `HTTP 502`.
pub fn parse_http_status(text: &str) -> Option<u16> {
    let upper = text.to_ascii_uppercase();
    let upper = upper.as_str();
    let mut best: Option<u16> = None;
    let bytes = upper.as_bytes();
    let mut index = 0;
    while index + 4 <= bytes.len() {
        if &bytes[index..index + 4] == b"HTTP" {
            let mut cursor = index + 4;
            if cursor < bytes.len() && bytes[cursor] == b'/' {
                cursor += 1;
                while cursor < bytes.len()
                    && (bytes[cursor].is_ascii_digit() || bytes[cursor] == b'.')
                {
                    cursor += 1;
                }
            }
            while cursor < bytes.len() && bytes[cursor] == b' ' {
                cursor += 1;
            }
            let start = cursor;
            while cursor < bytes.len() && bytes[cursor].is_ascii_digit() {
                cursor += 1;
            }
            if cursor > start {
                if let Ok(code) = upper[start..cursor].parse::<u16>() {
                    if (100..=599).contains(&code) {
                        best = Some(code);
                    }
                }
            }
        }
        index += 1;
    }
    best
}

/// Classify a network / transport error message (engine error text, CDP
/// error, client error) into one of the network failure classes.
pub fn classify_network(text: &str) -> ActionFailure {
    if let Some(kind) = FailureClass::from_name(text.trim()) {
        if kind == FailureClass::HttpError {
            return ActionFailure::with_status(kind, parse_http_status(text));
        }
        return ActionFailure::new(kind);
    }
    let lower = text.to_ascii_lowercase();
    let contains = |needles: &[&str]| needles.iter().any(|needle| lower.contains(needle));

    if contains(&["too many redirects", "too_many_redirects", "max_redirects"]) {
        return ActionFailure::new(FailureClass::TooManyRedirects);
    }
    if contains(&[
        "timed out",
        "timeout",
        "err_timed_out",
        "deadline has elapsed",
        "deadline exceeded",
    ]) {
        return ActionFailure::new(FailureClass::TimeoutError);
    }
    if lower.contains("err_http_response_code_failure") || lower.starts_with("http error") {
        return ActionFailure::with_status(FailureClass::HttpError, parse_http_status(text));
    }
    if contains(&[
        "err_cert",
        "certificate",
        "cert verify",
        "invalid peer",
        "self-signed",
        "self signed",
        "unknown issuer",
        "tls handshake",
        "tls error",
        "ssl error",
        "ssl handshake",
        "handshake failure",
        "webpki",
    ]) {
        return ActionFailure::new(FailureClass::TlsError);
    }
    if contains(&[
        "err_name_not_resolved",
        "dns error",
        "dns ",
        "failed to lookup",
        "lookup address",
        "name or service not known",
        "nodename nor servname",
        "no such host",
        "temporary failure in name resolution",
        "resolve host",
        "could not resolve",
    ]) {
        return ActionFailure::new(FailureClass::DnsError);
    }
    if contains(&[
        "err_connection_refused",
        "connection refused",
        "econnrefused",
        "connection reset",
        "err_connection_reset",
        "err_connection_closed",
        "err_connection_aborted",
        "affected connection",
        "broken pipe",
        "connect error",
    ]) {
        return ActionFailure::new(FailureClass::ConnectionRefused);
    }
    if contains(&[
        "cdp connection closed",
        "target closed",
        "session closed",
        "browser has disconnected",
        "engine exited",
        "process exited",
        "worker crashed",
        "crashed",
        "browser slot failed",
        "new page failed",
    ]) {
        return ActionFailure::new(FailureClass::Crashed);
    }
    if contains(&[
        "blockedbysrf",
        "ssrf",
        "access to private/internal",
        "is not allowed",
    ]) {
        return ActionFailure::new(FailureClass::BlockedBySSRF);
    }
    ActionFailure::new(FailureClass::Other)
}

/// Classify an action failure from its `reason` text. Existing Missing / Stale
/// reasons map onto their classes; everything else goes through the network
/// classifier and falls back to Other.
pub fn classify_reason(reason: &str) -> ActionFailure {
    let lower = reason.to_ascii_lowercase();
    if lower.contains("stale") {
        return ActionFailure::new(FailureClass::Stale);
    }
    if lower.contains("matched no element")
        || lower.contains("does not exist on the page")
        || lower.contains("element not found")
        || lower.contains("no element")
        || lower.contains("is not fillable")
        || lower.contains("is missing")
    {
        return ActionFailure::new(FailureClass::Missing);
    }
    classify_network(reason)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_classes_are_separated() {
        assert_eq!(
            classify_network("net::ERR_NAME_NOT_RESOLVED").kind,
            FailureClass::DnsError
        );
        assert_eq!(
            classify_network("dns error: failed to lookup address information").kind,
            FailureClass::DnsError
        );
        assert_eq!(
            classify_network("net::ERR_CONNECTION_REFUSED").kind,
            FailureClass::ConnectionRefused
        );
        assert_eq!(
            classify_network("tcp connect error: Connection refused (os error 111)").kind,
            FailureClass::ConnectionRefused
        );
        assert_eq!(
            classify_network("invalid peer certificate: UnknownIssuer").kind,
            FailureClass::TlsError
        );
        assert_eq!(
            classify_network("certificate verify failed: self-signed certificate").kind,
            FailureClass::TlsError
        );
        assert_eq!(
            classify_network("CDP call timed out: Page.navigate").kind,
            FailureClass::TimeoutError
        );
        assert_eq!(
            classify_network("too many redirects").kind,
            FailureClass::TooManyRedirects
        );
        assert_eq!(
            classify_network("CDP connection closed").kind,
            FailureClass::Crashed
        );
        assert_eq!(
            classify_network("Request blocked: Access to private/internal IP address").kind,
            FailureClass::BlockedBySSRF
        );
        assert_eq!(classify_network("something else").kind, FailureClass::Other);
    }

    #[test]
    fn http_error_carries_status() {
        let failure = classify_network(
            "Network error: net::ERR_HTTP_RESPONSE_CODE_FAILURE: HTTP 429 with an empty body for http://127.0.0.1:1/blocked",
        );
        assert_eq!(failure.kind, FailureClass::HttpError);
        assert_eq!(failure.status, Some(429));
        assert_eq!(
            classify_network("HTTP 502 bad gateway").kind,
            FailureClass::Other
        );
        assert_eq!(parse_http_status("HTTP/1.1 503"), Some(503));
        assert_eq!(parse_http_status("no code here"), None);
    }

    #[test]
    fn existing_missing_and_stale_reasons_stay_compatible() {
        let stale = classify_reason("ref `e1` is stale: element was removed; take a new snapshot");
        assert_eq!(stale.kind, FailureClass::Stale);
        let missing = classify_reason("selector `#nope` matched no element");
        assert_eq!(missing.kind, FailureClass::Missing);
        let missing_ref = classify_reason("ref `e9` does not exist on the page");
        assert_eq!(missing_ref.kind, FailureClass::Missing);
        let timeout = classify_reason("action timed out after 45s");
        assert_eq!(timeout.kind, FailureClass::TimeoutError);
        let other = classify_reason("session `p-1` not found");
        assert_eq!(other.kind, FailureClass::Other);
    }
}
