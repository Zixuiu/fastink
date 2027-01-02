//! Unified element locator chain.
//!
//! One target may carry several locator channels; they are tried in the
//! fixed priority order
//! **ElementRef → CSS → Role/Text → XPath → coordinates** so the most
//! specific and most stable handle wins:
//!
//! 1. `ElementRef` issued by a snapshot on this page. A stale ref fails
//!    loudly ([`DomError::StaleElementRef`]) and never silently falls back.
//! 2. CSS selector.
//! 3. ARIA role (with optional accessible name), then text.
//! 4. XPath expression.
//! 5. Viewport coordinates.
//!
//! Ambiguity: when a channel matches more than one element the default
//! [`AmbiguityPolicy::Error`] returns [`DomError::Ambiguous`] with the match
//! count; [`AmbiguityPolicy::First`] picks the first in document order and
//! records the match count plus a note in [`Located`].
//!
//! Waiting: `timeout_ms = 0` is a single attempt and reports
//! [`DomError::ElementNotFound`]; `timeout_ms > 0` polls every `poll_ms` and
//! reports [`DomError::Timeout`] when the deadline passes.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::time::{sleep, Instant};

use crate::error::DomError;
use crate::refs::{RefError, RefRegistry};
use crate::traits::ElementLocator;
use crate::types::{DomElement, LocatorQuery};

pub const DEFAULT_POLL_MS: u64 = 50;

/// Fixed channel priority: ElementRef → CSS → Role/Text → XPath → Point.
pub const PRIORITY: [ChannelKind; 6] = [
    ChannelKind::ElementRef,
    ChannelKind::Css,
    ChannelKind::Role,
    ChannelKind::Text,
    ChannelKind::XPath,
    ChannelKind::Point,
];

/// One locator tier of a [`TargetQuery`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelKind {
    ElementRef,
    Css,
    Role,
    Text,
    XPath,
    Point,
}

impl ChannelKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ChannelKind::ElementRef => "element_ref",
            ChannelKind::Css => "css",
            ChannelKind::Role => "role",
            ChannelKind::Text => "text",
            ChannelKind::XPath => "xpath",
            ChannelKind::Point => "point",
        }
    }
}

/// What to do when one channel matches several elements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AmbiguityPolicy {
    /// Report [`DomError::Ambiguous`] with the match count.
    #[default]
    Error,
    /// Take the first match in document order and record the ambiguity.
    First,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RoleQuery {
    pub role: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub exact: bool,
}

impl RoleQuery {
    pub fn new(role: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            name: None,
            exact: false,
        }
    }

    pub fn named(role: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            name: Some(name.into()),
            exact: false,
        }
    }

    pub fn to_query(&self) -> LocatorQuery {
        LocatorQuery::Role {
            role: self.role.clone(),
            name: self.name.clone(),
            exact: self.exact,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextQuery {
    pub text: String,
    #[serde(default)]
    pub exact: bool,
    #[serde(default)]
    pub tag: Option<String>,
}

impl TextQuery {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            exact: false,
            tag: None,
        }
    }

    pub fn to_query(&self) -> LocatorQuery {
        LocatorQuery::Text {
            text: self.text.clone(),
            exact: self.exact,
            tag: self.tag.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PointQuery {
    pub x: f64,
    pub y: f64,
}

/// A target that may be described by several channels at once.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TargetQuery {
    #[serde(default)]
    pub element_ref: Option<String>,
    #[serde(default)]
    pub css: Option<String>,
    #[serde(default)]
    pub role: Option<RoleQuery>,
    #[serde(default)]
    pub text: Option<TextQuery>,
    #[serde(default)]
    pub xpath: Option<String>,
    #[serde(default)]
    pub point: Option<PointQuery>,
    #[serde(default)]
    pub ambiguity: AmbiguityPolicy,
    #[serde(default)]
    pub timeout_ms: u64,
    #[serde(default = "default_poll_ms")]
    pub poll_ms: u64,
}

fn default_poll_ms() -> u64 {
    DEFAULT_POLL_MS
}

impl Default for TargetQuery {
    fn default() -> Self {
        Self {
            element_ref: None,
            css: None,
            role: None,
            text: None,
            xpath: None,
            point: None,
            ambiguity: AmbiguityPolicy::Error,
            timeout_ms: 0,
            poll_ms: DEFAULT_POLL_MS,
        }
    }
}

impl TargetQuery {
    pub fn css(selector: impl Into<String>) -> Self {
        Self {
            css: Some(selector.into()),
            ..Self::default()
        }
    }

    pub fn element_ref(ref_id: impl Into<String>) -> Self {
        Self {
            element_ref: Some(ref_id.into()),
            ..Self::default()
        }
    }

    pub fn with_timeout(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }

    pub fn with_poll(mut self, poll_ms: u64) -> Self {
        self.poll_ms = poll_ms;
        self
    }

    pub fn with_ambiguity(mut self, ambiguity: AmbiguityPolicy) -> Self {
        self.ambiguity = ambiguity;
        self
    }

    /// Configured channels in the fixed priority order.
    pub fn channels(&self) -> Vec<(ChannelKind, LocatorQuery)> {
        let mut channels = Vec::new();
        if let Some(ref_id) = &self.element_ref {
            channels.push((
                ChannelKind::ElementRef,
                LocatorQuery::Ref {
                    ref_id: ref_id.clone(),
                },
            ));
        }
        if let Some(css) = &self.css {
            channels.push((ChannelKind::Css, LocatorQuery::css_all(css.clone())));
        }
        if let Some(role) = &self.role {
            channels.push((ChannelKind::Role, role.to_query()));
        }
        if let Some(text) = &self.text {
            channels.push((ChannelKind::Text, text.to_query()));
        }
        if let Some(xpath) = &self.xpath {
            channels.push((
                ChannelKind::XPath,
                LocatorQuery::XPath {
                    expression: xpath.clone(),
                    all: true,
                },
            ));
        }
        if let Some(point) = &self.point {
            channels.push((
                ChannelKind::Point,
                LocatorQuery::Point {
                    x: point.x,
                    y: point.y,
                },
            ));
        }
        channels
    }

    /// Human-readable target description used in error messages.
    pub fn describe(&self) -> String {
        let parts: Vec<String> = self
            .channels()
            .into_iter()
            .map(|(kind, query)| describe_query(kind, &query))
            .collect();
        if parts.is_empty() {
            "empty locator".into()
        } else {
            parts.join(" | ")
        }
    }
}

/// Outcome of a successful target resolution.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Located {
    pub element: DomElement,
    pub channel: ChannelKind,
    /// How many elements the winning channel matched.
    pub matched: usize,
    /// True when more than one element matched and the `first` policy won.
    pub ambiguous: bool,
    #[serde(default)]
    pub note: String,
}

fn describe_query(kind: ChannelKind, query: &LocatorQuery) -> String {
    match (kind, query) {
        (_, LocatorQuery::Ref { ref_id }) => format!("ref `{ref_id}`"),
        (_, LocatorQuery::Css { selector, all }) => {
            if *all {
                format!("css `{selector}` (all)")
            } else {
                format!("css `{selector}`")
            }
        }
        (_, LocatorQuery::Id { id }) => format!("id `{id}`"),
        (_, LocatorQuery::Text { text, exact, tag }) => match tag {
            Some(tag) => format!("text `{text}` (tag `{tag}`, exact={exact})"),
            None => format!("text `{text}` (exact={exact})"),
        },
        (_, LocatorQuery::XPath { expression, .. }) => format!("xpath `{expression}`"),
        (_, LocatorQuery::Role { role, name, exact }) => match name {
            Some(name) => format!("role `{role}` name `{name}` (exact={exact})"),
            None => format!("role `{role}`"),
        },
        (_, LocatorQuery::Point { x, y }) => format!("point ({x}, {y})"),
        (_, LocatorQuery::BoxModel { selector }) => format!("box `{selector}`"),
    }
}

async fn locate_channel<L: ElementLocator + ?Sized>(
    locator: &L,
    kind: ChannelKind,
    query: &LocatorQuery,
    registry: Option<&RefRegistry>,
) -> Result<Vec<DomElement>, DomError> {
    if kind == ChannelKind::ElementRef {
        if let (Some(registry), LocatorQuery::Ref { ref_id }) = (registry, query) {
            registry
                .resolve(ref_id, None)
                .map_err(RefError::into_dom_error)?;
        }
    }
    let result = locator.locate(query).await;
    match result {
        Ok(elements) if elements.is_empty() && kind == ChannelKind::ElementRef => {
            let ref_id = match query {
                LocatorQuery::Ref { ref_id } => ref_id.clone(),
                _ => String::new(),
            };
            Err(RefError::ElementGone {
                ref_id,
                reason: "the element is no longer present in the page".into(),
            }
            .into_dom_error())
        }
        Ok(elements) => Ok(elements),
        Err(DomError::ElementNotFound) if kind == ChannelKind::ElementRef => {
            let ref_id = match query {
                LocatorQuery::Ref { ref_id } => ref_id.clone(),
                _ => String::new(),
            };
            Err(RefError::ElementGone {
                ref_id,
                reason: "the element is no longer present in the page".into(),
            }
            .into_dom_error())
        }
        Err(error) => Err(error),
    }
}

/// Resolve `target` against `locator`, honoring the channel priority,
/// ambiguity policy and wait timeout.
pub async fn locate_target<L: ElementLocator + ?Sized>(
    locator: &L,
    target: &TargetQuery,
    registry: Option<&RefRegistry>,
) -> Result<Located, DomError> {
    let channels = target.channels();
    if channels.is_empty() {
        return Err(DomError::InvalidQuery(
            "locator needs element_ref, css, role, text, xpath or point".into(),
        ));
    }
    let timeout = Duration::from_millis(target.timeout_ms);
    let deadline = Instant::now() + timeout;
    let poll = Duration::from_millis(target.poll_ms.max(1));
    loop {
        for (kind, query) in &channels {
            let elements = locate_channel(locator, *kind, query, registry).await?;
            if elements.is_empty() {
                continue;
            }
            let matched = elements.len();
            if matched > 1 && target.ambiguity == AmbiguityPolicy::Error {
                return Err(DomError::Ambiguous {
                    query: describe_query(*kind, query),
                    count: matched,
                });
            }
            let ambiguous = matched > 1;
            let note = if ambiguous {
                format!(
                    "{} matched {matched} elements; policy `first` kept the first in document order",
                    describe_query(*kind, query)
                )
            } else {
                String::new()
            };
            return Ok(Located {
                element: elements.into_iter().next().expect("non-empty"),
                channel: *kind,
                matched,
                ambiguous,
                note,
            });
        }
        if target.timeout_ms == 0 {
            return Err(DomError::ElementNotFound);
        }
        let now = Instant::now();
        if now >= deadline {
            return Err(DomError::Timeout {
                query: target.describe(),
                timeout_ms: target.timeout_ms,
            });
        }
        sleep(poll.min(deadline.saturating_duration_since(now))).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::StaticDom;
    use crate::refs::ElementRef;
    use std::collections::BTreeMap;

    const FIXTURE: &str = r#"<!doctype html><html><body>
      <main>
        <h1>Welcome</h1>
        <ul class="items"><li>Alpha</li><li>Beta</li><li>Gamma</li></ul>
        <button id="go" type="button">Sign in</button>
      </main>
    </body></html>"#;

    fn registry_for() -> RefRegistry {
        let mut registry = RefRegistry::new("s1", "p1");
        registry.snapshot(&[DomElement {
            tag: "button".into(),
            id: Some("go".into()),
            classes: Vec::new(),
            text: "Sign in".into(),
            rect: None,
            attributes: BTreeMap::new(),
        }]);
        registry
    }

    #[test]
    fn channel_priority_is_ref_then_css_then_role_text_xpath_point() {
        assert_eq!(
            PRIORITY.map(|kind| kind.as_str()),
            ["element_ref", "css", "role", "text", "xpath", "point"]
        );
        let target = TargetQuery {
            element_ref: Some("e1".into()),
            css: Some("#go".into()),
            role: Some(RoleQuery::new("button")),
            text: Some(TextQuery::new("Sign in")),
            xpath: Some("//button".into()),
            point: Some(PointQuery { x: 1.0, y: 2.0 }),
            ..TargetQuery::default()
        };
        let kinds: Vec<&str> = target
            .channels()
            .iter()
            .map(|(kind, _)| kind.as_str())
            .collect();
        assert_eq!(
            kinds,
            ["element_ref", "css", "role", "text", "xpath", "point"]
        );
    }

    #[tokio::test]
    async fn css_wins_over_role_text_and_xpath() {
        let dom = StaticDom::parse(FIXTURE);
        let target = TargetQuery {
            css: Some("#go".into()),
            role: Some(RoleQuery::named("button", "Sign in")),
            xpath: Some("//h1".into()),
            ..TargetQuery::default()
        };
        let located = locate_target(&dom, &target, None).await.unwrap();
        assert_eq!(located.channel, ChannelKind::Css);
        assert_eq!(located.element.id.as_deref(), Some("go"));
        assert!(!located.ambiguous);
    }

    #[tokio::test]
    async fn missing_css_falls_through_to_role_then_xpath() {
        let dom = StaticDom::parse(FIXTURE);
        let target = TargetQuery {
            css: Some("#missing".into()),
            role: Some(RoleQuery::named("button", "sign in")),
            xpath: Some("//h1".into()),
            ..TargetQuery::default()
        };
        let located = locate_target(&dom, &target, None).await.unwrap();
        assert_eq!(located.channel, ChannelKind::Role);
        assert_eq!(located.element.text, "Sign in");

        let target = TargetQuery {
            css: Some("#missing".into()),
            xpath: Some("//h1".into()),
            ..TargetQuery::default()
        };
        let located = locate_target(&dom, &target, None).await.unwrap();
        assert_eq!(located.channel, ChannelKind::XPath);
        assert_eq!(located.element.text, "Welcome");
    }

    #[tokio::test]
    async fn ambiguity_errors_by_default_and_first_records_the_match_count() {
        let dom = StaticDom::parse(FIXTURE);
        let target = TargetQuery::css("li");
        let error = locate_target(&dom, &target, None).await.unwrap_err();
        assert_eq!(error.kind(), "ambiguous_locator");
        match error {
            DomError::Ambiguous { count, query } => {
                assert_eq!(count, 3);
                assert!(query.contains("li"));
            }
            other => panic!("unexpected error: {other}"),
        }

        let target = TargetQuery::css("li").with_ambiguity(AmbiguityPolicy::First);
        let located = locate_target(&dom, &target, None).await.unwrap();
        assert_eq!(located.element.text, "Alpha");
        assert_eq!(located.matched, 3);
        assert!(located.ambiguous);
        assert!(located.note.contains("3 elements"));
    }

    #[tokio::test]
    async fn zero_timeout_is_element_not_found() {
        let dom = StaticDom::parse(FIXTURE);
        let error = locate_target(&dom, &TargetQuery::css(".nope"), None)
            .await
            .unwrap_err();
        assert_eq!(error.kind(), "element_not_found");
    }

    #[tokio::test]
    async fn positive_timeout_polls_then_reports_timeout() {
        let dom = StaticDom::parse(FIXTURE);
        let started = Instant::now();
        let error = locate_target(
            &dom,
            &TargetQuery::css(".nope").with_timeout(120).with_poll(20),
            None,
        )
        .await
        .unwrap_err();
        let elapsed = started.elapsed();
        assert_eq!(error.kind(), "timeout");
        assert!(elapsed >= Duration::from_millis(110), "elapsed {elapsed:?}");
        match error {
            DomError::Timeout { timeout_ms, .. } => assert_eq!(timeout_ms, 120),
            other => panic!("unexpected error: {other}"),
        }
    }

    struct RefLocator {
        refs: BTreeMap<String, Vec<DomElement>>,
        stale: Option<String>,
    }

    impl ElementLocator for RefLocator {
        async fn locate(&self, query: &LocatorQuery) -> Result<Vec<DomElement>, DomError> {
            match query {
                LocatorQuery::Ref { ref_id } => {
                    if self.stale.as_deref() == Some(ref_id.as_str()) {
                        return Err(DomError::StaleElementRef {
                            ref_id: ref_id.clone(),
                            reason: "page navigated".into(),
                        });
                    }
                    Ok(self.refs.get(ref_id).cloned().unwrap_or_default())
                }
                _ => Ok(Vec::new()),
            }
        }
    }

    #[tokio::test]
    async fn ref_channel_resolves_through_the_registry_and_reports_stale_refs() {
        let registry = registry_for();
        let element = DomElement {
            tag: "button".into(),
            id: Some("go".into()),
            classes: Vec::new(),
            text: "Sign in".into(),
            rect: None,
            attributes: BTreeMap::new(),
        };
        let mut refs = BTreeMap::new();
        refs.insert("e1".to_string(), vec![element.clone()]);
        let locator = RefLocator {
            refs: refs.clone(),
            stale: None,
        };
        let target = TargetQuery::element_ref("e1").with_ambiguity(AmbiguityPolicy::First);
        let located = locate_target(&locator, &target, Some(&registry))
            .await
            .unwrap();
        assert_eq!(located.channel, ChannelKind::ElementRef);
        assert_eq!(located.element.text, "Sign in");

        // Registry caught a navigation: the stale ref fails without falling back.
        let mut navigated = registry_for();
        navigated.on_navigation();
        let target = TargetQuery {
            element_ref: Some("e1".into()),
            css: Some("#go".into()),
            ..TargetQuery::default()
        };
        let error = locate_target(&locator, &target, Some(&navigated))
            .await
            .unwrap_err();
        assert_eq!(error.kind(), "stale_element_ref");
        assert!(format!("{error}").contains("navigation"));

        // The page itself reports stale: propagated as-is.
        let stale_locator = RefLocator {
            refs,
            stale: Some("e1".into()),
        };
        let error = locate_target(&stale_locator, &target, Some(&registry))
            .await
            .unwrap_err();
        assert_eq!(error.kind(), "stale_element_ref");

        // The element vanished from the page: reported stale, not not-found.
        let empty_locator = RefLocator {
            refs: BTreeMap::new(),
            stale: None,
        };
        let error = locate_target(
            &empty_locator,
            &TargetQuery::element_ref("e1"),
            Some(&registry),
        )
        .await
        .unwrap_err();
        assert_eq!(error.kind(), "stale_element_ref");
        assert!(format!("{error}").contains("no longer present"));
    }

    #[tokio::test]
    async fn target_query_describes_all_configured_channels() {
        let target = TargetQuery {
            element_ref: Some("e2".into()),
            css: Some("#go".into()),
            role: Some(RoleQuery::named("button", "Sign in")),
            text: Some(TextQuery::new("Sign in")),
            xpath: Some("//button".into()),
            point: Some(PointQuery { x: 3.0, y: 4.0 }),
            ..TargetQuery::default()
        };
        let description = target.describe();
        for part in [
            "ref `e2`",
            "css `#go`",
            "role `button`",
            "text `Sign in`",
            "xpath `//button`",
            "point (3, 4)",
        ] {
            assert!(
                description.contains(part),
                "missing {part} in {description}"
            );
        }
    }

    #[test]
    fn registry_ref_matches_session_and_version() {
        let registry = registry_for();
        let reference: ElementRef = registry.resolve("e1", None).unwrap().clone();
        assert!(reference.is_current_for(registry.scope(), 1, 1));
        assert!(!reference.is_current_for(registry.scope(), 2, 1));
    }
}
