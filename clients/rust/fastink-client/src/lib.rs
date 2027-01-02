//! Client for the local FastInk render service (`fastink-engine`).
//!
//! One `render(url)` call posts the URL to the running service and turns the
//! returned aria snapshot into Markdown. The client never starts a browser:
//! the service owns the engine, the session and the identity.

pub mod http;
pub mod markdown;

use std::time::Duration;

pub const DEFAULT_ENDPOINT: &str = "http://127.0.0.1:8793";
pub const DEFAULT_TIMEOUT_SECONDS: f64 = 90.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Endpoint(String),
    Io(String),
    Protocol(String),
    Http { status: u16, body: String },
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Endpoint(message) => write!(formatter, "bad endpoint: {message}"),
            Error::Io(message) => write!(formatter, "{message}"),
            Error::Protocol(message) => write!(formatter, "{message}"),
            Error::Http { status, body } => write!(formatter, "service returned {status}: {body}"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug, Clone)]
pub struct Page {
    pub url: String,
    pub status: u16,
    pub markdown: String,
    pub snapshot: String,
    pub backend_used: Option<String>,
    pub session_id: Option<String>,
    pub identity_hash: Option<String>,
    pub policy: Option<String>,
    pub challenge_detected: bool,
    pub error: Option<String>,
    pub json: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct Request<'a> {
    pub url: &'a str,
    pub policy: Option<&'a str>,
    pub seed: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct Client {
    endpoint: String,
    host: String,
    port: u16,
    timeout: Duration,
    policy: Option<String>,
    seed: Option<u64>,
}

impl Client {
    pub fn new(endpoint: &str) -> Result<Self, Error> {
        let trimmed = endpoint.trim().trim_end_matches('/');
        let rest = if let Some(rest) = trimmed.strip_prefix("http://") {
            rest
        } else if trimmed.starts_with("https://") {
            return Err(Error::Endpoint(
                "https endpoints are not supported by this client; use http://127.0.0.1:<port>"
                    .into(),
            ));
        } else {
            trimmed
        };
        let (host, port) = match rest.rsplit_once(':') {
            Some((host, port)) => {
                let port = port
                    .parse::<u16>()
                    .map_err(|_| Error::Endpoint(format!("bad port in {endpoint:?}")))?;
                (host.to_owned(), port)
            }
            None => (rest.to_owned(), 80),
        };
        if host.is_empty() {
            return Err(Error::Endpoint(format!("no host in {endpoint:?}")));
        }
        if rest.contains('/') {
            return Err(Error::Endpoint(format!(
                "endpoint must be scheme://host:port without a path, got {endpoint:?}"
            )));
        }
        Ok(Self {
            endpoint: format!("http://{host}:{port}"),
            host,
            port,
            timeout: Duration::from_secs_f64(DEFAULT_TIMEOUT_SECONDS),
            policy: None,
            seed: None,
        })
    }

    pub fn from_env() -> Result<Self, Error> {
        let endpoint = std::env::var("FASTINK_ENDPOINT").unwrap_or_else(|_| DEFAULT_ENDPOINT.into());
        Self::new(&endpoint)
    }

    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub fn timeout_seconds(&self) -> f64 {
        self.timeout.as_secs_f64()
    }

    pub fn policy(&self) -> Option<&str> {
        self.policy.as_deref()
    }

    pub fn seed(&self) -> Option<u64> {
        self.seed
    }

    pub fn with_timeout_seconds(mut self, seconds: f64) -> Result<Self, Error> {
        if !(seconds.is_finite() && seconds > 0.0) {
            return Err(Error::Endpoint(format!("bad timeout {seconds}")));
        }
        self.timeout = Duration::from_secs_f64(seconds);
        Ok(self)
    }

    pub fn with_policy(mut self, policy: &str) -> Result<Self, Error> {
        if policy != "economy" && policy != "stealth" {
            return Err(Error::Endpoint(format!(
                "unknown policy {policy:?}: expected economy or stealth"
            )));
        }
        self.policy = Some(policy.to_owned());
        Ok(self)
    }

    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = Some(seed);
        self
    }

    pub fn render(&self, url: &str) -> Result<Page, Error> {
        self.render_with(Request {
            url,
            policy: self.policy.as_deref(),
            seed: self.seed,
        })
    }

    pub fn render_with(&self, request: Request<'_>) -> Result<Page, Error> {
        let target = request.url.trim();
        if target.is_empty() {
            return Err(Error::Endpoint("url is empty".into()));
        }
        let mut path = format!("/render?url={}", percent_encode(target));
        if let Some(policy) = request.policy {
            path.push_str(&format!("&policy={}", percent_encode(policy)));
        }
        if let Some(seed) = request.seed {
            path.push_str(&format!("&seed={seed}"));
        }
        let response = http::get(&self.host, self.port, &path, self.timeout)?;
        let text = String::from_utf8_lossy(&response.body).into_owned();
        let json: serde_json::Value = serde_json::from_str(&text).map_err(|error| {
            if response.status == 200 {
                Error::Protocol(format!("service returned non-JSON body: {error}"))
            } else {
                Error::Http {
                    status: response.status,
                    body: text.chars().take(400).collect(),
                }
            }
        })?;
        if response.status != 200 {
            let message = json
                .get("error")
                .and_then(|value| value.as_str())
                .unwrap_or_default()
                .to_owned();
            return Err(Error::Http {
                status: response.status,
                body: if message.is_empty() {
                    text.chars().take(400).collect()
                } else {
                    message
                },
            });
        }
        let string = |key: &str| {
            json.get(key)
                .and_then(|value| value.as_str())
                .map(str::to_owned)
        };
        let snapshot = string("snapshot").unwrap_or_default();
        let markdown = markdown::snapshot_to_markdown(&snapshot);
        Ok(Page {
            url: target.to_owned(),
            status: response.status,
            markdown,
            snapshot,
            backend_used: string("backend_used"),
            session_id: string("session_id"),
            identity_hash: string("identity_hash"),
            policy: string("policy"),
            challenge_detected: json
                .get("challenge_detected")
                .and_then(|value| value.as_bool())
                .unwrap_or(false),
            error: string("error"),
            json,
        })
    }
}

pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_loopback_endpoints() {
        let client = Client::new("http://127.0.0.1:8793/").unwrap();
        assert_eq!(client.host, "127.0.0.1");
        assert_eq!(client.port, 8793);
        assert_eq!(client.endpoint(), "http://127.0.0.1:8793");
        assert_eq!(Client::new("127.0.0.1:9000").unwrap().port, 9000);
    }

    #[test]
    fn rejects_https_and_paths() {
        assert!(matches!(Client::new("https://example.com"), Err(Error::Endpoint(_))));
        assert!(matches!(Client::new("http://127.0.0.1:8793/render"), Err(Error::Endpoint(_))));
    }

    #[test]
    fn validates_policy_and_seed() {
        let client = Client::new("http://127.0.0.1:8793").unwrap();
        assert!(client.with_policy("stealth").is_ok());
        assert!(client.with_policy("chromium").is_err());
        assert_eq!(client.with_seed(7).seed(), Some(7));
    }

    #[test]
    fn encodes_query_values() {
        assert_eq!(
            percent_encode("https://example.com/?a=1&b=é"),
            "https%3A%2F%2Fexample.com%2F%3Fa%3D1%26b%3D%C3%A9"
        );
    }
}
