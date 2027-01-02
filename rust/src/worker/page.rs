//! Browser contexts and pages driven over CDP.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use base64::Engine;
use serde_json::{json, Map, Value};
use tokio::sync::{broadcast, Mutex};

use super::cdp::Cdp;
use super::error::WorkerError;
use super::js;
use super::snapshot;
use crate::control::errors::classify_network;

const MAX_TRACE_REQUESTS: usize = 2048;

#[derive(Clone, Debug, Default)]
pub struct TargetSummary {
    pub target_id: String,
    pub target_type: String,
    pub target_url: String,
}

#[derive(Clone, Debug)]
pub struct AttributedRequest {
    pub url: String,
    pub method: String,
    pub resource_type: String,
    pub frame_id: Option<String>,
    pub target_id: String,
    pub target_type: String,
    pub target_url: String,
    pub script_url: Option<String>,
    pub initiator: Value,
}

fn auto_attach_params() -> Value {
    json!({
        "autoAttach": true,
        "waitForDebuggerOnStart": true,
        "flatten": true,
        "filter": [
            {"type": "iframe", "exclude": false},
            {"type": "worker", "exclude": false},
            {"type": "page", "exclude": true},
            {"type": "browser", "exclude": true},
            {"type": "tab", "exclude": true},
            {"type": "other", "exclude": true}
        ]
    })
}

async fn initialize_child_target(
    cdp: Cdp,
    session: String,
    target: TargetSummary,
    waiting: bool,
    init_scripts: Arc<Mutex<Vec<String>>>,
) {
    let scripts = init_scripts.lock().await.clone();
    let _ = cdp.call("Runtime.enable", json!({}), Some(&session)).await;
    let _ = cdp.call("Network.enable", json!({}), Some(&session)).await;
    if target.target_type == "iframe" {
        let _ = cdp.call("Page.enable", json!({}), Some(&session)).await;
        for script in &scripts {
            let _ = cdp
                .call(
                    "Page.addScriptToEvaluateOnNewDocument",
                    json!({"source": script}),
                    Some(&session),
                )
                .await;
        }
    } else if target.target_type == "worker" {
        for script in &scripts {
            let _ = cdp
                .call(
                    "Runtime.evaluate",
                    json!({"expression": script, "awaitPromise": false}),
                    Some(&session),
                )
                .await;
        }
    }
    let _ = cdp
        .call("Target.setAutoAttach", auto_attach_params(), Some(&session))
        .await;
    if waiting || target.target_type == "iframe" || target.target_type == "worker" {
        let _ = cdp
            .call("Runtime.runIfWaitingForDebugger", json!({}), Some(&session))
            .await;
    }
}

fn attributed_request(
    event: &super::cdp::Event,
    target: &TargetSummary,
) -> Option<AttributedRequest> {
    let params = &event.params;
    let url = params.pointer("/request/url")?.as_str()?.to_string();
    let method = params
        .pointer("/request/method")
        .and_then(Value::as_str)
        .unwrap_or("GET")
        .to_string();
    let resource_type = params
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("Other")
        .to_string();
    let frame_id = params
        .get("frameId")
        .and_then(Value::as_str)
        .map(String::from);
    let initiator = params.get("initiator").cloned().unwrap_or(Value::Null);
    let script_url = initiator
        .get("url")
        .and_then(Value::as_str)
        .map(String::from)
        .or_else(|| {
            initiator
                .pointer("/stack/callFrames/0/url")
                .and_then(Value::as_str)
                .map(String::from)
        });
    let initiator_type = initiator.get("targetType").and_then(Value::as_str);
    let target_type = if target.target_type == "page" {
        initiator_type.unwrap_or("page").to_string()
    } else {
        target.target_type.clone()
    };
    let initiator_worker = initiator.get("workerUrl").and_then(Value::as_str);
    let document_url = params.get("documentURL").and_then(Value::as_str);
    let target_url = if let Some(worker) = initiator_worker {
        worker.to_string()
    } else if !target.target_url.is_empty() {
        target.target_url.clone()
    } else {
        document_url.unwrap_or("").to_string()
    };
    Some(AttributedRequest {
        url,
        method,
        resource_type,
        frame_id,
        target_id: target.target_id.clone(),
        target_type,
        target_url,
        script_url,
        initiator,
    })
}

pub struct PageContext {
    pub cdp: Cdp,
    pub context_id: String,
}

impl PageContext {
    pub async fn new(cdp: &Cdp) -> Result<PageContext, WorkerError> {
        let result = cdp
            .call("Target.createBrowserContext", json!({}), None)
            .await?;
        let context_id = result
            .get("browserContextId")
            .and_then(Value::as_str)
            .ok_or_else(|| WorkerError::Failure("Error".into()))?
            .to_string();
        Ok(PageContext {
            cdp: cdp.clone(),
            context_id,
        })
    }

    pub async fn new_page(&self) -> Result<Page, WorkerError> {
        let target = self
            .cdp
            .call(
                "Target.createTarget",
                json!({"url": "about:blank", "browserContextId": self.context_id}),
                None,
            )
            .await?;
        let target_id = target
            .get("targetId")
            .and_then(Value::as_str)
            .ok_or_else(|| WorkerError::Failure("Error".into()))?
            .to_string();
        let attached = self
            .cdp
            .call(
                "Target.attachToTarget",
                json!({"targetId": target_id, "flatten": true}),
                None,
            )
            .await?;
        let session = attached
            .get("sessionId")
            .and_then(Value::as_str)
            .ok_or_else(|| WorkerError::Failure("Error".into()))?
            .to_string();
        let contexts: Arc<Mutex<Vec<(i64, String)>>> = Arc::new(Mutex::new(Vec::new()));
        {
            let mut events = self.cdp.subscribe();
            let contexts = Arc::clone(&contexts);
            let session = session.clone();
            tokio::spawn(async move {
                loop {
                    match events.recv().await {
                        Ok(event) => {
                            if event.session.as_deref() != Some(session.as_str()) {
                                continue;
                            }
                            match event.method.as_str() {
                                "Runtime.executionContextCreated" => {
                                    let context = &event.params["context"];
                                    if let (Some(id), Some(origin)) = (
                                        context.get("id").and_then(Value::as_i64),
                                        context.get("origin").and_then(Value::as_str),
                                    ) {
                                        contexts.lock().await.push((id, origin.to_string()));
                                    }
                                }
                                "Runtime.executionContextDestroyed" => {
                                    if let Some(id) = event
                                        .params
                                        .get("executionContextId")
                                        .and_then(Value::as_i64)
                                    {
                                        contexts
                                            .lock()
                                            .await
                                            .retain(|(existing, _)| *existing != id);
                                    }
                                }
                                "Runtime.executionContextsCleared" => {
                                    contexts.lock().await.clear();
                                }
                                _ => {}
                            }
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(_) => break,
                    }
                }
            });
        }
        let page = Page {
            cdp: self.cdp.clone(),
            session,
            target_id,
            contexts,
            targets: Arc::new(Mutex::new(HashMap::new())),
            session_targets: Arc::new(Mutex::new(HashMap::new())),
            init_scripts: Arc::new(Mutex::new(Vec::new())),
            requests: Arc::new(Mutex::new(Vec::new())),
            cursor: Arc::new(Mutex::new((0.0, 0.0))),
            console_errors: Arc::new(AtomicU32::new(0)),
            inflight: Arc::new(Mutex::new(HashSet::new())),
            last_activity: Arc::new(Mutex::new(Instant::now())),
            history: Arc::new(Mutex::new(NavHistory::default())),
        };
        {
            let mut session_targets = page.session_targets.lock().await;
            session_targets.insert(
                page.session.clone(),
                TargetSummary {
                    target_id: page.target_id.clone(),
                    target_type: "page".to_string(),
                    target_url: String::new(),
                },
            );
        }
        {
            let mut targets = page.targets.lock().await;
            targets.insert(
                page.target_id.clone(),
                TargetSummary {
                    target_id: page.target_id.clone(),
                    target_type: "page".to_string(),
                    target_url: String::new(),
                },
            );
        }
        for method in ["Page.enable", "Runtime.enable", "Network.enable"] {
            page.cdp
                .call(method, json!({}), Some(&page.session))
                .await?;
        }
        let _ = page.add_init_script(super::page_dialogs::DIALOG_SHIM).await;
        let _ = page.evaluate(super::page_dialogs::DIALOG_SHIM).await;
        page.install_target_attachments().await;
        page.spawn_target_listener();
        Ok(page)
    }

    pub async fn close(&self) {
        let _ = self
            .cdp
            .call(
                "Target.disposeBrowserContext",
                json!({"browserContextId": self.context_id}),
                None,
            )
            .await;
    }
}

#[derive(Clone)]
pub struct Page {
    pub cdp: Cdp,
    pub session: String,
    target_id: String,
    contexts: Arc<Mutex<Vec<(i64, String)>>>,
    targets: Arc<Mutex<HashMap<String, TargetSummary>>>,
    session_targets: Arc<Mutex<HashMap<String, TargetSummary>>>,
    init_scripts: Arc<Mutex<Vec<String>>>,
    requests: Arc<Mutex<Vec<AttributedRequest>>>,
    cursor: Arc<Mutex<(f64, f64)>>,
    console_errors: Arc<AtomicU32>,
    inflight: Arc<Mutex<HashSet<String>>>,
    last_activity: Arc<Mutex<Instant>>,
    history: Arc<Mutex<NavHistory>>,
}

/// Document-level navigation history for back/go-forward. The engine's
/// `Page.navigate` does not push `window.history` entries, so the control
/// layer records every successful `goto` URL itself.
#[derive(Debug, Clone, Default)]
pub struct NavHistory {
    pub entries: Vec<String>,
    pub index: usize,
}

pub struct NavResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Option<Vec<u8>>,
    pub url: String,
}

impl Page {
    pub async fn add_init_script(&self, source: &str) -> Result<(), String> {
        self.init_scripts.lock().await.push(source.to_string());
        self.cdp
            .call(
                "Page.addScriptToEvaluateOnNewDocument",
                json!({"source": source}),
                Some(&self.session),
            )
            .await
            .map(|_| ())
    }

    async fn install_target_attachments(&self) {
        let _ = self
            .cdp
            .call(
                "Target.setAutoAttach",
                auto_attach_params(),
                Some(&self.session),
            )
            .await;
    }

    fn spawn_target_listener(&self) {
        let mut events = self.cdp.subscribe();
        let cdp = self.cdp.clone();
        let main_session = self.session.clone();
        let main_target_id = self.target_id.clone();
        let targets = Arc::clone(&self.targets);
        let session_targets = Arc::clone(&self.session_targets);
        let init_scripts = Arc::clone(&self.init_scripts);
        let requests = Arc::clone(&self.requests);
        let console_errors = Arc::clone(&self.console_errors);
        let inflight = Arc::clone(&self.inflight);
        let last_activity = Arc::clone(&self.last_activity);
        tokio::spawn(async move {
            loop {
                match events.recv().await {
                    Ok(event) => match event.method.as_str() {
                        "Target.attachedToTarget" => {
                            let parent_session = event
                                .session
                                .clone()
                                .unwrap_or_else(|| main_session.clone());
                            let parent_known = if parent_session == main_session {
                                true
                            } else {
                                session_targets.lock().await.contains_key(&parent_session)
                            };
                            if !parent_known {
                                continue;
                            }
                            let child_session = event
                                .params
                                .get("sessionId")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string();
                            let info = &event.params["targetInfo"];
                            let target = TargetSummary {
                                target_id: info
                                    .get("targetId")
                                    .and_then(Value::as_str)
                                    .unwrap_or("")
                                    .to_string(),
                                target_type: info
                                    .get("type")
                                    .and_then(Value::as_str)
                                    .unwrap_or("other")
                                    .to_string(),
                                target_url: info
                                    .get("url")
                                    .and_then(Value::as_str)
                                    .unwrap_or("")
                                    .to_string(),
                            };
                            if child_session.is_empty() {
                                continue;
                            }
                            let waiting = event
                                .params
                                .get("waitingForDebugger")
                                .and_then(Value::as_bool)
                                .unwrap_or(false);
                            session_targets
                                .lock()
                                .await
                                .insert(child_session.clone(), target.clone());
                            targets
                                .lock()
                                .await
                                .insert(target.target_id.clone(), target.clone());
                            let child_cdp = cdp.clone();
                            let child_scripts = Arc::clone(&init_scripts);
                            tokio::spawn(async move {
                                initialize_child_target(
                                    child_cdp,
                                    child_session,
                                    target,
                                    waiting,
                                    child_scripts,
                                )
                                .await;
                            });
                        }
                        "Target.targetInfoChanged" => {
                            let info = &event.params["targetInfo"];
                            if let Some(id) = info.get("targetId").and_then(Value::as_str) {
                                let url = info
                                    .get("url")
                                    .and_then(Value::as_str)
                                    .unwrap_or("")
                                    .to_string();
                                let target_type = info
                                    .get("type")
                                    .and_then(Value::as_str)
                                    .unwrap_or("page")
                                    .to_string();
                                let mut map = targets.lock().await;
                                if let Some(existing) = map.get_mut(id) {
                                    existing.target_url = url.clone();
                                    existing.target_type = target_type.clone();
                                }
                                let mut sessions = session_targets.lock().await;
                                for summary in sessions.values_mut() {
                                    if summary.target_id == id {
                                        summary.target_url = url.clone();
                                        summary.target_type = target_type.clone();
                                    }
                                }
                            }
                        }
                        "Network.requestWillBeSent" => {
                            let session = event
                                .session
                                .clone()
                                .unwrap_or_else(|| main_session.clone());
                            let target = session_targets
                                .lock()
                                .await
                                .get(&session)
                                .cloned()
                                .unwrap_or(TargetSummary {
                                    target_id: main_target_id.clone(),
                                    target_type: "page".to_string(),
                                    target_url: String::new(),
                                });
                            if let Some(request_id) =
                                event.params.get("requestId").and_then(Value::as_str)
                            {
                                inflight
                                    .lock()
                                    .await
                                    .insert(format!("{session}:{request_id}"));
                                *last_activity.lock().await = Instant::now();
                            }
                            if let Some(record) = attributed_request(&event, &target) {
                                let mut list = requests.lock().await;
                                if list.len() >= MAX_TRACE_REQUESTS {
                                    list.remove(0);
                                }
                                list.push(record);
                            }
                        }
                        "Network.loadingFinished" | "Network.loadingFailed" => {
                            if let Some(request_id) =
                                event.params.get("requestId").and_then(Value::as_str)
                            {
                                let suffix = format!(":{request_id}");
                                inflight.lock().await.retain(|key| !key.ends_with(&suffix));
                                *last_activity.lock().await = Instant::now();
                            }
                        }
                        "Runtime.exceptionThrown" => {
                            console_errors.fetch_add(1, Ordering::Relaxed);
                        }
                        "Runtime.consoleAPICalled" => {
                            if event.params.get("type").and_then(Value::as_str) == Some("error") {
                                console_errors.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                        _ => {}
                    },
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
                }
            }
        });
    }

    pub async fn attributed_requests(&self) -> Vec<AttributedRequest> {
        self.requests.lock().await.clone()
    }

    /// Record a successful navigation in the control-layer history.
    pub async fn record_navigation(&self, url: &str) {
        let mut history = self.history.lock().await;
        if history.entries.last().map(String::as_str) == Some(url) {
            return;
        }
        if !history.entries.is_empty() {
            let keep = history.index + 1;
            history.entries.truncate(keep);
        }
        if history.entries.len() >= 64 {
            history.entries.remove(0);
            history.index = history.index.saturating_sub(1);
        }
        history.entries.push(url.to_string());
        history.index = history.entries.len() - 1;
    }

    pub async fn navigation_history(&self) -> (Vec<String>, usize) {
        let history = self.history.lock().await;
        (history.entries.clone(), history.index)
    }

    pub async fn restore_navigation_history(&self, entries: Vec<String>, index: usize) {
        let mut history = self.history.lock().await;
        history.entries = entries;
        history.index = index.min(history.entries.len().saturating_sub(1));
    }

    /// Console errors and uncaught exceptions seen on this page so far.
    pub fn console_error_count(&self) -> u32 {
        self.console_errors.load(Ordering::Relaxed)
    }

    /// In-flight network request count and when network activity last changed.
    pub async fn network_activity(&self) -> (usize, Instant) {
        let inflight = self.inflight.lock().await.len();
        let last = *self.last_activity.lock().await;
        (inflight, last)
    }

    pub async fn targets(&self) -> Vec<TargetSummary> {
        self.targets.lock().await.values().cloned().collect()
    }

    pub async fn dispatch_input(&self, method: &str, params: Value) -> Result<Value, String> {
        self.cdp.call(method, params, Some(&self.session)).await
    }

    pub async fn evaluate(&self, expression: &str) -> Result<Value, String> {
        let result = self
            .cdp
            .call(
                "Runtime.evaluate",
                json!({
                    "expression": expression,
                    "returnByValue": true,
                    "awaitPromise": true,
                    "userGesture": true,
                }),
                Some(&self.session),
            )
            .await?;
        if let Some(exception) = result.get("exceptionDetails") {
            let text = exception
                .pointer("/exception/description")
                .and_then(Value::as_str)
                .or_else(|| exception.get("text").and_then(Value::as_str))
                .unwrap_or("evaluation failed");
            return Err(text.to_string());
        }
        Ok(result
            .pointer("/result/value")
            .cloned()
            .unwrap_or(Value::Null))
    }

    pub async fn goto(&self, url: &str, timeout: Duration) -> Result<NavResponse, WorkerError> {
        let mut events = self.cdp.subscribe();
        let deadline = Instant::now() + timeout;
        let navigation = self
            .cdp
            .call_timeout(
                "Page.navigate",
                json!({"url": url}),
                Some(&self.session),
                timeout,
            )
            .await
            .map_err(|error| {
                let failure = classify_network(&error);
                WorkerError::Navigation {
                    kind: failure.kind,
                    status: failure.status,
                    detail: error,
                }
            })?;
        if let Some(text) = navigation
            .get("errorText")
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
        {
            let failure = classify_network(text);
            return Err(WorkerError::Navigation {
                kind: failure.kind,
                status: failure.status,
                detail: text.to_string(),
            });
        }
        let frame_id = navigation.get("frameId").cloned();
        let mut main_request: Option<String> = None;
        let mut status: Option<u16> = None;
        let mut headers: HashMap<String, String> = HashMap::new();
        let mut final_url = url.to_string();
        let mut body: Option<Vec<u8>> = None;
        let mut finished = false;
        let mut dom_ready = false;
        let mut last_ready_poll = Instant::now() - Duration::from_millis(100);
        loop {
            let now = Instant::now();
            if now >= deadline {
                return Err(WorkerError::Navigation {
                    kind: crate::control::FailureClass::TimeoutError,
                    status: None,
                    detail: format!("navigation timed out after {}ms", timeout.as_millis()),
                });
            }
            if !dom_ready && now.duration_since(last_ready_poll) >= Duration::from_millis(50) {
                last_ready_poll = now;
                if let Ok(Value::String(state)) = self.evaluate(js::READY_STATE).await {
                    if state != "loading" {
                        dom_ready = true;
                    }
                }
            }
            if status.is_some() && dom_ready && (finished || body.is_some()) {
                break;
            }
            let wait = Duration::from_millis(50).min(deadline.saturating_duration_since(now));
            match tokio::time::timeout(wait, events.recv()).await {
                Ok(Ok(event)) => {
                    if event.session.as_deref() != Some(self.session.as_str()) {
                        continue;
                    }
                    match event.method.as_str() {
                        "Network.requestWillBeSent" => {
                            let is_document = event.params.get("type").and_then(Value::as_str)
                                == Some("Document");
                            let same_frame = match (&frame_id, event.params.get("frameId")) {
                                (Some(expected), Some(actual)) => expected == actual,
                                _ => true,
                            };
                            if is_document && same_frame {
                                if let Some(id) =
                                    event.params.get("requestId").and_then(Value::as_str)
                                {
                                    main_request = Some(id.to_string());
                                    status = None;
                                    headers.clear();
                                    body = None;
                                    finished = false;
                                }
                            }
                        }
                        "Network.responseReceived" => {
                            let is_document = event.params.get("type").and_then(Value::as_str)
                                == Some("Document");
                            let matches = event
                                .params
                                .get("requestId")
                                .and_then(Value::as_str)
                                .is_some_and(|id| main_request.as_deref() == Some(id));
                            if is_document && matches {
                                if let Some(response) = event.params.get("response") {
                                    status = response
                                        .get("status")
                                        .and_then(Value::as_u64)
                                        .map(|code| code as u16);
                                    headers = read_headers(response.get("headers"));
                                    if let Some(value) = response.get("url").and_then(Value::as_str)
                                    {
                                        final_url = value.to_string();
                                    }
                                }
                            }
                        }
                        "Network.loadingFinished" => {
                            let matches = event
                                .params
                                .get("requestId")
                                .and_then(Value::as_str)
                                .is_some_and(|id| main_request.as_deref() == Some(id));
                            if matches {
                                finished = true;
                                if let Some(id) = main_request.clone() {
                                    if let Ok(result) = self
                                        .cdp
                                        .call_timeout(
                                            "Network.getResponseBody",
                                            json!({"requestId": id}),
                                            Some(&self.session),
                                            Duration::from_secs(5),
                                        )
                                        .await
                                    {
                                        body = decode_body(&result);
                                    }
                                }
                            }
                        }
                        "Page.domContentEventFired" => {
                            dom_ready = true;
                        }
                        _ => {}
                    }
                }
                Ok(Err(_)) => break,
                Err(_) => {}
            }
        }
        if status.is_none() {
            status = self
                .evaluate(js::NAVIGATION_STATUS)
                .await
                .ok()
                .and_then(|value| value.as_u64())
                .map(|code| code as u16)
                .filter(|code| *code > 0);
        }
        if body.is_none() {
            body = self
                .evaluate(js::DOCUMENT_HTML)
                .await
                .ok()
                .and_then(|value| value.as_str().map(|text| text.as_bytes().to_vec()));
        }
        let status = status.ok_or_else(|| WorkerError::Navigation {
            kind: crate::control::FailureClass::Other,
            status: None,
            detail: "navigation finished without a document response".into(),
        })?;
        self.record_navigation(&final_url).await;
        Ok(NavResponse {
            status,
            headers,
            body,
            url: final_url,
        })
    }

    pub async fn evaluate_in_context(
        &self,
        context_id: i64,
        expression: &str,
    ) -> Result<Value, String> {
        let result = self
            .cdp
            .call(
                "Runtime.evaluate",
                json!({
                    "expression": expression,
                    "contextId": context_id,
                    "returnByValue": true,
                    "awaitPromise": true,
                    "userGesture": true,
                }),
                Some(&self.session),
            )
            .await?;
        if let Some(exception) = result.get("exceptionDetails") {
            let text = exception
                .pointer("/exception/description")
                .and_then(Value::as_str)
                .or_else(|| exception.get("text").and_then(Value::as_str))
                .unwrap_or("evaluation failed");
            return Err(text.to_string());
        }
        Ok(result
            .pointer("/result/value")
            .cloned()
            .unwrap_or(Value::Null))
    }

    /// True once the origin has issued a Cloudflare clearance cookie into
    /// this session's cookie jar.
    pub async fn clearance_cookie(&self) -> bool {
        let Ok(result) = self
            .cdp
            .call("Network.getAllCookies", json!({}), Some(&self.session))
            .await
        else {
            return false;
        };
        result
            .get("cookies")
            .and_then(Value::as_array)
            .is_some_and(|cookies| {
                cookies.iter().any(|cookie| {
                    cookie.get("name").and_then(Value::as_str) == Some("cf_clearance")
                        && cookie
                            .get("value")
                            .and_then(Value::as_str)
                            .is_some_and(|value| !value.is_empty())
                })
            })
    }

    /// Dispatches the pointer sequence onto the Turnstile checkbox inside the
    /// challenge iframe, then falls back to the top document for widgets that
    /// render inline.
    pub async fn click_turnstile(&self) -> Value {
        let contexts = self.contexts.lock().await.clone();
        eprintln!(
            "turnstile contexts={:?} targets={:?}",
            contexts,
            self.targets
                .lock()
                .await
                .values()
                .map(|t| (t.target_type.clone(), t.target_url.clone()))
                .collect::<Vec<_>>()
        );
        let mut order: Vec<(Option<i64>, String)> = contexts
            .iter()
            .filter(|(_, origin)| origin.contains("challenges.cloudflare.com"))
            .map(|(id, origin)| (Some(*id), origin.clone()))
            .collect();
        order.push((None, "top".to_owned()));
        let mut fallback: Option<Value> = None;
        for (context_id, origin) in order {
            let result = match context_id {
                Some(id) => self.evaluate_in_context(id, js::TURNSTILE_CLICK).await,
                None => self.evaluate(js::TURNSTILE_CLICK).await,
            };
            if let Ok(mut value) = result {
                if value.get("clicked").and_then(Value::as_bool) == Some(true) {
                    if let Some(fields) = value.as_object_mut() {
                        fields.insert("origin".to_owned(), json!(origin));
                    }
                    // Only a checkbox reached through the DOM / an open shadow
                    // root receives the dispatched sequence; a hit on the
                    // shadow host does not cross into a closed shadow tree.
                    let direct = value
                        .get("found_checkboxes")
                        .and_then(Value::as_u64)
                        .unwrap_or(0)
                        > 0
                        || value.get("how").and_then(Value::as_str) == Some("shadow");
                    if direct {
                        return value;
                    }
                    fallback.get_or_insert(value);
                }
            }
        }
        // Fallback: a real CDP input click at the widget's checkbox spot in
        // the top document. The engine's own hit testing reaches into the
        // cross-origin challenge iframe and its closed shadow tree.
        if let Ok(Value::Object(point)) = self.evaluate(js::TURNSTILE_WIDGET_POINT).await {
            if let (Some(x), Some(y)) = (
                point.get("x").and_then(Value::as_f64),
                point.get("y").and_then(Value::as_f64),
            ) {
                if self.input_click(x, y).await {
                    return json!({"clicked": true, "how": "cdp-input", "x": x, "y": y});
                }
            }
        }
        fallback.unwrap_or_else(|| json!({"clicked": false}))
    }

    async fn input_click(&self, x: f64, y: f64) -> bool {
        for (kind, buttons) in [("mouseMoved", 0), ("mousePressed", 1), ("mouseReleased", 0)] {
            let clicked = self
                .cdp
                .call(
                    "Input.dispatchMouseEvent",
                    json!({
                        "type": kind,
                        "x": x,
                        "y": y,
                        "button": "left",
                        "clickCount": if kind == "mouseMoved" { 0 } else { 1 },
                        "buttons": buttons,
                        "pointerType": "mouse",
                    }),
                    Some(&self.session),
                )
                .await;
            if clicked.is_err() {
                return false;
            }
        }
        true
    }

    async fn dispatch_mouse(
        &self,
        kind: &str,
        x: f64,
        y: f64,
        buttons: i64,
        click_count: i64,
    ) -> bool {
        self.cdp
            .call(
                "Input.dispatchMouseEvent",
                json!({
                    "type": kind,
                    "x": x,
                    "y": y,
                    "button": if kind == "mouseMoved" { "none" } else { "left" },
                    "clickCount": click_count,
                    "buttons": buttons,
                    "pointerType": "mouse",
                }),
                Some(&self.session),
            )
            .await
            .is_ok()
    }

    /// Humanized click: Fitts-timed Bezier move to a landing point inside the
    /// target box, a log-normal button dwell, then release.
    pub async fn human_click(&self, x: f64, y: f64, width: f64, height: f64, seed: u64) -> bool {
        let from = *self.cursor.lock().await;
        let (land_x, land_y) = crate::humanize::landing_point(x, y, width, height, seed);
        let path = crate::humanize::mouse_path(from, (land_x, land_y), width.max(16.0), seed);
        let started = Instant::now();
        for sample in &path {
            let due = Duration::from_secs_f64(sample.t_ms / 1000.0);
            if let Some(remaining) = due.checked_sub(started.elapsed()) {
                tokio::time::sleep(remaining).await;
            }
            if !self
                .dispatch_mouse("mouseMoved", sample.x, sample.y, 0, 0)
                .await
            {
                return false;
            }
        }
        *self.cursor.lock().await = (land_x, land_y);
        if !self
            .dispatch_mouse("mousePressed", land_x, land_y, 1, 1)
            .await
        {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(
            crate::humanize::click_dwell_ms(seed) as u64
        ))
        .await;
        self.dispatch_mouse("mouseReleased", land_x, land_y, 0, 1)
            .await
    }

    /// Humanized typing: one CDP key pair per character with log-normal
    /// inter-key and hold timings.
    pub async fn human_type(&self, text: &str, seed: u64) -> bool {
        let events = crate::humanize::key_events(text, seed);
        let started = Instant::now();
        for event in &events {
            let due = Duration::from_secs_f64(event.t_ms / 1000.0);
            if let Some(remaining) = due.checked_sub(started.elapsed()) {
                tokio::time::sleep(remaining).await;
            }
            let ch = event.key.chars().next().unwrap_or(' ');
            let (key, code, virtual_key) = crate::humanize::key_descriptor(ch);
            let pressed = self
                .cdp
                .call(
                    "Input.dispatchKeyEvent",
                    json!({
                        "type": "keyDown",
                        "key": key,
                        "code": code,
                        "text": ch.to_string(),
                        "unmodifiedText": ch.to_string(),
                        "windowsVirtualKeyCode": virtual_key,
                        "nativeVirtualKeyCode": virtual_key,
                    }),
                    Some(&self.session),
                )
                .await
                .is_ok();
            if !pressed {
                return false;
            }
            tokio::time::sleep(Duration::from_secs_f64(event.hold_ms / 1000.0)).await;
            let released = self
                .cdp
                .call(
                    "Input.dispatchKeyEvent",
                    json!({
                        "type": "keyUp",
                        "key": key,
                        "code": code,
                        "windowsVirtualKeyCode": virtual_key,
                        "nativeVirtualKeyCode": virtual_key,
                    }),
                    Some(&self.session),
                )
                .await
                .is_ok();
            if !released {
                return false;
            }
        }
        true
    }

    /// Humanized wheel input: an inertial burst of `mouseWheel` events.
    pub async fn human_scroll(&self, delta_px: i64, seed: u64) -> bool {
        let events = crate::humanize::wheel_sequence(delta_px as f64, seed);
        let (x, y) = *self.cursor.lock().await;
        let started = Instant::now();
        for event in &events {
            let due = Duration::from_secs_f64(event.t_ms / 1000.0);
            if let Some(remaining) = due.checked_sub(started.elapsed()) {
                tokio::time::sleep(remaining).await;
            }
            let sent = self
                .cdp
                .call(
                    "Input.dispatchMouseEvent",
                    json!({
                        "type": "mouseWheel",
                        "x": x,
                        "y": y,
                        "deltaX": 0,
                        "deltaY": event.delta_y,
                        "pointerType": "mouse",
                    }),
                    Some(&self.session),
                )
                .await
                .is_ok();
            if !sent {
                return false;
            }
        }
        true
    }

    pub async fn aria_snapshot(&self) -> Result<String, WorkerError> {
        let links = self
            .evaluate(js::LINK_HREFS)
            .await
            .ok()
            .and_then(|value| value.as_array().cloned())
            .map(|entries| {
                let mut map = HashMap::new();
                for entry in entries {
                    if let (Some(name), Some(href)) = (
                        entry.get("name").and_then(Value::as_str),
                        entry.get("href").and_then(Value::as_str),
                    ) {
                        map.entry(name.trim().to_string())
                            .or_insert_with(|| href.to_string());
                    }
                }
                map
            })
            .unwrap_or_default();
        let tree = self
            .cdp
            .call(
                "Accessibility.getFullAXTree",
                json!({}),
                Some(&self.session),
            )
            .await
            .map_err(|_| WorkerError::Failure("Error".into()))?;
        let nodes = tree
            .get("nodes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(snapshot::render(&nodes, &links))
    }

    pub async fn refs(&self) -> Result<Value, WorkerError> {
        let entries = self
            .evaluate(js::REFS)
            .await
            .map_err(|_| WorkerError::Failure("Error".into()))?;
        let mut map = Map::new();
        for (index, entry) in entries.as_array().into_iter().flatten().enumerate() {
            let id = entry
                .get("id")
                .and_then(Value::as_str)
                .map(String::from)
                .unwrap_or_else(|| format!("e{}", index + 1));
            map.insert(
                id,
                json!({
                    "role": entry.get("role").cloned().unwrap_or(Value::Null),
                    "name": entry.get("name").cloned().unwrap_or(Value::Null),
                }),
            );
        }
        Ok(Value::Object(map))
    }

    pub async fn close(&self) {
        let _ = self
            .cdp
            .call(
                "Target.closeTarget",
                json!({"targetId": self.target_id}),
                None,
            )
            .await;
    }
}

pub fn header<'a>(headers: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

fn read_headers(value: Option<&Value>) -> HashMap<String, String> {
    let mut headers = HashMap::new();
    if let Some(Value::Object(map)) = value {
        for (key, value) in map {
            let text = match value {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            headers.insert(key.to_lowercase(), text);
        }
    }
    headers
}

fn decode_body(result: &Value) -> Option<Vec<u8>> {
    let body = result.get("body").and_then(Value::as_str)?;
    if result
        .get("base64Encoded")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        base64::engine::general_purpose::STANDARD.decode(body).ok()
    } else {
        Some(body.as_bytes().to_vec())
    }
}
