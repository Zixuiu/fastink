//! The eight core traits of the FastInk browser layer.
//!
//! They are async contracts over the shared types in [`crate::types`]. A live
//! CDP-backed implementation, a static HTML implementation and test doubles
//! can all satisfy the same surface.

#![allow(async_fn_in_trait)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::DomError;
use crate::types::{DomElement, LocatorQuery, PageState, Rect};

/// Owns the browser process: navigation entry point and shutdown.
pub trait BrowserBackend: Send + Sync {
    /// Open a page at `url` and return its state.
    async fn navigate(&self, url: &str) -> Result<PageState, DomError>;

    /// Tear the backend down.
    async fn shutdown(&self) -> Result<(), DomError>;
}

/// Drives one page inside a running backend.
pub trait PageController: Send + Sync {
    /// Navigate the controlled page to `url`.
    async fn goto(&self, url: &str) -> Result<PageState, DomError>;

    /// Evaluate a script in the page and return its JSON value.
    async fn evaluate(&self, script: &str) -> Result<Value, DomError>;

    /// Read the current page state.
    async fn state(&self) -> Result<PageState, DomError>;
}

/// Resolves [`LocatorQuery`] values against a document or live page.
pub trait ElementLocator: Send + Sync {
    /// Return every element matching `query`, in document order.
    async fn locate(&self, query: &LocatorQuery) -> Result<Vec<DomElement>, DomError>;

    /// Return the first element matching `query` or [`DomError::ElementNotFound`].
    async fn locate_one(&self, query: &LocatorQuery) -> Result<DomElement, DomError> {
        self.locate(query)
            .await?
            .into_iter()
            .next()
            .ok_or(DomError::ElementNotFound)
    }

    /// Return the layout box of the first element matching `selector`.
    async fn bounding_box(&self, selector: &str) -> Result<Rect, DomError> {
        let element = self
            .locate_one(&LocatorQuery::BoxModel {
                selector: selector.to_owned(),
            })
            .await?;
        element
            .rect
            .filter(|rect| !rect.is_empty())
            .ok_or_else(|| DomError::Unsupported("element has no layout box".into()))
    }
}

/// Performs input actions against the page.
pub trait ActionExecutor: Send + Sync {
    /// Click the first element matching `query`.
    async fn click(&self, query: &LocatorQuery) -> Result<DomElement, DomError>;

    /// Focus the first element matching `query` and type `text` into it.
    async fn type_text(&self, query: &LocatorQuery, text: &str) -> Result<DomElement, DomError>;

    /// Scroll the page by a viewport delta in CSS pixels.
    async fn scroll_by(&self, delta_x: f64, delta_y: f64) -> Result<(), DomError>;
}

/// Observes page state and waits for conditions on it.
pub trait StateObserver: Send + Sync {
    /// Current page state.
    async fn observe(&self) -> Result<PageState, DomError>;

    /// Wait until `query` matches at least one element, up to `timeout_ms`.
    async fn wait_for(&self, query: &LocatorQuery, timeout_ms: u64)
        -> Result<DomElement, DomError>;
}

/// State an action is expected to leave behind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Expectation {
    ElementPresent { query: LocatorQuery },
    ElementAbsent { query: LocatorQuery },
    TextContains { query: LocatorQuery, text: String },
    UrlContains { text: String },
    TitleContains { text: String },
}

/// Outcome of checking one [`Expectation`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VerificationResult {
    pub satisfied: bool,
    pub detail: String,
}

/// Checks whether an action produced the expected page state.
pub trait ActionVerifier: Send + Sync {
    async fn verify(&self, expectation: &Expectation) -> Result<VerificationResult, DomError>;
}

/// A saved browser session (cookies, identity, storage).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SessionRecord {
    pub key: String,
    #[serde(default)]
    pub cookies: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<String, String>,
}

/// Persists session records by key.
pub trait SessionStore: Send + Sync {
    async fn load(&self, key: &str) -> Result<Option<SessionRecord>, DomError>;
    async fn save(&self, record: &SessionRecord) -> Result<(), DomError>;
    async fn remove(&self, key: &str) -> Result<bool, DomError>;
}

/// A unit of browser work handed to the scheduler.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskSpec {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub priority: i8,
    #[serde(default)]
    pub timeout_ms: u64,
}

/// Scheduler lifecycle state of a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Queued,
    Running,
    Done,
    Failed,
    Cancelled,
}

/// Scheduler view of one task.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskStatus {
    pub id: String,
    pub state: TaskState,
    #[serde(default)]
    pub detail: String,
}

/// Accepts browser work and reports on it.
pub trait TaskScheduler: Send + Sync {
    async fn submit(&self, spec: TaskSpec) -> Result<String, DomError>;
    async fn cancel(&self, id: &str) -> Result<bool, DomError>;
    async fn status(&self, id: &str) -> Result<TaskStatus, DomError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::StaticDom;

    async fn locate(dom: &StaticDom) -> Result<DomElement, DomError> {
        dom.locate_one(&LocatorQuery::css("h1")).await
    }

    #[test]
    fn locator_satisfies_shared_trait_surface() {
        let dom = StaticDom::parse("<html><body><h1>Hi</h1></body></html>");
        let element = tokio_block(locate(&dom)).unwrap();
        assert_eq!(element.tag, "h1");
        assert_eq!(element.text, "Hi");
        let missing = tokio_block(dom.locate_one(&LocatorQuery::css("h2")));
        assert_eq!(missing, Err(DomError::ElementNotFound));
    }

    #[test]
    fn expectation_round_trips() {
        let expectation = Expectation::ElementPresent {
            query: LocatorQuery::css("#go"),
        };
        let encoded = serde_json::to_string(&expectation).unwrap();
        let decoded: Expectation = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, expectation);
    }

    /// Minimal executor for the async `ElementLocator` methods in unit tests.
    fn tokio_block<F: std::future::Future>(future: F) -> F::Output {
        use std::task::{Context, Poll};
        use std::thread;
        struct NoopWaker;
        impl std::task::Wake for NoopWaker {
            fn wake(self: std::sync::Arc<Self>) {}
        }
        let waker = std::task::Waker::from(std::sync::Arc::new(NoopWaker));
        let mut context = Context::from_waker(&waker);
        let mut future = std::pin::pin!(future);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(value) => return value,
                Poll::Pending => thread::yield_now(),
            }
        }
    }
}
