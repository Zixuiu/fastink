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

/// Page-side ARIA role + accessible-name helper mirroring `dom::role`.
const ROLE_HELPER: &str = r#"const __fi_norm = (value) => ((value || '') + '').replace(/\s+/g, ' ').trim();
const __fi_text = (el) => {
  if (!el) return '';
  return __fi_norm((el.innerText || el.textContent || '') + '');
};
const __fi_role = (el) => {
  const explicit = (el.getAttribute('role') || '').trim().split(/\s+/)[0];
  if (explicit) return explicit.toLowerCase();
  const tag = (el.tagName || '').toLowerCase();
  const type = (el.getAttribute('type') || '').toLowerCase();
  switch (tag) {
    case 'a': return el.hasAttribute('href') ? 'link' : 'generic';
    case 'area': return 'link';
    case 'article': return 'article';
    case 'aside': return 'complementary';
    case 'button': return 'button';
    case 'dialog': return 'dialog';
    case 'footer': return 'contentinfo';
    case 'form': return 'form';
    case 'header': return 'banner';
    case 'h1': case 'h2': case 'h3': case 'h4': case 'h5': case 'h6': return 'heading';
    case 'hr': return 'separator';
    case 'img': return el.getAttribute('alt') === '' ? 'presentation' : 'img';
    case 'input':
      if (['button','submit','reset','image'].includes(type)) return 'button';
      if (type === 'checkbox') return 'checkbox';
      if (type === 'radio') return 'radio';
      if (type === 'range') return 'slider';
      if (type === 'number') return 'spinbutton';
      if (type === 'search') return 'searchbox';
      if (type === 'hidden') return 'presentation';
      return 'textbox';
    case 'li': return 'listitem';
    case 'main': return 'main';
    case 'nav': return 'navigation';
    case 'ol': case 'ul': return 'list';
    case 'option': return 'option';
    case 'output': return 'status';
    case 'p': return 'paragraph';
    case 'progress': return 'progressbar';
    case 'section': return 'region';
    case 'select':
      if (el.hasAttribute('multiple') || Number(el.getAttribute('size') || '1') > 1) return 'listbox';
      return 'combobox';
    case 'table': return 'table';
    case 'tbody': case 'thead': case 'tfoot': return 'rowgroup';
    case 'td': return 'cell';
    case 'textarea': return 'textbox';
    case 'th': return 'columnheader';
    case 'tr': return 'row';
    case 'fieldset': case 'details': case 'optgroup': return 'group';
    case 'summary': return 'button';
    default: return 'generic';
  }
};
const __fi_name = (el) => {
  const labelledby = el.getAttribute('aria-labelledby');
  if (labelledby) {
    const parts = [];
    for (const id of labelledby.split(/\s+/)) {
      if (!id) continue;
      const target = document.getElementById(id);
      if (target) parts.push(__fi_text(target));
    }
    const joined = __fi_norm(parts.join(' '));
    if (joined) return joined;
  }
  const aria = __fi_norm(el.getAttribute('aria-label'));
  if (aria) return aria;
  if (el.id) {
    try {
      const label = document.querySelector('label[for="' + String(el.id).replace(/["\\]/g, '\\$&') + '"]');
      if (label) {
        const text = __fi_text(label);
        if (text) return text;
      }
    } catch (error) {}
  }
  try {
    const wrapping = el.closest ? el.closest('label') : null;
    if (wrapping) {
      const text = __fi_text(wrapping);
      if (text) return text;
    }
  } catch (error) {}
  for (const attribute of ['placeholder', 'alt', 'title']) {
    const value = __fi_norm(el.getAttribute(attribute));
    if (value) return value;
  }
  if ((el.tagName || '').toLowerCase() === 'input') {
    const value = __fi_norm(el.getAttribute('value'));
    if (value) return value;
  }
  return __fi_text(el);
};"#;

/// Selector for the interactive elements a snapshot turns into refs.
pub const DEFAULT_REF_CANDIDATES: &str = "a[href], button, input, select, textarea, [role=\"button\"], [role=\"link\"], [role=\"textbox\"], [role=\"checkbox\"], [tabindex]";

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
        LocatorQuery::XPath { expression, all } => {
            let trimmed = expression.trim();
            if trimmed.is_empty() {
                return Err(DomError::InvalidQuery("xpath expression is empty".into()));
            }
            let expression = literal(trimmed);
            let limit = if *all {
                format!("{MAX_ELEMENTS}")
            } else {
                "1".to_owned()
            };
            Ok(format!(
                "(() => {{ {DESCRIBE} const out = []; try {{ const snap = document.evaluate({expression}, document, null, XPathResult.ORDERED_NODE_SNAPSHOT_TYPE, null); const limit = {limit}; for (let i = 0; i < snap.snapshotLength && out.length < limit; i++) {{ const node = snap.snapshotItem(i); if (node && node.nodeType === 1) out.push(describe(node)); }} }} catch (error) {{ return []; }} return out; }})()"
            ))
        }
        LocatorQuery::Role { role, name, exact } => {
            let wanted = role.trim().to_ascii_lowercase();
            if wanted.is_empty() {
                return Err(DomError::InvalidQuery("role is empty".into()));
            }
            let wanted = literal(&wanted);
            let name = match name {
                Some(name) if !name.trim().is_empty() => literal(&name.trim().to_lowercase()),
                _ => "null".to_owned(),
            };
            let exact = if *exact { "true" } else { "false" };
            Ok(format!(
                "(() => {{ {DESCRIBE} {ROLE_HELPER} const wanted = {wanted}; const wantedName = {name}; const exact = {exact}; const out = []; for (const el of Array.from(document.querySelectorAll('*'))) {{ if (__fi_role(el) !== wanted) continue; if (wantedName !== null) {{ const actual = __fi_norm(__fi_name(el)).toLowerCase(); if (exact ? actual !== wantedName : !actual.includes(wantedName)) continue; }} out.push(describe(el)); if (out.length >= {MAX_ELEMENTS}) break; }} return out; }})()"
            ))
        }
        LocatorQuery::Ref { ref_id } => {
            let trimmed = ref_id.trim();
            if trimmed.is_empty() {
                return Err(DomError::InvalidQuery("ref id is empty".into()));
            }
            let selector = literal(&format!(
                "[data-fastink-ref=\"{}\"]",
                trimmed.replace('\\', "\\\\").replace('"', "\\\"")
            ));
            Ok(format!(
                "(() => {{ {DESCRIBE} const el = document.querySelector({selector}); return el ? [describe(el)] : []; }})()"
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

/// JavaScript that evaluates to the first matching DOM element (or `null`)
/// for `query`. Used by control actions that need to scroll, focus or read
/// back the located element, not just describe it.
pub fn element_script(query: &LocatorQuery) -> Result<String, DomError> {
    match query {
        LocatorQuery::Css { selector, .. } => {
            let selector = require_selector(selector)?;
            let selector = literal(&selector);
            Ok(format!(
                "(() => {{ const el = document.querySelector({selector}); return el || null; }})()"
            ))
        }
        LocatorQuery::Id { id } => {
            let trimmed = id.trim();
            if trimmed.is_empty() {
                return Err(DomError::InvalidQuery("id is empty".into()));
            }
            let id = literal(trimmed);
            Ok(format!(
                "(() => {{ const el = document.getElementById({id}); return el || null; }})()"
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
                "(() => {{ const normalize = (value) => ((value || '') + '').replace(/\\s+/g, ' ').trim().toLowerCase(); const needle = normalize({needle}); const exact = {exact}; const tag = {tag}; const candidates = []; for (const el of Array.from(document.querySelectorAll('*'))) {{ if (tag && (el.tagName || '').toLowerCase() !== tag) continue; const value = normalize(el.textContent || ''); if (exact ? value === needle : value.includes(needle)) candidates.push(el); }} const match = candidates.find(el => !candidates.some(other => other !== el && el.contains(other))); return match || null; }})()"
            ))
        }
        LocatorQuery::XPath { expression, .. } => {
            let trimmed = expression.trim();
            if trimmed.is_empty() {
                return Err(DomError::InvalidQuery("xpath expression is empty".into()));
            }
            let expression = literal(trimmed);
            Ok(format!(
                "(() => {{ try {{ const node = document.evaluate({expression}, document, null, XPathResult.FIRST_ORDERED_NODE_TYPE, null).singleNodeValue; return node && node.nodeType === 1 ? node : null; }} catch (error) {{ return null; }} }})()"
            ))
        }
        LocatorQuery::Role { role, name, exact } => {
            let wanted = role.trim().to_ascii_lowercase();
            if wanted.is_empty() {
                return Err(DomError::InvalidQuery("role is empty".into()));
            }
            let wanted = literal(&wanted);
            let name = match name {
                Some(name) if !name.trim().is_empty() => literal(&name.trim().to_lowercase()),
                _ => "null".to_owned(),
            };
            let exact = if *exact { "true" } else { "false" };
            Ok(format!(
                "(() => {{ {ROLE_HELPER} const wanted = {wanted}; const wantedName = {name}; const exact = {exact}; for (const el of Array.from(document.querySelectorAll('*'))) {{ if (__fi_role(el) !== wanted) continue; if (wantedName !== null) {{ const actual = __fi_norm(__fi_name(el)).toLowerCase(); if (exact ? actual !== wantedName : !actual.includes(wantedName)) continue; }} return el; }} return null; }})()"
            ))
        }
        LocatorQuery::Ref { ref_id } => {
            let trimmed = ref_id.trim();
            if trimmed.is_empty() {
                return Err(DomError::InvalidQuery("ref id is empty".into()));
            }
            let selector = literal(&format!(
                "[data-fastink-ref=\"{}\"]",
                trimmed.replace('\\', "\\\\").replace('"', "\\\"")
            ));
            Ok(format!(
                "(() => {{ const el = document.querySelector({selector}); return el || null; }})()"
            ))
        }
        LocatorQuery::Point { x, y } => {
            require_finite(*x, *y)?;
            Ok(format!(
                "(() => {{ let el = document.elementFromPoint({x}, {y}); let depth = 0; while (el && el.shadowRoot && depth < 5) {{ let inner = null; try {{ inner = el.shadowRoot.elementFromPoint({x}, {y}); }} catch (error) {{}} if (!inner || inner === el) break; el = inner; depth += 1; }} return el || null; }})()"
            ))
        }
        LocatorQuery::BoxModel { selector } => {
            let selector = require_selector(selector)?;
            let selector = literal(&selector);
            Ok(format!(
                "(() => {{ const el = document.querySelector({selector}); return el || null; }})()"
            ))
        }
    }
}

/// JavaScript that marks snapshot candidates with versioned ref attributes
/// and installs the document token + mutation observer used to expire them.
pub fn ref_snapshot_script(
    selector: Option<&str>,
    doc_token: &str,
    snapshot_tag: &str,
    min_changes: u64,
    ratio: f64,
) -> String {
    let selector = match selector.map(str::trim).filter(|s| !s.is_empty()) {
        Some(selector) => literal(selector),
        None => literal(DEFAULT_REF_CANDIDATES),
    };
    let doc_token = literal(doc_token);
    let snapshot_tag = literal(snapshot_tag);
    let ratio = if ratio.is_finite() && ratio > 0.0 {
        ratio
    } else {
        0.3
    };
    format!(
        "(() => {{ {DESCRIBE} for (const old of Array.from(document.querySelectorAll('[data-fastink-ref]'))) old.removeAttribute('data-fastink-ref'); const root = document.documentElement; if (root) root.setAttribute('data-fastink-doc', {doc_token}); const total = document.querySelectorAll('*').length; const limit = Math.max({min_changes}, Math.floor(total * {ratio})); window.__fastinkDoc = {{ token: {doc_token}, changed: 0, limit: limit }}; try {{ if (window.__fastinkObserver) window.__fastinkObserver.disconnect(); const observer = new MutationObserver((records) => {{ let changed = 0; for (const record of records) {{ changed += (record.addedNodes ? record.addedNodes.length : 0) + (record.removedNodes ? record.removedNodes.length : 0); }} if (window.__fastinkDoc) window.__fastinkDoc.changed += changed; }}); if (root) observer.observe(root, {{ childList: true, subtree: true }}); window.__fastinkObserver = observer; }} catch (error) {{}} const elements = Array.from(document.querySelectorAll({selector})).slice(0, {MAX_ELEMENTS}); const tag = {snapshot_tag}; return elements.map((el, index) => {{ const ref = 'e' + (index + 1); el.setAttribute('data-fastink-ref', ref + '#' + tag); const item = describe(el); item.ref_id = ref; item.token = ref + '#' + tag; return item; }}); }})()"
    )
}

/// JavaScript that checks a ref's document token, mutation budget and
/// presence, returning one of `ok`, `stale_document`, `stale_dom` or
/// `element_gone` together with the element descriptor when `ok`.
pub fn ref_probe_script(token: &str, doc_token: &str) -> String {
    let doc_token = literal(doc_token);
    let selector = literal(&format!(
        "[data-fastink-ref=\"{}\"]",
        token.replace('\\', "\\\\").replace('"', "\\\"")
    ));
    format!(
        "(() => {{ {DESCRIBE} const root = document.documentElement; const doc = root ? root.getAttribute('data-fastink-doc') : null; if (doc !== {doc_token}) return {{ state: 'stale_document', doc: doc }}; const state = window.__fastinkDoc || null; if (state && state.changed >= state.limit) return {{ state: 'stale_dom', changed: state.changed, limit: state.limit }}; const el = document.querySelector({selector}); if (!el) return {{ state: 'element_gone', changed: state ? state.changed : 0 }}; return {{ state: 'ok', changed: state ? state.changed : 0, element: describe(el) }}; }})()"
    )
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
    fn xpath_role_and_ref_scripts_are_built_and_validated() {
        let xpath = query_script(&LocatorQuery::xpath("//li[@data-kind='b']")).unwrap();
        assert!(xpath.contains("document.evaluate(\"//li[@data-kind='b']\""));
        assert!(xpath.contains("const limit = 1;"));
        let all = query_script(&LocatorQuery::xpath_all("//li")).unwrap();
        assert!(all.contains(&format!("const limit = {MAX_ELEMENTS};")));
        assert!(matches!(
            query_script(&LocatorQuery::xpath("  ")),
            Err(DomError::InvalidQuery(_))
        ));

        let role = query_script(&LocatorQuery::Role {
            role: "BUTTON".into(),
            name: Some("Submit Order".into()),
            exact: true,
        })
        .unwrap();
        assert!(role.contains("const wanted = \"button\";"));
        assert!(role.contains("const wantedName = \"submit order\";"));
        assert!(role.contains("__fi_role(el) !== wanted"));
        assert!(matches!(
            query_script(&LocatorQuery::Role {
                role: " ".into(),
                name: None,
                exact: false
            }),
            Err(DomError::InvalidQuery(_))
        ));

        let reference = query_script(&LocatorQuery::Ref {
            ref_id: "e3".into(),
        })
        .unwrap();
        assert!(reference.contains("document.querySelector(\"[data-fastink-ref=\\\"e3\\\"]\")"));
        assert!(matches!(
            query_script(&LocatorQuery::Ref { ref_id: "".into() }),
            Err(DomError::InvalidQuery(_))
        ));
    }

    #[test]
    fn element_script_returns_the_element_for_every_channel() {
        let css = element_script(&LocatorQuery::css("#go")).unwrap();
        assert!(css.contains("document.querySelector(\"#go\")"));
        let xpath = element_script(&LocatorQuery::xpath("//li[@data-kind='b']")).unwrap();
        assert!(xpath.contains("XPathResult.FIRST_ORDERED_NODE_TYPE"));
        assert!(xpath.contains("document.evaluate(\"//li[@data-kind='b']\""));
        let role = element_script(&LocatorQuery::role("button", Some("Submit".into()))).unwrap();
        assert!(role.contains("__fi_role(el) !== wanted"));
        assert!(role.contains("const wanted = \"button\""));
        let reference = element_script(&LocatorQuery::Ref {
            ref_id: "e1#d1v1".into(),
        })
        .unwrap();
        assert!(reference.contains("data-fastink-ref=\\\"e1#d1v1\\\""));
        let point = element_script(&LocatorQuery::Point { x: 1.0, y: 2.0 }).unwrap();
        assert!(point.contains("document.elementFromPoint(1, 2)"));
        assert!(matches!(
            element_script(&LocatorQuery::xpath("  ")),
            Err(DomError::InvalidQuery(_))
        ));
    }

    #[test]
    fn snapshot_and_probe_scripts_carry_versioned_tokens() {
        let snapshot = ref_snapshot_script(None, "s1:p1:d1", "d1v1", 32, 0.3);
        assert!(snapshot.contains("MutationObserver"));
        assert!(snapshot.contains("data-fastink-doc"));
        assert!(snapshot.contains("data-fastink-ref"));
        assert!(snapshot.contains("const total = document.querySelectorAll('*').length"));
        assert!(snapshot.contains("e' + (index + 1)"));
        let custom = ref_snapshot_script(Some("#go"), "s1:p1:d1", "d1v2", 32, 0.3);
        assert!(custom.contains("document.querySelectorAll(\"#go\")"));

        let probe = ref_probe_script("e1#d1v1", "s1:p1:d1");
        assert!(probe.contains("[data-fastink-ref=\\\"e1#d1v1\\\"]"));
        assert!(probe.contains("state: 'stale_document'"));
        assert!(probe.contains("state: 'stale_dom'"));
        assert!(probe.contains("state: 'element_gone'"));
        assert!(probe.contains("state: 'ok'"));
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
