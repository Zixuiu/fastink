//! Model providers over plain HTTP: OpenAI-compatible chat completions and
//! Claude-style Messages. Both translate to one internal chat/tool-call shape.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use super::config::{ApiKey, ProviderConfig, ProviderKind};
use super::tools::ToolSpec;
use crate::browser::BoxFuture;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
    #[serde(default)]
    pub tool_calls: Vec<ToolCall>,
    #[serde(default)]
    pub tool_call_id: Option<String>,
    #[serde(default)]
    pub tool_name: Option<String>,
    #[serde(default)]
    pub is_error: bool,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self::plain(Role::System, content)
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self::plain(Role::User, content)
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self::plain(Role::Assistant, content)
    }

    pub fn assistant_tool_calls(content: impl Into<String>, tool_calls: Vec<ToolCall>) -> Self {
        Self {
            role: Role::Assistant,
            content: content.into(),
            tool_calls,
            tool_call_id: None,
            tool_name: None,
            is_error: false,
        }
    }

    pub fn tool_result(call: &ToolCall, content: impl Into<String>, is_error: bool) -> Self {
        Self {
            role: Role::Tool,
            content: content.into(),
            tool_calls: Vec::new(),
            tool_call_id: Some(call.id.clone()),
            tool_name: Some(call.name.clone()),
            is_error,
        }
    }

    fn plain(role: Role, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
            is_error: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
    pub tools: Vec<ToolSpec>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
}

#[derive(Clone, Debug)]
pub struct ChatResponse {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    pub finish_reason: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderErrorKind {
    Transport,
    Timeout,
    RateLimited,
    Server,
    Auth,
    BadRequest,
    InvalidResponse,
}

#[derive(Clone, Debug, Serialize)]
pub struct ProviderError {
    pub kind: ProviderErrorKind,
    pub message: String,
    pub status: Option<u16>,
}

impl ProviderError {
    pub fn new(kind: ProviderErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            status: None,
        }
    }

    pub fn with_status(mut self, status: u16) -> Self {
        self.status = Some(status);
        self
    }

    pub fn retryable(&self) -> bool {
        matches!(
            self.kind,
            ProviderErrorKind::Transport
                | ProviderErrorKind::Timeout
                | ProviderErrorKind::RateLimited
                | ProviderErrorKind::Server
        )
    }
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.status {
            Some(status) => write!(
                formatter,
                "provider error ({:?}, {status}): {}",
                self.kind, self.message
            ),
            None => write!(
                formatter,
                "provider error ({:?}): {}",
                self.kind, self.message
            ),
        }
    }
}

pub trait ChatProvider: Send + Sync {
    fn complete<'a>(
        &'a self,
        request: &'a ChatRequest,
    ) -> BoxFuture<'a, Result<ChatResponse, ProviderError>>;
}

const MAX_ERROR_BODY: usize = 400;

fn status_error(status: u16, body: &str) -> ProviderError {
    let snippet: String = body.chars().take(MAX_ERROR_BODY).collect();
    let kind = match status {
        401 | 403 => ProviderErrorKind::Auth,
        429 => ProviderErrorKind::RateLimited,
        500..=599 => ProviderErrorKind::Server,
        _ => ProviderErrorKind::BadRequest,
    };
    ProviderError::new(kind, snippet).with_status(status)
}

fn transport_error(error: reqwest::Error) -> ProviderError {
    if error.is_timeout() {
        ProviderError::new(ProviderErrorKind::Timeout, "model request timed out")
    } else {
        ProviderError::new(ProviderErrorKind::Transport, error.to_string())
    }
}

fn client(timeout: Duration) -> Result<reqwest::Client, ProviderError> {
    reqwest::Client::builder()
        .timeout(timeout)
        .build()
        .map_err(|error| ProviderError::new(ProviderErrorKind::Transport, error.to_string()))
}

fn parse_arguments(raw: &str) -> Result<Value, String> {
    if raw.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str(raw).map_err(|error| format!("invalid tool arguments: {error}"))
}

pub struct OpenAiCompatProvider {
    client: reqwest::Client,
    config: ProviderConfig,
    key: ApiKey,
    endpoint: String,
}

impl OpenAiCompatProvider {
    pub fn new(
        config: ProviderConfig,
        key: ApiKey,
        timeout: Duration,
    ) -> Result<Self, ProviderError> {
        if config.kind != ProviderKind::OpenAiCompatible {
            return Err(ProviderError::new(
                ProviderErrorKind::BadRequest,
                "OpenAiCompatProvider requires kind=openai_compatible",
            ));
        }
        let base = config.base_url.trim_end_matches('/');
        let endpoint = if base.ends_with("/chat/completions") {
            base.to_owned()
        } else {
            format!("{base}/chat/completions")
        };
        Ok(Self {
            client: client(timeout)?,
            config,
            key,
            endpoint,
        })
    }

    fn body(&self, request: &ChatRequest) -> Value {
        let messages: Vec<Value> = request
            .messages
            .iter()
            .map(|message| match message.role {
                Role::System => json!({"role": "system", "content": message.content}),
                Role::User => json!({"role": "user", "content": message.content}),
                Role::Assistant => {
                    if message.tool_calls.is_empty() {
                        json!({"role": "assistant", "content": message.content})
                    } else {
                        let calls: Vec<Value> = message
                            .tool_calls
                            .iter()
                            .map(|call| {
                                json!({
                                    "id": call.id,
                                    "type": "function",
                                    "function": {
                                        "name": call.name,
                                        "arguments": call.arguments.to_string(),
                                    },
                                })
                            })
                            .collect();
                        json!({
                            "role": "assistant",
                            "content": if message.content.is_empty() {
                                Value::Null
                            } else {
                                Value::String(message.content.clone())
                            },
                            "tool_calls": calls,
                        })
                    }
                }
                Role::Tool => json!({
                    "role": "tool",
                    "tool_call_id": message.tool_call_id.clone().unwrap_or_default(),
                    "content": message.content,
                }),
            })
            .collect();
        let mut body = Map::new();
        body.insert("model".into(), Value::String(self.config.model.clone()));
        body.insert("messages".into(), Value::Array(messages));
        if !request.tools.is_empty() {
            let tools: Vec<Value> = request
                .tools
                .iter()
                .map(|tool| {
                    json!({
                        "type": "function",
                        "function": {
                            "name": tool.name,
                            "description": tool.description,
                            "parameters": tool.parameters,
                        },
                    })
                })
                .collect();
            body.insert("tools".into(), Value::Array(tools));
        }
        if let Some(max_tokens) = request.max_tokens {
            body.insert("max_tokens".into(), json!(max_tokens));
        }
        if let Some(temperature) = request.temperature {
            body.insert("temperature".into(), json!(temperature));
        }
        Value::Object(body)
    }
}

impl ChatProvider for OpenAiCompatProvider {
    fn complete<'a>(
        &'a self,
        request: &'a ChatRequest,
    ) -> BoxFuture<'a, Result<ChatResponse, ProviderError>> {
        Box::pin(async move {
            let payload = self.body(request);
            let response = self
                .client
                .post(&self.endpoint)
                .header("authorization", format!("Bearer {}", self.key.expose()))
                .header("content-type", "application/json")
                .body(payload.to_string())
                .send()
                .await
                .map_err(transport_error)?;
            let status = response.status().as_u16();
            let raw = response.text().await.map_err(|error| {
                ProviderError::new(ProviderErrorKind::Transport, error.to_string())
            })?;
            if status >= 400 {
                return Err(status_error(status, &raw));
            }
            let body: Value = serde_json::from_str(&raw).map_err(|_| {
                ProviderError::new(ProviderErrorKind::InvalidResponse, "response is not JSON")
            })?;
            parse_openai_response(&body)
        })
    }
}

fn parse_openai_response(body: &Value) -> Result<ChatResponse, ProviderError> {
    let choice = body
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .ok_or_else(|| ProviderError::new(ProviderErrorKind::InvalidResponse, "missing choices"))?;
    let message = choice
        .get("message")
        .ok_or_else(|| ProviderError::new(ProviderErrorKind::InvalidResponse, "missing message"))?;
    let content = message
        .get("content")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let mut tool_calls = Vec::new();
    if let Some(calls) = message.get("tool_calls").and_then(Value::as_array) {
        for (index, call) in calls.iter().enumerate() {
            let id = call
                .get("id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| format!("call_{index}"));
            let function = call.get("function");
            let name = function
                .and_then(|function| function.get("name"))
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    ProviderError::new(ProviderErrorKind::InvalidResponse, "tool call missing name")
                })?
                .to_owned();
            let arguments_raw = function
                .and_then(|function| function.get("arguments"))
                .cloned()
                .unwrap_or(Value::String(String::new()));
            let arguments = match arguments_raw {
                Value::String(raw) => parse_arguments(&raw).map_err(|error| {
                    ProviderError::new(ProviderErrorKind::InvalidResponse, error)
                })?,
                other => other,
            };
            tool_calls.push(ToolCall {
                id,
                name,
                arguments,
            });
        }
    }
    Ok(ChatResponse {
        content,
        tool_calls,
        finish_reason: choice
            .get("finish_reason")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

pub struct AnthropicProvider {
    client: reqwest::Client,
    config: ProviderConfig,
    key: ApiKey,
    endpoint: String,
    version: String,
}

const DEFAULT_ANTHROPIC_VERSION: &str = "2023-06-01";
const DEFAULT_ANTHROPIC_MAX_TOKENS: u32 = 2048;

impl AnthropicProvider {
    pub fn new(
        config: ProviderConfig,
        key: ApiKey,
        timeout: Duration,
    ) -> Result<Self, ProviderError> {
        if config.kind != ProviderKind::Anthropic {
            return Err(ProviderError::new(
                ProviderErrorKind::BadRequest,
                "AnthropicProvider requires kind=anthropic",
            ));
        }
        let base = config.base_url.trim_end_matches('/');
        let endpoint = if base.ends_with("/messages") {
            base.to_owned()
        } else if base.ends_with("/v1") {
            format!("{base}/messages")
        } else {
            format!("{base}/v1/messages")
        };
        let version = config
            .anthropic_version
            .clone()
            .unwrap_or_else(|| DEFAULT_ANTHROPIC_VERSION.to_owned());
        Ok(Self {
            client: client(timeout)?,
            config,
            key,
            endpoint,
            version,
        })
    }

    fn body(&self, request: &ChatRequest) -> Value {
        let mut system_parts = Vec::new();
        let mut messages: Vec<(String, Vec<Value>)> = Vec::new();
        for message in &request.messages {
            match message.role {
                Role::System => system_parts.push(message.content.clone()),
                Role::User => {
                    push_block(
                        &mut messages,
                        "user",
                        json!({"type": "text", "text": message.content}),
                    );
                }
                Role::Assistant => {
                    if message.content.is_empty() && message.tool_calls.is_empty() {
                        continue;
                    }
                    if !message.content.is_empty() {
                        push_block(
                            &mut messages,
                            "assistant",
                            json!({"type": "text", "text": message.content}),
                        );
                    }
                    for call in &message.tool_calls {
                        push_block(
                            &mut messages,
                            "assistant",
                            json!({
                                "type": "tool_use",
                                "id": call.id,
                                "name": call.name,
                                "input": call.arguments,
                            }),
                        );
                    }
                }
                Role::Tool => {
                    push_block(
                        &mut messages,
                        "user",
                        json!({
                            "type": "tool_result",
                            "tool_use_id": message.tool_call_id.clone().unwrap_or_default(),
                            "content": message.content,
                            "is_error": message.is_error,
                        }),
                    );
                }
            }
        }
        let mut body = Map::new();
        body.insert("model".into(), Value::String(self.config.model.clone()));
        body.insert(
            "max_tokens".into(),
            json!(request.max_tokens.unwrap_or(DEFAULT_ANTHROPIC_MAX_TOKENS)),
        );
        if !system_parts.is_empty() {
            body.insert("system".into(), Value::String(system_parts.join("\n\n")));
        }
        let messages: Vec<Value> = messages
            .into_iter()
            .map(|(role, blocks)| json!({"role": role, "content": blocks}))
            .collect();
        body.insert("messages".into(), Value::Array(messages));
        if !request.tools.is_empty() {
            let tools: Vec<Value> = request
                .tools
                .iter()
                .map(|tool| {
                    json!({
                        "name": tool.name,
                        "description": tool.description,
                        "input_schema": tool.parameters,
                    })
                })
                .collect();
            body.insert("tools".into(), Value::Array(tools));
        }
        if let Some(temperature) = request.temperature {
            body.insert("temperature".into(), json!(temperature));
        }
        Value::Object(body)
    }
}

fn push_block(messages: &mut Vec<(String, Vec<Value>)>, role: &str, block: Value) {
    match messages.last_mut() {
        Some((last_role, blocks)) if last_role == role => blocks.push(block),
        _ => messages.push((role.to_owned(), vec![block])),
    }
}

impl ChatProvider for AnthropicProvider {
    fn complete<'a>(
        &'a self,
        request: &'a ChatRequest,
    ) -> BoxFuture<'a, Result<ChatResponse, ProviderError>> {
        Box::pin(async move {
            let payload = self.body(request);
            let response = self
                .client
                .post(&self.endpoint)
                .header("x-api-key", self.key.expose())
                .header("anthropic-version", &self.version)
                .header("content-type", "application/json")
                .body(payload.to_string())
                .send()
                .await
                .map_err(transport_error)?;
            let status = response.status().as_u16();
            let raw = response.text().await.map_err(|error| {
                ProviderError::new(ProviderErrorKind::Transport, error.to_string())
            })?;
            if status >= 400 {
                return Err(status_error(status, &raw));
            }
            let body: Value = serde_json::from_str(&raw).map_err(|_| {
                ProviderError::new(ProviderErrorKind::InvalidResponse, "response is not JSON")
            })?;
            parse_anthropic_response(&body)
        })
    }
}

fn parse_anthropic_response(body: &Value) -> Result<ChatResponse, ProviderError> {
    let blocks = body
        .get("content")
        .and_then(Value::as_array)
        .ok_or_else(|| ProviderError::new(ProviderErrorKind::InvalidResponse, "missing content"))?;
    let mut content = String::new();
    let mut tool_calls = Vec::new();
    for block in blocks {
        match block.get("type").and_then(Value::as_str) {
            Some("text") => {
                if let Some(text) = block.get("text").and_then(Value::as_str) {
                    content.push_str(text);
                }
            }
            Some("tool_use") => {
                let id = block
                    .get("id")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| {
                        ProviderError::new(
                            ProviderErrorKind::InvalidResponse,
                            "tool_use missing id",
                        )
                    })?;
                let name = block
                    .get("name")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| {
                        ProviderError::new(
                            ProviderErrorKind::InvalidResponse,
                            "tool_use missing name",
                        )
                    })?;
                let arguments = block.get("input").cloned().unwrap_or_else(|| json!({}));
                tool_calls.push(ToolCall {
                    id,
                    name,
                    arguments,
                });
            }
            _ => {}
        }
    }
    Ok(ChatResponse {
        content,
        tool_calls,
        finish_reason: body
            .get("stop_reason")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}
