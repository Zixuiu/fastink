//! The browser boundary. The agent runtime only ever calls this trait, so the
//! browser core (worker, CDP, engine) stays on the other side of the seam and
//! tests can plug in a deterministic in-memory implementation.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::browser::BoxFuture;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PageState {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub ready: bool,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub refs: BTreeMap<String, String>,
}

impl PageState {
    pub fn summary(&self) -> String {
        let text: String = self.text.chars().take(2000).collect();
        let mut out = format!(
            "url: {}\ntitle: {}\nready: {}\ntext:\n{}",
            self.url, self.title, self.ready, text
        );
        if !self.refs.is_empty() {
            out.push_str("\nrefs:");
            for (reference, description) in &self.refs {
                out.push_str(&format!("\n- {reference}: {description}"));
            }
        }
        out
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Screenshot {
    pub mime: String,
    pub data_base64: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Locator {
    Css { selector: String },
    Ref { reference: String },
    Text { text: String },
    Role { role: String, name: Option<String> },
}

impl Locator {
    pub fn key(&self) -> String {
        match self {
            Locator::Css { selector } => format!("css:{selector}"),
            Locator::Ref { reference } => format!("ref:{reference}"),
            Locator::Text { text } => format!("text:{text}"),
            Locator::Role { role, name } => {
                format!("role:{role}:{}", name.as_deref().unwrap_or(""))
            }
        }
    }
}

impl std::fmt::Display for Locator {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.key())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Located {
    pub locator: Locator,
    pub tag: String,
    pub text: String,
    pub visible: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WaitCondition {
    Text { text: String },
    Selector { selector: String },
    UrlContains { fragment: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrowserErrorKind {
    NotFound,
    NotInteractable,
    Timeout,
    Navigation,
    Unsupported,
    Backend,
}

impl BrowserErrorKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            BrowserErrorKind::NotFound => "not_found",
            BrowserErrorKind::NotInteractable => "not_interactable",
            BrowserErrorKind::Timeout => "timeout",
            BrowserErrorKind::Navigation => "navigation",
            BrowserErrorKind::Unsupported => "unsupported",
            BrowserErrorKind::Backend => "backend",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BrowserError {
    pub kind: BrowserErrorKind,
    pub message: String,
}

impl BrowserError {
    pub fn new(kind: BrowserErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(BrowserErrorKind::NotFound, message)
    }

    pub fn not_interactable(message: impl Into<String>) -> Self {
        Self::new(BrowserErrorKind::NotInteractable, message)
    }

    pub fn timeout(message: impl Into<String>) -> Self {
        Self::new(BrowserErrorKind::Timeout, message)
    }

    pub fn navigation(message: impl Into<String>) -> Self {
        Self::new(BrowserErrorKind::Navigation, message)
    }

    pub fn unsupported(message: impl Into<String>) -> Self {
        Self::new(BrowserErrorKind::Unsupported, message)
    }

    pub fn backend(message: impl Into<String>) -> Self {
        Self::new(BrowserErrorKind::Backend, message)
    }
}

impl std::fmt::Display for BrowserError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.kind.as_str(), self.message)
    }
}

impl std::error::Error for BrowserError {}

pub trait BrowserPort: Send + Sync {
    fn open_url<'a>(&'a self, url: &'a str) -> BoxFuture<'a, Result<PageState, BrowserError>>;

    fn observe<'a>(&'a self) -> BoxFuture<'a, Result<PageState, BrowserError>>;

    fn locate<'a>(&'a self, locator: &'a Locator) -> BoxFuture<'a, Result<Located, BrowserError>>;

    fn click<'a>(&'a self, locator: &'a Locator) -> BoxFuture<'a, Result<(), BrowserError>>;

    fn type_text<'a>(
        &'a self,
        locator: &'a Locator,
        text: &'a str,
    ) -> BoxFuture<'a, Result<(), BrowserError>>;

    fn submit<'a>(&'a self, locator: &'a Locator) -> BoxFuture<'a, Result<(), BrowserError>>;

    fn scroll<'a>(&'a self, delta_px: i64) -> BoxFuture<'a, Result<PageState, BrowserError>>;

    fn screenshot<'a>(&'a self) -> BoxFuture<'a, Result<Screenshot, BrowserError>>;

    fn wait_for<'a>(
        &'a self,
        condition: &'a WaitCondition,
        timeout_ms: u64,
    ) -> BoxFuture<'a, Result<PageState, BrowserError>>;
}

impl<T: BrowserPort + ?Sized> BrowserPort for std::sync::Arc<T> {
    fn open_url<'a>(&'a self, url: &'a str) -> BoxFuture<'a, Result<PageState, BrowserError>> {
        (**self).open_url(url)
    }

    fn observe<'a>(&'a self) -> BoxFuture<'a, Result<PageState, BrowserError>> {
        (**self).observe()
    }

    fn locate<'a>(&'a self, locator: &'a Locator) -> BoxFuture<'a, Result<Located, BrowserError>> {
        (**self).locate(locator)
    }

    fn click<'a>(&'a self, locator: &'a Locator) -> BoxFuture<'a, Result<(), BrowserError>> {
        (**self).click(locator)
    }

    fn type_text<'a>(
        &'a self,
        locator: &'a Locator,
        text: &'a str,
    ) -> BoxFuture<'a, Result<(), BrowserError>> {
        (**self).type_text(locator, text)
    }

    fn submit<'a>(&'a self, locator: &'a Locator) -> BoxFuture<'a, Result<(), BrowserError>> {
        (**self).submit(locator)
    }

    fn scroll<'a>(&'a self, delta_px: i64) -> BoxFuture<'a, Result<PageState, BrowserError>> {
        (**self).scroll(delta_px)
    }

    fn screenshot<'a>(&'a self) -> BoxFuture<'a, Result<Screenshot, BrowserError>> {
        (**self).screenshot()
    }

    fn wait_for<'a>(
        &'a self,
        condition: &'a WaitCondition,
        timeout_ms: u64,
    ) -> BoxFuture<'a, Result<PageState, BrowserError>> {
        (**self).wait_for(condition, timeout_ms)
    }
}
