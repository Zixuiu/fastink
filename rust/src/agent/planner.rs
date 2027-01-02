//! Task planning and result verification.
//!
//! The planner asks the model for a structured plan (goal, steps, success
//! criteria) once per run, and the runtime re-plans whenever a step fails
//! verification or the success criteria are not met yet.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::browser::{BrowserError, PageState};
use super::provider::ChatMessage;
use super::tools::ToolInvocation;
use crate::browser::BoxFuture;

pub const PLANNER_PROMPT: &str = "\
You are the planning stage of a browser automation agent. \
Given the task and the current page, respond with a single JSON object and nothing else: \
{\"goal\": string, \"steps\": [string], \"success\": {\"url_contains\": string|null, \"text_contains\": string|null}}. \
Keep the steps short and ordered; use null for a success criterion you cannot infer.";

pub const EXECUTOR_PROMPT: &str = "\
You are the execution stage of FastInk's browser agent. You act on a real web page only through the provided tools. \
Observe before acting when you do not know the page, prefer stable refs or selectors, and call finish_task only after \
the page shows the planned success state. Call escalate_to_human when a human is required (captcha, confirmation, \
credentials, ambiguity). Never invent page content: rely on tool results.";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SuccessCriteria {
    #[serde(default)]
    pub url_contains: Option<String>,
    #[serde(default)]
    pub text_contains: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Plan {
    #[serde(default)]
    pub goal: String,
    #[serde(default)]
    pub steps: Vec<String>,
    #[serde(default)]
    pub success: SuccessCriteria,
    #[serde(default)]
    pub revision: u32,
}

impl Plan {
    pub fn from_content(content: &str, fallback_goal: &str) -> Self {
        let json =
            extract_json_object(content).and_then(|raw| serde_json::from_str::<Value>(&raw).ok());
        let mut plan = match json {
            Some(value) => plan_from_value(&value),
            None => Plan::default(),
        };
        if plan.goal.trim().is_empty() {
            plan.goal = fallback_goal.to_owned();
        }
        plan
    }

    pub fn check(&self, state: Option<&PageState>) -> Result<(), String> {
        let Some(state) = state else {
            if self.success.url_contains.is_some() || self.success.text_contains.is_some() {
                return Err("no page state has been observed yet".into());
            }
            return Ok(());
        };
        if let Some(expected) = &self.success.url_contains {
            if !state.url.contains(expected.as_str()) {
                return Err(format!("url `{}` does not contain `{expected}`", state.url));
            }
        }
        if let Some(expected) = &self.success.text_contains {
            if !state.text.contains(expected.as_str()) {
                return Err(format!("page text does not contain `{expected}`"));
            }
        }
        Ok(())
    }

    pub fn summary(&self) -> String {
        let mut out = format!("{}", self.goal);
        for (index, step) in self.steps.iter().enumerate() {
            out.push_str(&format!(" {}. {};", index + 1, step));
        }
        out
    }
}

fn plan_from_value(value: &Value) -> Plan {
    let mut plan = Plan::default();
    plan.goal = value
        .get("goal")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .chars()
        .take(300)
        .collect();
    if let Some(steps) = value.get("steps").and_then(Value::as_array) {
        plan.steps = steps
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|step| !step.is_empty())
            .take(12)
            .map(str::to_owned)
            .collect();
    }
    let success = value
        .get("success")
        .or_else(|| value.get("success_criteria"));
    if let Some(success) = success {
        plan.success.url_contains = success
            .get("url_contains")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        plan.success.text_contains = success
            .get("text_contains")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
    }
    plan
}

fn extract_json_object(content: &str) -> Option<String> {
    let start = content.find('{')?;
    let end = content.rfind('}')?;
    if end < start {
        return None;
    }
    Some(content[start..=end].to_owned())
}

pub fn planner_messages(task: &str, state: Option<&PageState>) -> Vec<ChatMessage> {
    let page = state
        .map(PageState::summary)
        .unwrap_or_else(|| "No page observed yet.".to_owned());
    vec![
        ChatMessage::system(PLANNER_PROMPT),
        ChatMessage::user(format!("Task: {task}\n\nCurrent page:\n{page}")),
    ]
}

pub struct VerifyContext {
    pub action: Option<ToolInvocation>,
    pub before: Option<PageState>,
    pub after: Option<PageState>,
    pub action_ok: bool,
    pub action_error: Option<BrowserError>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyReport {
    pub passed: bool,
    pub reason: String,
}

impl VerifyReport {
    pub fn passed() -> Self {
        Self {
            passed: true,
            reason: String::new(),
        }
    }

    pub fn failed(reason: impl Into<String>) -> Self {
        Self {
            passed: false,
            reason: reason.into(),
        }
    }
}

pub trait Verifier: Send + Sync {
    fn verify<'a>(&'a self, context: &'a VerifyContext) -> BoxFuture<'a, VerifyReport>;
}

/// Programmatic post-action verification: the action must have succeeded,
/// mutating actions must leave the page ready, and observe must return
/// readable content.
pub struct DefaultVerifier;

impl Verifier for DefaultVerifier {
    fn verify<'a>(&'a self, context: &'a VerifyContext) -> BoxFuture<'a, VerifyReport> {
        Box::pin(async move {
            if !context.action_ok {
                return VerifyReport::failed(
                    context
                        .action_error
                        .as_ref()
                        .map(ToString::to_string)
                        .unwrap_or_else(|| "action failed".into()),
                );
            }
            let Some(action) = &context.action else {
                return VerifyReport::passed();
            };
            match action {
                ToolInvocation::Observe | ToolInvocation::Locate { .. } => {
                    if action.name() == super::tools::TOOL_OBSERVE {
                        let empty = context
                            .after
                            .as_ref()
                            .is_none_or(|state| state.text.trim().is_empty());
                        if empty {
                            return VerifyReport::failed("observe returned no visible content");
                        }
                    }
                    VerifyReport::passed()
                }
                ToolInvocation::OpenUrl { .. }
                | ToolInvocation::Click { .. }
                | ToolInvocation::Type { .. }
                | ToolInvocation::Submit { .. }
                | ToolInvocation::Scroll { .. }
                | ToolInvocation::Wait { .. } => match &context.after {
                    Some(state) if state.ready => VerifyReport::passed(),
                    Some(_) => VerifyReport::failed(format!(
                        "page is not ready after {}",
                        action.describe()
                    )),
                    None => VerifyReport::failed(format!(
                        "no page state available after {}",
                        action.describe()
                    )),
                },
                ToolInvocation::Screenshot
                | ToolInvocation::FinishTask { .. }
                | ToolInvocation::Escalate { .. } => VerifyReport::passed(),
            }
        })
    }
}
