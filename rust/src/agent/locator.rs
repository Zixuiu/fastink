//! Element location: CSS selector, engine ref id or a viewport point.
//!
//! This is the minimal locator used until the shared ElementLocator lands;
//! the `Locator` enum and `resolve` entry point are the interface it will
//! replace, so actions only ever depend on those two.

use serde::de::{self, Deserializer};
use serde::Deserialize;
use serde_json::{json, Value};

use super::input::Point;
use super::PageDriver;

/// Interactive elements enumerated for `Locator::Ref("eN")`, 1-based.
pub const REF_CANDIDATES: &str =
    "a[href], button, input, select, textarea, [role=\"button\"], [role=\"link\"]";

#[derive(Clone, Debug, PartialEq)]
pub enum Locator {
    Selector(String),
    Ref(String),
    Point { x: f64, y: f64 },
}

impl Locator {
    pub fn selector(selector: impl Into<String>) -> Locator {
        Locator::Selector(selector.into())
    }

    pub fn is_element(&self) -> bool {
        !matches!(self, Locator::Point { .. })
    }

    pub fn describe(&self) -> String {
        match self {
            Locator::Selector(selector) => format!("selector {selector}"),
            Locator::Ref(id) => format!("ref {id}"),
            Locator::Point { x, y } => format!("point ({x}, {y})"),
        }
    }
}

impl<'de> Deserialize<'de> for Locator {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        match value {
            Value::String(text) => {
                if let Some(id) = text.strip_prefix("ref:") {
                    Ok(Locator::Ref(id.to_string()))
                } else {
                    Ok(Locator::Selector(text))
                }
            }
            Value::Object(map) => {
                if let Some(selector) = map.get("selector").and_then(Value::as_str) {
                    Ok(Locator::Selector(selector.to_string()))
                } else if let Some(id) = map.get("ref").and_then(Value::as_str) {
                    Ok(Locator::Ref(id.to_string()))
                } else if let (Some(x), Some(y)) = (
                    map.get("x").and_then(Value::as_f64),
                    map.get("y").and_then(Value::as_f64),
                ) {
                    Ok(Locator::Point { x, y })
                } else {
                    Err(de::Error::custom(
                        "locator needs selector, ref or x/y coordinates",
                    ))
                }
            }
            _ => Err(de::Error::custom("locator must be a string or an object")),
        }
    }
}

/// The located element's state, enough for every action and check.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resolved {
    pub found: bool,
    pub visible: bool,
    pub enabled: bool,
    pub occluded: bool,
    pub in_viewport: bool,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub tag: String,
    pub text: String,
    pub value: Option<String>,
    pub checked: Option<bool>,
    pub focused: bool,
    /// Set when the ref was issued by a snapshot but its element is gone.
    pub stale: Option<String>,
}

impl Resolved {
    pub fn point(&self) -> Point {
        Point {
            x: self.x,
            y: self.y,
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "found": self.found,
            "visible": self.visible,
            "enabled": self.enabled,
            "occluded": self.occluded,
            "in_viewport": self.in_viewport,
            "x": self.x,
            "y": self.y,
            "width": self.width,
            "height": self.height,
            "tag": self.tag,
            "text": self.text,
            "value": self.value,
            "checked": self.checked,
            "focused": self.focused,
            "stale": self.stale,
        })
    }

    pub fn from_value(value: &Value) -> Resolved {
        Resolved {
            found: value.get("found").and_then(Value::as_bool).unwrap_or(false),
            visible: value
                .get("visible")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            enabled: value
                .get("enabled")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            occluded: value
                .get("occluded")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            in_viewport: value
                .get("in_viewport")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            x: value.get("x").and_then(Value::as_f64).unwrap_or(0.0),
            y: value.get("y").and_then(Value::as_f64).unwrap_or(0.0),
            width: value.get("width").and_then(Value::as_f64).unwrap_or(0.0),
            height: value.get("height").and_then(Value::as_f64).unwrap_or(0.0),
            tag: value
                .get("tag")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            text: value
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            value: value.get("value").and_then(Value::as_str).map(String::from),
            checked: value.get("checked").and_then(Value::as_bool),
            focused: value
                .get("focused")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            stale: value.get("stale").and_then(Value::as_str).map(String::from),
        }
    }
}

/// Shared JS helpers: describe an element (geometry, visibility, hit test).
pub const DESCRIBE_HELPER: &str = r#"
const __fd_visible = (el) => {
  if (!el) return false;
  let rect = null;
  try { rect = el.getBoundingClientRect(); } catch (error) {}
  if (!rect || !(rect.width > 0) || !(rect.height > 0)) return false;
  let style = null;
  try {
    const view = el.ownerDocument && el.ownerDocument.defaultView;
    style = view ? view.getComputedStyle(el) : null;
  } catch (error) {}
  if (style && (style.visibility === 'hidden' || style.display === 'none' || style.opacity === '0')) return false;
  return true;
};
const __fd_ref = (id) => {
  const state = (typeof window !== 'undefined' && window.__fastinkRefs) || null;
  if (state && state.refs && state.refs[id]) {
    try { return document['querySelector']('[data-fastink-ref="' + id + '"]'); } catch (error) { return null; }
  }
  if (!state) {
    const index = parseInt(String(id).slice(1), 10) - 1;
    if (index >= 0) {
      try { return Array.from(document.querySelectorAll('a[href], button'))[index] || null; } catch (error) { return null; }
    }
  }
  return null;
};
const __fd_describe = (el) => {
  if (!el) return { found: false };
  let rect = { left: 0, top: 0, width: 0, height: 0 };
  try { rect = el.getBoundingClientRect(); } catch (error) {}
  const width = Math.max(0, Number(rect.width) || 0);
  const height = Math.max(0, Number(rect.height) || 0);
  const x = (Number(rect.left) || 0) + width / 2;
  const y = (Number(rect.top) || 0) + height / 2;
  const visible = __fd_visible(el);
  const enabled = !el.disabled && el.getAttribute('aria-disabled') !== 'true';
  let occluded = false;
  let hit_tag = null;
  if (visible) {
    try {
      const hit = el.ownerDocument.elementFromPoint(x, y);
      if (hit && hit !== el && !el.contains(hit) && !hit.contains(el)) {
        occluded = true;
        hit_tag = String(hit.tagName || '').toLowerCase();
      }
    } catch (error) {}
  }
  let view = null;
  try { view = el.ownerDocument ? el.ownerDocument.defaultView : window; } catch (error) {}
  const in_viewport = visible && x >= 0 && y >= 0
    && x <= ((view && view.innerWidth) || 0) && y <= ((view && view.innerHeight) || 0);
  const text = String(el.innerText !== undefined ? el.innerText : (el.textContent || '')).trim();
  return {
    found: true,
    visible: visible,
    enabled: enabled,
    occluded: occluded,
    hit_tag: hit_tag,
    in_viewport: in_viewport,
    x: x,
    y: y,
    width: width,
    height: height,
    tag: String(el.tagName || '').toLowerCase(),
    text: text.slice(0, 4000),
    value: el.value === undefined ? null : String(el.value),
    checked: el.checked === undefined ? null : Boolean(el.checked),
    focused: el.ownerDocument ? el.ownerDocument.activeElement === el : false,
  };
};
"#;

/// JS expression evaluating to the located element or `null` (points have no
/// element expression).
pub fn element_expression(locator: &Locator) -> Option<String> {
    match locator {
        Locator::Selector(selector) => Some(format!(
            "document.querySelector({})",
            Value::String(selector.clone())
        )),
        Locator::Ref(id) => {
            if !is_ref_id(id) {
                return None;
            }
            Some(format!("__fd_ref({})", Value::String(id.clone())))
        }
        Locator::Point { .. } => None,
    }
}

fn is_ref_id(id: &str) -> bool {
    id.strip_prefix('e')
        .and_then(|digits| digits.parse::<usize>().ok())
        .is_some_and(|index| index >= 1)
}

/// Wrap JS body statements in an IIFE that includes the describe helpers.
pub fn wrap(body: &str) -> String {
    format!(
        "(() => {{\n{helpers}\n{body}\n}})()",
        helpers = DESCRIBE_HELPER
    )
}

/// Resolve a locator to element state.
pub async fn resolve(driver: &dyn PageDriver, locator: &Locator) -> Result<Resolved, String> {
    let expression = resolve_script(locator);
    let value = driver.evaluate(&expression).await?;
    Ok(Resolved::from_value(&value))
}

pub fn resolve_script(locator: &Locator) -> String {
    match locator {
        Locator::Point { x, y } => {
            let body = format!(
                r#"
  const x = {x};
  const y = {y};
  let el = null;
  try {{ el = document.elementFromPoint(x, y); }} catch (error) {{}}
  return {{
    found: true, visible: true, enabled: true, occluded: false, in_viewport: true,
    x: x, y: y, width: 0, height: 0,
    tag: el ? String(el.tagName || '').toLowerCase() : '',
    text: el ? String(el.textContent || '').trim().slice(0, 4000) : '',
    value: null, checked: null, focused: false,
  }};"#
            );
            wrap(&body)
        }
        Locator::Ref(id) => {
            let id_json = Value::String(id.clone()).to_string();
            let body = format!(
                r#"
  const id = {id_json};
  const state = (typeof window !== 'undefined' && window.__fastinkRefs) || null;
  const issued = !!(state && state.refs && state.refs[id]);
  const el = __fd_ref(id);
  if (!el) return {{ found: false, stale: issued ? 'removed' : null }};
  return __fd_describe(el);"#
            );
            wrap(&body)
        }
        _ => {
            let expression = element_expression(locator).unwrap_or_else(|| "null".to_string());
            let body = format!("  return __fd_describe({expression});");
            wrap(&body)
        }
    }
}

/// Scroll the located element to the centre of the viewport.
pub async fn scroll_into_view(driver: &dyn PageDriver, locator: &Locator) -> Result<bool, String> {
    let Some(expression) = element_expression(locator) else {
        return Ok(false);
    };
    let body = format!(
        r#"
  const el = {expression};
  if (!el) return false;
  try {{ el.scrollIntoView({{ block: 'center', inline: 'center' }}); }} catch (error) {{}}
  return true;"#
    );
    let value = driver.evaluate(&wrap(&body)).await?;
    Ok(value == Value::Bool(true))
}
