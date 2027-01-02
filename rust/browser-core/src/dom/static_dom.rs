//! Locator over a static HTML document (no layout engine).
//!
//! CSS selectors, ids and text search work against the parsed document.
//! Coordinate hit-testing and layout boxes need a rendered page and are
//! reported as [`DomError::Unsupported`] here.

use std::collections::BTreeMap;

use scraper::{ElementRef, Html, Selector};

use crate::error::DomError;
use crate::traits::ElementLocator;
use crate::types::{DomElement, LocatorQuery, PageState};

const MAX_TEXT_CHARS: usize = 200;
const MAX_ELEMENTS: usize = 200;

/// An HTML document queried without a browser. The markup is kept as text
/// and parsed per query so the locator stays `Send + Sync` for shared use.
pub struct StaticDom {
    html: String,
}

impl StaticDom {
    pub fn parse(html: &str) -> Self {
        Self {
            html: html.to_owned(),
        }
    }

    /// Synchronous query used by the service handler and by tests.
    pub fn locate_sync(&self, query: &LocatorQuery) -> Result<Vec<DomElement>, DomError> {
        let document = Html::parse_document(&self.html);
        match query {
            LocatorQuery::Css { selector, all } => {
                let selector = self.parse_selector(selector)?;
                let mut elements: Vec<DomElement> =
                    document.select(&selector).map(describe).collect();
                if !*all {
                    elements.truncate(1);
                }
                elements.truncate(MAX_ELEMENTS);
                Ok(elements)
            }
            LocatorQuery::Id { id } => {
                let id = id.trim();
                if id.is_empty() {
                    return Err(DomError::InvalidQuery("id is empty".into()));
                }
                let any = self.any_selector()?;
                Ok(document
                    .select(&any)
                    .filter(|element| element.value().attr("id") == Some(id))
                    .take(1)
                    .map(describe)
                    .collect())
            }
            LocatorQuery::Text { text, exact, tag } => {
                if text.trim().is_empty() {
                    return Err(DomError::InvalidQuery("text is empty".into()));
                }
                let needle = fold(text);
                let tag = tag
                    .as_deref()
                    .map(|tag| tag.trim().to_lowercase())
                    .filter(|tag| !tag.is_empty());
                let any = self.any_selector()?;
                let candidates: Vec<ElementRef<'_>> = document
                    .select(&any)
                    .filter(|element| {
                        tag.as_deref()
                            .is_none_or(|tag| element.value().name().eq_ignore_ascii_case(tag))
                    })
                    .filter(|element| {
                        let value = fold(&element_text(*element));
                        if *exact {
                            value == needle
                        } else {
                            value.contains(&needle)
                        }
                    })
                    .collect();
                let leaves: Vec<DomElement> = candidates
                    .iter()
                    .filter(|element| {
                        !candidates.iter().any(|other| {
                            other.id() != element.id()
                                && element.descendants().any(|node| node.id() == other.id())
                        })
                    })
                    .take(MAX_ELEMENTS)
                    .map(|element| describe(*element))
                    .collect();
                Ok(leaves)
            }
            LocatorQuery::XPath { expression, all } => {
                let matched = crate::dom::xpath::evaluate(&document, expression)?;
                let mut elements: Vec<DomElement> = matched.into_iter().map(describe).collect();
                if !*all {
                    elements.truncate(1);
                }
                elements.truncate(MAX_ELEMENTS);
                Ok(elements)
            }
            LocatorQuery::Role { role, name, exact } => {
                let wanted = role.trim().to_ascii_lowercase();
                if wanted.is_empty() {
                    return Err(DomError::InvalidQuery("role is empty".into()));
                }
                let any = self.any_selector()?;
                let mut elements: Vec<DomElement> = document
                    .select(&any)
                    .filter(|element| crate::dom::role::role_of(*element) == wanted)
                    .filter(|element| match name {
                        Some(name) if !name.trim().is_empty() => {
                            crate::dom::role::name_matches(*element, Some(&document), name, *exact)
                        }
                        _ => true,
                    })
                    .take(MAX_ELEMENTS)
                    .map(describe)
                    .collect();
                elements.truncate(MAX_ELEMENTS);
                Ok(elements)
            }
            LocatorQuery::Ref { ref_id } => {
                let wanted = ref_id.trim();
                if wanted.is_empty() {
                    return Err(DomError::InvalidQuery("ref id is empty".into()));
                }
                let any = self.any_selector()?;
                Ok(document
                    .select(&any)
                    .filter(|element| element.value().attr("data-fastink-ref") == Some(wanted))
                    .take(MAX_ELEMENTS)
                    .map(describe)
                    .collect())
            }
            LocatorQuery::Point { .. } => Err(DomError::Unsupported(
                "coordinate hit-testing needs a rendered page; query a live page instead".into(),
            )),
            LocatorQuery::BoxModel { .. } => Err(DomError::Unsupported(
                "layout boxes need a rendered page; query a live page instead".into(),
            )),
        }
    }

    /// Title and structural facts available without a browser.
    pub fn page_state(&self) -> PageState {
        let document = Html::parse_document(&self.html);
        let title = document
            .select(&Selector::parse("title").expect("title selector"))
            .next()
            .map(|element| normalize(&element_text(element)))
            .unwrap_or_default();
        let element_count = Selector::parse("*")
            .ok()
            .map(|any| document.select(&any).count() as u64);
        PageState {
            url: String::new(),
            title,
            ready_state: "static".into(),
            viewport: Default::default(),
            element_count,
        }
    }

    fn parse_selector(&self, selector: &str) -> Result<Selector, DomError> {
        let trimmed = selector.trim();
        if trimmed.is_empty() {
            return Err(DomError::InvalidQuery("selector is empty".into()));
        }
        Selector::parse(trimmed)
            .map_err(|error| DomError::InvalidSelector(format!("{trimmed}: {error:?}")))
    }

    fn any_selector(&self) -> Result<Selector, DomError> {
        Selector::parse("*").map_err(|error| DomError::InvalidSelector(format!("*: {error:?}")))
    }
}

impl ElementLocator for StaticDom {
    async fn locate(&self, query: &LocatorQuery) -> Result<Vec<DomElement>, DomError> {
        self.locate_sync(query)
    }
}

fn describe(element: ElementRef<'_>) -> DomElement {
    let value = element.value();
    let classes = value
        .attr("class")
        .map(|class| {
            class
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<String>>()
        })
        .unwrap_or_default();
    let attributes: BTreeMap<String, String> = value
        .attrs()
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    DomElement {
        tag: value.name().to_lowercase(),
        id: value.attr("id").map(str::to_owned),
        classes,
        text: element_text(element),
        rect: None,
        attributes,
    }
}

fn element_text(element: ElementRef<'_>) -> String {
    let mut text = String::new();
    for node in element.descendants() {
        if let Some(value) = node.value().as_text() {
            text.push_str(value);
            text.push(' ');
        }
    }
    let normalized = normalize(&text);
    if normalized.chars().count() > MAX_TEXT_CHARS {
        normalized.chars().take(MAX_TEXT_CHARS).collect()
    } else {
        normalized
    }
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fold(text: &str) -> String {
    normalize(text).to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"<!doctype html>
<html>
  <head><title>Static fixture</title></head>
  <body>
    <main id="app">
      <h1 class="title hero">Welcome to FastInk</h1>
      <ul class="items">
        <li data-sku="a1">Alpha</li>
        <li data-sku="b2">Beta</li>
        <li data-sku="c3">Gamma</li>
      </ul>
      <button id="go" class="primary" type="button">Sign in</button>
      <p class="note">Sign in to continue</p>
    </main>
  </body>
</html>"#;

    fn block<F: std::future::Future>(future: F) -> F::Output {
        use std::task::{Context, Poll, Wake, Waker};
        struct Noop;
        impl Wake for Noop {
            fn wake(self: std::sync::Arc<Self>) {}
        }
        let waker = Waker::from(std::sync::Arc::new(Noop));
        let mut context = Context::from_waker(&waker);
        let mut future = std::pin::pin!(future);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(value) => return value,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    #[test]
    fn query_selector_returns_first_match_with_attributes() {
        let dom = StaticDom::parse(FIXTURE);
        let element = block(dom.locate_one(&LocatorQuery::css("button.primary"))).unwrap();
        assert_eq!(element.tag, "button");
        assert_eq!(element.id.as_deref(), Some("go"));
        assert_eq!(element.classes, vec!["primary"]);
        assert_eq!(element.text, "Sign in");
        assert_eq!(
            element.attributes.get("type").map(String::as_str),
            Some("button")
        );
        assert_eq!(element.rect, None);
    }

    #[test]
    fn query_selector_all_returns_document_order() {
        let dom = StaticDom::parse(FIXTURE);
        let items = dom
            .locate_sync(&LocatorQuery::css_all("ul.items > li"))
            .unwrap();
        let texts: Vec<&str> = items.iter().map(|item| item.text.as_str()).collect();
        assert_eq!(texts, vec!["Alpha", "Beta", "Gamma"]);
        assert_eq!(
            items[1].attributes.get("data-sku").map(String::as_str),
            Some("b2")
        );
    }

    #[test]
    fn get_element_by_id_ignores_special_characters() {
        let dom = StaticDom::parse(r#"<div id="a.b:c"><span>hit</span></div>"#);
        let element = dom
            .locate_sync(&LocatorQuery::Id { id: "a.b:c".into() })
            .unwrap();
        assert_eq!(element.len(), 1);
        assert_eq!(element[0].tag, "div");
        assert_eq!(element[0].text, "hit");
    }

    #[test]
    fn text_search_prefers_the_leaf_most_match() {
        let dom = StaticDom::parse(FIXTURE);
        let matches = dom
            .locate_sync(&LocatorQuery::Text {
                text: "sign in".into(),
                exact: false,
                tag: None,
            })
            .unwrap();
        let tags: Vec<&str> = matches.iter().map(|item| item.tag.as_str()).collect();
        assert_eq!(tags, vec!["button", "p"]);

        let exact = dom
            .locate_sync(&LocatorQuery::Text {
                text: "SIGN IN".into(),
                exact: true,
                tag: Some("button".into()),
            })
            .unwrap();
        assert_eq!(exact.len(), 1);
        assert_eq!(exact[0].id.as_deref(), Some("go"));
    }

    #[test]
    fn no_match_is_an_empty_list_and_locate_one_reports_not_found() {
        let dom = StaticDom::parse(FIXTURE);
        assert!(dom
            .locate_sync(&LocatorQuery::css(".missing"))
            .unwrap()
            .is_empty());
        assert_eq!(
            block(dom.locate_one(&LocatorQuery::css(".missing"))),
            Err(DomError::ElementNotFound)
        );
    }

    #[test]
    fn invalid_selector_and_empty_query_are_client_errors() {
        let dom = StaticDom::parse(FIXTURE);
        assert!(matches!(
            dom.locate_sync(&LocatorQuery::css("li[")),
            Err(DomError::InvalidSelector(_))
        ));
        assert!(matches!(
            dom.locate_sync(&LocatorQuery::css("  ")),
            Err(DomError::InvalidQuery(_))
        ));
    }

    #[test]
    fn layout_queries_are_unsupported_without_a_page() {
        let dom = StaticDom::parse(FIXTURE);
        assert!(matches!(
            dom.locate_sync(&LocatorQuery::Point { x: 1.0, y: 2.0 }),
            Err(DomError::Unsupported(_))
        ));
        assert!(matches!(
            dom.locate_sync(&LocatorQuery::BoxModel {
                selector: "h1".into()
            }),
            Err(DomError::Unsupported(_))
        ));
        assert!(matches!(
            block(dom.bounding_box("h1")),
            Err(DomError::Unsupported(_))
        ));
    }

    #[test]
    fn xpath_role_and_ref_queries_run_against_the_static_document() {
        let dom = StaticDom::parse(
            r#"<!doctype html><html><body>
              <ul><li data-kind="a">Alpha</li><li data-kind="b">Beta</li></ul>
              <button id="go" aria-label="Submit order">Go</button>
              <input id="agree" type="checkbox"><label for="agree">Agree to terms</label>
              <button data-fastink-ref="e7">Ref target</button>
            </body></html>"#,
        );
        let xpath = dom
            .locate_sync(&LocatorQuery::xpath("//li[@data-kind='b']"))
            .unwrap();
        assert_eq!(xpath.len(), 1);
        assert_eq!(xpath[0].text, "Beta");

        let xpath_all = dom.locate_sync(&LocatorQuery::xpath_all("//li")).unwrap();
        assert_eq!(xpath_all.len(), 2);

        let role = dom
            .locate_sync(&LocatorQuery::Role {
                role: "button".into(),
                name: Some("submit order".into()),
                exact: false,
            })
            .unwrap();
        assert_eq!(role.len(), 1);
        assert_eq!(role[0].id.as_deref(), Some("go"));

        let checkbox = dom
            .locate_sync(&LocatorQuery::Role {
                role: "checkbox".into(),
                name: Some("Agree to terms".into()),
                exact: true,
            })
            .unwrap();
        assert_eq!(checkbox[0].id.as_deref(), Some("agree"));

        let reference = dom
            .locate_sync(&LocatorQuery::Ref {
                ref_id: "e7".into(),
            })
            .unwrap();
        assert_eq!(reference.len(), 1);
        assert_eq!(reference[0].text, "Ref target");

        assert!(dom
            .locate_sync(&LocatorQuery::Ref {
                ref_id: "e8".into()
            })
            .unwrap()
            .is_empty());
    }

    #[test]
    fn page_state_reports_title_and_element_count() {
        let dom = StaticDom::parse(FIXTURE);
        let state = dom.page_state();
        assert_eq!(state.title, "Static fixture");
        assert_eq!(state.ready_state, "static");
        assert!(state.element_count.unwrap_or(0) > 10);
    }
}
