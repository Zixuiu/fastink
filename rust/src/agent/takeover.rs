//! Human-in-the-loop hook: the runtime suspends an escalation request, hands
//! it to an external hook (UI, operator queue, test auto-responder), and
//! resumes only when a decision is submitted for that request id.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::sync::oneshot;

use super::browser::PageState;
use crate::browser::BoxFuture;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TakeoverRequest {
    #[serde(default)]
    pub id: String,
    pub task: String,
    pub reason: String,
    pub step: usize,
    #[serde(default)]
    pub page: Option<PageState>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum HumanDecision {
    Approve {
        #[serde(default)]
        note: String,
    },
    Reject {
        reason: String,
    },
    TakeOver,
}

pub trait TakeoverHook: Send + Sync {
    /// Deliver a pending request to the human side. Returning `Err` fails the
    /// handoff without waiting for the timeout.
    fn notify<'a>(&'a self, request: &'a TakeoverRequest) -> BoxFuture<'a, Result<(), String>>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TakeoverOutcome {
    Decided(HumanDecision),
    TimedOut(String),
    HookFailed(String),
}

pub struct TakeoverBroker {
    pending: Mutex<HashMap<String, oneshot::Sender<HumanDecision>>>,
    counter: AtomicU64,
}

impl Default for TakeoverBroker {
    fn default() -> Self {
        Self::new()
    }
}

impl TakeoverBroker {
    pub fn new() -> Self {
        Self {
            pending: Mutex::new(HashMap::new()),
            counter: AtomicU64::new(0),
        }
    }

    pub fn shared() -> Arc<Self> {
        Arc::new(Self::new())
    }

    /// Register a request and get back its id plus the receiver a decision
    /// will be delivered on.
    pub fn register(
        &self,
        mut request: TakeoverRequest,
    ) -> (TakeoverRequest, oneshot::Receiver<HumanDecision>) {
        if request.id.trim().is_empty() {
            let next = self.counter.fetch_add(1, Ordering::Relaxed) + 1;
            request.id = format!("takeover-{next}");
        }
        let (sender, receiver) = oneshot::channel();
        self.pending
            .lock()
            .unwrap()
            .insert(request.id.clone(), sender);
        (request, receiver)
    }

    /// Submit a human decision for a pending request. Returns false when the
    /// id is unknown or already decided.
    pub fn resolve(&self, id: &str, decision: HumanDecision) -> bool {
        let sender = self.pending.lock().unwrap().remove(id);
        match sender {
            Some(sender) => sender.send(decision).is_ok(),
            None => false,
        }
    }

    pub fn pending(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.pending.lock().unwrap().keys().cloned().collect();
        ids.sort();
        ids
    }

    pub fn cancel(&self, id: &str) -> bool {
        self.pending.lock().unwrap().remove(id).is_some()
    }

    /// Suspend until a decision arrives, the hook fails, or the timeout
    /// elapses. A timed-out request stays pending so an operator can still
    /// resolve it by id later.
    pub async fn request(
        &self,
        hook: Option<&dyn TakeoverHook>,
        request: TakeoverRequest,
        timeout: Duration,
    ) -> TakeoverOutcome {
        let (request, receiver) = self.register(request);
        if let Some(hook) = hook {
            if let Err(error) = hook.notify(&request).await {
                self.cancel(&request.id);
                return TakeoverOutcome::HookFailed(error);
            }
        }
        match tokio::time::timeout(timeout, receiver).await {
            Ok(Ok(decision)) => TakeoverOutcome::Decided(decision),
            Ok(Err(_)) => TakeoverOutcome::TimedOut(request.id),
            Err(_) => TakeoverOutcome::TimedOut(request.id),
        }
    }
}
