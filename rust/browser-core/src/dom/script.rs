//! Page-side scripts that answer a [`LocatorQuery`] inside a rendered page.
//!
//! Each script evaluates to an array of element descriptors shaped like
//! [`crate::types::DomElement`]:

use crate::error::DomError;
use crate::types::LocatorQuery;

/// Cap on elements returned for one query so a broad selector cannot flood
/// the CDP reply.
pub const MAX_ELEMENTS: usize = 200;

const DESCRIBE: &str = r#"const describe = (el) => {
  if (!el) return null;
  let rect = null;
  try {
    const r = el.getBoundingClientRect();
    if (r) rect = { x: r.left, y: r.top, width: r.width, height: r.height };
  } catch (error) {}
  let className = '';
  try {
    className = typeof el.className === 'string' ? el.className : (el.getAttribute ? (el.getAttribute('class') || '') : '');
  } catch (error) {}
  let text = '';
  try { text = ((el.innerText || el.textContent || '') + '').replace(/\s+/g, ' ').trim().slice(0, 200); } catch (error) {}
  return {
    tag: (el.tagName || '').toLowerCase(),
    id: el.id || null,
    classes: className ? className.split(/\s+/).filter(Boolean) : [],
    text: text,
    rect: rect
  };
};"#;

fn literal(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into())
}

fn require_selector(selector: &str) -> Result<String, DomError> {
    let trimmed = selector.trim();
    if trimmed.is_empty() {
        return Err(DomError::InvalidQuery("selector is empty".into()));
    }
    Ok(trimmed.to_owned())
}

fn require_finite(x: f64, y: f64) -> Result<(), DomError> {
    if !x.is_finite() || !y.is_finite() {
        return Err(DomError::InvalidQuery(
            "point coordinates must be finite".into(),
        ));
    }
    Ok(())
}

/// Build the JavaScript expression a live page evaluates for `query`.
pub fn query_script(query: &LocatorQuery) -> Result<String, DomError> {
    match query {
        LocatorQuery::Css { selector, all } => {
            let selector = require_selector(selector)?;
            let selector = literal(&selector);
            if *all {
                Ok(format!(
                    "(() => {{ {DESCRIBE} return Array.from(document.querySelectorAll({selector})).slice(0, {MAX_ELEMENTS}).map(describe); }})()"
                ))
            } else {
                Ok(format!(
                    "(() => {{ {DESCRIBE} const el = document.querySelector({selector}); return el ? [describe(el)] : []; }})()"
                ))
            }
        }
        LocatorQuery::Id { id } => {
            let trimmed = id.trim();
            if trimmed.is_empty() {
                return Err(DomError::InvalidQuery("id is empty".into()));
            }
            let id = literal(trimmed);
            Ok(format!(
                "(() => {{ {DESCRIBE} const el = document.getElementById({id}); return el ? [describe(el)] : []; }})()"
            ))
        }
        LocatorQuery::Text { text, exact, tag } => {
            if text.trim().is_empty() {
                return Err(DomError::InvalidQuery("text is empty".into()));
            }
            let needle = literal(text);
            let exact = if *exact { "true" } else { "false" };
            let tag = match tag {
                Some(tag) if !tag.trim().is_empty() => literal(&tag.trim().to_lowercase()),
                _ => "null".to_owned(),
            };
            Ok(format!(
                "(() => {{ {DESCRIBE} const normalize = (value) => ((value || '') + '').replace(/\\s+/g, ' ').trim().toLowerCase(); const needle = normalize({needle}); const exact = {exact}; const tag = {tag}; const candidates = []; for (const el of Array.from(document.querySelectorAll('*'))) {{ if (tag && (el.tagName || '').toLowerCase() !== tag) continue; const value = normalize(el.textContent || ''); if (exact ? value === needle : value.includes(needle)) candidates.push(el); }} const matches = candidates.filter(el => !candidates.some(other => other !== el && el.contains(other))); return matches.slice(0, {MAX_ELEMENTS}).map(describe); }})()"
            ))
        }
        LocatorQuery::Point { x, y } => {
            require_finite(*x, *y)?;
            Ok(format!(
                "(() => {{ {DESCRIBE} let el = document.elementFromPoint({x}, {y}); let depth = 0; while (el && el.shadowRoot && depth < 5) {{ let inner = null; try {{ inner = el.shadowRoot.elementFromPoint({x}, {y}); }} catch (error) {{}} if (!inner || inner === el) break; el = inner; depth += 1; }} return el ? [describe(el)] : []; }})()"
            ))
        }
        LocatorQuery::BoxModel { selector } => {
            let selector = require_selector(selector)?;
            let selector = literal(&selector);
            Ok(format!(
                "(() => {{ {DESCRIBE} const el = document.querySelector({selector}); if (!el) return []; let rect = null; try {{ const r = el.getBoundingClientRect(); if (r) rect = {{ x: r.left, y: r.top, width: r.width, height: r.height }}; }} catch (error) {{}} if (!rect) return []; return [describe(el)]; }})()"
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_selector_is_quoted_into_the_script() {
        let script = query_script(&LocatorQuery::css("a[href=\"x\"]")).unwrap();
        assert!(script.contains("document.querySelector(\"a[href=\\\"x\\\"]\")"));
        assert!(script.contains("getBoundingClientRect"));
        let script = query_script(&LocatorQuery::css_all("li")).unwrap();
        assert!(script.contains("querySelectorAll(\"li\")"));
    }

    #[test]
    fn empty_queries_are_rejected() {
        assert!(matches!(
            query_script(&LocatorQuery::css("  ")),
            Err(DomError::InvalidQuery(_))
        ));
        assert!(matches!(
            query_script(&LocatorQuery::Id { id: "".into() }),
            Err(DomError::InvalidQuery(_))
        ));
        assert!(matches!(
            query_script(&LocatorQuery::Text {
                text: " ".into(),
                exact: false,
                tag: None
            }),
            Err(DomError::InvalidQuery(_))
        ));
        assert!(matches!(
            query_script(&LocatorQuery::Point {
                x: f64::NAN,
                y: 0.0
            }),
            Err(DomError::InvalidQuery(_))
        ));
    }

    #[test]
    fn point_query_uses_element_from_point_and_shadow_fallback() {
        let script = query_script(&LocatorQuery::Point { x: 12.5, y: 40.0 }).unwrap();
        assert!(script.contains("document.elementFromPoint(12.5, 40)"));
        assert!(script.contains("shadowRoot.elementFromPoint"));
    }

    #[test]
    fn text_query_normalizes_and_filters_leaf_most_matches() {
        let script = query_script(&LocatorQuery::Text {
            text: "Sign In".into(),
            exact: true,
            tag: Some("BUTTON".into()),
        })
        .unwrap();
        assert!(script.contains("const needle = normalize(\"Sign In\")"));
        assert!(script.contains("const exact = true"));
        assert!(script.contains("const tag = \"button\""));
        assert!(script.contains("el.contains(other)"));
    }
}
