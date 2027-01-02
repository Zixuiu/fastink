use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Axis-aligned viewport box in CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }

    pub fn center(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    pub fn is_empty(&self) -> bool {
        self.width <= 0.0 || self.height <= 0.0
    }

    pub fn contains(&self, x: f64, y: f64) -> bool {
        !self.is_empty() && x >= self.x && x <= self.right() && y >= self.y && y <= self.bottom()
    }
}

/// What to look for in a document or a live page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LocatorQuery {
    /// CSS selector: `querySelector` when `all` is false, `querySelectorAll`
    /// when true.
    Css {
        selector: String,
        #[serde(default)]
        all: bool,
    },
    /// `getElementById(id)`.
    Id { id: String },
    /// Text search over element text; `exact` requires the whole trimmed
    /// text to match, and `tag` optionally restricts the element name.
    Text {
        text: String,
        #[serde(default)]
        exact: bool,
        #[serde(default)]
        tag: Option<String>,
    },
    /// XPath expression. On a live page it runs through `document.evaluate`;
    /// on a static DOM a pure-Rust subset is evaluated (see
    /// [`crate::dom::xpath`]).
    #[serde(rename = "xpath")]
    XPath {
        expression: String,
        #[serde(default)]
        all: bool,
    },
    /// ARIA role match, optionally constrained by the accessible name.
    Role {
        role: String,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        exact: bool,
    },
    /// A snapshot reference previously handed out by
    /// [`crate::refs::RefRegistry`] / [`crate::refs::LiveRefDom`].
    #[serde(rename = "ref")]
    Ref { ref_id: String },
    /// Viewport coordinate hit-test (`document.elementFromPoint`).
    Point { x: f64, y: f64 },
    /// The layout box (`getBoundingClientRect`) of the first element that
    /// matches a CSS selector.
    #[serde(rename = "box")]
    BoxModel { selector: String },
}

impl LocatorQuery {
    pub fn css(selector: impl Into<String>) -> Self {
        LocatorQuery::Css {
            selector: selector.into(),
            all: false,
        }
    }

    pub fn css_all(selector: impl Into<String>) -> Self {
        LocatorQuery::Css {
            selector: selector.into(),
            all: true,
        }
    }

    pub fn xpath(expression: impl Into<String>) -> Self {
        LocatorQuery::XPath {
            expression: expression.into(),
            all: false,
        }
    }

    pub fn xpath_all(expression: impl Into<String>) -> Self {
        LocatorQuery::XPath {
            expression: expression.into(),
            all: true,
        }
    }

    pub fn role(role: impl Into<String>, name: Option<String>) -> Self {
        LocatorQuery::Role {
            role: role.into(),
            name,
            exact: false,
        }
    }

    /// True when answering the query needs a laid-out page.
    pub fn needs_layout(&self) -> bool {
        matches!(
            self,
            LocatorQuery::Point { .. } | LocatorQuery::BoxModel { .. }
        )
    }
}

/// One matched element as reported to callers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DomElement {
    pub tag: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<String>,
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rect: Option<Rect>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<String, String>,
}

/// A snapshot of the page the browser layer is attached to.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PageState {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub ready_state: String,
    #[serde(default)]
    pub viewport: Rect,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element_count: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_geometry_helpers() {
        let rect = Rect::new(10.0, 20.0, 100.0, 40.0);
        assert_eq!(rect.right(), 110.0);
        assert_eq!(rect.bottom(), 60.0);
        assert_eq!(rect.center(), (60.0, 40.0));
        assert!(rect.contains(10.0, 20.0));
        assert!(rect.contains(110.0, 60.0));
        assert!(!rect.contains(9.0, 20.0));
        assert!(Rect::new(0.0, 0.0, 0.0, 10.0).is_empty());
        assert!(!Rect::new(0.0, 0.0, 0.0, 10.0).contains(0.0, 0.0));
    }

    #[test]
    fn query_round_trips_through_json() {
        let query: LocatorQuery =
            serde_json::from_str(r#"{"kind":"css","selector":"h1"}"#).unwrap();
        assert_eq!(query, LocatorQuery::css("h1"));
        let query: LocatorQuery =
            serde_json::from_str(r#"{"kind":"text","text":"Sign in"}"#).unwrap();
        assert_eq!(
            query,
            LocatorQuery::Text {
                text: "Sign in".into(),
                exact: false,
                tag: None,
            }
        );
        let encoded = serde_json::to_string(&LocatorQuery::Point { x: 4.0, y: 8.0 }).unwrap();
        assert!(encoded.contains(r#""kind":"point""#));
        assert!(LocatorQuery::Point { x: 1.0, y: 1.0 }.needs_layout());
        assert!(!LocatorQuery::css("main").needs_layout());
    }
}
