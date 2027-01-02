use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::net::TcpListener;

use super::browser::{
    BrowserError, BrowserPort, Located, Locator, PageState, Screenshot, WaitCondition,
};
use super::config::{AgentConfig, ApiKey, ProviderConfig, ProviderKind};
use super::planner::{Plan, SuccessCriteria};
use super::provider::{
    AnthropicProvider, ChatMessage, ChatProvider, ChatRequest, OpenAiCompatProvider,
};
use super::recovery::RetryPolicy;
use super::runtime::{AgentOutcome, AgentRuntime};
use super::takeover::{HumanDecision, TakeoverBroker, TakeoverHook, TakeoverRequest};
use super::tools::{all_tool_specs, ToolInvocation};
use crate::browser::BoxFuture;

// ---------------------------------------------------------------- mock browser

struct MockState {
    url: String,
    title: String,
    ready: bool,
    text: String,
    refs: BTreeMap<String, String>,
    typed: Vec<(String, String)>,
}

struct MockBrowser {
    state: StdMutex<MockState>,
    calls: StdMutex<Vec<String>>,
    fail_css_click_once: AtomicBool,
}

impl MockBrowser {
    fn new() -> Self {
        Self {
            state: StdMutex::new(MockState {
                url: "about:blank".into(),
                title: String::new(),
                ready: true,
                text: String::new(),
                refs: BTreeMap::new(),
                typed: Vec::new(),
            }),
            calls: StdMutex::new(Vec::new()),
            fail_css_click_once: AtomicBool::new(true),
        }
    }

    fn record(&self, call: impl Into<String>) {
        self.calls.lock().unwrap().push(call.into());
    }

    fn snapshot(&self) -> PageState {
        let state = self.state.lock().unwrap();
        PageState {
            url: state.url.clone(),
            title: state.title.clone(),
            ready: state.ready,
            text: state.text.clone(),
            refs: state.refs.clone(),
        }
    }

    fn click_inner(&self, locator: &Locator) -> Result<(), BrowserError> {
        self.record(format!("click {}", locator.key()));
        match locator {
            Locator::Css { .. } if self.fail_css_click_once.swap(false, Ordering::SeqCst) => Err(
                BrowserError::not_found("element not found for CSS selector"),
            ),
            Locator::Css { .. }
            | Locator::Text { .. }
            | Locator::Role { .. }
            | Locator::Ref { .. } => {
                let mut state = self.state.lock().unwrap();
                state.url = "https://example.test/welcome".into();
                state.title = "Welcome".into();
                state.text = "Welcome, alice".into();
                state.ready = true;
                Ok(())
            }
        }
    }
}

fn ready<'a, T: Send + 'a>(value: T) -> BoxFuture<'a, T> {
    Box::pin(std::future::ready(value))
}

impl BrowserPort for MockBrowser {
    fn open_url<'a>(&'a self, url: &'a str) -> BoxFuture<'a, Result<PageState, BrowserError>> {
        self.record(format!("open {url}"));
        {
            let mut state = self.state.lock().unwrap();
            state.url = url.to_owned();
            state.title = "Login".into();
            state.ready = true;
            state.text = "Login form".into();
            state.refs.clear();
            state.refs.insert("e1".into(), "textbox 用户名".into());
            state.refs.insert("e2".into(), "button 提交".into());
        }
        ready(Ok(self.snapshot()))
    }

    fn observe<'a>(&'a self) -> BoxFuture<'a, Result<PageState, BrowserError>> {
        self.record("observe");
        ready(Ok(self.snapshot()))
    }

    fn locate<'a>(&'a self, locator: &'a Locator) -> BoxFuture<'a, Result<Located, BrowserError>> {
        self.record(format!("locate {}", locator.key()));
        ready(Ok(Located {
            locator: locator.clone(),
            tag: "input".into(),
            text: String::new(),
            visible: true,
        }))
    }

    fn click<'a>(&'a self, locator: &'a Locator) -> BoxFuture<'a, Result<(), BrowserError>> {
        let result = self.click_inner(locator);
        ready(result)
    }

    fn type_text<'a>(
        &'a self,
        locator: &'a Locator,
        text: &'a str,
    ) -> BoxFuture<'a, Result<(), BrowserError>> {
        self.record(format!("type {} {text}", locator.key()));
        {
            let mut state = self.state.lock().unwrap();
            state.typed.push((locator.key(), text.to_owned()));
            state.text = format!("Login form with typed {}", text);
        }
        ready(Ok(()))
    }

    fn submit<'a>(&'a self, locator: &'a Locator) -> BoxFuture<'a, Result<(), BrowserError>> {
        self.record(format!("submit {}", locator.key()));
        {
            let mut state = self.state.lock().unwrap();
            state.url = "https://example.test/welcome".into();
            state.title = "Welcome".into();
            state.text = "Welcome, alice".into();
            state.ready = true;
        }
        ready(Ok(()))
    }

    fn scroll<'a>(&'a self, delta_px: i64) -> BoxFuture<'a, Result<PageState, BrowserError>> {
        self.record(format!("scroll {delta_px}"));
        ready(Ok(self.snapshot()))
    }

    fn screenshot<'a>(&'a self) -> BoxFuture<'a, Result<Screenshot, BrowserError>> {
        self.record("screenshot");
        ready(Ok(Screenshot {
            mime: "image/png".into(),
            data_base64: "AA==".into(),
            width: 800,
            height: 600,
        }))
    }

    fn wait_for<'a>(
        &'a self,
        condition: &'a WaitCondition,
        timeout_ms: u64,
    ) -> BoxFuture<'a, Result<PageState, BrowserError>> {
        self.record(format!(
            "wait {} {timeout_ms}",
            serde_json::to_string(condition).unwrap_or_default()
        ));
        ready(Ok(self.snapshot()))
    }
}

// -------------------------------------------------------------- mock HTTP server

#[derive(Clone)]
struct MockModel {
    replies: Arc<StdMutex<VecDeque<Value>>>,
    requests: Arc<StdMutex<Vec<(Option<String>, Option<String>, Value)>>>,
}

async fn openai_handler(State(model): State<MockModel>, Json(body): Json<Value>) -> Json<Value> {
    model.requests.lock().unwrap().push((None, None, body));
    let reply = model
        .replies
        .lock()
        .unwrap()
        .pop_front()
        .unwrap_or_else(|| json!({"error": {"message": "script exhausted"}}));
    Json(reply)
}

async fn anthropic_handler(
    State(model): State<MockModel>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
    let api_key = headers
        .get("x-api-key")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let version = headers
        .get("anthropic-version")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    model
        .requests
        .lock()
        .unwrap()
        .push((api_key, version, body));
    let reply = model
        .replies
        .lock()
        .unwrap()
        .pop_front()
        .unwrap_or_else(|| json!({"error": {"message": "script exhausted"}}));
    Json(reply)
}

async fn spawn_openai_mock(replies: Vec<Value>) -> (String, MockModel) {
    let model = MockModel {
        replies: Arc::new(StdMutex::new(replies.into())),
        requests: Arc::new(StdMutex::new(Vec::new())),
    };
    let app = Router::new()
        .route("/v1/chat/completions", post(openai_handler))
        .with_state(model.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{addr}/v1"), model)
}

async fn spawn_anthropic_mock(replies: Vec<Value>) -> (String, MockModel) {
    let model = MockModel {
        replies: Arc::new(StdMutex::new(replies.into())),
        requests: Arc::new(StdMutex::new(Vec::new())),
    };
    let app = Router::new()
        .route("/v1/messages", post(anthropic_handler))
        .with_state(model.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{addr}"), model)
}

// ------------------------------------------------------------------ script helpers

fn openai_text(content: &str) -> Value {
    json!({
        "choices": [{
            "message": {"role": "assistant", "content": content},
            "finish_reason": "stop"
        }]
    })
}

fn openai_tool_calls(calls: &[(&str, Value)]) -> Value {
    let tool_calls: Vec<Value> = calls
        .iter()
        .enumerate()
        .map(|(index, (name, arguments))| {
            json!({
                "id": format!("call_{}", index + 1),
                "type": "function",
                "function": {
                    "name": name,
                    "arguments": arguments.to_string(),
                }
            })
        })
        .collect();
    json!({
        "choices": [{
            "message": {
                "role": "assistant",
                "content": Value::Null,
                "tool_calls": tool_calls
            },
            "finish_reason": "tool_calls"
        }]
    })
}

fn config(kind: ProviderKind, base_url: &str) -> AgentConfig {
    AgentConfig {
        provider: ProviderConfig {
            kind,
            base_url: base_url.to_owned(),
            model: "mock-model".into(),
            api_key_env: Some("FASTINK_AGENT_TEST_KEY".into()),
            api_key_file: None,
            anthropic_version: None,
        },
        max_steps: 12,
        max_replans: 3,
        tool_attempts: 2,
        takeover_timeout_seconds: 5,
        request_timeout_seconds: 5,
        temperature: None,
        max_tokens: Some(512),
        system_prompt: None,
    }
}

const PLAN_COMPLETE: &str = r#"{"goal":"登录并确认欢迎页","steps":["打开登录页","输入用户名","提交表单"],"success":{"url_contains":"/welcome","text_contains":"Welcome"}}"#;
const PLAN_NO_CRITERIA: &str = r#"{"goal":"完成人工确认","steps":["上报确认"],"success":{}}"#;

fn openai_provider(base_url: &str) -> OpenAiCompatProvider {
    let key = ApiKey::new("test-key").unwrap();
    OpenAiCompatProvider::new(
        config(ProviderKind::OpenAiCompatible, base_url).provider,
        key,
        Duration::from_secs(5),
    )
    .unwrap()
}

struct AutoApprove {
    broker: Arc<TakeoverBroker>,
    seen: StdMutex<Vec<TakeoverRequest>>,
}

impl TakeoverHook for AutoApprove {
    fn notify<'a>(&'a self, request: &'a TakeoverRequest) -> BoxFuture<'a, Result<(), String>> {
        self.seen.lock().unwrap().push(request.clone());
        let resolved = self.broker.resolve(
            &request.id,
            HumanDecision::Approve {
                note: "operator confirmed".into(),
            },
        );
        ready(if resolved {
            Ok(())
        } else {
            Err("failed to resolve takeover request".into())
        })
    }
}

// ------------------------------------------------------------------------ tests

#[tokio::test]
async fn mock_openai_loop_plans_tools_verifies_and_recovers() {
    let (base_url, model) = spawn_openai_mock(vec![
        openai_text(PLAN_COMPLETE),
        openai_tool_calls(&[(
            "browser_open_url",
            json!({"url": "https://example.test/login"}),
        )]),
        openai_tool_calls(&[(
            "browser_type",
            json!({"selector": "#user", "text": "alice"}),
        )]),
        openai_tool_calls(&[(
            "browser_click",
            json!({"selector": "#submit", "text": "Submit"}),
        )]),
        openai_tool_calls(&[("finish_task", json!({"summary": "已登录，欢迎页已显示"}))]),
    ])
    .await;
    let browser = Arc::new(MockBrowser::new());
    let runtime = AgentRuntime::new(
        openai_provider(&base_url),
        Arc::clone(&browser),
        config(ProviderKind::OpenAiCompatible, &base_url),
    )
    .unwrap();

    let outcome = runtime.run("登录 example.test 并确认欢迎页").await;
    let AgentOutcome::Completed {
        summary,
        steps,
        plan,
        transcript,
    } = outcome
    else {
        panic!("expected completion, got {outcome:?}");
    };
    assert_eq!(summary, "已登录，欢迎页已显示");
    assert_eq!(steps, 4);
    assert_eq!(plan.success.url_contains.as_deref(), Some("/welcome"));
    assert_eq!(plan.success.text_contains.as_deref(), Some("Welcome"));
    assert_eq!(transcript.len(), 4);
    assert!(transcript.iter().all(|record| record.ok));
    assert_eq!(transcript[2].tool, "browser_click");

    let calls = browser.calls.lock().unwrap().clone();
    assert!(calls.contains(&"open https://example.test/login".to_string()));
    assert!(calls.contains(&"type css:#user alice".to_string()));
    // First CSS click fails with NotFound; recovery switches to the text locator.
    assert!(calls.contains(&"click css:#submit".to_string()));
    assert!(calls.contains(&"click text:Submit".to_string()));

    let requests = model.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 5);
    // Planner call sends no tools; executor calls send the full tool catalog.
    assert!(requests[0].2.get("tools").is_none());
    assert_eq!(
        requests[1].2["tools"].as_array().unwrap().len(),
        all_tool_specs().len()
    );
    assert_eq!(requests[1].2["model"], "mock-model");
    let assistant_turn = &requests[2].2["messages"];
    let messages = assistant_turn.as_array().unwrap();
    assert!(messages
        .iter()
        .any(|message| message["role"] == "assistant" && message.get("tool_calls").is_some()));
    assert!(messages
        .iter()
        .any(|message| message["role"] == "tool" && message["tool_call_id"] == "call_1"));
}

#[tokio::test]
async fn anthropic_provider_sends_messages_tools_and_parses_tool_use() {
    let (base_url, model) = spawn_anthropic_mock(vec![json!({
        "content": [
            {"type": "text", "text": "先观察页面"},
            {"type": "tool_use", "id": "toolu_1", "name": "browser_observe", "input": {}}
        ],
        "stop_reason": "tool_use"
    })])
    .await;
    let provider = AnthropicProvider::new(
        ProviderConfig {
            kind: ProviderKind::Anthropic,
            base_url: base_url.clone(),
            model: "claude-mock".into(),
            api_key_env: Some("FASTINK_AGENT_TEST_KEY".into()),
            api_key_file: None,
            anthropic_version: None,
        },
        ApiKey::new("test-key").unwrap(),
        Duration::from_secs(5),
    )
    .unwrap();
    let request = ChatRequest {
        messages: vec![
            ChatMessage::system("system prompt"),
            ChatMessage::user("观察页面"),
        ],
        tools: all_tool_specs(),
        max_tokens: Some(256),
        temperature: None,
    };
    let response = provider.complete(&request).await.unwrap();
    assert_eq!(response.content, "先观察页面");
    assert_eq!(response.tool_calls.len(), 1);
    assert_eq!(response.tool_calls[0].id, "toolu_1");
    assert_eq!(response.tool_calls[0].name, "browser_observe");

    let recorded = model.requests.lock().unwrap().clone();
    assert_eq!(recorded.len(), 1);
    let (api_key, version, body) = &recorded[0];
    assert_eq!(api_key.as_deref(), Some("test-key"));
    assert_eq!(version.as_deref(), Some("2023-06-01"));
    assert_eq!(body["system"], "system prompt");
    assert_eq!(body["model"], "claude-mock");
    assert!(body["tools"][0].get("input_schema").is_some());
    assert_eq!(body["messages"][0]["role"], "user");
}

#[tokio::test]
async fn takeover_hook_suspends_until_external_approval() {
    let (base_url, model) = spawn_openai_mock(vec![
        openai_text(PLAN_NO_CRITERIA),
        openai_tool_calls(&[(
            "escalate_to_human",
            json!({"reason": "页面要求验证码，需要人工确认"}),
        )]),
        openai_tool_calls(&[("finish_task", json!({"summary": "人工确认后完成"}))]),
    ])
    .await;
    let broker = TakeoverBroker::shared();
    let hook = Arc::new(AutoApprove {
        broker: Arc::clone(&broker),
        seen: StdMutex::new(Vec::new()),
    });
    let browser = Arc::new(MockBrowser::new());
    let runtime = AgentRuntime::new(
        openai_provider(&base_url),
        browser,
        config(ProviderKind::OpenAiCompatible, &base_url),
    )
    .unwrap()
    .with_takeover(Arc::clone(&broker), Some(hook.clone()));

    let outcome = runtime.run("处理需要人工确认的任务").await;
    let AgentOutcome::Completed { summary, steps, .. } = outcome else {
        panic!("expected completion after approval, got {outcome:?}");
    };
    assert_eq!(summary, "人工确认后完成");
    assert_eq!(steps, 3);
    let seen = hook.seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].reason.contains("验证码"));
    assert_eq!(seen[0].step, 2);
    assert!(broker.pending().is_empty());
    let requests = model.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 3);
    let messages = requests[2].2["messages"].as_array().unwrap();
    assert!(messages.iter().any(|message| message["role"] == "tool"
        && message["content"]
            .as_str()
            .unwrap_or_default()
            .contains("approved")));
}

#[tokio::test]
async fn takeover_times_out_and_reports_pending_request_id() {
    let (base_url, _model) = spawn_openai_mock(vec![
        openai_text(PLAN_NO_CRITERIA),
        openai_tool_calls(&[("escalate_to_human", json!({"reason": "需要人工接管"}))]),
    ])
    .await;
    let browser = Arc::new(MockBrowser::new());
    let mut cfg = config(ProviderKind::OpenAiCompatible, &base_url);
    cfg.takeover_timeout_seconds = 0;
    let runtime = AgentRuntime::new(openai_provider(&base_url), browser, cfg).unwrap();
    let outcome = runtime.run("需要人工的任务").await;
    let AgentOutcome::NeedsHuman {
        request_id, reason, ..
    } = outcome
    else {
        panic!("expected NeedsHuman, got {outcome:?}");
    };
    assert!(request_id.starts_with("takeover-"));
    assert!(reason.contains("人工"));
    assert!(runtime.broker().pending().contains(&request_id));
}

#[tokio::test]
async fn verification_failure_triggers_replan_then_completes() {
    let (base_url, model) = spawn_openai_mock(vec![
        openai_text(PLAN_COMPLETE),
        openai_tool_calls(&[(
            "browser_open_url",
            json!({"url": "https://example.test/login"}),
        )]),
        // Premature finish: page does not show the planned success criteria yet.
        openai_tool_calls(&[("finish_task", json!({"summary": "提前完成"}))]),
        openai_tool_calls(&[("browser_submit", json!({"text": "提交"}))]),
        openai_tool_calls(&[("finish_task", json!({"summary": "提交后到达欢迎页"}))]),
    ])
    .await;
    let browser = Arc::new(MockBrowser::new());
    let runtime = AgentRuntime::new(
        openai_provider(&base_url),
        browser,
        config(ProviderKind::OpenAiCompatible, &base_url),
    )
    .unwrap();
    let outcome = runtime.run("登录并提交").await;
    let AgentOutcome::Completed { summary, plan, .. } = outcome else {
        panic!("expected completion after replan, got {outcome:?}");
    };
    assert_eq!(summary, "提交后到达欢迎页");
    assert_eq!(plan.success.text_contains.as_deref(), Some("Welcome"));

    let requests = model.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 5);
    let third_messages = requests[3].2["messages"].as_array().unwrap();
    assert!(third_messages.iter().any(|message| message["content"]
        .as_str()
        .unwrap_or_default()
        .contains("Verification failed")));
}

#[tokio::test]
async fn exhausted_replans_with_unmet_criteria_reports_blocked() {
    let (base_url, _model) = spawn_openai_mock(vec![
        openai_text(PLAN_COMPLETE),
        openai_tool_calls(&[(
            "browser_open_url",
            json!({"url": "https://example.test/login"}),
        )]),
        openai_tool_calls(&[("finish_task", json!({"summary": "提前完成"}))]),
    ])
    .await;
    let browser = Arc::new(MockBrowser::new());
    let mut cfg = config(ProviderKind::OpenAiCompatible, &base_url);
    cfg.max_replans = 0;
    let runtime = AgentRuntime::new(openai_provider(&base_url), browser, cfg).unwrap();
    let outcome = runtime.run("登录并提交").await;
    let AgentOutcome::Blocked {
        reason, transcript, ..
    } = outcome
    else {
        panic!("expected Blocked, got {outcome:?}");
    };
    assert!(reason.contains("success criteria not met"));
    assert!(transcript
        .iter()
        .any(|record| record.detail.contains("verification failed")));
}

#[tokio::test]
async fn provider_errors_fail_cleanly() {
    let (base_url, _model) = spawn_openai_mock(vec![]).await;
    let browser = Arc::new(MockBrowser::new());
    let mut cfg = config(ProviderKind::OpenAiCompatible, &base_url);
    cfg.tool_attempts = 1;
    let runtime = AgentRuntime::new(openai_provider(&base_url), browser, cfg).unwrap();
    let outcome = runtime.run("trigger transport error").await;
    // The scripted server returns `{"error": ...}` with status 200, which is
    // an invalid chat response and must surface as Failed, not a panic.
    assert!(matches!(outcome, AgentOutcome::Failed { .. }));
}

#[test]
fn config_rejects_inline_keys_and_redacts_resolved_secret() {
    let inline = r#"{
        "provider": {
            "kind": "openai_compatible",
            "base_url": "https://example.test/v1",
            "model": "m",
            "api_key": "sk-should-not-be-accepted"
        }
    }"#;
    assert!(AgentConfig::parse(inline).is_err());

    let env_name = "FASTINK_AGENT_TEST_RESOLVE_KEY";
    std::env::set_var(env_name, "sk-test-not-real");
    let parsed = AgentConfig::parse(&format!(
        r#"{{
            "provider": {{
                "kind": "openai",
                "base_url": "https://example.test/v1",
                "model": "m",
                "api_key_env": "{env_name}"
            }},
            "max_steps": 6
        }}"#
    ))
    .unwrap();
    assert_eq!(parsed.provider.kind, ProviderKind::OpenAiCompatible);
    assert_eq!(parsed.max_steps, 6);
    let key = parsed.provider.resolve_api_key().unwrap();
    assert_eq!(key.expose(), "sk-test-not-real");
    let debug = format!("{key:?}");
    assert!(!debug.contains("sk-test-not-real"));
    assert!(debug.contains("redacted"));

    let path = std::env::temp_dir().join(format!("fastink-agent-key-{}.txt", std::process::id()));
    std::fs::write(&path, "  sk-file-secret  \n").unwrap();
    let from_file = AgentConfig::parse(&format!(
        r#"{{
            "provider": {{
                "kind": "anthropic",
                "base_url": "https://api.example.test",
                "model": "claude",
                "api_key_file": "{}"
            }}
        }}"#,
        path.display()
    ))
    .unwrap();
    let key = from_file.provider.resolve_api_key().unwrap();
    assert_eq!(key.expose(), "sk-file-secret");
    let _ = std::fs::remove_file(&path);

    let missing = AgentConfig::parse(
        r#"{
            "provider": {
                "kind": "anthropic",
                "base_url": "https://api.example.test",
                "model": "claude",
                "api_key_env": "FASTINK_AGENT_TEST_MISSING_VAR"
            }
        }"#,
    )
    .unwrap();
    assert!(missing.provider.resolve_api_key().is_err());

    let bad_url = AgentConfig::parse(
        r#"{
            "provider": {
                "kind": "openai_compatible",
                "base_url": "https://user:pass@example.test/v1",
                "model": "m",
                "api_key_env": "X"
            }
        }"#,
    );
    assert!(bad_url.is_err());
}

#[test]
fn tool_catalog_and_argument_parsing() {
    let names: Vec<String> = all_tool_specs().into_iter().map(|tool| tool.name).collect();
    for expected in [
        "browser_open_url",
        "browser_observe",
        "browser_locate",
        "browser_click",
        "browser_type",
        "browser_submit",
        "browser_scroll",
        "browser_screenshot",
        "browser_wait",
        "finish_task",
        "escalate_to_human",
    ] {
        assert!(
            names.iter().any(|name| name == expected),
            "missing {expected}"
        );
    }
    assert_eq!(all_tool_specs().len(), 11);

    let click = ToolInvocation::parse(
        "browser_click",
        &json!({"selector": "#submit", "text": "Submit"}),
    )
    .unwrap();
    match click {
        ToolInvocation::Click { candidates } => {
            assert_eq!(candidates.len(), 2);
            assert_eq!(candidates[0].key(), "css:#submit");
            assert_eq!(candidates[1].key(), "text:Submit");
        }
        other => panic!("unexpected invocation {other:?}"),
    }

    assert!(
        ToolInvocation::parse("browser_open_url", &json!({"url": "file:///etc/passwd"})).is_err()
    );
    assert!(ToolInvocation::parse("browser_type", &json!({"text": "hello"})).is_err());
    assert!(ToolInvocation::parse("browser_wait", &json!({})).is_err());
    let wait = ToolInvocation::parse(
        "browser_wait",
        &json!({"text": "Welcome", "timeout_ms": 999_999}),
    )
    .unwrap();
    match wait {
        ToolInvocation::Wait { timeout_ms, .. } => assert_eq!(timeout_ms, 60_000),
        other => panic!("unexpected invocation {other:?}"),
    }
    assert!(ToolInvocation::parse("unknown_tool", &json!({})).is_err());
}

#[test]
fn planner_parses_json_and_checks_success_criteria() {
    let plan = Plan::from_content(
        "```json\n{\"goal\":\"g\",\"steps\":[\"a\",\"b\"],\"success\":{\"url_contains\":\"/done\",\"text_contains\":\"Done\"}}\n```",
        "fallback",
    );
    assert_eq!(plan.goal, "g");
    assert_eq!(plan.steps.len(), 2);
    let state = PageState {
        url: "https://example.test/done".into(),
        text: "All Done".into(),
        ready: true,
        ..PageState::default()
    };
    assert!(plan.check(Some(&state)).is_ok());
    let wrong = PageState {
        url: "https://example.test/login".into(),
        text: "Login".into(),
        ready: true,
        ..PageState::default()
    };
    assert!(plan.check(Some(&wrong)).is_err());

    let fallback = Plan::from_content("not json at all", "fallback goal");
    assert_eq!(fallback.goal, "fallback goal");
    assert_eq!(fallback.success, SuccessCriteria::default());

    let retry = RetryPolicy::new(3);
    assert!(retry.delay(1) <= retry.delay(2));
    assert!(retry.delay(9) <= Duration::from_millis(250));
}
