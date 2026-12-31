//! Browser contexts and pages driven over CDP.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use std::sync::Arc;

use base64::Engine;
use serde_json::{json, Map, Value};
use tokio::sync::{broadcast, Mutex};

use super::cdp::Cdp;
use super::error::WorkerError;
use super::js;
use super::snapshot;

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
                                        contexts.lock().await.retain(|(existing, _)| *existing != id);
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
        };
        for method in ["Page.enable", "Runtime.enable", "Network.enable"] {
            page.cdp
                .call(method, json!({}), Some(&page.session))
                .await?;
        }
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
}

pub struct NavResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Option<Vec<u8>>,
    pub url: String,
}

impl Page {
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
        Ok(result.pointer("/result/value").cloned().unwrap_or(Value::Null))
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
            .map_err(|_| WorkerError::Failure("Error".into()))?;
        if navigation
            .get("errorText")
            .and_then(Value::as_str)
            .is_some_and(|text| !text.is_empty())
        {
            return Err(WorkerError::Failure("Error".into()));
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
                return Err(WorkerError::Failure("TimeoutError".into()));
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
                            let is_document =
                                event.params.get("type").and_then(Value::as_str) == Some("Document");
                            let same_frame = match (&frame_id, event.params.get("frameId")) {
                                (Some(expected), Some(actual)) => expected == actual,
                                _ => true,
                            };
                            if is_document && same_frame {
                                if let Some(id) = event.params.get("requestId").and_then(Value::as_str) {
                                    main_request = Some(id.to_string());
                                    status = None;
                                    headers.clear();
                                    body = None;
                                    finished = false;
                                }
                            }
                        }
                        "Network.responseReceived" => {
                            let is_document =
                                event.params.get("type").and_then(Value::as_str) == Some("Document");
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
                                    if let Some(value) = response.get("url").and_then(Value::as_str) {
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
        let status = status.ok_or_else(|| WorkerError::Failure("Error".into()))?;
        Ok(NavResponse {
            status,
            headers,
            body,
            url: final_url,
        })
    }

    pub async fn evaluate_in_context(&self, context_id: i64, expression: &str) -> Result<Value, String> {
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
        Ok(result.pointer("/result/value").cloned().unwrap_or(Value::Null))
    }

    pub async fn click_challenge_frame(&self) -> bool {
        let contexts = self.contexts.lock().await.clone();
        for (id, origin) in contexts {
            if origin.contains("challenges.cloudflare.com") {
                let _ = self
                    .evaluate_in_context(
                        id,
                        &js::click_any("input[type=\"checkbox\"], [role=\"checkbox\"], button, label"),
                    )
                    .await;
                return true;
            }
        }
        false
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
                        map.entry(name.trim().to_string()).or_insert_with(|| href.to_string());
                    }
                }
                map
            })
            .unwrap_or_default();
        let tree = self
            .cdp
            .call("Accessibility.getFullAXTree", json!({}), Some(&self.session))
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
            map.insert(
                format!("e{}", index + 1),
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
            .call("Target.closeTarget", json!({"targetId": self.target_id}), None)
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
