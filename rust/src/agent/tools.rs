//! Model-facing tool catalog and argument parsing. Page tools mirror the
//! browser capability list (open / observe / locate / click / type / submit /
//! scroll / screenshot / wait) plus two control tools (finish, escalate).

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::browser::{Locator, WaitCondition};

pub const TOOL_OPEN_URL: &str = "browser_open_url";
pub const TOOL_OBSERVE: &str = "browser_observe";
pub const TOOL_LOCATE: &str = "browser_locate";
pub const TOOL_CLICK: &str = "browser_click";
pub const TOOL_TYPE: &str = "browser_type";
pub const TOOL_SUBMIT: &str = "browser_submit";
pub const TOOL_SCROLL: &str = "browser_scroll";
pub const TOOL_SCREENSHOT: &str = "browser_screenshot";
pub const TOOL_WAIT: &str = "browser_wait";
pub const TOOL_FINISH: &str = "finish_task";
pub const TOOL_ESCALATE: &str = "escalate_to_human";

const DEFAULT_WAIT_TIMEOUT_MS: u64 = 5_000;
const MAX_WAIT_TIMEOUT_MS: u64 = 60_000;
const MAX_SCROLL_PX: i64 = 20_000;
const MAX_TEXT_LEN: usize = 8_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

fn locator_properties() -> Value {
    json!({
        "type": "object",
        "properties": {
            "selector": {
                "type": "string",
                "description": "CSS selector for the element"
            },
            "ref": {
                "type": "string",
                "description": "Element ref reported by browser_observe or browser_locate"
            },
            "text": {
                "type": "string",
                "description": "Visible text of the element (fallback locator)"
            },
            "role": {
                "type": "string",
                "description": "ARIA role such as button or link"
            },
            "name": {
                "type": "string",
                "description": "Accessible name used together with role"
            }
        }
    })
}

fn with_locator(required: &[&str]) -> Value {
    let mut schema = locator_properties();
    let mut properties = match schema.get("properties").cloned() {
        Some(Value::Object(map)) => map,
        _ => serde_json::Map::new(),
    };
    if required.contains(&"text") {
        properties.insert(
            "text".into(),
            json!({
                "type": "string",
                "description": "Text to type into the element"
            }),
        );
    }
    if required.contains(&"url") {
        properties.insert(
            "url".into(),
            json!({
                "type": "string",
                "description": "Absolute http(s) URL to open"
            }),
        );
    }
    schema["properties"] = Value::Object(properties);
    if !required.is_empty() {
        schema["required"] = json!(required);
    }
    schema
}

pub fn page_tool_specs() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: TOOL_OPEN_URL.into(),
            description: "Open an absolute http(s) URL in the browser and return the new page state.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "url": {
                        "type": "string",
                        "description": "Absolute http(s) URL to open"
                    }
                },
                "required": ["url"]
            }),
        },
        ToolSpec {
            name: TOOL_OBSERVE.into(),
            description: "Read the current page state: url, title, readiness, visible text and element refs.".into(),
            parameters: json!({"type": "object", "properties": {}}),
        },
        ToolSpec {
            name: TOOL_LOCATE.into(),
            description: "Locate one element by selector, ref, visible text or role and report its summary.".into(),
            parameters: with_locator(&[]),
        },
        ToolSpec {
            name: TOOL_CLICK.into(),
            description: "Click an element located by selector, ref, visible text or role.".into(),
            parameters: with_locator(&[]),
        },
        ToolSpec {
            name: TOOL_TYPE.into(),
            description: "Type text into an input element located by selector, ref, visible text or role.".into(),
            parameters: with_locator(&["text"]),
        },
        ToolSpec {
            name: TOOL_SUBMIT.into(),
            description: "Submit the form that contains the located element.".into(),
            parameters: with_locator(&[]),
        },
        ToolSpec {
            name: TOOL_SCROLL.into(),
            description: "Scroll the page vertically by delta_px (positive scrolls down) and return the page state.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "delta_px": {
                        "type": "integer",
                        "description": "Vertical scroll delta in pixels"
                    }
                },
                "required": ["delta_px"]
            }),
        },
        ToolSpec {
            name: TOOL_SCREENSHOT.into(),
            description: "Capture a screenshot of the current viewport.".into(),
            parameters: json!({"type": "object", "properties": {}}),
        },
        ToolSpec {
            name: TOOL_WAIT.into(),
            description: "Wait until text appears, a selector is present, or the url contains a fragment; returns the page state.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "text": {"type": "string", "description": "Wait until this text is visible"},
                    "selector": {"type": "string", "description": "Wait until this CSS selector matches"},
                    "url_contains": {"type": "string", "description": "Wait until the url contains this fragment"},
                    "timeout_ms": {
                        "type": "integer",
                        "description": "Maximum wait in milliseconds (default 5000)"
                    }
                }
            }),
        },
    ]
}

pub fn control_tool_specs() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: TOOL_FINISH.into(),
            description:
                "Declare the task complete once the success criteria are met on the current page."
                    .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "summary": {
                        "type": "string",
                        "description": "Short summary of what was accomplished"
                    }
                },
                "required": ["summary"]
            }),
        },
        ToolSpec {
            name: TOOL_ESCALATE.into(),
            description:
                "Report a blocker and ask a human to confirm, take over, or unlock the next step."
                    .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "reason": {
                        "type": "string",
                        "description": "Why the agent cannot continue without a human"
                    }
                },
                "required": ["reason"]
            }),
        },
    ]
}

pub fn all_tool_specs() -> Vec<ToolSpec> {
    let mut specs = page_tool_specs();
    specs.extend(control_tool_specs());
    specs
}

#[derive(Clone, Debug, PartialEq)]
pub enum ToolInvocation {
    OpenUrl {
        url: String,
    },
    Observe,
    Locate {
        candidates: Vec<Locator>,
    },
    Click {
        candidates: Vec<Locator>,
    },
    Type {
        candidates: Vec<Locator>,
        text: String,
    },
    Submit {
        candidates: Vec<Locator>,
    },
    Scroll {
        delta_px: i64,
    },
    Screenshot,
    Wait {
        condition: WaitCondition,
        timeout_ms: u64,
    },
    FinishTask {
        summary: String,
    },
    Escalate {
        reason: String,
    },
}

impl ToolInvocation {
    pub fn parse(name: &str, arguments: &Value) -> Result<Self, String> {
        let empty = Value::Object(serde_json::Map::new());
        let arguments = if arguments.is_null() {
            &empty
        } else {
            arguments
        };
        if !arguments.is_object() {
            return Err(format!("{name}: arguments must be a JSON object"));
        }
        match name {
            TOOL_OPEN_URL => {
                let url = required_string(arguments, "url", name)?;
                let parsed = reqwest::Url::parse(&url)
                    .map_err(|_| format!("{name}: url must be a valid absolute http(s) URL"))?;
                if !matches!(parsed.scheme(), "http" | "https") {
                    return Err(format!("{name}: url must use http or https"));
                }
                Ok(ToolInvocation::OpenUrl {
                    url: parsed.to_string(),
                })
            }
            TOOL_OBSERVE => Ok(ToolInvocation::Observe),
            TOOL_LOCATE => Ok(ToolInvocation::Locate {
                candidates: locator_candidates(arguments, name)?,
            }),
            TOOL_CLICK => Ok(ToolInvocation::Click {
                candidates: locator_candidates(arguments, name)?,
            }),
            TOOL_TYPE => Ok(ToolInvocation::Type {
                candidates: locator_candidates(arguments, name)?,
                text: required_string(arguments, "text", name)?,
            }),
            TOOL_SUBMIT => Ok(ToolInvocation::Submit {
                candidates: locator_candidates(arguments, name)?,
            }),
            TOOL_SCROLL => {
                let delta = arguments
                    .get("delta_px")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| format!("{name}: delta_px is required"))?;
                Ok(ToolInvocation::Scroll {
                    delta_px: delta.clamp(-MAX_SCROLL_PX, MAX_SCROLL_PX),
                })
            }
            TOOL_SCREENSHOT => Ok(ToolInvocation::Screenshot),
            TOOL_WAIT => {
                let condition = if let Some(text) = optional_string(arguments, "text") {
                    WaitCondition::Text { text }
                } else if let Some(selector) = optional_string(arguments, "selector") {
                    WaitCondition::Selector { selector }
                } else if let Some(fragment) = optional_string(arguments, "url_contains") {
                    WaitCondition::UrlContains { fragment }
                } else {
                    return Err(format!(
                        "{name}: one of text, selector or url_contains is required"
                    ));
                };
                let timeout_ms = arguments
                    .get("timeout_ms")
                    .and_then(Value::as_u64)
                    .unwrap_or(DEFAULT_WAIT_TIMEOUT_MS)
                    .clamp(1, MAX_WAIT_TIMEOUT_MS);
                Ok(ToolInvocation::Wait {
                    condition,
                    timeout_ms,
                })
            }
            TOOL_FINISH => Ok(ToolInvocation::FinishTask {
                summary: required_string(arguments, "summary", name)?,
            }),
            TOOL_ESCALATE => Ok(ToolInvocation::Escalate {
                reason: required_string(arguments, "reason", name)?,
            }),
            _ => Err(format!("unknown tool: {name}")),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            ToolInvocation::OpenUrl { .. } => TOOL_OPEN_URL,
            ToolInvocation::Observe => TOOL_OBSERVE,
            ToolInvocation::Locate { .. } => TOOL_LOCATE,
            ToolInvocation::Click { .. } => TOOL_CLICK,
            ToolInvocation::Type { .. } => TOOL_TYPE,
            ToolInvocation::Submit { .. } => TOOL_SUBMIT,
            ToolInvocation::Scroll { .. } => TOOL_SCROLL,
            ToolInvocation::Screenshot => TOOL_SCREENSHOT,
            ToolInvocation::Wait { .. } => TOOL_WAIT,
            ToolInvocation::FinishTask { .. } => TOOL_FINISH,
            ToolInvocation::Escalate { .. } => TOOL_ESCALATE,
        }
    }

    /// Actions that change page state and therefore need a fresh observation
    /// before the result can be verified.
    pub fn is_mutating(&self) -> bool {
        matches!(
            self,
            ToolInvocation::OpenUrl { .. }
                | ToolInvocation::Click { .. }
                | ToolInvocation::Type { .. }
                | ToolInvocation::Submit { .. }
                | ToolInvocation::Scroll { .. }
        )
    }

    pub fn describe(&self) -> String {
        match self {
            ToolInvocation::OpenUrl { url } => format!("open {url}"),
            ToolInvocation::Observe => "observe".into(),
            ToolInvocation::Locate { candidates } => {
                format!("locate {}", describe_locators(candidates))
            }
            ToolInvocation::Click { candidates } => {
                format!("click {}", describe_locators(candidates))
            }
            ToolInvocation::Type { candidates, text } => {
                format!(
                    "type \"{}\" into {}",
                    text.chars().take(40).collect::<String>(),
                    describe_locators(candidates)
                )
            }
            ToolInvocation::Submit { candidates } => {
                format!("submit {}", describe_locators(candidates))
            }
            ToolInvocation::Scroll { delta_px } => format!("scroll {delta_px}px"),
            ToolInvocation::Screenshot => "screenshot".into(),
            ToolInvocation::Wait { timeout_ms, .. } => format!("wait up to {timeout_ms}ms"),
            ToolInvocation::FinishTask { summary } => format!("finish: {summary}"),
            ToolInvocation::Escalate { reason } => format!("escalate: {reason}"),
        }
    }
}

fn describe_locators(candidates: &[Locator]) -> String {
    let keys: Vec<String> = candidates.iter().map(Locator::key).collect();
    keys.join(" | ")
}

fn required_string(arguments: &Value, key: &str, tool: &str) -> Result<String, String> {
    optional_string(arguments, key).ok_or_else(|| format!("{tool}: {key} is required"))
}

fn optional_string(arguments: &Value, key: &str) -> Option<String> {
    arguments
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(MAX_TEXT_LEN).collect())
}

fn locator_candidates(arguments: &Value, tool: &str) -> Result<Vec<Locator>, String> {
    let mut candidates = Vec::new();
    if let Some(reference) = optional_string(arguments, "ref") {
        candidates.push(Locator::Ref { reference });
    }
    if let Some(selector) = optional_string(arguments, "selector") {
        candidates.push(Locator::Css { selector });
    }
    if tool != TOOL_TYPE {
        if let Some(text) = optional_string(arguments, "text") {
            candidates.push(Locator::Text { text });
        }
    }
    if let Some(role) = optional_string(arguments, "role") {
        candidates.push(Locator::Role {
            role,
            name: optional_string(arguments, "name"),
        });
    }
    if candidates.is_empty() && tool == TOOL_TYPE {
        // For browser_type the `text` argument is the text to type, so a
        // locator must be provided separately.
        return Err(format!(
            "{tool}: provide ref, selector, role or a locator text"
        ));
    }
    if candidates.is_empty() {
        return Err(format!(
            "{tool}: provide one of ref, selector, text or role"
        ));
    }
    Ok(candidates)
}
