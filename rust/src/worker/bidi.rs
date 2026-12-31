//! Minimal WebDriver BiDi client for camoufox/Firefox (request/response only).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Map, Value};
use tokio::sync::{mpsc, oneshot, Mutex};
use tokio_tungstenite::tungstenite::Message;

#[derive(Clone)]
pub struct Bidi {
    out: mpsc::UnboundedSender<String>,
    pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>>,
    next: Arc<AtomicU64>,
}

impl Bidi {
    pub async fn connect(port: u16) -> Result<Bidi, String> {
        let url = format!("ws://127.0.0.1:{port}/session");
        let (stream, _) = tokio_tungstenite::connect_async(url.as_str())
            .await
            .map_err(|error| format!("BiDi connect failed: {error}"))?;
        let (mut sink, mut source) = stream.split();
        let (out_tx, mut out_rx) = mpsc::unbounded_channel::<String>();
        tokio::spawn(async move {
            while let Some(text) = out_rx.recv().await {
                if sink.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
        });
        let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let dispatch = Arc::clone(&pending);
        tokio::spawn(async move {
            while let Some(message) = source.next().await {
                let text = match message {
                    Ok(Message::Text(text)) => text.to_string(),
                    Ok(Message::Binary(bytes)) => String::from_utf8_lossy(&bytes).to_string(),
                    Ok(Message::Close(_)) => break,
                    Ok(_) => continue,
                    Err(_) => break,
                };
                let Ok(value) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };
                let Some(id) = value.get("id").and_then(Value::as_u64) else {
                    continue;
                };
                if let Some(waiter) = dispatch.lock().await.remove(&id) {
                    let result = if value.get("type").and_then(Value::as_str) == Some("error") {
                        Err(value
                            .get("message")
                            .and_then(Value::as_str)
                            .unwrap_or("BiDi error")
                            .to_string())
                    } else {
                        Ok(value.get("result").cloned().unwrap_or(Value::Null))
                    };
                    let _ = waiter.send(result);
                }
            }
            dispatch.lock().await.clear();
        });
        let bidi = Bidi {
            out: out_tx,
            pending,
            next: Arc::new(AtomicU64::new(1)),
        };
        bidi.call_timeout("session.new", json!({"capabilities": {}}), Duration::from_secs(10))
            .await?;
        Ok(bidi)
    }

    pub async fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        self.call_timeout(method, params, Duration::from_secs(20))
            .await
    }

    pub async fn call_timeout(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, String> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (sender, receiver) = oneshot::channel();
        self.pending.lock().await.insert(id, sender);
        let message = json!({"id": id, "method": method, "params": params});
        if self.out.send(message.to_string()).is_err() {
            self.pending.lock().await.remove(&id);
            return Err("BiDi connection closed".into());
        }
        match tokio::time::timeout(timeout, receiver).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err("BiDi connection closed".into()),
            Err(_) => {
                self.pending.lock().await.remove(&id);
                Err(format!("BiDi call timed out: {method}"))
            }
        }
    }

    pub async fn evaluate(&self, context: &str, expression: &str) -> Result<Value, String> {
        let response = self
            .call(
                "script.evaluate",
                json!({
                    "expression": expression,
                    "target": {"context": context},
                    "awaitPromise": true,
                    "resultOwnership": "none",
                }),
            )
            .await?;
        if response.get("type").and_then(Value::as_str) == Some("exception") {
            let text = response
                .pointer("/exceptionDetails/text")
                .and_then(Value::as_str)
                .unwrap_or("evaluation failed");
            return Err(text.to_string());
        }
        Ok(simplify(response.get("result").unwrap_or(&Value::Null)))
    }
}

/// Convert a BiDi remote value (or local-value list) into plain JSON.
pub fn simplify(value: &Value) -> Value {
    let Some(kind) = value.get("type").and_then(Value::as_str) else {
        return value.clone();
    };
    match kind {
        "undefined" | "null" => Value::Null,
        "boolean" => value.get("value").cloned().unwrap_or(Value::Bool(false)),
        "number" | "bigint" => value.get("value").cloned().unwrap_or(Value::Null),
        "string" => value.get("value").cloned().unwrap_or(Value::Null),
        "array" => value
            .get("value")
            .and_then(Value::as_array)
            .map(|items| Value::Array(items.iter().map(simplify).collect()))
            .unwrap_or_else(|| Value::Array(Vec::new())),
        "object" | "map" => {
            let mut map = Map::new();
            if let Some(entries) = value.get("value").and_then(Value::as_array) {
                for entry in entries {
                    if let Some(pair) = entry.as_array() {
                        if let Some(key) = pair.first().and_then(Value::as_str) {
                            let item = pair.get(1).map(simplify).unwrap_or(Value::Null);
                            map.insert(key.to_string(), item);
                        }
                    }
                }
            }
            Value::Object(map)
        }
        "set" => value
            .get("value")
            .and_then(Value::as_array)
            .map(|items| Value::Array(items.iter().map(simplify).collect()))
            .unwrap_or_else(|| Value::Array(Vec::new())),
        _ => value.get("value").cloned().unwrap_or(Value::Null),
    }
}
