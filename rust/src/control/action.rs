//! BrowserPage control layer: the shared vocabulary between the HTTP/MCP
//! surface, the service and the browser worker. Every action is expressed as
//! a `PageRequest`, answered with `ActionResult`, and verified against the
//! `StateDigest` before and after the action ran on the real page.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::wait::WaitCondition;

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

/// One rendered list item found in the live DOM (covers virtual lists,
/// where only the visible window of items exists in the document).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SnapshotItem {
    pub index: i64,
    pub tag: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub text: String,
    pub visible: bool,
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
    /// Rendered list items from the largest list container on the page; a
    /// virtual list reports exactly the window it has mounted right now.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<SnapshotItem>,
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
    pub kind: Option<String>,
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
            kind: None,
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
            kind: None,
            reason: Some(reason),
            session_id: None,
            state_change: None,
            data: Value::Null,
            error_kind,
            attempts: 1,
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

/// Options for the `scroll` action: wheel delta, element-into-view or a
/// lazy-load scroll-to-bottom loop (bounded by steps and total timeout).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ScrollOptions {
    #[serde(default)]
    pub delta_px: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locator: Option<Locator>,
    #[serde(default)]
    pub to_bottom: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_steps: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<String>,
}

impl ScrollOptions {
    pub fn wheel(delta_px: i64) -> Self {
        Self {
            delta_px,
            ..Self::default()
        }
    }

    /// Exactly one scroll mode must be requested.
    pub fn mode(&self) -> Result<ScrollMode, String> {
        let has_locator = self.locator.is_some();
        if let Some(locator) = &self.locator {
            locator.validate()?;
        }
        let modes = usize::from(self.delta_px != 0)
            + usize::from(has_locator)
            + usize::from(self.to_bottom);
        if modes != 1 {
            return Err("scroll needs exactly one of `delta_px`, `locator` or `to_bottom`".into());
        }
        if self.delta_px != 0 {
            return Ok(ScrollMode::Wheel);
        }
        if has_locator {
            return Ok(ScrollMode::IntoView);
        }
        Ok(ScrollMode::ToBottom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollMode {
    Wheel,
    IntoView,
    ToBottom,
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locator: Option<Locator>,
        #[serde(default)]
        to_bottom: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_steps: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        timeout_ms: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        block: Option<String>,
    },
    Wait {
        condition: WaitCondition,
        #[serde(default)]
        timeout_ms: Option<u64>,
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
    Upload {
        locator: Locator,
        files: Vec<String>,
    },
    Download {
        locator: Locator,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        save_dir: Option<String>,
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
            PageRequest::Wait { .. } => "wait",
            PageRequest::Screenshot { .. } => "screenshot",
            PageRequest::Cookies { .. } => "cookies",
            PageRequest::State { .. } => "state",
            PageRequest::Upload { .. } => "upload",
            PageRequest::Download { .. } => "download",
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
    async fn scroll_with(&self, session: &str, options: &ScrollOptions) -> ActionResult {
        let _ = (session, options);
        ActionResult::failure("scroll", "extended scroll unsupported by this engine")
    }
    async fn wait(
        &self,
        session: &str,
        condition: &WaitCondition,
        timeout_ms: u64,
    ) -> ActionResult {
        let _ = (session, condition, timeout_ms);
        ActionResult::failure("wait", "wait_for unsupported by this engine")
    }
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
    async fn upload(&self, session: &str, locator: &Locator, files: &[String]) -> ActionResult {
        let _ = (session, locator, files);
        ActionResult::failure("upload", "file upload unsupported by this engine")
    }
    async fn download(
        &self,
        session: &str,
        locator: &Locator,
        save_dir: Option<&str>,
    ) -> ActionResult {
        let _ = (session, locator, save_dir);
        ActionResult::failure("download", "file download unsupported by this engine")
    }
    async fn recover(&self, session: &str, options: RecoverOptions) -> ActionResult {
        let _ = (session, options);
        ActionResult::failure("recover", "page recovery unsupported by this engine")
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
    fn scroll_options_pick_exactly_one_mode() {
        assert_eq!(ScrollOptions::wheel(600).mode().unwrap(), ScrollMode::Wheel);
        let into = ScrollOptions {
            locator: Some(Locator {
                selector: Some("#row".into()),
                ..Locator::default()
            }),
            block: Some("center".into()),
            ..ScrollOptions::default()
        };
        assert_eq!(into.mode().unwrap(), ScrollMode::IntoView);
        let bottom = ScrollOptions {
            to_bottom: true,
            max_steps: Some(5),
            timeout_ms: Some(4000),
            ..ScrollOptions::default()
        };
        assert_eq!(bottom.mode().unwrap(), ScrollMode::ToBottom);
        assert!(ScrollOptions::default().mode().is_err());
        let both = ScrollOptions {
            delta_px: 200,
            to_bottom: true,
            ..ScrollOptions::default()
        };
        assert!(both.mode().is_err());
        let bad_locator = ScrollOptions {
            locator: Some(Locator::default()),
            ..ScrollOptions::default()
        };
        assert!(bad_locator.mode().is_err());
    }

    #[test]
    fn wait_request_round_trips_on_the_wire() {
        let wire = json!({
            "op": "wait",
            "condition": {"kind": "selector", "selector": "#done", "state": "absent"},
            "timeout_ms": 1500
        });
        let parsed: PageRequest = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(parsed.action_name(), "wait");
        assert_eq!(serde_json::to_value(&parsed).unwrap(), wire);
        let scroll: PageRequest = serde_json::from_value(json!({
            "op": "scroll",
            "to_bottom": true,
            "max_steps": 4
        }))
        .unwrap();
        assert_eq!(scroll.action_name(), "scroll");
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
