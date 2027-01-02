//! BrowserPage control layer: the shared vocabulary between the HTTP/MCP
//! surface, the service and the browser worker. Every action is expressed as
//! a `PageRequest`, answered with `ActionResult`, and verified against the
//! `StateDigest` before and after the action ran on the real page.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Multi-channel locator. Every configured channel is tried in the fixed
/// priority order ElementRef → CSS → Role/Text → XPath → coordinates; the
/// first channel that matches wins. Existing single-channel calls
/// (`selector`, `ref`, `x`/`y`) keep working unchanged.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Locator {
    #[serde(default, alias = "css", skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    #[serde(
        default,
        rename = "ref",
        alias = "element_ref",
        skip_serializing_if = "Option::is_none"
    )]
    pub ref_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exact: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xpath: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ambiguity: Option<browser_core::AmbiguityPolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
}

impl Locator {
    /// Flat payload keys that belong to a locator. `text` is shared with the
    /// fill value, so `fill` excludes it when reading a flat payload.
    pub fn has_flat_fields(payload: &Value, include_text: bool) -> bool {
        [
            "selector",
            "css",
            "ref",
            "element_ref",
            "role",
            "name",
            "exact",
            "tag",
            "xpath",
            "x",
            "y",
            "ambiguity",
            "timeout_ms",
        ]
        .iter()
        .any(|key| payload.get(*key).is_some())
            || (include_text && payload.get("text").is_some())
    }

    fn trimmed(value: &Option<String>) -> Option<&str> {
        value.as_deref().map(str::trim).filter(|s| !s.is_empty())
    }

    /// Validate the locator and translate it into the shared `TargetQuery`
    /// priority chain. At least one channel is required; coordinates need
    /// both finite x and y; refs keep the e1..eN snapshot format.
    pub fn target_query(&self) -> Result<browser_core::TargetQuery, String> {
        let selector = Self::trimmed(&self.selector);
        let ref_id = Self::trimmed(&self.ref_id);
        let role = Self::trimmed(&self.role);
        let text = Self::trimmed(&self.text);
        let xpath = Self::trimmed(&self.xpath);
        let point = self.x.is_some() || self.y.is_some();
        let channels = usize::from(selector.is_some())
            + usize::from(ref_id.is_some())
            + usize::from(role.is_some())
            + usize::from(text.is_some())
            + usize::from(xpath.is_some())
            + usize::from(point);
        if channels == 0 {
            return Err(
                "locator needs at least one of selector, ref, role, text, xpath or x/y".into(),
            );
        }
        let mut target = browser_core::TargetQuery::default();
        if let Some(ref_id) = ref_id {
            let valid = ref_id.strip_prefix('e').is_some_and(|rest| {
                !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())
            });
            if !valid {
                return Err(format!("invalid ref `{ref_id}`: expected e1..eN"));
            }
            target.element_ref = Some(ref_id.to_string());
        }
        if let Some(selector) = selector {
            target.css = Some(selector.to_string());
        }
        if let Some(role) = role {
            target.role = Some(browser_core::RoleQuery {
                role: role.to_string(),
                name: Self::trimmed(&self.name).map(str::to_string),
                exact: self.exact.unwrap_or(false),
            });
        }
        if let Some(text) = text {
            target.text = Some(browser_core::TextQuery {
                text: text.to_string(),
                exact: self.exact.unwrap_or(false),
                tag: Self::trimmed(&self.tag).map(str::to_string),
            });
        }
        if let Some(xpath) = xpath {
            target.xpath = Some(xpath.to_string());
        }
        if point {
            match (self.x, self.y) {
                (Some(x), Some(y)) if x.is_finite() && y.is_finite() => {
                    target.point = Some(browser_core::PointQuery { x, y });
                }
                _ => return Err("coordinate locator needs both finite x and y".into()),
            }
        }
        if let Some(ambiguity) = self.ambiguity {
            target.ambiguity = ambiguity;
        }
        target.timeout_ms = self.timeout_ms.unwrap_or(0);
        Ok(target)
    }

    pub fn validate(&self) -> Result<(), String> {
        self.target_query().map(|_| ())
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

    pub fn located(kind: &str, target: &str, rect: Option<Rect>) -> Self {
        Self {
            kind: kind.into(),
            target: target.into(),
            rect,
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
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_change: Option<StateChange>,
    #[serde(default)]
    pub data: Value,
}

impl ActionResult {
    pub fn success(action: &str) -> Self {
        Self {
            ok: true,
            action: action.into(),
            kind: None,
            reason: None,
            session_id: None,
            state_change: None,
            data: Value::Null,
        }
    }

    pub fn failure(action: &str, reason: impl Into<String>) -> Self {
        let reason = reason.into();
        Self {
            ok: false,
            action: action.into(),
            kind: None,
            reason: Some(if reason.is_empty() {
                "action failed".into()
            } else {
                reason
            }),
            session_id: None,
            state_change: None,
            data: Value::Null,
        }
    }

    pub fn failure_kind(action: &str, kind: impl Into<String>, reason: impl Into<String>) -> Self {
        let mut result = Self::failure(action, reason);
        result.kind = Some(kind.into());
        result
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

/// Wire request for one browser page operation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum PageRequest {
    Open,
    Navigate {
        url: String,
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
        assert_eq!(css.target_query().unwrap().css.as_deref(), Some("#submit"));

        let reference = Locator {
            ref_id: Some("e3".into()),
            ..Locator::default()
        };
        assert_eq!(
            reference.target_query().unwrap().element_ref.as_deref(),
            Some("e3")
        );

        let point = Locator {
            x: Some(12.0),
            y: Some(34.0),
            ..Locator::default()
        };
        let target = point.target_query().unwrap();
        assert_eq!(
            target.point.as_ref().map(|p| (p.x, p.y)),
            Some((12.0, 34.0))
        );

        let role = Locator {
            role: Some("button".into()),
            name: Some("Submit".into()),
            ..Locator::default()
        };
        let target = role.target_query().unwrap();
        assert_eq!(target.role.unwrap().name.as_deref(), Some("Submit"));

        let xpath = Locator {
            xpath: Some("//li".into()),
            ..Locator::default()
        };
        assert_eq!(xpath.target_query().unwrap().xpath.as_deref(), Some("//li"));
    }

    #[test]
    fn locator_accepts_multiple_channels_for_the_priority_chain() {
        let mixed = Locator {
            selector: Some("#a".into()),
            ref_id: Some("e1".into()),
            x: Some(1.0),
            y: Some(2.0),
            ..Locator::default()
        };
        let target = mixed.target_query().unwrap();
        let kinds: Vec<&str> = target
            .channels()
            .iter()
            .map(|(kind, _)| kind.as_str())
            .collect();
        assert_eq!(kinds, ["element_ref", "css", "point"]);
    }

    #[test]
    fn locator_rejects_missing_and_malformed_channels() {
        assert!(Locator::default().target_query().is_err());
        let bad_ref = Locator {
            ref_id: Some("ref-1".into()),
            ..Locator::default()
        };
        assert!(bad_ref.target_query().is_err());
        let half_point = Locator {
            x: Some(1.0),
            ..Locator::default()
        };
        assert!(half_point.target_query().is_err());
    }

    #[test]
    fn locator_deserializes_ref_alias_and_flat_aliases() {
        let locator: Locator = serde_json::from_value(json!({"ref": "e7"})).unwrap();
        assert_eq!(
            locator.target_query().unwrap().element_ref.as_deref(),
            Some("e7")
        );
        let aliases: Locator =
            serde_json::from_value(json!({"css": "#a", "element_ref": "e2"})).unwrap();
        assert_eq!(aliases.selector.as_deref(), Some("#a"));
        assert_eq!(aliases.ref_id.as_deref(), Some("e2"));
    }

    #[test]
    fn flat_fields_are_detected_without_stealing_fill_text() {
        let payload = json!({"session_id": "p-1", "text": "hello"});
        assert!(!Locator::has_flat_fields(&payload, false));
        assert!(Locator::has_flat_fields(&payload, true));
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
