//! Agent configuration and secret resolution.
//!
//! Provider endpoints, model ids and secret references live in a JSON file
//! (or an in-memory struct); the API key itself is only ever read from an
//! environment variable or a secret file. The resolved key never implements
//! `Display` and is redacted in `Debug` so it cannot leak into logs.

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

const DEFAULT_MAX_STEPS: usize = 24;
const DEFAULT_MAX_REPLANS: usize = 4;
const DEFAULT_TOOL_ATTEMPTS: usize = 3;
const DEFAULT_TAKEOVER_TIMEOUT_SECONDS: u64 = 300;
const DEFAULT_REQUEST_TIMEOUT_SECONDS: u64 = 90;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderKind {
    #[serde(
        rename = "openai_compatible",
        alias = "openai",
        alias = "openai-compatible",
        alias = "openai_compat"
    )]
    OpenAiCompatible,
    #[serde(rename = "anthropic", alias = "claude", alias = "anthropic_messages")]
    Anthropic,
}

impl ProviderKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderKind::OpenAiCompatible => "openai_compatible",
            ProviderKind::Anthropic => "anthropic",
        }
    }
}

/// Where the API key comes from. Inline keys are intentionally impossible:
/// deserialization rejects an `api_key` field so a key can never be committed
/// in a config file or pasted into source.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ProviderConfig {
    pub kind: ProviderKind,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub api_key_env: Option<String>,
    #[serde(default)]
    pub api_key_file: Option<PathBuf>,
    #[serde(default)]
    pub anthropic_version: Option<String>,
}

impl ProviderConfig {
    pub fn validate(&self) -> Result<(), String> {
        let url = reqwest::Url::parse(&self.base_url)
            .map_err(|_| "provider.base_url must be a valid http(s) URL".to_string())?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err("provider.base_url must use http or https".into());
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err("provider.base_url must not embed credentials".into());
        }
        if self.model.trim().is_empty() {
            return Err("provider.model must not be empty".into());
        }
        match (&self.api_key_env, &self.api_key_file) {
            (None, None) => {
                return Err(
                    "provider needs api_key_env or api_key_file; inline keys are not supported"
                        .into(),
                )
            }
            (Some(name), _) if name.trim().is_empty() => {
                return Err("provider.api_key_env must not be empty".into())
            }
            (_, Some(path)) if path.as_os_str().is_empty() => {
                return Err("provider.api_key_file must not be empty".into())
            }
            _ => {}
        }
        Ok(())
    }

    /// Resolve the secret from the configured file or environment variable.
    pub fn resolve_api_key(&self) -> Result<ApiKey, String> {
        self.validate()?;
        let raw = if let Some(path) = &self.api_key_file {
            std::fs::read_to_string(path)
                .map_err(|error| format!("cannot read provider.api_key_file: {error}"))?
        } else if let Some(name) = &self.api_key_env {
            std::env::var(name).map_err(|_| format!("environment variable {name} is not set"))?
        } else {
            unreachable!("validated above")
        };
        ApiKey::new(raw.trim())
    }
}

/// A secret value that is redacted in `Debug` and has no `Display`.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl ApiKey {
    pub fn new(value: impl Into<String>) -> Result<Self, String> {
        let value = value.into();
        if value.is_empty() {
            return Err("resolved API key is empty".into());
        }
        if value.chars().any(|character| character.is_whitespace()) {
            return Err("resolved API key contains whitespace".into());
        }
        Ok(Self(value))
    }

    pub(crate) fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ApiKey(<redacted>)")
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AgentConfig {
    pub provider: ProviderConfig,
    #[serde(default = "default_max_steps")]
    pub max_steps: usize,
    #[serde(default = "default_max_replans")]
    pub max_replans: usize,
    #[serde(default = "default_tool_attempts")]
    pub tool_attempts: usize,
    #[serde(default = "default_takeover_timeout_seconds")]
    pub takeover_timeout_seconds: u64,
    #[serde(default = "default_request_timeout_seconds")]
    pub request_timeout_seconds: u64,
    #[serde(default)]
    pub temperature: Option<f32>,
    #[serde(default)]
    pub max_tokens: Option<u32>,
    #[serde(default)]
    pub system_prompt: Option<String>,
}

fn default_max_steps() -> usize {
    DEFAULT_MAX_STEPS
}

fn default_max_replans() -> usize {
    DEFAULT_MAX_REPLANS
}

fn default_tool_attempts() -> usize {
    DEFAULT_TOOL_ATTEMPTS
}

fn default_takeover_timeout_seconds() -> u64 {
    DEFAULT_TAKEOVER_TIMEOUT_SECONDS
}

fn default_request_timeout_seconds() -> u64 {
    DEFAULT_REQUEST_TIMEOUT_SECONDS
}

impl AgentConfig {
    pub fn validate(&self) -> Result<(), String> {
        self.provider.validate()?;
        if self.max_steps == 0 || self.max_steps > 200 {
            return Err("max_steps must be between 1 and 200".into());
        }
        if self.max_replans > 50 {
            return Err("max_replans must be at most 50".into());
        }
        if self.tool_attempts == 0 || self.tool_attempts > 10 {
            return Err("tool_attempts must be between 1 and 10".into());
        }
        if self.request_timeout_seconds == 0 || self.request_timeout_seconds > 600 {
            return Err("request_timeout_seconds must be between 1 and 600".into());
        }
        Ok(())
    }

    pub fn request_timeout(&self) -> Duration {
        Duration::from_secs(self.request_timeout_seconds.max(1))
    }

    pub fn takeover_timeout(&self) -> Duration {
        Duration::from_secs(self.takeover_timeout_seconds)
    }

    pub fn parse(input: &str) -> Result<Self, String> {
        let config: AgentConfig = serde_json::from_str(input)
            .map_err(|error| format!("invalid agent config: {error}"))?;
        config.validate()?;
        Ok(config)
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read agent config {}: {error}", path.display()))?;
        Self::parse(&raw)
    }
}
