//! BrowserPage control layer: the shared vocabulary between the HTTP/MCP
//! surface, the service and the browser worker. Every action is expressed as
//! a `PageRequest`, answered with `ActionResult`, and verified against the
//! `StateDigest` before and after the action ran on the real page.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::errors::{classify_reason, ActionFailure, FailureClass};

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ActionFailure>,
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
            error: None,
        }
    }

    pub fn failure(action: &str, reason: impl Into<String>) -> Self {
        let reason = reason.into();
        Self {
            ok: false,
            action: action.into(),
            reason: Some(if reason.is_empty() {
                "action failed".into()
            } else {
                reason
            }),
            session_id: None,
            state_change: None,
            data: Value::Null,
            error: None,
        }
    }

    pub fn with_failure(mut self, failure: ActionFailure) -> Self {
        self.error = Some(failure);
        self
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

    pub fn and_then_data<F: FnOnce(&mut Self)>(mut self, apply: F) -> Self {
        apply(&mut self);
        self
    }
}

/// One cookie to store in the session's jar. Either `domain` or `url`
/// anchors the cookie; the rest is optional and mirrors the CDP fields.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CookieSpec {
    pub name: String,
    #[serde(default)]
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<f64>,
    #[serde(default, alias = "httpOnly")]
    pub http_only: bool,
    #[serde(default)]
    pub secure: bool,
    #[serde(default, alias = "sameSite", skip_serializing_if = "Option::is_none")]
    pub same_site: Option<String>,
}

fn unsafe_cookie_text(text: &str) -> bool {
    text.bytes()
        .any(|byte| byte == b'\r' || byte == b'\n' || byte == 0)
}

impl CookieSpec {
    /// Rejects values that could forge a Cookie/Set-Cookie header or point at
    /// a non-http target before anything reaches CDP.
    pub fn validate(&self) -> Result<(), String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("cookie needs a non-empty `name`".into());
        }
        if name.len() > 256 || self.value.len() > 4096 {
            return Err("cookie name or value is too long".into());
        }
        if unsafe_cookie_text(name) || unsafe_cookie_text(&self.value) {
            return Err("cookie name/value must not contain control characters".into());
        }
        if name.contains('=') || name.contains(';') {
            return Err("cookie name must not contain `=` or `;`".into());
        }
        let domain_given = self
            .domain
            .as_deref()
            .is_some_and(|domain| !domain.trim().is_empty());
        let url_given = self
            .url
            .as_deref()
            .is_some_and(|url| !url.trim().is_empty());
        if !domain_given && !url_given {
            return Err("cookie needs a `domain` or `url`".into());
        }
        if let Some(domain) = &self.domain {
            if domain
                .bytes()
                .any(|byte| byte.is_ascii_whitespace() || byte == b'/')
            {
                return Err("cookie `domain` is invalid".into());
            }
        }
        if let Some(url) = &self.url {
            match url::Url::parse(url) {
                Ok(parsed) if matches!(parsed.scheme(), "http" | "https") => {}
                _ => return Err("cookie `url` must be an http or https URL".into()),
            }
        }
        if let Some(path) = &self.path {
            if !path.is_empty() && (!path.starts_with('/') || unsafe_cookie_text(path)) {
                return Err("cookie `path` must start with `/`".into());
            }
        }
        if let Some(expires) = self.expires {
            if !expires.is_finite() || expires < 0.0 {
                return Err("cookie `expires` must be a non-negative unix timestamp".into());
            }
        }
        if let Some(same_site) = &self.same_site {
            if !matches!(
                same_site.to_ascii_lowercase().as_str(),
                "lax" | "strict" | "none"
            ) {
                return Err("cookie `same_site` must be Lax, Strict or None".into());
            }
        }
        Ok(())
    }

    pub fn normalized_same_site(&self) -> Option<&'static str> {
        self.same_site
            .as_deref()
            .map(|same_site| match same_site.to_ascii_lowercase().as_str() {
                "strict" => "Strict",
                "none" => "None",
                _ => "Lax",
            })
    }
}

/// Cookie jar action on one page session's isolated jar.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum CookieRequest {
    Get,
    Set {
        #[serde(flatten)]
        cookie: CookieSpec,
    },
    Clear,
}

/// Login-state action: serialise cookies + localStorage to the server-side
/// state directory (`OBSCURA_STATE_DIR`), restore them, or drop a saved state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum StateAction {
    Save { name: String },
    Load { name: String },
    Clear { name: String },
}

/// Options for one navigation: redirect budget and per-navigation timeout.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NavigateOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_redirects: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
}

/// Verdict or read-only listing for recorded JavaScript dialogs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DialogAction {
    Accept,
    Dismiss,
    List,
}

/// `dialog` request: apply a verdict to the latest dialog, switch the
/// automatic policy, or list what was recorded without changing anything.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DialogRequest {
    #[serde(default)]
    pub action: Option<DialogAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_accept: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_text: Option<String>,
}

/// Wire request for one browser page operation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum PageRequest {
    Open,
    Navigate {
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_redirects: Option<usize>,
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
    Cookies {
        #[serde(flatten)]
        request: CookieRequest,
    },
    State {
        #[serde(flatten)]
        action: StateAction,
    },
    Dialog {
        #[serde(flatten)]
        request: DialogRequest,
    },
    Close,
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
            PageRequest::Cookies { .. } => "cookies",
            PageRequest::State { .. } => "state",
            PageRequest::Dialog { .. } => "dialog",
            PageRequest::Close => "close",
        }
    }
}

/// BrowserPage is the control contract the HTTP/MCP surface talks to. The
/// service implements it on top of the real CDP worker; failures come back as
/// `ok == false` with the concrete reason instead of a faked success.
#[allow(async_fn_in_trait)]
pub trait BrowserPage: Send + Sync {
    async fn open(&self) -> ActionResult;
    async fn navigate(&self, session: &str, url: &str, options: &NavigateOptions) -> ActionResult;
    async fn snapshot(&self, session: &str) -> ActionResult;
    async fn click(&self, session: &str, locator: &Locator) -> ActionResult;
    async fn fill(&self, session: &str, locator: &Locator, text: &str) -> ActionResult;
    async fn type_text(&self, session: &str, text: &str) -> ActionResult;
    async fn press_key(&self, session: &str, key: &str) -> ActionResult;
    async fn scroll(&self, session: &str, delta_px: i64) -> ActionResult;
    async fn screenshot(&self, session: &str, full_page: bool) -> ActionResult;
    async fn close(&self, session: &str) -> ActionResult;
    async fn cookies(&self, session: &str, request: &CookieRequest) -> ActionResult {
        let _ = (session, request);
        ActionResult::failure("cookies", "cookie management unsupported by this engine")
    }
    async fn state(&self, session: &str, action: &StateAction) -> ActionResult {
        let _ = (session, action);
        ActionResult::failure(
            "state",
            "session state persistence unsupported by this engine",
        )
    }
    async fn dialog(&self, session: &str, request: &DialogRequest) -> ActionResult {
        let _ = (session, request);
        ActionResult::failure("dialog", "dialog handling unsupported by this engine")
    }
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
        return ActionResult::failure(action, reason.clone())
            .with_failure(classify_reason(&reason));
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
    fn cookie_requests_round_trip_on_the_wire() {
        let get = PageRequest::Cookies {
            request: CookieRequest::Get,
        };
        let wire = serde_json::to_value(&get).unwrap();
        assert_eq!(wire["op"], "cookies");
        assert_eq!(wire["action"], "get");
        assert_eq!(serde_json::from_value::<PageRequest>(wire).unwrap(), get);

        let set = serde_json::from_value::<PageRequest>(json!({
            "op": "cookies",
            "action": "set",
            "name": "session",
            "value": "abc",
            "domain": "127.0.0.1",
            "path": "/",
            "httpOnly": true,
            "secure": false,
            "sameSite": "Lax",
            "expires": 1_900_000_000.0
        }))
        .unwrap();
        match &set {
            PageRequest::Cookies {
                request: CookieRequest::Set { cookie },
            } => {
                assert_eq!(cookie.name, "session");
                assert_eq!(cookie.value, "abc");
                assert_eq!(cookie.domain.as_deref(), Some("127.0.0.1"));
                assert!(cookie.http_only);
                assert_eq!(cookie.same_site.as_deref(), Some("Lax"));
                assert_eq!(cookie.expires, Some(1_900_000_000.0));
            }
            other => panic!("unexpected request: {other:?}"),
        }
        let serialized = serde_json::to_value(&set).unwrap();
        assert_eq!(serialized["action"], "set");
        assert_eq!(serialized["name"], "session");
        assert_eq!(serialized["http_only"], true);
        assert_eq!(
            serde_json::from_value::<PageRequest>(serialized).unwrap(),
            set
        );

        let clear = serde_json::from_value::<PageRequest>(json!({
            "op": "cookies",
            "action": "clear"
        }))
        .unwrap();
        assert_eq!(
            clear,
            PageRequest::Cookies {
                request: CookieRequest::Clear
            }
        );
    }

    #[test]
    fn state_requests_round_trip_on_the_wire() {
        for (wire, expected) in [
            (
                json!({"op": "state", "action": "save", "name": "alice"}),
                PageRequest::State {
                    action: StateAction::Save {
                        name: "alice".into(),
                    },
                },
            ),
            (
                json!({"op": "state", "action": "load", "name": "alice"}),
                PageRequest::State {
                    action: StateAction::Load {
                        name: "alice".into(),
                    },
                },
            ),
            (
                json!({"op": "state", "action": "clear", "name": "alice"}),
                PageRequest::State {
                    action: StateAction::Clear {
                        name: "alice".into(),
                    },
                },
            ),
        ] {
            let parsed = serde_json::from_value::<PageRequest>(wire.clone()).unwrap();
            assert_eq!(parsed, expected);
            assert_eq!(serde_json::to_value(&parsed).unwrap(), wire);
        }
        assert_eq!(
            PageRequest::State {
                action: StateAction::Save {
                    name: "alice".into()
                }
            }
            .action_name(),
            "state"
        );
    }

    #[test]
    fn cookie_spec_validation_rejects_bad_fields() {
        let ok = CookieSpec {
            name: "session".into(),
            value: "abc".into(),
            domain: Some("127.0.0.1".into()),
            path: Some("/".into()),
            same_site: Some("lax".into()),
            ..CookieSpec::default()
        };
        assert!(ok.validate().is_ok());
        assert_eq!(ok.normalized_same_site(), Some("Lax"));

        let mut missing_target = ok.clone();
        missing_target.domain = None;
        assert!(missing_target.validate().is_err());

        let mut injected = ok.clone();
        injected.value = "abc\r\nSet-Cookie: evil=1".into();
        assert!(injected.validate().is_err());

        let mut bad_name = ok.clone();
        bad_name.name = "a=b".into();
        assert!(bad_name.validate().is_err());

        let mut bad_path = ok.clone();
        bad_path.path = Some("relative".into());
        assert!(bad_path.validate().is_err());

        let mut bad_site = ok.clone();
        bad_site.same_site = Some("Whenever".into());
        assert!(bad_site.validate().is_err());

        let mut bad_url = ok.clone();
        bad_url.domain = None;
        bad_url.url = Some("file:///etc/passwd".into());
        assert!(bad_url.validate().is_err());

        let mut negative_expiry = ok;
        negative_expiry.expires = Some(-5.0);
        assert!(negative_expiry.validate().is_err());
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

    #[test]
    fn decode_reply_classifies_worker_failures() {
        let redirect = decode_reply(
            "navigate",
            422,
            json!({"error": "TooManyRedirects: more than 10 redirects"}),
        );
        assert_eq!(redirect.error.unwrap().kind, FailureClass::TooManyRedirects);
        let refused = decode_reply("navigate", 502, json!({"error": "ConnectionRefused"}));
        assert_eq!(refused.error.unwrap().kind, FailureClass::ConnectionRefused);
    }

    #[test]
    fn navigate_options_and_dialog_requests_round_trip() {
        let navigate: PageRequest = serde_json::from_value(json!({
            "op": "navigate",
            "url": "http://example.test/",
            "max_redirects": 3,
            "timeout_ms": 500
        }))
        .unwrap();
        assert_eq!(navigate.action_name(), "navigate");
        match navigate {
            PageRequest::Navigate {
                url,
                max_redirects,
                timeout_ms,
            } => {
                assert_eq!(url, "http://example.test/");
                assert_eq!(max_redirects, Some(3));
                assert_eq!(timeout_ms, Some(500));
            }
            other => panic!("unexpected request: {other:?}"),
        }
        let legacy: PageRequest =
            serde_json::from_value(json!({"op": "navigate", "url": "http://example.test/"}))
                .unwrap();
        match legacy {
            PageRequest::Navigate {
                max_redirects,
                timeout_ms,
                ..
            } => {
                assert_eq!(max_redirects, None);
                assert_eq!(timeout_ms, None);
            }
            other => panic!("unexpected request: {other:?}"),
        }

        let dialog: PageRequest = serde_json::from_value(json!({
            "op": "dialog",
            "action": "dismiss",
            "auto_accept": false,
            "prompt_text": "hello"
        }))
        .unwrap();
        assert_eq!(dialog.action_name(), "dialog");
        match dialog {
            PageRequest::Dialog { request } => {
                assert_eq!(request.action, Some(DialogAction::Dismiss));
                assert_eq!(request.auto_accept, Some(false));
                assert_eq!(request.prompt_text.as_deref(), Some("hello"));
            }
            other => panic!("unexpected request: {other:?}"),
        }
        let listing: DialogRequest = serde_json::from_value(json!({"session_id": "p-1"})).unwrap();
        assert_eq!(listing.action, None);
    }
}
