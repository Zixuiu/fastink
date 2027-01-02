//! JavaScript dialog handling for live page sessions. The engine's V8 runtime
//! has no modal dialog UI (`confirm` returns false, `prompt` null), so the
//! page-level shim installed before any page script runs records every
//! alert/confirm/prompt call and answers it with the session's policy
//! (auto-accept by default). Every page action returns the dialogs it saw in
//! `data.dialogs`, and `POST /page/dialog` inspects or answers the latest one.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::Mutex;

use super::page::Page;
use crate::control::{ActionResult, DialogAction, DialogRequest};

const MAX_HISTORY: usize = 50;

pub const DIALOG_SHIM: &str = r#"(() => {
  if (window.__fastinkDialogs && window.__fastinkDialogs.__shim) return;
  const state = { __shim: true, dialogs: [], autoAccept: true, accept: true, promptText: '' };
  Object.defineProperty(window, '__fastinkDialogs', { value: state, configurable: true });
  const record = (type, message, defaultValue) => {
    const accepted = state.autoAccept ? true : !!state.accept;
    state.dialogs.push({
      type: type,
      message: String(message === undefined || message === null ? '' : message),
      default_prompt: defaultValue === undefined ? null : String(defaultValue),
      accepted: accepted,
      handled: state.autoAccept ? 'auto_accept' : 'policy',
      url: String(location.href || '')
    });
    if (state.dialogs.length > 50) state.dialogs.shift();
    return accepted;
  };
  window.alert = function (message) { record('alert', message, null); };
  window.confirm = function (message) { return record('confirm', message, null); };
  window.prompt = function (message, defaultValue) {
    const accepted = record('prompt', message, defaultValue);
    if (!accepted) return null;
    if (state.promptText) return state.promptText;
    return defaultValue === undefined ? '' : String(defaultValue);
  };
})();"#;

const DRAIN_JS: &str = r#"(() => {
  const state = window.__fastinkDialogs;
  if (!state || !Array.isArray(state.dialogs)) return '[]';
  const out = state.dialogs.splice(0, state.dialogs.length);
  return JSON.stringify(out);
})()"#;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DialogPolicy {
    pub auto_accept: bool,
    pub accept: bool,
    pub prompt_text: String,
}

impl Default for DialogPolicy {
    fn default() -> Self {
        let auto_accept = std::env::var("FASTINK_DIALOG_AUTO_ACCEPT")
            .map(|value| {
                !matches!(
                    value.trim().to_ascii_lowercase().as_str(),
                    "0" | "false" | "off" | "no"
                )
            })
            .unwrap_or(true);
        Self {
            auto_accept,
            accept: true,
            prompt_text: String::new(),
        }
    }
}

impl DialogPolicy {
    fn script(&self) -> String {
        format!(
            "(() => {{ const s = window.__fastinkDialogs; if (!s) return; s.autoAccept = {}; s.accept = {}; s.promptText = {}; }})()",
            self.auto_accept,
            self.accept,
            Value::String(self.prompt_text.clone())
        )
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DialogRecord {
    pub seq: u64,
    #[serde(rename = "type")]
    pub kind: String,
    pub message: String,
    pub default_prompt: Option<String>,
    pub accepted: bool,
    pub handled: String,
    pub url: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct RawDialog {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    default_prompt: Option<String>,
    #[serde(default)]
    accepted: bool,
    #[serde(default)]
    handled: String,
    #[serde(default)]
    url: String,
}

pub struct DialogTracker {
    pub policy: DialogPolicy,
    pub history: Vec<DialogRecord>,
    next_seq: u64,
    applied: Option<DialogPolicy>,
}

impl Default for DialogTracker {
    fn default() -> Self {
        Self {
            policy: DialogPolicy::default(),
            history: Vec::new(),
            next_seq: 1,
            applied: None,
        }
    }
}

impl DialogTracker {
    fn ingest(&mut self, raw: Vec<RawDialog>) -> Vec<DialogRecord> {
        let mut fresh = Vec::new();
        for entry in raw {
            let record = DialogRecord {
                seq: self.next_seq,
                kind: entry.kind,
                message: entry.message,
                default_prompt: entry.default_prompt,
                accepted: entry.accepted,
                handled: entry.handled,
                url: entry.url,
            };
            self.next_seq += 1;
            self.history.push(record.clone());
            fresh.push(record);
        }
        if self.history.len() > MAX_HISTORY {
            let drop = self.history.len() - MAX_HISTORY;
            self.history.drain(0..drop);
        }
        fresh
    }

    pub fn last(&self) -> Option<&DialogRecord> {
        self.history.last()
    }
}

async fn collect(page: &Page) -> Vec<RawDialog> {
    let Ok(Ok(value)) = tokio::time::timeout(
        std::time::Duration::from_millis(300),
        page.evaluate(DRAIN_JS),
    )
    .await
    else {
        return Vec::new();
    };
    let Some(text) = value.as_str() else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<RawDialog>>(text).unwrap_or_default()
}

/// Push the tracker's policy into the page (current document and every later
/// document via a preload script) when it differs from the last applied one.
pub async fn apply_policy(page: &Page, tracker: &Mutex<DialogTracker>) {
    let script = {
        let mut guard = tracker.lock().await;
        if guard.applied.as_ref() == Some(&guard.policy) {
            return;
        }
        guard.applied = Some(guard.policy.clone());
        guard.policy.script()
    };
    let _ = page.add_init_script(&script).await;
    let _ = page.evaluate(&script).await;
}

/// Collect dialogs raised during the last action and attach them to its
/// result (`data.dialogs`) so callers see the popups inline.
pub async fn after_action(page: &Page, tracker: &Mutex<DialogTracker>, outcome: &mut ActionResult) {
    let raw = collect(page).await;
    let fresh = {
        let mut guard = tracker.lock().await;
        guard.ingest(raw)
    };
    apply_policy(page, tracker).await;
    if fresh.is_empty() {
        return;
    }
    let value = serde_json::to_value(&fresh).unwrap_or(Value::Null);
    if let Some(map) = outcome.data.as_object_mut() {
        map.insert("dialogs".into(), value);
    } else {
        outcome.data = json!({ "dialogs": value });
    }
}

/// `POST /page/dialog`: answer the most recent dialog (accept/dismiss) and set
/// the verdict for the next ones, or list what was recorded (read-only).
pub async fn dialog(
    page: &Page,
    session: &str,
    tracker: &Mutex<DialogTracker>,
    request: &DialogRequest,
) -> ActionResult {
    let action_name = "dialog";
    let raw = collect(page).await;
    let (data, need_apply) = {
        let mut guard = tracker.lock().await;
        let fresh = guard.ingest(raw);
        if let Some(auto_accept) = request.auto_accept {
            guard.policy.auto_accept = auto_accept;
        }
        if let Some(prompt_text) = &request.prompt_text {
            guard.policy.prompt_text = prompt_text.clone();
        }
        let verdict = match request.action.unwrap_or(DialogAction::List) {
            DialogAction::Accept => Some(true),
            DialogAction::Dismiss => Some(false),
            DialogAction::List => None,
        };
        if let Some(accept) = verdict {
            guard.policy.accept = accept;
            if let Some(last) = guard.history.last_mut() {
                last.accepted = accept;
                last.handled = "manual".into();
            }
        }
        let need_apply = guard.applied.as_ref() != Some(&guard.policy);
        let data = json!({
            "action": match request.action.unwrap_or(DialogAction::List) {
                DialogAction::Accept => "accept",
                DialogAction::Dismiss => "dismiss",
                DialogAction::List => "list",
            },
            "last_dialog": guard.last(),
            "dialogs": guard.history,
            "seen": fresh,
            "policy": guard.policy,
        });
        (data, need_apply)
    };
    if need_apply {
        apply_policy(page, tracker).await;
    }
    ActionResult::success(action_name)
        .with_session(session)
        .with_data(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracker_keeps_history_and_last_dialog() {
        let mut tracker = DialogTracker {
            policy: DialogPolicy {
                auto_accept: true,
                accept: true,
                prompt_text: String::new(),
            },
            history: Vec::new(),
            next_seq: 1,
            applied: None,
        };
        let fresh = tracker.ingest(vec![
            RawDialog {
                kind: "alert".into(),
                message: "one".into(),
                default_prompt: None,
                accepted: true,
                handled: "auto_accept".into(),
                url: "http://a/".into(),
            },
            RawDialog {
                kind: "confirm".into(),
                message: "two".into(),
                default_prompt: None,
                accepted: true,
                handled: "auto_accept".into(),
                url: "http://a/".into(),
            },
        ]);
        assert_eq!(fresh.len(), 2);
        assert_eq!(fresh[0].seq, 1);
        assert_eq!(fresh[1].seq, 2);
        assert_eq!(tracker.last().unwrap().kind, "confirm");
        assert_eq!(tracker.history.len(), 2);
    }

    #[test]
    fn policy_script_sets_flag_values() {
        let policy = DialogPolicy {
            auto_accept: false,
            accept: false,
            prompt_text: "why".into(),
        };
        let script = policy.script();
        assert!(script.contains("s.autoAccept = false"), "{script}");
        assert!(script.contains("s.accept = false"), "{script}");
        assert!(script.contains("\"why\""), "{script}");
    }
}
