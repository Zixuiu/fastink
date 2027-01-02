//! The agent loop: plan → model tool call → browser action → verify → replan,
//! with retry/alternate-locator recovery and a human takeover hook.

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

macro_rules! retry_call {
    ($retry:expr, $call:expr) => {{
        let mut attempt = 1u32;
        loop {
            match $call.await {
                Ok(value) => break Ok(value),
                Err(error) => {
                    let recoverable = browser_recovery(&error) != RecoveryAction::Replan;
                    if !recoverable || attempt >= $retry.attempts {
                        break Err(error);
                    }
                    tokio::time::sleep($retry.delay(attempt)).await;
                    attempt += 1;
                }
            }
        }
    }};
}

use super::browser::{BrowserError, BrowserPort, Located, Locator, PageState, Screenshot};
use super::config::AgentConfig;
use super::planner::{
    planner_messages, DefaultVerifier, Plan, SuccessCriteria, Verifier, VerifyContext,
    EXECUTOR_PROMPT,
};
use super::provider::{ChatMessage, ChatProvider, ChatRequest, ChatResponse, ProviderError};
use super::recovery::{browser_recovery, RecoveryAction, RetryPolicy};
use super::takeover::{
    HumanDecision, TakeoverBroker, TakeoverHook, TakeoverOutcome, TakeoverRequest,
};
use super::tools::{all_tool_specs, ToolInvocation};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StepRecord {
    pub step: usize,
    pub tool: String,
    pub ok: bool,
    pub detail: String,
    pub attempts: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum AgentOutcome {
    Completed {
        summary: String,
        steps: usize,
        plan: Plan,
        transcript: Vec<StepRecord>,
    },
    NeedsHuman {
        request_id: String,
        reason: String,
        steps: usize,
        transcript: Vec<StepRecord>,
    },
    Blocked {
        reason: String,
        steps: usize,
        transcript: Vec<StepRecord>,
    },
    Failed {
        error: String,
        steps: usize,
        transcript: Vec<StepRecord>,
    },
}

struct ToolSuccess {
    result: Value,
    state: Option<PageState>,
}

enum LocatorOp<'a> {
    Locate,
    Click,
    Type(&'a str),
    Submit,
}

pub struct AgentRuntime<P: ChatProvider, B: BrowserPort> {
    provider: P,
    browser: B,
    config: AgentConfig,
    verifier: Arc<dyn Verifier>,
    broker: Arc<TakeoverBroker>,
    hook: Option<Arc<dyn TakeoverHook>>,
}

impl<P: ChatProvider, B: BrowserPort> AgentRuntime<P, B> {
    pub fn new(provider: P, browser: B, config: AgentConfig) -> Result<Self, String> {
        config.validate()?;
        Ok(Self {
            provider,
            browser,
            config,
            verifier: Arc::new(DefaultVerifier),
            broker: TakeoverBroker::shared(),
            hook: None,
        })
    }

    pub fn with_verifier(mut self, verifier: Arc<dyn Verifier>) -> Self {
        self.verifier = verifier;
        self
    }

    pub fn with_takeover(
        mut self,
        broker: Arc<TakeoverBroker>,
        hook: Option<Arc<dyn TakeoverHook>>,
    ) -> Self {
        self.broker = broker;
        self.hook = hook;
        self
    }

    pub fn broker(&self) -> Arc<TakeoverBroker> {
        Arc::clone(&self.broker)
    }

    fn system_prompt(&self) -> String {
        self.config
            .system_prompt
            .clone()
            .unwrap_or_else(|| EXECUTOR_PROMPT.to_owned())
    }

    fn retry_policy(&self) -> RetryPolicy {
        RetryPolicy::new(self.config.tool_attempts as u32)
    }

    pub async fn run(&self, task: &str) -> AgentOutcome {
        let retry = self.retry_policy();
        let mut transcript: Vec<StepRecord> = Vec::new();
        let mut page: Option<PageState> = None;

        let plan = self.create_plan(task, &retry).await;
        let mut replans = 0usize;
        let mut messages = vec![
            ChatMessage::system(self.system_prompt()),
            ChatMessage::user(format!("Task: {task}\n\nPlan: {}", plan.summary())),
        ];
        let tools = all_tool_specs();
        let mut steps = 0usize;

        while steps < self.config.max_steps {
            steps += 1;
            let request = ChatRequest {
                messages: messages.clone(),
                tools: tools.clone(),
                max_tokens: self.config.max_tokens,
                temperature: self.config.temperature,
            };
            let response = match self.complete_with_retry(&request, &retry).await {
                Ok(response) => response,
                Err(error) => {
                    return AgentOutcome::Failed {
                        error: error.to_string(),
                        steps,
                        transcript: transcript.clone(),
                    }
                }
            };

            if response.tool_calls.is_empty() {
                messages.push(ChatMessage::assistant(response.content.clone()));
                match plan.check(page.as_ref()) {
                    Ok(()) => {
                        let summary = if response.content.trim().is_empty() {
                            "task complete".to_owned()
                        } else {
                            response.content.trim().to_owned()
                        };
                        transcript.push(StepRecord {
                            step: steps,
                            tool: "assistant".into(),
                            ok: true,
                            detail: summary.clone(),
                            attempts: 1,
                        });
                        return AgentOutcome::Completed {
                            summary,
                            steps,
                            plan,
                            transcript: transcript.clone(),
                        };
                    }
                    Err(reason) => {
                        if replans >= self.config.max_replans {
                            return AgentOutcome::Blocked {
                                reason: format!("success criteria not met: {reason}"),
                                steps,
                                transcript: transcript.clone(),
                            };
                        }
                        replans += 1;
                        transcript.push(StepRecord {
                            step: steps,
                            tool: "assistant".into(),
                            ok: false,
                            detail: format!("verification failed: {reason}"),
                            attempts: 1,
                        });
                        messages.push(ChatMessage::user(format!(
                            "Verification failed: {reason}. Continue working and satisfy the plan's success criteria, then call finish_task."
                        )));
                        continue;
                    }
                }
            }

            messages.push(ChatMessage::assistant_tool_calls(
                response.content.clone(),
                response.tool_calls.clone(),
            ));
            let mut replan_reason: Option<String> = None;
            let mut terminal: Option<AgentOutcome> = None;

            for call in &response.tool_calls {
                let invocation = match ToolInvocation::parse(&call.name, &call.arguments) {
                    Ok(invocation) => invocation,
                    Err(error) => {
                        transcript.push(StepRecord {
                            step: steps,
                            tool: call.name.clone(),
                            ok: false,
                            detail: error.clone(),
                            attempts: 1,
                        });
                        messages.push(ChatMessage::tool_result(
                            call,
                            json!({"ok": false, "error": error}).to_string(),
                            true,
                        ));
                        continue;
                    }
                };

                match invocation {
                    ToolInvocation::FinishTask { summary } => match plan.check(page.as_ref()) {
                        Ok(()) => {
                            transcript.push(StepRecord {
                                step: steps,
                                tool: invocation.name().into(),
                                ok: true,
                                detail: summary.clone(),
                                attempts: 1,
                            });
                            terminal = Some(AgentOutcome::Completed {
                                summary,
                                steps,
                                plan: plan.clone(),
                                transcript: transcript.clone(),
                            });
                        }
                        Err(reason) => {
                            let detail = format!("verification failed: {reason}");
                            transcript.push(StepRecord {
                                step: steps,
                                tool: invocation.name().into(),
                                ok: false,
                                detail: detail.clone(),
                                attempts: 1,
                            });
                            messages.push(ChatMessage::tool_result(
                                call,
                                json!({"ok": false, "error": detail}).to_string(),
                                true,
                            ));
                            if replans >= self.config.max_replans {
                                terminal = Some(AgentOutcome::Blocked {
                                    reason: format!("success criteria not met: {reason}"),
                                    steps,
                                    transcript: transcript.clone(),
                                });
                            } else {
                                replans += 1;
                                replan_reason = Some(reason);
                            }
                        }
                    },
                    ToolInvocation::Escalate { reason } => {
                        let outcome = self.escalate(task, &reason, steps, page.as_ref()).await;
                        match outcome {
                            TakeoverOutcome::Decided(HumanDecision::Approve { note }) => {
                                transcript.push(StepRecord {
                                    step: steps,
                                    tool: invocation.name().into(),
                                    ok: true,
                                    detail: format!("approved: {note}"),
                                    attempts: 1,
                                });
                                messages.push(ChatMessage::tool_result(
                                    call,
                                    json!({"ok": true, "decision": "approved", "note": note})
                                        .to_string(),
                                    false,
                                ));
                            }
                            TakeoverOutcome::Decided(HumanDecision::Reject { reason }) => {
                                transcript.push(StepRecord {
                                    step: steps,
                                    tool: invocation.name().into(),
                                    ok: false,
                                    detail: format!("rejected: {reason}"),
                                    attempts: 1,
                                });
                                terminal = Some(AgentOutcome::Blocked {
                                    reason: format!("human rejected: {reason}"),
                                    steps,
                                    transcript: transcript.clone(),
                                });
                            }
                            TakeoverOutcome::Decided(HumanDecision::TakeOver) => {
                                transcript.push(StepRecord {
                                    step: steps,
                                    tool: invocation.name().into(),
                                    ok: false,
                                    detail: "human took over".into(),
                                    attempts: 1,
                                });
                                terminal = Some(AgentOutcome::NeedsHuman {
                                    request_id: String::new(),
                                    reason: format!("human took over: {reason}"),
                                    steps,
                                    transcript: transcript.clone(),
                                });
                            }
                            TakeoverOutcome::TimedOut(request_id) => {
                                transcript.push(StepRecord {
                                    step: steps,
                                    tool: invocation.name().into(),
                                    ok: false,
                                    detail: format!("waiting for human decision {request_id}"),
                                    attempts: 1,
                                });
                                terminal = Some(AgentOutcome::NeedsHuman {
                                    request_id,
                                    reason,
                                    steps,
                                    transcript: transcript.clone(),
                                });
                            }
                            TakeoverOutcome::HookFailed(error) => {
                                transcript.push(StepRecord {
                                    step: steps,
                                    tool: invocation.name().into(),
                                    ok: false,
                                    detail: format!("takeover hook failed: {error}"),
                                    attempts: 1,
                                });
                                terminal = Some(AgentOutcome::NeedsHuman {
                                    request_id: String::new(),
                                    reason: format!("takeover hook failed: {error}"),
                                    steps,
                                    transcript: transcript.clone(),
                                });
                            }
                        }
                    }
                    page_tool => {
                        let before = page.clone();
                        match self.execute_page_tool(&page_tool, &retry).await {
                            Ok(mut success) => {
                                if page_tool.is_mutating() && success.state.is_none() {
                                    if let Ok(state) = self.browser.observe().await {
                                        success.state = Some(state);
                                    }
                                }
                                let after = success.state.clone().or_else(|| page.clone());
                                if let Some(state) = &success.state {
                                    page = Some(state.clone());
                                }
                                let report = self
                                    .verifier
                                    .verify(&VerifyContext {
                                        action: Some(page_tool.clone()),
                                        before: before.clone(),
                                        after: after.clone(),
                                        action_ok: true,
                                        action_error: None,
                                    })
                                    .await;
                                if report.passed {
                                    let mut payload = json!({"ok": true, "result": success.result});
                                    if let Some(state) = &success.state {
                                        payload["page"] =
                                            serde_json::to_value(state).unwrap_or(Value::Null);
                                    }
                                    transcript.push(StepRecord {
                                        step: steps,
                                        tool: page_tool.name().into(),
                                        ok: true,
                                        detail: page_tool.describe(),
                                        attempts: 1,
                                    });
                                    messages.push(ChatMessage::tool_result(
                                        call,
                                        payload.to_string(),
                                        false,
                                    ));
                                } else {
                                    transcript.push(StepRecord {
                                        step: steps,
                                        tool: page_tool.name().into(),
                                        ok: false,
                                        detail: format!("verification failed: {}", report.reason),
                                        attempts: 1,
                                    });
                                    messages.push(ChatMessage::tool_result(
                                        call,
                                        json!({"ok": false, "error": report.reason}).to_string(),
                                        true,
                                    ));
                                    if replans >= self.config.max_replans {
                                        terminal = Some(AgentOutcome::Blocked {
                                            reason: format!(
                                                "verification failed: {}",
                                                report.reason
                                            ),
                                            steps,
                                            transcript: transcript.clone(),
                                        });
                                    } else {
                                        replans += 1;
                                        replan_reason = Some(report.reason);
                                    }
                                }
                            }
                            Err(error) => {
                                let report = self
                                    .verifier
                                    .verify(&VerifyContext {
                                        action: Some(page_tool.clone()),
                                        before: before.clone(),
                                        after: page.clone(),
                                        action_ok: false,
                                        action_error: Some(error.clone()),
                                    })
                                    .await;
                                let detail =
                                    format!("{} failed: {}", page_tool.describe(), report.reason);
                                transcript.push(StepRecord {
                                    step: steps,
                                    tool: page_tool.name().into(),
                                    ok: false,
                                    detail: detail.clone(),
                                    attempts: retry.attempts,
                                });
                                messages.push(ChatMessage::tool_result(
                                    call,
                                    json!({"ok": false, "error": detail, "kind": error.kind})
                                        .to_string(),
                                    true,
                                ));
                                if replans < self.config.max_replans {
                                    replans += 1;
                                    replan_reason = Some(detail);
                                } else {
                                    let outcome =
                                        self.escalate(task, &detail, steps, page.as_ref()).await;
                                    match outcome {
                                        TakeoverOutcome::Decided(HumanDecision::Approve {
                                            note,
                                        }) => {
                                            messages.push(ChatMessage::user(format!(
                                                "An operator approved continuing after the failure: {note}"
                                            )));
                                        }
                                        TakeoverOutcome::Decided(HumanDecision::Reject {
                                            reason,
                                        }) => {
                                            terminal = Some(AgentOutcome::Blocked {
                                                reason: format!("human rejected: {reason}"),
                                                steps,
                                                transcript: transcript.clone(),
                                            });
                                        }
                                        TakeoverOutcome::Decided(HumanDecision::TakeOver) => {
                                            terminal = Some(AgentOutcome::NeedsHuman {
                                                request_id: String::new(),
                                                reason: detail,
                                                steps,
                                                transcript: transcript.clone(),
                                            });
                                        }
                                        TakeoverOutcome::TimedOut(request_id) => {
                                            terminal = Some(AgentOutcome::NeedsHuman {
                                                request_id,
                                                reason: detail,
                                                steps,
                                                transcript: transcript.clone(),
                                            });
                                        }
                                        TakeoverOutcome::HookFailed(error) => {
                                            terminal = Some(AgentOutcome::NeedsHuman {
                                                request_id: String::new(),
                                                reason: format!("takeover hook failed: {error}"),
                                                steps,
                                                transcript: transcript.clone(),
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if terminal.is_some() || replan_reason.is_some() {
                    break;
                }
            }

            if let Some(outcome) = terminal {
                return outcome;
            }
            if let Some(reason) = replan_reason {
                messages.push(ChatMessage::user(format!(
                    "Verification failed: {reason}. Replan: choose a different strategy for the next step and continue."
                )));
            }
        }

        AgentOutcome::Blocked {
            reason: format!("step budget of {} exhausted", self.config.max_steps),
            steps,
            transcript,
        }
    }

    async fn create_plan(&self, task: &str, retry: &RetryPolicy) -> Plan {
        let request = ChatRequest {
            messages: planner_messages(task, None),
            tools: Vec::new(),
            max_tokens: self.config.max_tokens,
            temperature: self.config.temperature,
        };
        let mut attempt = 1u32;
        loop {
            match self.provider.complete(&request).await {
                Ok(response) => return Plan::from_content(&response.content, task),
                Err(error) if error.retryable() && attempt < retry.attempts => {
                    tokio::time::sleep(retry.delay(attempt)).await;
                    attempt += 1;
                }
                Err(_) => {
                    return Plan {
                        goal: task.to_owned(),
                        steps: Vec::new(),
                        success: SuccessCriteria::default(),
                        revision: 0,
                    }
                }
            }
        }
    }

    async fn complete_with_retry(
        &self,
        request: &ChatRequest,
        retry: &RetryPolicy,
    ) -> Result<ChatResponse, ProviderError> {
        let mut attempt = 1u32;
        loop {
            match self.provider.complete(request).await {
                Ok(response) => return Ok(response),
                Err(error) if error.retryable() && attempt < retry.attempts => {
                    tokio::time::sleep(retry.delay(attempt)).await;
                    attempt += 1;
                }
                Err(error) => return Err(error),
            }
        }
    }

    async fn escalate(
        &self,
        task: &str,
        reason: &str,
        step: usize,
        page: Option<&PageState>,
    ) -> TakeoverOutcome {
        let request = TakeoverRequest {
            id: String::new(),
            task: task.to_owned(),
            reason: reason.to_owned(),
            step,
            page: page.cloned(),
        };
        self.broker
            .request(
                self.hook.as_deref(),
                request,
                self.config.takeover_timeout(),
            )
            .await
    }

    async fn execute_page_tool(
        &self,
        invocation: &ToolInvocation,
        retry: &RetryPolicy,
    ) -> Result<ToolSuccess, BrowserError> {
        match invocation {
            ToolInvocation::OpenUrl { url } => {
                let state = retry_call!(retry, self.browser.open_url(url))?;
                Ok(ToolSuccess {
                    result: json!({"opened": true}),
                    state: Some(state),
                })
            }
            ToolInvocation::Observe => {
                let state = retry_call!(retry, self.browser.observe())?;
                Ok(ToolSuccess {
                    result: json!({"observed": true}),
                    state: Some(state),
                })
            }
            ToolInvocation::Locate { candidates } => {
                self.execute_locator_op(LocatorOp::Locate, candidates, retry)
                    .await
            }
            ToolInvocation::Click { candidates } => {
                self.execute_locator_op(LocatorOp::Click, candidates, retry)
                    .await
            }
            ToolInvocation::Type { candidates, text } => {
                self.execute_locator_op(LocatorOp::Type(text), candidates, retry)
                    .await
            }
            ToolInvocation::Submit { candidates } => {
                self.execute_locator_op(LocatorOp::Submit, candidates, retry)
                    .await
            }
            ToolInvocation::Scroll { delta_px } => {
                let state = retry_call!(retry, self.browser.scroll(*delta_px))?;
                Ok(ToolSuccess {
                    result: json!({"scrolled_px": delta_px}),
                    state: Some(state),
                })
            }
            ToolInvocation::Screenshot => {
                let screenshot: Screenshot = retry_call!(retry, self.browser.screenshot())?;
                Ok(ToolSuccess {
                    result: json!({"screenshot": screenshot}),
                    state: None,
                })
            }
            ToolInvocation::Wait {
                condition,
                timeout_ms,
            } => {
                let state = retry_call!(retry, self.browser.wait_for(condition, *timeout_ms))?;
                Ok(ToolSuccess {
                    result: json!({"condition_met": condition}),
                    state: Some(state),
                })
            }
            ToolInvocation::FinishTask { .. } | ToolInvocation::Escalate { .. } => Err(
                BrowserError::unsupported("control tool is handled by the runtime"),
            ),
        }
    }

    async fn execute_locator_op(
        &self,
        op: LocatorOp<'_>,
        candidates: &[Locator],
        retry: &RetryPolicy,
    ) -> Result<ToolSuccess, BrowserError> {
        let mut last_error: Option<BrowserError> = None;
        for (index, locator) in candidates.iter().enumerate() {
            let more_candidates = index + 1 < candidates.len();
            let mut attempt = 1u32;
            loop {
                let outcome: Result<Value, BrowserError> = match &op {
                    LocatorOp::Locate => self
                        .browser
                        .locate(locator)
                        .await
                        .map(|located: Located| json!({"element": located})),
                    LocatorOp::Click => self
                        .browser
                        .click(locator)
                        .await
                        .map(|()| json!({"clicked": true})),
                    LocatorOp::Type(text) => self
                        .browser
                        .type_text(locator, text)
                        .await
                        .map(|()| json!({"typed": true})),
                    LocatorOp::Submit => self
                        .browser
                        .submit(locator)
                        .await
                        .map(|()| json!({"submitted": true})),
                };
                match outcome {
                    Ok(result) => {
                        let state = if matches!(
                            &op,
                            LocatorOp::Click | LocatorOp::Type(_) | LocatorOp::Submit
                        ) {
                            self.browser.observe().await.ok()
                        } else {
                            None
                        };
                        return Ok(ToolSuccess { result, state });
                    }
                    Err(error) => {
                        let recovery = browser_recovery(&error);
                        last_error = Some(error);
                        match recovery {
                            RecoveryAction::Replan | RecoveryAction::Escalate => break,
                            RecoveryAction::AlternateLocator if more_candidates => break,
                            RecoveryAction::Retry | RecoveryAction::AlternateLocator => {
                                if attempt >= retry.attempts {
                                    break;
                                }
                                tokio::time::sleep(retry.delay(attempt)).await;
                                attempt += 1;
                            }
                        }
                    }
                }
            }
            if !more_candidates {
                break;
            }
        }
        Err(last_error.unwrap_or_else(|| BrowserError::not_found("no locator candidates")))
    }
}
