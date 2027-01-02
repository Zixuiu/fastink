//! Natural-language page task execution: a pluggable `Planner` turns a task
//! string into a sequence of `TaskAction`s, and `execute` runs them over the
//! shared `BrowserPage` contract step by step. The built-in deterministic
//! planner needs no model; an OpenAI-compatible or Ollama provider can be
//! configured through environment variables and falls back to it on failure.

use std::future::Future;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::browser::BoxFuture;

use super::{ActionResult, BrowserPage, Locator, StateChange};

pub const DEFAULT_MAX_STEPS: usize = 12;
pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;
pub const MAX_STEPS_LIMIT: usize = 50;
pub const MAX_TIMEOUT_MS: u64 = 600_000;
const MODEL_TIMEOUT: Duration = Duration::from_secs(10);

fn default_max_steps() -> usize {
    DEFAULT_MAX_STEPS
}

fn default_timeout_ms() -> u64 {
    DEFAULT_TIMEOUT_MS
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskLimits {
    #[serde(default = "default_max_steps")]
    pub max_steps: usize,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
}

impl Default for TaskLimits {
    fn default() -> Self {
        Self {
            max_steps: DEFAULT_MAX_STEPS,
            timeout_ms: DEFAULT_TIMEOUT_MS,
        }
    }
}

/// Wire request of `POST /page/task`.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskRequest {
    pub session: Option<String>,
    pub task: String,
    pub url: Option<String>,
    pub limits: TaskLimits,
}

impl TaskRequest {
    /// Parse the JSON request body; both `limits.{max_steps,timeout_ms}` and
    /// the flat aliases are accepted, as well as `session` / `session_id`.
    pub fn from_payload(payload: &Value) -> Result<Self, String> {
        let task = payload
            .get("task")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        if task.is_empty() {
            return Err("task is required".into());
        }
        let session = payload
            .get("session")
            .or_else(|| payload.get("session_id"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        let url = payload
            .get("url")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        let limits = payload.get("limits").and_then(Value::as_object);
        let max_steps = limits
            .and_then(|limits| limits.get("max_steps"))
            .or_else(|| payload.get("max_steps"))
            .and_then(Value::as_u64)
            .unwrap_or(DEFAULT_MAX_STEPS as u64) as usize;
        let timeout_ms = limits
            .and_then(|limits| limits.get("timeout_ms"))
            .or_else(|| payload.get("timeout_ms"))
            .and_then(Value::as_u64)
            .unwrap_or(DEFAULT_TIMEOUT_MS);
        if !(1..=MAX_STEPS_LIMIT).contains(&max_steps) {
            return Err(format!(
                "limits.max_steps must be between 1 and {MAX_STEPS_LIMIT}"
            ));
        }
        if !(1..=MAX_TIMEOUT_MS).contains(&timeout_ms) {
            return Err(format!(
                "limits.timeout_ms must be between 1 and {MAX_TIMEOUT_MS}"
            ));
        }
        Ok(Self {
            session,
            task: task.to_string(),
            url,
            limits: TaskLimits {
                max_steps,
                timeout_ms,
            },
        })
    }
}

/// One interactive element of a snapshot with its semantic annotation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SemanticElement {
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default, rename = "type")]
    pub input_type: Option<String>,
    #[serde(default, rename = "dom_id")]
    pub id: Option<String>,
    #[serde(default)]
    pub placeholder: Option<String>,
    #[serde(default)]
    pub href: Option<String>,
    #[serde(default)]
    pub selector: Option<String>,
    #[serde(default)]
    pub actions: Vec<String>,
    #[serde(default)]
    pub visible: bool,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub clickable: bool,
    #[serde(default)]
    pub in_viewport: bool,
    #[serde(default)]
    pub form: Option<Value>,
    #[serde(default, rename = "ref", skip_serializing_if = "Option::is_none")]
    pub ref_id: Option<String>,
}

impl SemanticElement {
    pub fn ref_id(&self) -> &str {
        self.ref_id.as_deref().unwrap_or("")
    }
}

/// Turn a snapshot `data.refs` map into an ordered element list.
pub fn elements_from_snapshot(data: &Value) -> Vec<SemanticElement> {
    let Some(map) = data.get("refs").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut entries: Vec<(&String, &Value)> = map.iter().collect();
    entries.sort_by_key(|(key, _)| {
        key.strip_prefix('e')
            .and_then(|rest| rest.parse::<usize>().ok())
            .unwrap_or(usize::MAX)
    });
    let mut elements = Vec::with_capacity(entries.len());
    for (key, value) in entries {
        if let Ok(mut element) = serde_json::from_value::<SemanticElement>(value.clone()) {
            element.ref_id = Some(key.clone());
            elements.push(element);
        }
    }
    elements
}

/// How a planned action names its target: semantic hints resolved against the
/// latest snapshot, or an explicit locator channel.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TargetSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    #[serde(default, rename = "ref", skip_serializing_if = "Option::is_none")]
    pub ref_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
}

impl TargetSpec {
    fn is_empty(&self) -> bool {
        self.role.as_deref().unwrap_or("").is_empty()
            && self.name.as_deref().unwrap_or("").is_empty()
            && self.text.as_deref().unwrap_or("").is_empty()
            && self.placeholder.as_deref().unwrap_or("").is_empty()
            && self.selector.as_deref().unwrap_or("").is_empty()
            && self.ref_id.as_deref().unwrap_or("").is_empty()
    }

    fn describe(&self) -> String {
        let mut parts = Vec::new();
        if let Some(role) = &self.role {
            parts.push(format!("role={role}"));
        }
        if let Some(name) = &self.name {
            parts.push(format!("name={name}"));
        }
        if let Some(text) = &self.text {
            parts.push(format!("text={text}"));
        }
        if let Some(placeholder) = &self.placeholder {
            parts.push(format!("placeholder={placeholder}"));
        }
        if let Some(selector) = &self.selector {
            parts.push(format!("selector={selector}"));
        }
        if let Some(ref_id) = &self.ref_id {
            parts.push(format!("ref={ref_id}"));
        }
        if parts.is_empty() {
            "empty target".into()
        } else {
            parts.join(",")
        }
    }
}

/// One planned action. The JSON form is `{"op":"click","target":{...}}`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum TaskAction {
    Navigate {
        url: String,
    },
    Click {
        target: TargetSpec,
    },
    Fill {
        target: TargetSpec,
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
    Snapshot,
}

impl TaskAction {
    pub fn op(&self) -> &'static str {
        match self {
            TaskAction::Navigate { .. } => "navigate",
            TaskAction::Click { .. } => "click",
            TaskAction::Fill { .. } => "fill",
            TaskAction::TypeText { .. } => "type_text",
            TaskAction::PressKey { .. } => "press_key",
            TaskAction::Scroll { .. } => "scroll",
            TaskAction::Screenshot { .. } => "screenshot",
            TaskAction::Snapshot => "snapshot",
        }
    }

    fn target(&self) -> Option<&TargetSpec> {
        match self {
            TaskAction::Click { target } | TaskAction::Fill { target, .. } => Some(target),
            _ => None,
        }
    }
}

/// Pluggable planner: task text (+ current element semantics) to action list.
pub trait Planner: Send + Sync {
    fn name(&self) -> String;

    fn plan<'a>(
        &'a self,
        task: &'a str,
        elements: &'a [SemanticElement],
    ) -> BoxFuture<'a, Result<Vec<TaskAction>, String>>;
}

/// Built-in deterministic planner: keyword + semantic-label matching, no
/// network. Every clause of the task maps to one action; when nothing matches
/// it fails instead of guessing.
pub struct DeterministicPlanner;

impl Planner for DeterministicPlanner {
    fn name(&self) -> String {
        "deterministic".into()
    }

    fn plan<'a>(
        &'a self,
        task: &'a str,
        _elements: &'a [SemanticElement],
    ) -> BoxFuture<'a, Result<Vec<TaskAction>, String>> {
        Box::pin(async move { parse_task(task) })
    }
}

// ---------------------------------------------------------------------------
// Deterministic planner parsing
// ---------------------------------------------------------------------------

const CONNECTORS: &[&str] = &["然后", "接着", "随后", "之后", "and then", "then"];

const CLAUSE_VERBS: &[&str] = &[
    "点击",
    "单击",
    "点一下",
    "勾选",
    "取消勾选",
    "选中",
    "输入",
    "填入",
    "填写",
    "键入",
    "打开",
    "访问",
    "浏览",
    "前往",
    "截图",
    "截屏",
    "滚动",
    "下滑",
    "上滑",
    "回车",
    "按",
    "click",
    "fill",
    "type",
    "enter",
    "press",
    "scroll",
    "screenshot",
    "navigate",
    "open ",
    "go to ",
    "visit ",
    "check ",
    "select ",
];

fn strip_leading_connector(text: &str) -> &str {
    let trimmed = text.trim_start();
    for connector in [
        "然后",
        "接着",
        "随后",
        "之后",
        "并且",
        "并",
        "再",
        "and then ",
        "then ",
    ] {
        if let Some(rest) = trimmed.strip_prefix(connector) {
            return rest.trim_start();
        }
    }
    trimmed
}

fn starts_with_verb(text: &str) -> bool {
    let rest = strip_leading_connector(text);
    let lower = rest.to_lowercase();
    if CLAUSE_VERBS
        .iter()
        .any(|verb| lower.starts_with(&verb.to_lowercase()))
    {
        return true;
    }
    let locative = ["在", "向", "往"]
        .iter()
        .any(|prefix| lower.starts_with(prefix));
    let fill_verb = ["输入", "填入", "填写", "键入"]
        .iter()
        .any(|verb| lower.contains(verb));
    locative && fill_verb
}

fn split_clauses(task: &str) -> Vec<String> {
    let chars: Vec<char> = task.chars().collect();
    let mut clauses = Vec::new();
    let mut current = String::new();
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if matches!(ch, '。' | '；' | ';' | '\n' | '\r') {
            clauses.push(std::mem::take(&mut current));
            index += 1;
            continue;
        }
        if ch == ',' || ch == '，' {
            let rest: String = chars[index + 1..].iter().collect();
            if starts_with_verb(&rest) {
                clauses.push(std::mem::take(&mut current));
                index += 1;
                continue;
            }
        }
        let rest: String = chars[index..].iter().collect();
        let rest_lower = rest.to_lowercase();
        if !current.trim().is_empty() {
            if let Some(connector) = CONNECTORS
                .iter()
                .find(|connector| rest_lower.starts_with(*connector))
            {
                clauses.push(std::mem::take(&mut current));
                index += connector.chars().count();
                continue;
            }
        } else if let Some(connector) = CONNECTORS
            .iter()
            .find(|connector| rest_lower.starts_with(*connector))
        {
            index += connector.chars().count();
            continue;
        }
        current.push(ch);
        index += 1;
    }
    if !current.trim().is_empty() {
        clauses.push(current);
    }
    clauses
}

fn strip_quotes(text: &str) -> String {
    let trimmed = text.trim();
    for (open, close) in [
        ('"', '"'),
        ('\'', '\''),
        ('「', '」'),
        ('【', '】'),
        ('“', '”'),
        ('《', '》'),
    ] {
        if let Some(inner) = trimmed
            .strip_prefix(open)
            .and_then(|rest| rest.strip_suffix(close))
        {
            return inner.trim().to_string();
        }
    }
    trimmed.to_string()
}

fn normalize_text(text: &str) -> String {
    let lower = text.trim().to_lowercase();
    let collapsed: String = lower.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed
        .trim_matches(|ch: char| {
            ch.is_whitespace()
                || matches!(
                    ch,
                    '.' | ',' | '!' | '?' | ':' | ';' | '。' | '，' | '！' | '？'
                )
        })
        .to_string()
}

fn extract_url(text: &str) -> Option<String> {
    for token in text.split_whitespace() {
        let cleaned = token
            .trim_matches(|ch: char| matches!(ch, '"' | '\'' | '「' | '」' | '，' | ',' | '。'));
        if cleaned.starts_with("http://") || cleaned.starts_with("https://") {
            return Some(cleaned.to_string());
        }
    }
    None
}

const ROLE_HINTS: &[(&str, &str)] = &[
    ("复选框", "checkbox"),
    ("checkbox", "checkbox"),
    ("单选框", "radio"),
    ("radio", "radio"),
    ("下拉框", "select"),
    ("下拉", "select"),
    ("select", "select"),
    ("按钮", "button"),
    ("button", "button"),
    ("链接", "link"),
    ("link", "link"),
    ("输入框", "textbox"),
    ("文本框", "textbox"),
    ("搜索框", "textbox"),
    ("textbox", "textbox"),
    ("输入", "textbox"),
    ("框", "textbox"),
    ("box", "textbox"),
    ("field", "textbox"),
];

const TARGET_SUFFIXES: &[&str] = &[
    "输入框",
    "文本框",
    "搜索框",
    "按钮",
    "链接",
    "复选框",
    "单选框",
    "下拉框",
    "框",
    "button",
    "link",
    "checkbox",
    "radio",
    "select",
    "input",
    "field",
    "box",
];

fn clean_target_name(raw: &str) -> String {
    let mut name = strip_quotes(raw).trim().to_string();
    for prefix in ["the ", "a ", "an "] {
        if name.to_lowercase().starts_with(prefix) {
            name = name[prefix.len()..].trim().to_string();
        }
    }
    let trimmed_lower = name.to_lowercase();
    for suffix in TARGET_SUFFIXES {
        if trimmed_lower.ends_with(suffix) && name.chars().count() > suffix.chars().count() {
            let cut = name.len() - suffix.len();
            if name.is_char_boundary(cut) {
                name = name[..cut].trim().to_string();
                break;
            }
        }
    }
    name.trim().to_string()
}

fn guess_role(raw: &str) -> Option<String> {
    let lower = raw.to_lowercase();
    for (needle, role) in ROLE_HINTS {
        if lower.contains(needle) {
            return Some((*role).to_string());
        }
    }
    None
}

fn make_target(raw: &str, default_role: Option<&str>) -> TargetSpec {
    let name = clean_target_name(raw);
    let role = guess_role(raw).or_else(|| default_role.map(str::to_string));
    if name.is_empty() && role.is_none() {
        return TargetSpec::default();
    }
    TargetSpec {
        role,
        name: if name.is_empty() { None } else { Some(name) },
        ..TargetSpec::default()
    }
}

fn parse_key(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let named: &[(&str, &str)] = &[
        ("回车", "Enter"),
        ("enter", "Enter"),
        ("制表", "Tab"),
        ("tab", "Tab"),
        ("退出", "Escape"),
        ("取消", "Escape"),
        ("escape", "Escape"),
        ("空格", "Space"),
        ("space", "Space"),
        ("退格", "Backspace"),
        ("backspace", "Backspace"),
        ("del", "Delete"),
        ("delete", "Delete"),
        ("下箭头", "ArrowDown"),
        ("arrowdown", "ArrowDown"),
        ("arrowdown", "ArrowDown"),
        ("上箭头", "ArrowUp"),
        ("arrowup", "ArrowUp"),
        ("control+a", "Control+a"),
        ("ctrl+a", "Control+a"),
    ];
    for (needle, key) in named {
        if lower.contains(needle) {
            return Some((*key).to_string());
        }
    }
    None
}

fn parse_clause(clause: &str) -> Option<TaskAction> {
    let lower = clause.to_lowercase();
    let trimmed = clause.trim();

    // navigate
    if let Some(url) = extract_url(trimmed) {
        let navigate_verb = [
            "打开", "访问", "浏览", "前往", "go to", "open", "navigate", "visit",
        ]
        .iter()
        .any(|verb| lower.contains(verb));
        if navigate_verb || normalize_text(trimmed) == url.to_lowercase() {
            return Some(TaskAction::Navigate { url });
        }
    }

    // fill / type: "在{t}输入{v}", "fill {t} with {v}", "type {v} into {t}"
    if let Some(action) = parse_fill(trimmed, &lower) {
        return Some(action);
    }

    // click
    if let Some(action) = parse_click(trimmed, &lower) {
        return Some(action);
    }

    // press_key
    if lower.contains("按")
        || lower.contains("press")
        || lower.contains("回车")
        || lower.contains("enter")
    {
        if let Some(key) = parse_key(&lower) {
            let is_press = lower.contains("按")
                || lower.contains("press")
                || lower.contains("回车")
                || lower.contains("enter");
            if is_press {
                return Some(TaskAction::PressKey { key });
            }
        }
    }

    // scroll
    if ["滚动", "下滑", "上滑", "scroll"]
        .iter()
        .any(|verb| lower.contains(verb))
    {
        let amount = trimmed
            .split(|ch: char| !ch.is_ascii_digit())
            .filter_map(|token| token.parse::<i64>().ok())
            .next()
            .unwrap_or(600)
            .abs();
        let up = lower.contains("上滑") || lower.contains("向上") || lower.contains("up");
        let delta = if up { -amount } else { amount };
        return Some(TaskAction::Scroll { delta_px: delta });
    }

    // screenshot
    if ["截图", "截屏", "screenshot", "screen shot"]
        .iter()
        .any(|verb| lower.contains(verb))
    {
        let full_page = ["全页", "整页", "full"]
            .iter()
            .any(|word| lower.contains(word));
        return Some(TaskAction::Screenshot { full_page });
    }

    None
}

fn parse_fill(clause: &str, lower: &str) -> Option<TaskAction> {
    let chinese_verbs = ["填入", "填写", "输入", "键入"];
    let verb_pos = chinese_verbs.iter().find_map(|verb| clause.find(verb));
    if let Some(pos) = verb_pos {
        let before = &clause[..pos];
        let verb_len = chinese_verbs
            .iter()
            .find(|verb| clause[pos..].starts_with(**verb))
            .map(|verb| verb.len())
            .unwrap_or(0);
        let after = clause[pos + verb_len..].trim();
        let value = strip_quotes(after);
        if value.is_empty() {
            return None;
        }
        if let Some(at) = before.rfind(['在', '向', '往']) {
            let mut target_raw = before[at + '在'.len_utf8()..].trim();
            for filler in ["里面", "中", "里"] {
                if let Some(stripped) = target_raw.strip_suffix(filler) {
                    target_raw = stripped.trim();
                }
            }
            if !target_raw.is_empty() {
                let target = make_target(target_raw, Some("textbox"));
                return Some(TaskAction::Fill {
                    target,
                    text: value,
                });
            }
        }
        if before.trim().is_empty() {
            return Some(TaskAction::TypeText { text: value });
        }
        return None;
    }

    // English: fill <target> with <value>
    if let Some(pos) = lower.find("fill ") {
        let rest = clause[pos + 5..].trim();
        if let Some(split) = rest.to_lowercase().find(" with ") {
            let target_raw = rest[..split].trim();
            let value = strip_quotes(rest[split + 6..].trim());
            if !target_raw.is_empty() && !value.is_empty() {
                let target = make_target(target_raw, Some("textbox"));
                return Some(TaskAction::Fill {
                    target,
                    text: value,
                });
            }
        }
    }
    // English: type <value> into <target>
    for verb in ["type ", "enter "] {
        if let Some(pos) = lower.find(verb) {
            let rest = clause[pos + verb.len()..].trim();
            if let Some(split) = rest.to_lowercase().find(" into ") {
                let value = strip_quotes(rest[..split].trim());
                let target_raw = rest[split + 6..].trim();
                if !target_raw.is_empty() && !value.is_empty() {
                    let target = make_target(target_raw, Some("textbox"));
                    return Some(TaskAction::Fill {
                        target,
                        text: value,
                    });
                }
            } else if verb == "type " {
                let value = strip_quotes(rest);
                if !value.is_empty() {
                    return Some(TaskAction::TypeText { text: value });
                }
            }
        }
    }
    None
}

fn parse_click(clause: &str, lower: &str) -> Option<TaskAction> {
    let verbs = [
        "取消勾选",
        "点击",
        "单击",
        "点一下",
        "勾选",
        "选中",
        "click ",
    ];
    let mut verb_pos = None;
    let mut verb_len = 0;
    for verb in verbs {
        if let Some(pos) = lower.find(verb) {
            if verb_pos.is_none_or(|current| pos < current) {
                verb_pos = Some(pos);
                verb_len = verb.len();
            }
        }
    }
    if lower.starts_with("click") && verb_pos.is_none() {
        verb_pos = Some(0);
        verb_len = 5;
    }
    let verb_pos = verb_pos?;
    if lower.starts_with("click ") && verb_pos == 0 {
        verb_len = 5;
    }
    let raw = clause[verb_pos + verb_len..].trim();
    let mut target = make_target(raw, None);
    if raw.contains("勾选") || lower.contains("勾选") || lower.contains("check ") {
        target.role = Some("checkbox".into());
    }
    if target.is_empty() {
        // "click" without a description: fall back to a submit-style button
        target.role = Some("button".into());
    }
    Some(TaskAction::Click { target })
}

/// Parse a task string into actions with the deterministic rules.
pub fn parse_task(task: &str) -> Result<Vec<TaskAction>, String> {
    let mut actions = Vec::new();
    for clause in split_clauses(task) {
        let trimmed = clause.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(action) = parse_clause(trimmed) {
            actions.push(action);
        }
    }
    if actions.is_empty() {
        return Err(format!("planner could not parse task: {task}"));
    }
    Ok(actions)
}

// ---------------------------------------------------------------------------
// Optional model planner (OpenAI-compatible / Ollama)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Provider {
    OpenAi {
        base: String,
        key: String,
        model: String,
    },
    Ollama {
        base: String,
        model: String,
    },
}

impl Provider {
    fn label(&self) -> &'static str {
        match self {
            Provider::OpenAi { .. } => "openai",
            Provider::Ollama { .. } => "ollama",
        }
    }
}

fn env_nonempty(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn provider_from_env() -> Option<Provider> {
    let forced = env_nonempty("FASTINK_PLANNER").map(|value| value.to_lowercase());
    if forced.as_deref() == Some("deterministic") || forced.as_deref() == Some("off") {
        return None;
    }
    let openai = || {
        let key = env_nonempty("OPENAI_API_KEY")?;
        let base = env_nonempty("OPENAI_BASE_URL")
            .unwrap_or_else(|| "https://api.openai.com/v1".to_string());
        let model = env_nonempty("OPENAI_MODEL").unwrap_or_else(|| "gpt-4o-mini".to_string());
        Some(Provider::OpenAi {
            base: base.trim_end_matches('/').to_string(),
            key,
            model,
        })
    };
    let ollama = || {
        let base = env_nonempty("OLLAMA_HOST")
            .or_else(|| env_nonempty("OLLAMA_BASE_URL"))
            .or_else(|| env_nonempty("OLLAMA_MODEL").map(|_| "http://127.0.0.1:11434".into()))?;
        let base = if base.starts_with("http://") || base.starts_with("https://") {
            base
        } else {
            format!("http://{base}")
        };
        let model = env_nonempty("OLLAMA_MODEL").unwrap_or_else(|| "llama3.2".to_string());
        Some(Provider::Ollama {
            base: base.trim_end_matches('/').to_string(),
            model,
        })
    };
    match forced.as_deref() {
        Some("openai") => openai(),
        Some("ollama") => ollama(),
        _ => openai().or_else(ollama),
    }
}

struct ModelPlanner {
    provider: Provider,
    client: reqwest::Client,
}

impl ModelPlanner {
    fn new(provider: Provider) -> Self {
        Self {
            provider,
            client: reqwest::Client::new(),
        }
    }

    fn prompt(task: &str, elements: &[SemanticElement]) -> String {
        let mut list = String::new();
        for element in elements.iter().take(40) {
            list.push_str(&format!(
                "- ref={} role={} name=\"{}\" text=\"{}\" placeholder=\"{}\" selector=\"{}\" actions={}\n",
                element.ref_id(),
                element.role,
                element.name,
                element.text.clone().unwrap_or_default(),
                element.placeholder.clone().unwrap_or_default(),
                element.selector.clone().unwrap_or_default(),
                element.actions.join(",")
            ));
        }
        format!(
            "Translate the web task into a JSON object {{\"steps\":[...]}} using only these ops:\n\
{{\"op\":\"navigate\",\"url\":\"http://...\"}}\n\
{{\"op\":\"click\",\"target\":{{\"role\":\"button\",\"name\":\"...\"}}}}\n\
{{\"op\":\"fill\",\"target\":{{\"role\":\"textbox\",\"name\":\"...\"}},\"text\":\"...\"}}\n\
{{\"op\":\"type_text\",\"text\":\"...\"}}\n\
{{\"op\":\"press_key\",\"key\":\"Enter\"}}\n\
{{\"op\":\"scroll\",\"delta_px\":600}}\n\
{{\"op\":\"screenshot\",\"full_page\":false}}\n\
Targets match by role/name/text/placeholder, or explicitly selector/ref.\n\
Task: {task}\nElements:\n{list}\nReturn only the JSON object."
        )
    }

    async fn request(&self, system: &str, user: &str) -> Result<String, String> {
        match &self.provider {
            Provider::OpenAi { base, key, model } => {
                let url = format!("{base}/chat/completions");
                let body = json!({
                    "model": model,
                    "temperature": 0,
                    "messages": [
                        {"role": "system", "content": system},
                        {"role": "user", "content": user}
                    ]
                });
                let response = self
                    .client
                    .post(&url)
                    .bearer_auth(key)
                    .json(&body)
                    .send()
                    .await
                    .map_err(|error| format!("openai request failed: {error}"))?;
                let status = response.status();
                let value: Value = response
                    .json()
                    .await
                    .map_err(|error| format!("openai reply was not JSON: {error}"))?;
                if !status.is_success() {
                    return Err(format!("openai returned HTTP {status}"));
                }
                value
                    .pointer("/choices/0/message/content")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| "openai reply has no message content".to_string())
            }
            Provider::Ollama { base, model } => {
                let url = format!("{base}/api/chat");
                let body = json!({
                    "model": model,
                    "stream": false,
                    "format": "json",
                    "messages": [
                        {"role": "system", "content": system},
                        {"role": "user", "content": user}
                    ]
                });
                let response = self
                    .client
                    .post(&url)
                    .json(&body)
                    .send()
                    .await
                    .map_err(|error| format!("ollama request failed: {error}"))?;
                let status = response.status();
                let value: Value = response
                    .json()
                    .await
                    .map_err(|error| format!("ollama reply was not JSON: {error}"))?;
                if !status.is_success() {
                    return Err(format!("ollama returned HTTP {status}"));
                }
                value
                    .pointer("/message/content")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| "ollama reply has no message content".to_string())
            }
        }
    }
}

fn strip_code_fence(text: &str) -> String {
    let trimmed = text.trim();
    if let Some(rest) = trimmed.strip_prefix("```") {
        let rest = rest.trim_start_matches(|ch: char| ch.is_ascii_alphanumeric());
        let rest = rest.trim_start_matches('\n');
        return rest.trim_end_matches("```").trim().to_string();
    }
    trimmed.to_string()
}

fn parse_plan_json(content: &str) -> Result<Vec<TaskAction>, String> {
    let text = strip_code_fence(content);
    let value: Value =
        serde_json::from_str(&text).map_err(|error| format!("model plan is not JSON: {error}"))?;
    let steps = match &value {
        Value::Array(items) => items.clone(),
        Value::Object(map) => map
            .get("steps")
            .and_then(Value::as_array)
            .cloned()
            .ok_or_else(|| "model plan has no steps array".to_string())?,
        _ => return Err("model plan must be an object or array".into()),
    };
    if steps.is_empty() {
        return Err("model plan has no steps".into());
    }
    let mut actions = Vec::with_capacity(steps.len());
    for step in steps {
        let action: TaskAction = serde_json::from_value(step)
            .map_err(|error| format!("model step is invalid: {error}"))?;
        actions.push(action);
    }
    Ok(actions)
}

impl Planner for ModelPlanner {
    fn name(&self) -> String {
        self.provider.label().to_string()
    }

    fn plan<'a>(
        &'a self,
        task: &'a str,
        elements: &'a [SemanticElement],
    ) -> BoxFuture<'a, Result<Vec<TaskAction>, String>> {
        Box::pin(async move {
            let system = "You are a deterministic web automation planner. Reply with JSON only.";
            let user = Self::prompt(task, elements);
            let content = self.request(system, &user).await?;
            parse_plan_json(&content)
        })
    }
}

async fn plan_with_fallback(
    task: &str,
    elements: &[SemanticElement],
) -> (Vec<TaskAction>, String, Option<String>) {
    let mut planner_error = None;
    if let Some(provider) = provider_from_env() {
        let planner = ModelPlanner::new(provider.clone());
        match tokio::time::timeout(MODEL_TIMEOUT, planner.plan(task, elements)).await {
            Ok(Ok(actions)) if !actions.is_empty() => {
                return (actions, provider.label().to_string(), None)
            }
            Ok(Ok(_)) => planner_error = Some("model plan was empty".to_string()),
            Ok(Err(error)) => planner_error = Some(error),
            Err(_) => {
                planner_error = Some(format!(
                    "model planning timed out after {}ms",
                    MODEL_TIMEOUT.as_millis()
                ))
            }
        }
    }
    let fallback = DeterministicPlanner;
    match fallback.plan(task, elements).await {
        Ok(actions) => (actions, "deterministic".to_string(), planner_error),
        Err(error) => (
            Vec::new(),
            "deterministic".to_string(),
            Some(match planner_error {
                Some(model_error) => format!("{model_error}; {error}"),
                None => error,
            }),
        ),
    }
}

// ---------------------------------------------------------------------------
// Execution over BrowserPage
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskStepReport {
    pub index: usize,
    pub op: String,
    pub action: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<TargetSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locator: Option<Locator>,
    #[serde(default)]
    pub resolved: Value,
    pub attempt: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_of: Option<usize>,
    pub strategy: String,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_change: Option<StateChange>,
    #[serde(default)]
    pub data: Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskReport {
    pub task: String,
    pub planner: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planner_error: Option<String>,
    pub elapsed_ms: u64,
    pub limits: TaskLimits,
    pub steps: Vec<TaskStepReport>,
}

struct Resolution {
    locator: Locator,
    alternate: Option<Locator>,
    resolved: Value,
}

fn role_matches(want: &str, actual: &str) -> bool {
    let want = want.trim().to_lowercase();
    let actual = actual.trim().to_lowercase();
    if want == actual {
        return true;
    }
    match want.as_str() {
        "textbox" => actual == "searchbox" || actual == "textbox",
        "searchbox" => actual == "searchbox" || actual == "textbox",
        "select" => actual == "select" || actual == "combobox",
        "combobox" => actual == "select" || actual == "combobox",
        _ => false,
    }
}

fn element_candidates(element: &SemanticElement) -> Vec<String> {
    let mut values = Vec::new();
    for raw in [
        Some(element.name.as_str()),
        element.text.as_deref(),
        element.placeholder.as_deref(),
        element.id.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        let normalized = normalize_text(raw);
        if !normalized.is_empty() {
            values.push(normalized);
        }
    }
    values
}

fn match_score(element: &SemanticElement, target: &TargetSpec, loose: bool) -> Option<i32> {
    let mut score = 0i32;
    let role = target.role.as_deref().unwrap_or("");
    if !role.is_empty() {
        if !role_matches(role, &element.role) {
            return None;
        }
        score += 20;
    }
    let mut wants = Vec::new();
    for value in [&target.name, &target.text, &target.placeholder] {
        if let Some(text) = value.as_deref().map(normalize_text) {
            if !text.is_empty() {
                wants.push(text);
            }
        }
    }
    if wants.is_empty() {
        if role.is_empty() {
            return None;
        }
    } else {
        let candidates = element_candidates(element);
        let mut total = 0i32;
        for want in &wants {
            let mut best = 0i32;
            for candidate in &candidates {
                if candidate == want {
                    best = best.max(60);
                } else if loose
                    && !candidate.is_empty()
                    && !want.is_empty()
                    && (candidate.contains(want.as_str()) || want.contains(candidate.as_str()))
                {
                    best = best.max(30);
                }
            }
            if best == 0 {
                return None;
            }
            total += best;
        }
        score += total;
    }
    if element.visible && element.clickable {
        score += 5;
    } else if element.visible {
        score += 2;
    } else if loose {
        score -= 10;
    } else {
        score -= 50;
    }
    Some(score)
}

fn match_target<'a>(
    elements: &'a [SemanticElement],
    target: &TargetSpec,
    loose: bool,
) -> Option<&'a SemanticElement> {
    let mut scored: Vec<(i32, &SemanticElement)> = elements
        .iter()
        .filter_map(|element| match_score(element, target, loose).map(|score| (score, element)))
        .collect();
    scored.sort_by(|left, right| right.0.cmp(&left.0));
    scored.first().map(|(_, element)| *element)
}

fn resolved_element_json(element: &SemanticElement) -> Value {
    json!({
        "ref": element.ref_id,
        "role": element.role,
        "name": element.name,
        "selector": element.selector,
        "actions": element.actions,
        "visible": element.visible,
        "enabled": element.enabled,
        "clickable": element.clickable,
        "in_viewport": element.in_viewport,
        "form": element.form,
    })
}

fn locator_for(element: &SemanticElement) -> Result<Locator, String> {
    if let Some(selector) = element.selector.as_deref().filter(|s| !s.trim().is_empty()) {
        return Ok(Locator {
            selector: Some(selector.to_string()),
            ..Locator::default()
        });
    }
    if let Some(ref_id) = element.ref_id.as_deref().filter(|s| !s.trim().is_empty()) {
        return Ok(Locator {
            ref_id: Some(ref_id.to_string()),
            ..Locator::default()
        });
    }
    Err(format!(
        "element `{}` has no usable selector or ref",
        element.name
    ))
}

fn alternate_locator(element: &SemanticElement, primary: &Locator) -> Option<Locator> {
    if primary.selector.is_some() {
        if let Some(ref_id) = element.ref_id.as_deref().filter(|s| !s.trim().is_empty()) {
            return Some(Locator {
                ref_id: Some(ref_id.to_string()),
                ..Locator::default()
            });
        }
    } else if let Some(selector) = element.selector.as_deref().filter(|s| !s.trim().is_empty()) {
        return Some(Locator {
            selector: Some(selector.to_string()),
            ..Locator::default()
        });
    }
    None
}

fn resolve_target(
    elements: &[SemanticElement],
    target: &TargetSpec,
    loose: bool,
    prefer_alternate: bool,
) -> Result<Resolution, String> {
    if target.is_empty() {
        return Err("empty target".into());
    }
    if let Some(selector) = target
        .selector
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let element = elements
            .iter()
            .find(|element| element.selector.as_deref() == Some(selector));
        let alternate = element
            .and_then(|element| element.ref_id.as_deref())
            .filter(|ref_id| !ref_id.is_empty())
            .map(|ref_id| Locator {
                ref_id: Some(ref_id.to_string()),
                ..Locator::default()
            });
        let primary = Locator {
            selector: Some(selector.to_string()),
            ..Locator::default()
        };
        let (locator, alternate) = if prefer_alternate {
            match alternate {
                Some(alternate) => (alternate, Some(primary)),
                None => (primary, None),
            }
        } else {
            (primary, alternate)
        };
        return Ok(Resolution {
            locator,
            alternate,
            resolved: element.map(resolved_element_json).unwrap_or(Value::Null),
        });
    }
    if let Some(ref_id) = target
        .ref_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let element = elements
            .iter()
            .find(|element| element.ref_id.as_deref() == Some(ref_id));
        let alternate = element
            .and_then(|element| element.selector.as_deref())
            .filter(|selector| !selector.is_empty())
            .map(|selector| Locator {
                selector: Some(selector.to_string()),
                ..Locator::default()
            });
        let primary = Locator {
            ref_id: Some(ref_id.to_string()),
            ..Locator::default()
        };
        let (locator, alternate) = if prefer_alternate {
            match alternate {
                Some(alternate) => (alternate, Some(primary)),
                None => (primary, None),
            }
        } else {
            (primary, alternate)
        };
        return Ok(Resolution {
            locator,
            alternate,
            resolved: element.map(resolved_element_json).unwrap_or(Value::Null),
        });
    }
    let element = match_target(elements, target, loose)
        .ok_or_else(|| format!("no element matches target {}", target.describe()))?;
    let primary = locator_for(element)?;
    let alternate = alternate_locator(element, &primary);
    let (locator, alternate) = if prefer_alternate {
        match alternate {
            Some(alternate) => (alternate, Some(primary)),
            None => (primary, None),
        }
    } else {
        (primary, alternate)
    };
    Ok(Resolution {
        locator,
        alternate,
        resolved: resolved_element_json(element),
    })
}

fn is_locator_failure(reason: &str) -> bool {
    [
        "matched no element",
        "does not exist on the page",
        "no layout box",
        "zero-size box",
        "invalid ref",
        "invalid selector",
        "no element matches target",
        "has no usable selector",
        "SyntaxError",
        "Failed to execute",
    ]
    .iter()
    .any(|needle| reason.contains(needle))
}

struct TaskExecution {
    session_id: String,
    owned_session: bool,
    planner: String,
    planner_error: Option<String>,
    task: String,
    limits: TaskLimits,
    steps: Vec<TaskStepReport>,
    last_change: Option<StateChange>,
    started: Instant,
    deadline: tokio::time::Instant,
}

impl TaskExecution {
    fn elapsed_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    fn timeout_reason(&self) -> String {
        format!("task timed out after {}ms", self.limits.timeout_ms)
    }

    async fn finish<P: BrowserPage>(
        &mut self,
        page: &P,
        ok: bool,
        reason: Option<String>,
    ) -> ActionResult {
        if self.owned_session {
            let _ =
                tokio::time::timeout(Duration::from_secs(5), page.close(&self.session_id)).await;
        }
        let report = TaskReport {
            task: self.task.clone(),
            planner: self.planner.clone(),
            planner_error: self.planner_error.clone(),
            elapsed_ms: self.elapsed_ms(),
            limits: self.limits.clone(),
            steps: std::mem::take(&mut self.steps),
        };
        let mut result = if ok {
            ActionResult::success("task")
        } else {
            ActionResult::failure("task", reason.unwrap_or_else(|| "task failed".to_string()))
        };
        result = result
            .with_session(&self.session_id)
            .with_data(serde_json::to_value(&report).unwrap_or(Value::Null));
        if let Some(change) = self.last_change.take() {
            result = result.with_state(change);
        }
        result
    }

    fn record(
        &mut self,
        index: usize,
        action: &TaskAction,
        locator: Option<Locator>,
        resolved: Value,
        attempt: usize,
        retry_of: Option<usize>,
        strategy: &str,
        outcome: StepOutcome,
    ) {
        if let Some(change) = &outcome.state_change {
            if change.changed {
                self.last_change = Some(change.clone());
            }
        }
        self.steps.push(TaskStepReport {
            index,
            op: action.op().to_string(),
            action: outcome.action,
            target: action.target().cloned(),
            locator,
            resolved,
            attempt,
            retry_of,
            strategy: strategy.to_string(),
            ok: outcome.ok,
            reason: outcome.reason,
            state_change: outcome.state_change,
            data: outcome.data,
        });
    }
}

struct StepOutcome {
    ok: bool,
    action: String,
    reason: Option<String>,
    state_change: Option<StateChange>,
    data: Value,
}

impl StepOutcome {
    fn from_result(op: &str, result: ActionResult) -> Self {
        Self {
            ok: result.ok,
            action: if result.action.is_empty() {
                op.to_string()
            } else {
                result.action
            },
            reason: result.reason,
            state_change: result.state_change,
            data: result.data,
        }
    }

    fn failure(op: &str, reason: impl Into<String>) -> Self {
        Self {
            ok: false,
            action: op.to_string(),
            reason: Some(reason.into()),
            state_change: None,
            data: Value::Null,
        }
    }

    fn timed_out(op: &str, reason: String) -> Self {
        Self::failure(op, reason)
    }
}

async fn within<F: Future>(deadline: tokio::time::Instant, future: F) -> Result<F::Output, ()> {
    tokio::time::timeout_at(deadline, future)
        .await
        .map_err(|_| ())
}

async fn snapshot_elements<P: BrowserPage>(
    page: &P,
    session: &str,
    deadline: tokio::time::Instant,
) -> Result<Result<Vec<SemanticElement>, String>, ()> {
    match within(deadline, page.snapshot(session, None)).await {
        Err(()) => Err(()),
        Ok(result) => {
            if result.ok {
                Ok(Ok(elements_from_snapshot(&result.data)))
            } else {
                Ok(Err(result
                    .reason
                    .unwrap_or_else(|| "snapshot failed".to_string())))
            }
        }
    }
}

async fn perform_located<P: BrowserPage>(
    page: &P,
    session: &str,
    action: &TaskAction,
    locator: &Locator,
    deadline: tokio::time::Instant,
) -> Result<ActionResult, ()> {
    match action {
        TaskAction::Click { .. } => within(deadline, page.click(session, locator, None)).await,
        TaskAction::Fill { text, .. } => {
            within(deadline, page.fill(session, locator, text, None)).await
        }
        _ => unreachable!("perform_located only handles click and fill"),
    }
}

pub async fn execute<P: BrowserPage>(page: &P, request: TaskRequest) -> ActionResult {
    let started = Instant::now();
    let deadline = tokio::time::Instant::now() + Duration::from_millis(request.limits.timeout_ms);
    let limits = request.limits.clone();

    // 1. Session: reuse the caller's, or open a private one and close it later.
    let (session_id, owned_session) = match request.session.clone() {
        Some(session) => (session, false),
        None => match within(deadline, page.open()).await {
            Err(()) => {
                return ActionResult::failure(
                    "task",
                    format!("task timed out after {}ms", limits.timeout_ms),
                )
                .with_data(json!({
                    "task": request.task,
                    "planner": "deterministic",
                    "elapsed_ms": started.elapsed().as_millis() as u64,
                    "limits": limits,
                    "steps": [],
                }));
            }
            Ok(opened) if opened.ok => match opened.session_id.clone() {
                Some(id) if !id.is_empty() => (id, true),
                _ => {
                    return ActionResult::failure("task", "open returned no session_id")
                        .with_data(json!({"steps": []}))
                }
            },
            Ok(opened) => {
                return ActionResult::failure(
                    "task",
                    opened
                        .reason
                        .unwrap_or_else(|| "failed to open a page session".to_string()),
                )
                .with_data(json!({"steps": []}))
            }
        },
    };

    let mut execution = TaskExecution {
        session_id,
        owned_session,
        planner: "deterministic".into(),
        planner_error: None,
        task: request.task.clone(),
        limits,
        steps: Vec::new(),
        last_change: None,
        started,
        deadline,
    };

    let mut elements: Vec<SemanticElement> = Vec::new();
    let mut cache_valid = false;
    let mut step_index = 0usize;

    // 2. Implicit navigation when `url` is supplied.
    let mut planned: Vec<TaskAction> = Vec::new();
    if let Some(url) = request.url.clone() {
        planned.push(TaskAction::Navigate { url });
    }

    // 3. Snapshot + plan (after the implicit navigation so the model sees the
    //    destination page).
    let mut prefixed_nav = if request.url.is_some() {
        Some(planned.remove(0))
    } else {
        None
    };
    if let Some(navigate) = prefixed_nav.take() {
        step_index += 1;
        if step_index > execution.limits.max_steps {
            return execution
                .finish(
                    page,
                    false,
                    Some(format!(
                        "max_steps reached ({})",
                        execution.limits.max_steps
                    )),
                )
                .await;
        }
        let outcome = match within(
            execution.deadline,
            page.navigate(&execution.session_id, url_of(&navigate), None),
        )
        .await
        {
            Err(()) => {
                let reason = execution.timeout_reason();
                execution.record(
                    step_index,
                    &navigate,
                    None,
                    Value::Null,
                    1,
                    None,
                    "primary",
                    StepOutcome::timed_out("navigate", reason.clone()),
                );
                return execution.finish(page, false, Some(reason)).await;
            }
            Ok(result) => StepOutcome::from_result("navigate", result),
        };
        let ok = outcome.ok;
        let reason = outcome.reason.clone();
        execution.record(
            step_index,
            &navigate,
            None,
            Value::Null,
            1,
            None,
            "primary",
            outcome,
        );
        if !ok {
            let reason = format!(
                "step {step_index} navigate failed: {}",
                reason.unwrap_or_else(|| "navigation failed".into())
            );
            return execution.finish(page, false, Some(reason)).await;
        }
        cache_valid = false;
    }

    if !cache_valid {
        match snapshot_elements(page, &execution.session_id, execution.deadline).await {
            Err(()) => {
                let reason = execution.timeout_reason();
                return execution.finish(page, false, Some(reason)).await;
            }
            Ok(Ok(found)) => {
                elements = found;
                cache_valid = true;
            }
            Ok(Err(error)) => {
                return execution
                    .finish(page, false, Some(format!("snapshot failed: {error}")))
                    .await;
            }
        }
    }

    let (planned_actions, planner_name, planner_error) =
        plan_with_fallback(&request.task, &elements).await;
    execution.planner = planner_name;
    execution.planner_error = planner_error;
    if planned_actions.is_empty() {
        let reason = execution
            .planner_error
            .clone()
            .unwrap_or_else(|| "planner produced no steps".to_string());
        return execution.finish(page, false, Some(reason)).await;
    }
    planned = planned_actions;

    // 4. Execute the plan, retrying one locate failure with a broader strategy.
    for action in planned {
        let mut attempt = 1usize;
        let mut loose = false;
        let mut prefer_alternate = false;
        let mut retry_of: Option<usize> = None;
        loop {
            if execution.deadline <= tokio::time::Instant::now() {
                let reason = execution.timeout_reason();
                return execution.finish(page, false, Some(reason)).await;
            }
            step_index += 1;
            if step_index > execution.limits.max_steps {
                return execution
                    .finish(
                        page,
                        false,
                        Some(format!(
                            "max_steps reached ({})",
                            execution.limits.max_steps
                        )),
                    )
                    .await;
            }
            let strategy = if attempt == 1 { "primary" } else { "fallback" };

            match &action {
                TaskAction::Click { target } | TaskAction::Fill { target, .. } => {
                    if !cache_valid {
                        match snapshot_elements(page, &execution.session_id, execution.deadline)
                            .await
                        {
                            Err(()) => {
                                let reason = execution.timeout_reason();
                                execution.record(
                                    step_index,
                                    &action,
                                    None,
                                    Value::Null,
                                    attempt,
                                    retry_of,
                                    strategy,
                                    StepOutcome::timed_out(action.op(), reason.clone()),
                                );
                                return execution.finish(page, false, Some(reason)).await;
                            }
                            Ok(Ok(found)) => {
                                elements = found;
                                cache_valid = true;
                            }
                            Ok(Err(error)) => {
                                let reason = format!("snapshot failed: {error}");
                                execution.record(
                                    step_index,
                                    &action,
                                    None,
                                    Value::Null,
                                    attempt,
                                    retry_of,
                                    strategy,
                                    StepOutcome::failure(action.op(), reason.clone()),
                                );
                                return execution
                                    .finish(
                                        page,
                                        false,
                                        Some(format!(
                                            "step {step_index} {} failed: {reason}",
                                            action.op()
                                        )),
                                    )
                                    .await;
                            }
                        }
                    }
                    match resolve_target(&elements, target, loose, prefer_alternate) {
                        Err(reason) => {
                            execution.record(
                                step_index,
                                &action,
                                None,
                                Value::Null,
                                attempt,
                                retry_of,
                                strategy,
                                StepOutcome::failure(action.op(), reason.clone()),
                            );
                            if attempt == 1 {
                                attempt = 2;
                                loose = true;
                                retry_of = Some(step_index);
                                continue;
                            }
                            let wrapped =
                                format!("step {step_index} {} failed: {reason}", action.op());
                            return execution.finish(page, false, Some(wrapped)).await;
                        }
                        Ok(resolution) => {
                            let result = perform_located(
                                page,
                                &execution.session_id,
                                &action,
                                &resolution.locator,
                                execution.deadline,
                            )
                            .await;
                            match result {
                                Err(()) => {
                                    let reason = execution.timeout_reason();
                                    execution.record(
                                        step_index,
                                        &action,
                                        Some(resolution.locator),
                                        resolution.resolved,
                                        attempt,
                                        retry_of,
                                        strategy,
                                        StepOutcome::timed_out(action.op(), reason.clone()),
                                    );
                                    return execution.finish(page, false, Some(reason)).await;
                                }
                                Ok(action_result) => {
                                    let retryable = !action_result.ok
                                        && is_locator_failure(
                                            action_result.reason.as_deref().unwrap_or(""),
                                        );
                                    let outcome =
                                        StepOutcome::from_result(action.op(), action_result);
                                    let ok = outcome.ok;
                                    let reason = outcome.reason.clone();
                                    execution.record(
                                        step_index,
                                        &action,
                                        Some(resolution.locator),
                                        resolution.resolved,
                                        attempt,
                                        retry_of,
                                        strategy,
                                        outcome,
                                    );
                                    if ok {
                                        cache_valid = false;
                                    } else if attempt == 1 && retryable {
                                        attempt = 2;
                                        loose = true;
                                        prefer_alternate = true;
                                        cache_valid = false;
                                        retry_of = Some(step_index);
                                        continue;
                                    } else if !ok {
                                        let wrapped = format!(
                                            "step {step_index} {} failed: {}",
                                            action.op(),
                                            reason.unwrap_or_else(|| "action failed".into())
                                        );
                                        return execution.finish(page, false, Some(wrapped)).await;
                                    }
                                }
                            }
                        }
                    }
                }
                other => {
                    let result = match other {
                        TaskAction::Navigate { url } => {
                            within(
                                execution.deadline,
                                page.navigate(&execution.session_id, url, None),
                            )
                            .await
                        }
                        TaskAction::TypeText { text } => {
                            within(
                                execution.deadline,
                                page.type_text(&execution.session_id, text, None),
                            )
                            .await
                        }
                        TaskAction::PressKey { key } => {
                            within(
                                execution.deadline,
                                page.press_key(&execution.session_id, key, None),
                            )
                            .await
                        }
                        TaskAction::Scroll { delta_px } => {
                            within(
                                execution.deadline,
                                page.scroll(&execution.session_id, *delta_px, None),
                            )
                            .await
                        }
                        TaskAction::Screenshot { full_page } => {
                            within(
                                execution.deadline,
                                page.screenshot(&execution.session_id, *full_page, None),
                            )
                            .await
                        }
                        TaskAction::Snapshot => {
                            within(
                                execution.deadline,
                                page.snapshot(&execution.session_id, None),
                            )
                            .await
                        }
                        TaskAction::Click { .. } | TaskAction::Fill { .. } => unreachable!(),
                    };
                    match result {
                        Err(()) => {
                            let reason = execution.timeout_reason();
                            execution.record(
                                step_index,
                                other,
                                None,
                                Value::Null,
                                attempt,
                                retry_of,
                                strategy,
                                StepOutcome::timed_out(other.op(), reason.clone()),
                            );
                            return execution.finish(page, false, Some(reason)).await;
                        }
                        Ok(action_result) => {
                            let outcome = StepOutcome::from_result(other.op(), action_result);
                            let ok = outcome.ok;
                            let reason = outcome.reason.clone();
                            execution.record(
                                step_index,
                                other,
                                None,
                                Value::Null,
                                attempt,
                                retry_of,
                                strategy,
                                outcome,
                            );
                            if !ok {
                                let wrapped = format!(
                                    "step {step_index} {} failed: {}",
                                    other.op(),
                                    reason.unwrap_or_else(|| "action failed".into())
                                );
                                return execution.finish(page, false, Some(wrapped)).await;
                            }
                            if !matches!(
                                other,
                                TaskAction::Screenshot { .. } | TaskAction::Snapshot
                            ) {
                                cache_valid = false;
                            }
                        }
                    }
                }
            }
            break;
        }
    }

    execution.finish(page, true, None).await
}

fn url_of(action: &TaskAction) -> &str {
    match action {
        TaskAction::Navigate { url } => url,
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_elements() -> Vec<SemanticElement> {
        vec![
            SemanticElement {
                role: "link".into(),
                name: "Next page".into(),
                text: Some("Next page".into()),
                selector: Some("a:nth-of-type(1)".into()),
                actions: vec!["click".into()],
                visible: true,
                enabled: true,
                clickable: true,
                in_viewport: true,
                ref_id: Some("e1".into()),
                ..SemanticElement::default()
            },
            SemanticElement {
                role: "button".into(),
                name: "登录".into(),
                text: Some("登录".into()),
                selector: Some("#login".into()),
                actions: vec!["click".into()],
                visible: true,
                enabled: true,
                clickable: true,
                in_viewport: true,
                ref_id: Some("e2".into()),
                ..SemanticElement::default()
            },
            SemanticElement {
                role: "textbox".into(),
                name: "搜索".into(),
                placeholder: Some("搜索关键词".into()),
                selector: Some("#q".into()),
                actions: vec![
                    "fill".into(),
                    "type_text".into(),
                    "press_key".into(),
                    "click".into(),
                ],
                visible: true,
                enabled: true,
                clickable: true,
                in_viewport: true,
                ref_id: Some("e3".into()),
                ..SemanticElement::default()
            },
        ]
    }

    #[test]
    fn deterministic_planner_parses_chinese_task() {
        let plan = parse_task("点击登录按钮，在搜索框输入 Rust，然后截图").unwrap();
        assert_eq!(plan.len(), 3);
        assert_eq!(
            plan[0],
            TaskAction::Click {
                target: TargetSpec {
                    role: Some("button".into()),
                    name: Some("登录".into()),
                    ..TargetSpec::default()
                }
            }
        );
        assert_eq!(
            plan[1],
            TaskAction::Fill {
                target: TargetSpec {
                    role: Some("textbox".into()),
                    name: Some("搜索".into()),
                    ..TargetSpec::default()
                },
                text: "Rust".into()
            }
        );
        assert_eq!(plan[2], TaskAction::Screenshot { full_page: false });
    }

    #[test]
    fn deterministic_planner_parses_english_and_keys() {
        let plan =
            parse_task("fill Search with Rust; click the Login button; press Enter").unwrap();
        assert_eq!(plan.len(), 3);
        assert_eq!(
            plan[0],
            TaskAction::Fill {
                target: TargetSpec {
                    role: Some("textbox".into()),
                    name: Some("Search".into()),
                    ..TargetSpec::default()
                },
                text: "Rust".into()
            }
        );
        assert!(
            matches!(&plan[1], TaskAction::Click { target } if target.role.as_deref() == Some("button") && target.name.as_deref() == Some("Login"))
        );
        assert_eq!(
            plan[2],
            TaskAction::PressKey {
                key: "Enter".into()
            }
        );
    }

    #[test]
    fn deterministic_planner_handles_navigation_scroll_and_quotes() {
        let plan = parse_task("打开 https://example.com/login ，然后向下滚动 800 像素，再在搜索框输入 \"hello, world\"").unwrap();
        assert_eq!(
            plan[0],
            TaskAction::Navigate {
                url: "https://example.com/login".into()
            }
        );
        assert_eq!(plan[1], TaskAction::Scroll { delta_px: 800 });
        assert_eq!(
            plan[2],
            TaskAction::Fill {
                target: TargetSpec {
                    role: Some("textbox".into()),
                    name: Some("搜索".into()),
                    ..TargetSpec::default()
                },
                text: "hello, world".into()
            }
        );
    }

    #[test]
    fn deterministic_planner_rejects_unparseable_text() {
        let error = parse_task("今天天气不错").unwrap_err();
        assert!(error.starts_with("planner could not parse task"));
        let plan = parse_task("输入 hello").unwrap();
        assert_eq!(
            plan,
            vec![TaskAction::TypeText {
                text: "hello".into()
            }]
        );
    }

    #[test]
    fn target_matching_prefers_semantics_and_supports_loose_mode() {
        let elements = sample_elements();
        let button = TargetSpec {
            role: Some("button".into()),
            name: Some("登录".into()),
            ..TargetSpec::default()
        };
        let matched = match_target(&elements, &button, false).unwrap();
        assert_eq!(matched.selector.as_deref(), Some("#login"));
        let box_target = TargetSpec {
            role: Some("textbox".into()),
            name: Some("搜索".into()),
            ..TargetSpec::default()
        };
        let matched = match_target(&elements, &box_target, false).unwrap();
        assert_eq!(matched.selector.as_deref(), Some("#q"));
        // strict: partial name does not match; loose: it does
        let partial = TargetSpec {
            name: Some("登".into()),
            ..TargetSpec::default()
        };
        assert!(match_target(&elements, &partial, false).is_none());
        assert_eq!(
            match_target(&elements, &partial, true)
                .unwrap()
                .ref_id
                .as_deref(),
            Some("e2")
        );
    }

    #[test]
    fn resolve_target_switches_channel_on_retry() {
        let elements = sample_elements();
        let target = TargetSpec {
            role: Some("button".into()),
            name: Some("登录".into()),
            ..TargetSpec::default()
        };
        let primary = resolve_target(&elements, &target, false, false).unwrap();
        assert_eq!(primary.locator.selector.as_deref(), Some("#login"));
        assert_eq!(
            primary.alternate.as_ref().and_then(|l| l.ref_id.as_deref()),
            Some("e2")
        );
        let retry = resolve_target(&elements, &target, true, true).unwrap();
        assert_eq!(retry.locator.ref_id.as_deref(), Some("e2"));
        assert_eq!(retry.alternate.unwrap().selector.as_deref(), Some("#login"));
    }

    #[test]
    fn request_parsing_validates_task_and_limits() {
        let request = TaskRequest::from_payload(
            &json!({"task": "截图", "limits": {"max_steps": 3, "timeout_ms": 500}}),
        )
        .unwrap();
        assert_eq!(request.limits.max_steps, 3);
        assert_eq!(request.limits.timeout_ms, 500);
        assert!(request.session.is_none());
        let flat = TaskRequest::from_payload(&json!({"task": "截图", "max_steps": 2})).unwrap();
        assert_eq!(flat.limits.max_steps, 2);
        assert_eq!(flat.limits.timeout_ms, DEFAULT_TIMEOUT_MS);
        assert_eq!(
            TaskRequest::from_payload(&json!({})).unwrap_err(),
            "task is required"
        );
        assert!(
            TaskRequest::from_payload(&json!({"task": "x", "max_steps": 0}))
                .unwrap_err()
                .contains("max_steps")
        );
        assert!(
            TaskRequest::from_payload(&json!({"task": "x", "timeout_ms": 0}))
                .unwrap_err()
                .contains("timeout_ms")
        );
    }

    #[test]
    fn elements_from_snapshot_orders_refs_and_keeps_semantics() {
        let data = json!({
            "refs": {
                "e10": {"role": "button", "name": "Ten", "selector": "#ten"},
                "e2": {"role": "textbox", "name": "Two", "selector": "#two", "actions": ["fill"]},
                "e1": {"role": "link", "name": "One", "selector": "#one"}
            }
        });
        let elements = elements_from_snapshot(&data);
        let refs: Vec<&str> = elements.iter().map(|e| e.ref_id()).collect();
        assert_eq!(refs, vec!["e1", "e2", "e10"]);
        assert_eq!(elements[1].actions, vec!["fill".to_string()]);
    }

    #[test]
    fn plan_json_parser_accepts_object_array_and_fences() {
        let plan = parse_plan_json(
            "```json\n{\"steps\":[{\"op\":\"click\",\"target\":{\"role\":\"button\",\"name\":\"Go\"}},{\"op\":\"screenshot\"}]}\n```",
        )
        .unwrap();
        assert_eq!(plan.len(), 2);
        assert_eq!(plan[1], TaskAction::Screenshot { full_page: false });
        let bare = parse_plan_json("[{\"op\":\"press_key\",\"key\":\"Enter\"}]").unwrap();
        assert_eq!(
            bare,
            vec![TaskAction::PressKey {
                key: "Enter".into()
            }]
        );
        assert!(parse_plan_json("not json").is_err());
        assert!(parse_plan_json("{\"steps\":[]}").is_err());
    }

    struct FakePage {
        snapshot_elements: Vec<SemanticElement>,
        clicks: std::sync::Mutex<Vec<String>>,
        fill_fail_selector: Option<String>,
        fail_once_selector: Option<String>,
        delay_ms: u64,
    }

    impl BrowserPage for FakePage {
        async fn open(&self) -> ActionResult {
            ActionResult::success("open")
                .with_session("fake-1")
                .with_data(json!({"session_id": "fake-1"}))
        }

        async fn navigate(&self, session: &str, url: &str, _tab_id: Option<&str>) -> ActionResult {
            ActionResult::success("navigate")
                .with_session(session)
                .with_data(json!({"url": url}))
        }

        async fn snapshot(&self, session: &str, _tab_id: Option<&str>) -> ActionResult {
            if self.delay_ms > 0 {
                tokio::time::sleep(Duration::from_millis(self.delay_ms)).await;
            }
            let mut refs = serde_json::Map::new();
            for (index, element) in self.snapshot_elements.iter().enumerate() {
                let mut value = serde_json::to_value(element).unwrap();
                if let Some(map) = value.as_object_mut() {
                    map.remove("ref");
                }
                refs.insert(format!("e{}", index + 1), value);
            }
            ActionResult::success("snapshot")
                .with_session(session)
                .with_data(json!({"refs": refs}))
        }

        async fn click(
            &self,
            session: &str,
            locator: &Locator,
            _tab_id: Option<&str>,
        ) -> ActionResult {
            let key = locator
                .selector
                .clone()
                .or_else(|| locator.ref_id.clone())
                .unwrap_or_default();
            self.clicks.lock().unwrap().push(key.clone());
            if self.fail_once_selector.as_deref() == Some(key.as_str()) {
                return ActionResult::failure("click", "selector matched no element")
                    .with_session(session);
            }
            ActionResult::success("click").with_session(session)
        }

        async fn fill(
            &self,
            session: &str,
            locator: &Locator,
            text: &str,
            _tab_id: Option<&str>,
        ) -> ActionResult {
            if self.fill_fail_selector.as_deref()
                == locator
                    .selector
                    .as_deref()
                    .map(|s| s)
                    .or(locator.ref_id.as_deref())
            {
                return ActionResult::failure("fill", "selector matched no element")
                    .with_session(session);
            }
            ActionResult::success("fill")
                .with_session(session)
                .with_data(json!({"value": text}))
        }

        async fn type_text(
            &self,
            session: &str,
            _text: &str,
            _tab_id: Option<&str>,
        ) -> ActionResult {
            ActionResult::success("type_text").with_session(session)
        }

        async fn press_key(
            &self,
            session: &str,
            _key: &str,
            _tab_id: Option<&str>,
        ) -> ActionResult {
            ActionResult::success("press_key").with_session(session)
        }

        async fn scroll(
            &self,
            session: &str,
            delta_px: i64,
            _tab_id: Option<&str>,
        ) -> ActionResult {
            ActionResult::success("scroll")
                .with_session(session)
                .with_data(json!({"delta_px": delta_px}))
        }

        async fn screenshot(
            &self,
            session: &str,
            _full_page: bool,
            _tab_id: Option<&str>,
        ) -> ActionResult {
            ActionResult::success("screenshot")
                .with_session(session)
                .with_data(json!({"bytes": 10}))
        }

        async fn close(&self, session: &str) -> ActionResult {
            ActionResult::success("close").with_session(session)
        }
    }

    #[tokio::test]
    async fn execute_runs_plan_and_closes_owned_session() {
        let page = FakePage {
            snapshot_elements: sample_elements(),
            clicks: std::sync::Mutex::new(Vec::new()),
            fill_fail_selector: None,
            fail_once_selector: None,
            delay_ms: 0,
        };
        let request = TaskRequest::from_payload(&json!({
            "task": "点击登录按钮，在搜索框输入 Rust，然后截图",
            "limits": {"max_steps": 8, "timeout_ms": 5000}
        }))
        .unwrap();
        let result = execute(&page, request).await;
        assert!(result.ok, "{result:?}");
        assert_eq!(result.action, "task");
        assert_eq!(result.session_id.as_deref(), Some("fake-1"));
        let steps = result.data["steps"].as_array().unwrap();
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0]["op"], "click");
        assert_eq!(steps[0]["resolved"]["ref"], "e2");
        assert_eq!(steps[1]["op"], "fill");
        assert_eq!(steps[1]["data"]["value"], "Rust");
        assert_eq!(steps[2]["op"], "screenshot");
        assert_eq!(result.data["planner"], "deterministic");
        assert_eq!(
            page.clicks.lock().unwrap().as_slice(),
            &["#login".to_string()]
        );
    }

    #[tokio::test]
    async fn execute_retries_locate_failure_with_fallback_step() {
        let page = FakePage {
            snapshot_elements: sample_elements(),
            clicks: std::sync::Mutex::new(Vec::new()),
            fill_fail_selector: None,
            fail_once_selector: Some("#login".to_string()),
            delay_ms: 0,
        };
        let request = TaskRequest::from_payload(&json!({
            "task": "点击登录按钮",
            "limits": {"max_steps": 5, "timeout_ms": 5000}
        }))
        .unwrap();
        let result = execute(&page, request).await;
        assert!(result.ok, "{result:?}");
        let steps = result.data["steps"].as_array().unwrap();
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0]["ok"], false);
        assert_eq!(steps[0]["attempt"], 1);
        assert_eq!(steps[0]["strategy"], "primary");
        assert_eq!(steps[1]["ok"], true);
        assert_eq!(steps[1]["attempt"], 2);
        assert_eq!(steps[1]["retry_of"], 1);
        assert_eq!(steps[1]["strategy"], "fallback");
        assert_eq!(steps[1]["locator"]["ref"], "e2");
    }

    #[tokio::test]
    async fn execute_fails_when_retry_also_misses() {
        let page = FakePage {
            snapshot_elements: sample_elements(),
            clicks: std::sync::Mutex::new(Vec::new()),
            fill_fail_selector: None,
            fail_once_selector: None,
            delay_ms: 0,
        };
        let request = TaskRequest::from_payload(&json!({
            "task": "点击不存在的按钮",
            "limits": {"max_steps": 5, "timeout_ms": 5000}
        }))
        .unwrap();
        let result = execute(&page, request).await;
        assert!(!result.ok);
        let reason = result.reason.unwrap();
        assert!(reason.contains("click failed"), "{reason}");
        let steps = result.data["steps"].as_array().unwrap();
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[1]["retry_of"], 1);
    }

    #[tokio::test]
    async fn execute_enforces_max_steps_and_timeout() {
        let page = FakePage {
            snapshot_elements: sample_elements(),
            clicks: std::sync::Mutex::new(Vec::new()),
            fill_fail_selector: None,
            fail_once_selector: None,
            delay_ms: 5,
        };
        let request = TaskRequest::from_payload(&json!({
            "task": "点击登录按钮，在搜索框输入 Rust，然后截图",
            "limits": {"max_steps": 2, "timeout_ms": 5000}
        }))
        .unwrap();
        let result = execute(&page, request).await;
        assert!(!result.ok);
        assert!(result.reason.unwrap().contains("max_steps"));
        assert_eq!(result.data["steps"].as_array().unwrap().len(), 2);

        let request = TaskRequest::from_payload(&json!({
            "task": "点击登录按钮",
            "limits": {"max_steps": 5, "timeout_ms": 1}
        }))
        .unwrap();
        tokio::time::sleep(Duration::from_millis(5)).await;
        let result = execute(&page, request).await;
        assert!(!result.ok);
        assert!(result.reason.unwrap().contains("timed out"));
    }
}
