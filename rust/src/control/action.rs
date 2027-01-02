//! BrowserPage control layer: the shared vocabulary between the HTTP/MCP
//! surface, the service and the browser worker. Every action is expressed as
//! a `PageRequest`, answered with `ActionResult`, and verified against the
//! `StateDigest` before and after the action ran on the real page.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Three locator channels: a CSS selector, an aria ref from `refs()` (e1..eN)
/// or an explicit viewport coordinate.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Locator {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    #[serde(default, rename = "ref", skip_serializing_if = "Option::is_none")]
    pub ref_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LocatorKind {
    Selector(String),
    Ref(String),
    Coordinates { x: f64, y: f64 },
}

impl Locator {
    /// Exactly one channel must be populated; mixed or empty locators fail
    /// instead of silently guessing a target.
    pub fn kind(&self) -> Result<LocatorKind, String> {
        let selector = self
            .selector
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let ref_id = self
            .ref_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let coordinates = self.x.is_some() || self.y.is_some();
        let channels = usize::from(selector.is_some())
            + usize::from(ref_id.is_some())
            + usize::from(coordinates);
        if channels != 1 {
            return Err("locator needs exactly one of selector, ref or x/y".into());
        }
        if let Some(selector) = selector {
            return Ok(LocatorKind::Selector(selector.to_string()));
        }
        if let Some(ref_id) = ref_id {
            let valid = ref_id.strip_prefix('e').is_some_and(|rest| {
                !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())
            });
            if !valid {
                return Err(format!("invalid ref `{ref_id}`: expected e1..eN"));
            }
            return Ok(LocatorKind::Ref(ref_id.to_string()));
        }
        match (self.x, self.y) {
            (Some(x), Some(y)) if x.is_finite() && y.is_finite() => {
                Ok(LocatorKind::Coordinates { x, y })
            }
            _ => Err("coordinate locator needs both finite x and y".into()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// A located element: which channel resolved it and where it sits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ElementRef {
    pub kind: String,
    pub target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rect: Option<Rect>,
}

impl ElementRef {
    pub fn selector(selector: &str, rect: Rect) -> Self {
        Self {
            kind: "selector".into(),
            target: selector.into(),
            rect: Some(rect),
        }
    }

    pub fn reference(ref_id: &str, rect: Rect) -> Self {
        Self {
            kind: "ref".into(),
            target: ref_id.into(),
            rect: Some(rect),
        }
    }

    pub fn coordinates(x: f64, y: f64) -> Self {
        Self {
            kind: "coordinates".into(),
            target: format!("{x},{y}"),
            rect: Some(Rect {
                x,
                y,
                width: 0.0,
                height: 0.0,
            }),
        }
    }
}

/// Full page observation: the state a caller reasons about after each step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PageSnapshot {
    pub state_id: String,
    pub url: String,
    pub title: String,
    pub ready_state: String,
    pub aria: String,
    pub refs: Value,
    pub dom_hash: String,
    pub visible_text_len: usize,
}

/// Cheap state fingerprint captured before/after every action.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StateDigest {
    pub url: String,
    pub title: String,
    pub ready_state: String,
    pub dom_hash: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StateChange {
    pub changed: bool,
    pub url_changed: bool,
    pub dom_changed: bool,
    pub title_changed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<StateDigest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<StateDigest>,
}

impl StateChange {
    pub fn between(before: Option<StateDigest>, after: Option<StateDigest>) -> Self {
        let (url_changed, dom_changed, title_changed) = match (&before, &after) {
            (Some(before), Some(after)) => (
                before.url != after.url,
                before.dom_hash != after.dom_hash,
                before.title != after.title,
            ),
            _ => (false, false, false),
        };
        Self {
            changed: url_changed || dom_changed || title_changed,
            url_changed,
            dom_changed,
            title_changed,
            before,
            after,
        }
    }
}

/// Final error class of a page action. Only `TimeoutError` and `Crashed`
/// (the connection dropped or the worker/engine died) are retryable; `Missing`,
/// `Stale` and `Failure` are semantic 4xx-style failures that must not be retried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorKind {
    TimeoutError,
    Missing,
    Stale,
    Crashed,
    Failure,
}

impl ErrorKind {
    pub fn classify(reason: &str) -> Self {
        let lower = reason.to_ascii_lowercase();
        if lower.contains("timeouterror")
            || lower.contains("timed out")
            || lower.contains("timeout")
        {
            return ErrorKind::TimeoutError;
        }
        if lower.contains("stale") {
            return ErrorKind::Stale;
        }
        if lower.contains("crashed")
            || lower.contains("cdp connection closed")
            || lower.contains("worker died")
        {
            return ErrorKind::Crashed;
        }
        if lower.contains("matched no element")
            || lower.contains("does not exist")
            || lower.contains("element not found")
            || lower.contains("no element")
            || lower.contains("not found")
        {
            return ErrorKind::Missing;
        }
        ErrorKind::Failure
    }

    /// Only transport-level failures are worth retrying; a missing element or
    /// a stale ref will fail again identically.
    pub fn retryable(self) -> bool {
        matches!(self, ErrorKind::TimeoutError | ErrorKind::Crashed)
    }
}

/// Optional session state restored after a page is rebuilt under its old
/// session id: cookie pairs (`"name=value"`) and localStorage entries.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PageRestore {
    #[serde(default)]
    pub cookies: Vec<String>,
    #[serde(default)]
    pub local_storage: std::collections::BTreeMap<String, String>,
}

/// Options for rebuilding a crashed page session in place.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RecoverOptions {
    /// Explicit URL to reopen; the service falls back to the last URL it saw.
    #[serde(default)]
    pub url: Option<String>,
    /// Reopen the last known URL after the page/context is rebuilt.
    #[serde(default = "default_true")]
    pub reopen: bool,
    #[serde(default)]
    pub restore: Option<PageRestore>,
}

pub fn default_true() -> bool {
    true
}

fn default_attempts() -> u32 {
    1
}

/// The single reply shape of every control action. `ok == false` always
/// carries a non-empty `reason`; success is never reported for a failed step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActionResult {
    pub ok: bool,
    pub action: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_change: Option<StateChange>,
    #[serde(default)]
    pub data: Value,
    /// Final error class; absent on success.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_kind: Option<ErrorKind>,
    /// How many attempts the action took (1 = no retry).
    #[serde(default = "default_attempts")]
    pub attempts: u32,
}

impl ActionResult {
    pub fn success(action: &str) -> Self {
        Self {
            ok: true,
            action: action.into(),
            reason: None,
            session_id: None,
            state_change: None,
            data: Value::Null,
            error_kind: None,
            attempts: 1,
        }
    }

    pub fn failure(action: &str, reason: impl Into<String>) -> Self {
        let reason = reason.into();
        let reason = if reason.is_empty() {
            "action failed".to_string()
        } else {
            reason
        };
        let error_kind = Some(ErrorKind::classify(&reason));
        Self {
            ok: false,
            action: action.into(),
            reason: Some(reason),
            session_id: None,
            state_change: None,
            data: Value::Null,
            error_kind,
            attempts: 1,
        }
    }

    pub fn with_session(mut self, session_id: &str) -> Self {
        if !session_id.is_empty() {
            self.session_id = Some(session_id.into());
        }
        self
    }

    pub fn with_state(mut self, change: StateChange) -> Self {
        self.state_change = Some(change);
        self
    }

    pub fn with_data(mut self, data: Value) -> Self {
        self.data = data;
        self
    }

    pub fn with_error_kind(mut self, kind: ErrorKind) -> Self {
        self.error_kind = Some(kind);
        self
    }

    pub fn with_attempts(mut self, attempts: u32) -> Self {
        self.attempts = attempts.max(1);
        self
    }

    pub fn and_then_data<F: FnOnce(&mut Self)>(mut self, apply: F) -> Self {
        apply(&mut self);
        self
    }
}

/// Wire request for one browser page operation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum PageRequest {
    Open,
    Navigate {
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        timeout_ms: Option<u64>,
    },
    Snapshot,
    Click {
        locator: Locator,
    },
    Fill {
        locator: Locator,
        text: String,
    },
    TypeText {
        text: String,
    },
    PressKey {
        key: String,
    },
    Scroll {
        #[serde(default)]
        delta_px: i64,
    },
    Screenshot {
        #[serde(default)]
        full_page: bool,
    },
    Close,
    /// Rebuild a crashed page/context under the same session id, optionally
    /// reopening a URL and restoring cookie/localStorage state.
    Recover {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        url: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore: Option<PageRestore>,
    },
}

impl PageRequest {
    pub fn action_name(&self) -> &'static str {
        match self {
            PageRequest::Open => "open",
            PageRequest::Navigate { .. } => "navigate",
            PageRequest::Snapshot => "snapshot",
            PageRequest::Click { .. } => "click",
            PageRequest::Fill { .. } => "fill",
            PageRequest::TypeText { .. } => "type_text",
            PageRequest::PressKey { .. } => "press_key",
            PageRequest::Scroll { .. } => "scroll",
            PageRequest::Screenshot { .. } => "screenshot",
            PageRequest::Close => "close",
            PageRequest::Recover { .. } => "recover",
        }
    }
}

/// BrowserPage is the control contract the HTTP/MCP surface talks to. The
/// service implements it on top of the real CDP worker; failures come back as
/// `ok == false` with the concrete reason instead of a faked success.
#[allow(async_fn_in_trait)]
pub trait BrowserPage: Send + Sync {
    async fn open(&self) -> ActionResult;
    async fn navigate(&self, session: &str, url: &str) -> ActionResult;
    async fn snapshot(&self, session: &str) -> ActionResult;
    async fn click(&self, session: &str, locator: &Locator) -> ActionResult;
    async fn fill(&self, session: &str, locator: &Locator, text: &str) -> ActionResult;
    async fn type_text(&self, session: &str, text: &str) -> ActionResult;
    async fn press_key(&self, session: &str, key: &str) -> ActionResult;
    async fn scroll(&self, session: &str, delta_px: i64) -> ActionResult;
    async fn screenshot(&self, session: &str, full_page: bool) -> ActionResult;
    async fn close(&self, session: &str) -> ActionResult;
    async fn recover(&self, session: &str, options: RecoverOptions) -> ActionResult;
}

/// Decode a worker/service reply into an ActionResult; a non-200 reply or a
/// malformed body becomes a failure instead of a silent success.
pub fn decode_reply(action: &str, status: u16, body: Value) -> ActionResult {
    if status != 200 {
        let reason = body
            .get("reason")
            .and_then(Value::as_str)
            .or_else(|| body.get("error").and_then(Value::as_str))
            .map(str::to_string)
            .unwrap_or_else(|| format!("worker returned HTTP {status}"));
        return ActionResult::failure(action, reason);
    }
    match serde_json::from_value::<ActionResult>(body) {
        Ok(result) => result,
        Err(error) => ActionResult::failure(action, format!("malformed action reply: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn locator_accepts_each_single_channel() {
        let css = Locator {
            selector: Some("#submit".into()),
            ..Locator::default()
        };
        assert_eq!(css.kind().unwrap(), LocatorKind::Selector("#submit".into()));

        let reference = Locator {
            ref_id: Some("e3".into()),
            ..Locator::default()
        };
        assert_eq!(reference.kind().unwrap(), LocatorKind::Ref("e3".into()));

        let point = Locator {
            x: Some(12.0),
            y: Some(34.0),
            ..Locator::default()
        };
        assert_eq!(
            point.kind().unwrap(),
            LocatorKind::Coordinates { x: 12.0, y: 34.0 }
        );
    }

    #[test]
    fn locator_rejects_missing_mixed_and_bad_channels() {
        assert!(Locator::default().kind().is_err());
        let mixed = Locator {
            selector: Some("#a".into()),
            x: Some(1.0),
            y: Some(2.0),
            ..Locator::default()
        };
        assert!(mixed.kind().is_err());
        let bad_ref = Locator {
            ref_id: Some("ref-1".into()),
            ..Locator::default()
        };
        assert!(bad_ref.kind().is_err());
        let half_point = Locator {
            x: Some(1.0),
            ..Locator::default()
        };
        assert!(half_point.kind().is_err());
    }

    #[test]
    fn locator_deserializes_ref_alias() {
        let locator: Locator = serde_json::from_value(json!({"ref": "e7"})).unwrap();
        assert_eq!(locator.kind().unwrap(), LocatorKind::Ref("e7".into()));
    }

    #[test]
    fn page_request_round_trips_on_the_wire() {
        let request = PageRequest::Fill {
            locator: Locator {
                selector: Some("#name".into()),
                ..Locator::default()
            },
            text: "hello".into(),
        };
        let wire = serde_json::to_value(&request).unwrap();
        assert_eq!(wire["op"], "fill");
        assert_eq!(wire["locator"]["selector"], "#name");
        assert_eq!(
            serde_json::from_value::<PageRequest>(wire).unwrap(),
            request
        );
        assert_eq!(
            serde_json::from_value::<PageRequest>(json!({"op": "open"})).unwrap(),
            PageRequest::Open
        );
        assert_eq!(
            serde_json::from_value::<PageRequest>(json!({"op": "scroll", "delta_px": 600}))
                .unwrap()
                .action_name(),
            "scroll"
        );
    }

    #[test]
    fn state_change_flags_each_dimension() {
        let before = StateDigest {
            url: "http://a/".into(),
            title: "A".into(),
            ready_state: "complete".into(),
            dom_hash: "1".into(),
        };
        let after = StateDigest {
            url: "http://a/next".into(),
            title: "A".into(),
            ready_state: "complete".into(),
            dom_hash: "2".into(),
        };
        let change = StateChange::between(Some(before), Some(after));
        assert!(change.changed);
        assert!(change.url_changed);
        assert!(change.dom_changed);
        assert!(!change.title_changed);
        assert!(!StateChange::between(None, None).changed);
    }

    #[test]
    fn error_kind_classifies_transport_and_semantic_failures() {
        assert_eq!(
            ErrorKind::classify("navigation failed: Failure(\"TimeoutError\")"),
            ErrorKind::TimeoutError
        );
        assert_eq!(
            ErrorKind::classify("action timed out after 45s"),
            ErrorKind::TimeoutError
        );
        assert_eq!(
            ErrorKind::classify("selector `#x` matched no element"),
            ErrorKind::Missing
        );
        assert_eq!(
            ErrorKind::classify("ref `e3` is stale: element was removed; take a new snapshot"),
            ErrorKind::Stale
        );
        assert_eq!(ErrorKind::classify("WorkerCrashed"), ErrorKind::Crashed);
        assert_eq!(
            ErrorKind::classify("CDP connection closed"),
            ErrorKind::Crashed
        );
        assert_eq!(
            ErrorKind::classify("click events were not dispatched"),
            ErrorKind::Failure
        );
        assert!(ErrorKind::TimeoutError.retryable());
        assert!(ErrorKind::Crashed.retryable());
        assert!(!ErrorKind::Missing.retryable());
        assert!(!ErrorKind::Stale.retryable());
        assert!(!ErrorKind::Failure.retryable());
    }

    #[test]
    fn failure_carries_error_kind_and_attempts() {
        let failure = ActionResult::failure("click", "selector `#nope` matched no element");
        assert_eq!(failure.error_kind, Some(ErrorKind::Missing));
        assert_eq!(failure.attempts, 1);
        let ok = ActionResult::success("click");
        assert_eq!(ok.error_kind, None);
        assert_eq!(ok.attempts, 1);
        let wire = serde_json::to_value(ActionResult::success("click")).unwrap();
        assert_eq!(wire["attempts"], 1);
        assert!(wire.get("error_kind").is_none());
    }

    #[test]
    fn recover_request_round_trips_on_the_wire() {
        let wire = json!({
            "op": "recover",
            "url": "http://a/",
            "restore": {"cookies": ["a=b"], "local_storage": {"k": "v"}}
        });
        let request: PageRequest = serde_json::from_value(wire).unwrap();
        assert_eq!(request.action_name(), "recover");
        match request {
            PageRequest::Recover { url, restore } => {
                assert_eq!(url.as_deref(), Some("http://a/"));
                let restore = restore.expect("restore");
                assert_eq!(restore.cookies, vec!["a=b".to_string()]);
                assert_eq!(
                    restore.local_storage.get("k").map(String::as_str),
                    Some("v")
                );
            }
            other => panic!("unexpected request: {other:?}"),
        }
        assert_eq!(
            serde_json::from_value::<PageRequest>(json!({"op": "recover"}))
                .unwrap()
                .action_name(),
            "recover"
        );
    }

    #[test]
    fn decode_reply_never_turns_errors_into_success() {
        let failed = decode_reply("click", 502, json!({"error": "RuntimeError"}));
        assert!(!failed.ok);
        assert_eq!(failed.reason.as_deref(), Some("RuntimeError"));
        let malformed = decode_reply("click", 200, json!({"unexpected": true}));
        assert!(!malformed.ok);
        assert!(malformed.reason.unwrap().contains("malformed"));
        let ok = decode_reply(
            "click",
            200,
            serde_json::to_value(ActionResult::success("click")).unwrap(),
        );
        assert!(ok.ok);
    }
}
