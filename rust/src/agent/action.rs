//! Action engine: click / double_click / right_click / hover / fill / type /
//! press / submit / select / scroll / focus / wait / assert over a page the
//! event dispatcher drives through the engine's CDP Input domain.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::input::{EventDispatcher, Point};
use super::locator::{self, Locator};
use super::recovery::{self, ActionError, FailureKind, RecoveryPolicy, RecoveryStep};
use super::verify::{Baseline, Check, Verifier};
use super::PageDriver;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Targeted {
    pub locator: Locator,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
    #[serde(default)]
    pub verify: Option<Check>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Click(Targeted),
    DoubleClick(Targeted),
    RightClick(Targeted),
    Hover(Targeted),
    Focus(Targeted),
    Submit(Targeted),
    Fill {
        locator: Locator,
        #[serde(default)]
        value: String,
        #[serde(default)]
        timeout_ms: Option<u64>,
        #[serde(default)]
        verify: Option<Check>,
    },
    Type {
        #[serde(default)]
        locator: Option<Locator>,
        text: String,
        #[serde(default)]
        clear: bool,
        #[serde(default)]
        timeout_ms: Option<u64>,
        #[serde(default)]
        verify: Option<Check>,
    },
    Press {
        key: String,
        #[serde(default)]
        timeout_ms: Option<u64>,
        #[serde(default)]
        verify: Option<Check>,
    },
    Select {
        locator: Locator,
        value: String,
        #[serde(default)]
        timeout_ms: Option<u64>,
        #[serde(default)]
        verify: Option<Check>,
    },
    Scroll {
        #[serde(default)]
        delta_y: f64,
        #[serde(default)]
        delta_x: f64,
        #[serde(default)]
        locator: Option<Locator>,
        #[serde(default)]
        timeout_ms: Option<u64>,
        #[serde(default)]
        verify: Option<Check>,
    },
    Wait {
        #[serde(default)]
        ms: Option<u64>,
        #[serde(default)]
        locator: Option<Locator>,
        #[serde(default)]
        selector: Option<String>,
        #[serde(default)]
        timeout_ms: Option<u64>,
    },
    Assert {
        check: Check,
        #[serde(default)]
        timeout_ms: Option<u64>,
    },
}

impl Action {
    pub fn name(&self) -> &'static str {
        match self {
            Action::Click(_) => "click",
            Action::DoubleClick(_) => "double_click",
            Action::RightClick(_) => "right_click",
            Action::Hover(_) => "hover",
            Action::Focus(_) => "focus",
            Action::Submit(_) => "submit",
            Action::Fill { .. } => "fill",
            Action::Type { .. } => "type",
            Action::Press { .. } => "press",
            Action::Select { .. } => "select",
            Action::Scroll { .. } => "scroll",
            Action::Wait { .. } => "wait",
            Action::Assert { .. } => "assert",
        }
    }

    pub fn timeout_ms(&self) -> Option<u64> {
        match self {
            Action::Click(target)
            | Action::DoubleClick(target)
            | Action::RightClick(target)
            | Action::Hover(target)
            | Action::Focus(target)
            | Action::Submit(target) => target.timeout_ms,
            Action::Fill { timeout_ms, .. }
            | Action::Type { timeout_ms, .. }
            | Action::Press { timeout_ms, .. }
            | Action::Select { timeout_ms, .. }
            | Action::Scroll { timeout_ms, .. }
            | Action::Wait { timeout_ms, .. }
            | Action::Assert { timeout_ms, .. } => *timeout_ms,
        }
    }

    pub fn verify(&self) -> Option<&Check> {
        match self {
            Action::Click(target)
            | Action::DoubleClick(target)
            | Action::RightClick(target)
            | Action::Hover(target)
            | Action::Focus(target)
            | Action::Submit(target) => target.verify.as_ref(),
            Action::Fill { verify, .. }
            | Action::Type { verify, .. }
            | Action::Press { verify, .. }
            | Action::Select { verify, .. }
            | Action::Scroll { verify, .. } => verify.as_ref(),
            Action::Wait { .. } | Action::Assert { .. } => None,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ActionOutcome {
    pub action: String,
    pub attempts: u32,
    pub elapsed_ms: u64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub recovered: Vec<RecoveryStep>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ScriptReport {
    pub completed: usize,
    pub total: usize,
    pub outcomes: Vec<ActionOutcome>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Value>,
}

pub struct ActionEngine {
    driver: Arc<dyn PageDriver>,
    policy: RecoveryPolicy,
    default_timeout: Duration,
    verify_timeout: Duration,
}

impl ActionEngine {
    pub fn new(driver: Arc<dyn PageDriver>) -> ActionEngine {
        ActionEngine {
            driver,
            policy: RecoveryPolicy::default(),
            default_timeout: Duration::from_secs(5),
            verify_timeout: Duration::from_secs(3),
        }
    }

    pub fn with_policy(mut self, policy: RecoveryPolicy) -> ActionEngine {
        self.policy = policy;
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> ActionEngine {
        self.default_timeout = timeout;
        self
    }

    pub fn with_verify_timeout(mut self, timeout: Duration) -> ActionEngine {
        self.verify_timeout = timeout;
        self
    }

    pub async fn execute(&self, action: &Action) -> Result<ActionOutcome, ActionError> {
        let started = Instant::now();
        let timeout = action
            .timeout_ms()
            .map(Duration::from_millis)
            .unwrap_or(self.default_timeout);
        let deadline = Instant::now() + timeout;
        let baseline = Baseline::capture(self.driver.as_ref())
            .await
            .unwrap_or_default();
        let mut steps = Vec::new();
        let (attempts, detail) = self
            .perform(action, &baseline, deadline, &mut steps)
            .await?;
        let mut verified = None;
        if let Some(check) = action.verify() {
            let verdict =
                Verifier::wait(self.driver.as_ref(), check, &baseline, self.verify_timeout).await;
            if !verdict.passed {
                return Err(ActionError::new(
                    FailureKind::Verification,
                    format!(
                        "verification failed after {}ms: {}",
                        verdict.elapsed_ms, verdict.detail
                    ),
                )
                .with_attempts(attempts, &steps));
            }
            verified = Some(verdict.detail);
        }
        Ok(ActionOutcome {
            action: action.name().to_string(),
            attempts,
            elapsed_ms: started.elapsed().as_millis() as u64,
            recovered: steps,
            verified,
            detail,
        })
    }

    pub async fn run(&self, actions: &[Action]) -> Result<Vec<ActionOutcome>, ActionError> {
        let mut outcomes = Vec::with_capacity(actions.len());
        for action in actions {
            outcomes.push(self.execute(action).await?);
        }
        Ok(outcomes)
    }

    /// Run every step, stopping at the first failure and reporting what ran.
    pub async fn script(&self, steps: &[Action]) -> ScriptReport {
        let mut outcomes = Vec::new();
        let mut error = None;
        for step in steps {
            match self.execute(step).await {
                Ok(outcome) => outcomes.push(outcome),
                Err(failure) => {
                    error = Some(failure.to_json());
                    break;
                }
            }
        }
        ScriptReport {
            completed: outcomes.len(),
            total: steps.len(),
            outcomes,
            error,
        }
    }

    async fn perform(
        &self,
        action: &Action,
        baseline: &Baseline,
        deadline: Instant,
        steps: &mut Vec<RecoveryStep>,
    ) -> Result<(u32, Option<String>), ActionError> {
        match action {
            Action::Click(target) => {
                self.pointer(target, PointerKind::Click, deadline, steps)
                    .await
            }
            Action::DoubleClick(target) => {
                self.pointer(target, PointerKind::DoubleClick, deadline, steps)
                    .await
            }
            Action::RightClick(target) => {
                self.pointer(target, PointerKind::RightClick, deadline, steps)
                    .await
            }
            Action::Hover(target) => {
                self.pointer(target, PointerKind::Hover, deadline, steps)
                    .await
            }
            Action::Focus(target) => self.act_focus(target, deadline, steps).await,
            Action::Submit(target) => self.act_submit(target, deadline, steps).await,
            Action::Fill { locator, value, .. } => {
                self.act_fill(locator, value, deadline, steps).await
            }
            Action::Type {
                locator,
                text,
                clear,
                ..
            } => {
                self.act_type(locator.as_ref(), text, *clear, deadline, steps)
                    .await
            }
            Action::Press { key, .. } => {
                EventDispatcher::press_combo(self.driver.as_ref(), key)
                    .await
                    .map_err(|error| {
                        ActionError::new(FailureKind::Unsupported, format!("press {key}: {error}"))
                    })?;
                Ok((1, None))
            }
            Action::Select { locator, value, .. } => {
                self.act_select(locator, value, deadline, steps).await
            }
            Action::Scroll {
                delta_y,
                delta_x,
                locator,
                ..
            } => {
                self.act_scroll(locator.as_ref(), *delta_y, *delta_x, deadline, steps)
                    .await
            }
            Action::Wait {
                ms,
                locator,
                selector,
                ..
            } => {
                self.act_wait(*ms, locator.as_ref(), selector.as_deref(), deadline, steps)
                    .await
            }
            Action::Assert { check, timeout_ms } => {
                let timeout = Duration::from_millis(timeout_ms.unwrap_or(3_000));
                let verdict = Verifier::wait(self.driver.as_ref(), check, baseline, timeout).await;
                if !verdict.passed {
                    return Err(ActionError::new(
                        FailureKind::Verification,
                        format!(
                            "assertion failed after {}ms: {}",
                            verdict.elapsed_ms, verdict.detail
                        ),
                    ));
                }
                Ok((verdict.attempts, None))
            }
        }
    }

    async fn pointer(
        &self,
        target: &Targeted,
        kind: PointerKind,
        deadline: Instant,
        steps: &mut Vec<RecoveryStep>,
    ) -> Result<(u32, Option<String>), ActionError> {
        if let Locator::Point { x, y } = &target.locator {
            let point = Point::new(*x, *y);
            dispatch_pointer(self.driver.as_ref(), kind, point).await?;
            return Ok((1, None));
        }
        let (resolved, attempts) = match recovery::locate(
            self.driver.as_ref(),
            &target.locator,
            &self.policy,
            deadline,
            steps,
        )
        .await
        {
            Ok(found) => found,
            Err(error)
                if self.policy.dom_fallback
                    && kind == PointerKind::Click
                    && error.kind == FailureKind::Occluded =>
            {
                self.dom_click(&target.locator).await?;
                steps.push(RecoveryStep::new(
                    "dom_fallback",
                    format!("clicked {} in the DOM", target.locator.describe()),
                ));
                return Ok((error.attempts, Some("dom_fallback".to_string())));
            }
            Err(error) => return Err(error),
        };
        let point = resolved.point();
        match dispatch_pointer(self.driver.as_ref(), kind, point).await {
            Ok(()) => Ok((attempts, None)),
            Err(error) if self.policy.dom_fallback && kind == PointerKind::Click => {
                self.dom_click(&target.locator).await?;
                steps.push(RecoveryStep::new(
                    "dom_fallback",
                    format!("input dispatch failed ({error}); clicked in the DOM"),
                ));
                Ok((attempts, Some("dom_fallback".to_string())))
            }
            Err(error) => Err(error.with_attempts(attempts, steps)),
        }
    }

    async fn dom_click(&self, locator: &Locator) -> Result<(), ActionError> {
        let Some(expression) = locator::element_expression(locator) else {
            return Err(ActionError::new(
                FailureKind::Unsupported,
                "points have no DOM element to click",
            ));
        };
        let body = format!(
            "  const el = {expression};\n  if (!el) return false;\n  el.click();\n  return true;"
        );
        let clicked = self
            .driver
            .evaluate(&locator::wrap(&body))
            .await
            .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
        if clicked == Value::Bool(true) {
            Ok(())
        } else {
            Err(ActionError::new(
                FailureKind::Missing,
                format!("{} disappeared before the DOM click", locator.describe()),
            ))
        }
    }

    async fn act_focus(
        &self,
        target: &Targeted,
        deadline: Instant,
        steps: &mut Vec<RecoveryStep>,
    ) -> Result<(u32, Option<String>), ActionError> {
        let (_, attempts) = recovery::locate(
            self.driver.as_ref(),
            &target.locator,
            &self.policy,
            deadline,
            steps,
        )
        .await?;
        let Some(expression) = locator::element_expression(&target.locator) else {
            return Err(ActionError::new(
                FailureKind::Unsupported,
                "focus needs an element locator",
            ));
        };
        let body = format!(
            "  const el = {expression};\n  if (!el) return false;\n  if (el.focus) {{ try {{ el.focus(); }} catch (error) {{}} }}\n  return el.ownerDocument ? el.ownerDocument.activeElement === el : false;"
        );
        let focused = self
            .driver
            .evaluate(&locator::wrap(&body))
            .await
            .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
        if focused == Value::Bool(true) {
            Ok((attempts, None))
        } else {
            Err(ActionError::new(
                FailureKind::Unsupported,
                format!("{} cannot take focus", target.locator.describe()),
            )
            .with_attempts(attempts, steps))
        }
    }

    async fn act_submit(
        &self,
        target: &Targeted,
        deadline: Instant,
        steps: &mut Vec<RecoveryStep>,
    ) -> Result<(u32, Option<String>), ActionError> {
        let (_, attempts) = recovery::locate(
            self.driver.as_ref(),
            &target.locator,
            &self.policy,
            deadline,
            steps,
        )
        .await?;
        let Some(expression) = locator::element_expression(&target.locator) else {
            return Err(ActionError::new(
                FailureKind::Unsupported,
                "submit needs an element locator",
            ));
        };
        let body = format!(
            "  const el = {expression};\n  if (!el) return 'none';\n  let form = el.tagName === 'FORM' ? el : (el.form || (el.closest ? el.closest('form') : null));\n  if (form) {{\n    const button = form.querySelector('button[type=\"submit\"], input[type=\"submit\"], button:not([type])');\n    if (button && typeof form.requestSubmit === 'function') form.requestSubmit(button);\n    else if (typeof form.requestSubmit === 'function') form.requestSubmit();\n    else form.submit();\n    return 'form';\n  }}\n  if (el.tagName === 'BUTTON' || el.tagName === 'INPUT') {{ el.click(); return 'button'; }}\n  return 'none';"
        );
        let how = self
            .driver
            .evaluate(&locator::wrap(&body))
            .await
            .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
        match how.as_str() {
            Some("form") | Some("button") => {
                if self.policy.wait_navigation {
                    let grace = self
                        .policy
                        .navigation_grace
                        .min(deadline.saturating_duration_since(Instant::now()));
                    recovery::settle_navigation(self.driver.as_ref(), grace, steps).await;
                }
                Ok((attempts, how.as_str().map(String::from)))
            }
            _ if self.policy.dom_fallback => {
                EventDispatcher::press_key(
                    self.driver.as_ref(),
                    &super::input::KeySpec::parse("Enter").expect("Enter is a known key"),
                )
                .await
                .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
                steps.push(RecoveryStep::new(
                    "press_enter_fallback",
                    format!(
                        "{} has no form; pressed Enter at the focus",
                        target.locator.describe()
                    ),
                ));
                Ok((attempts, Some("press_enter".to_string())))
            }
            _ => Err(ActionError::new(
                FailureKind::Unsupported,
                format!("{} is not inside a form", target.locator.describe()),
            )
            .with_attempts(attempts, steps)),
        }
    }

    async fn act_fill(
        &self,
        locator: &Locator,
        value: &str,
        deadline: Instant,
        steps: &mut Vec<RecoveryStep>,
    ) -> Result<(u32, Option<String>), ActionError> {
        let (_, attempts) =
            recovery::locate(self.driver.as_ref(), locator, &self.policy, deadline, steps).await?;
        let Some(expression) = locator::element_expression(locator) else {
            return Err(ActionError::new(
                FailureKind::Unsupported,
                "fill needs an element locator",
            ));
        };
        let value_json = Value::String(value.to_string()).to_string();
        let body = format!(
            "  const el = {expression};\n  const value = {value_json};\n  if (!el) return {{ ok: false, why: 'missing' }};\n  if (el.focus) {{ try {{ el.focus(); }} catch (error) {{}} }}\n  const tag = String(el.tagName || '').toLowerCase();\n  if (tag === 'input' || tag === 'textarea') {{\n    const proto = tag === 'textarea' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;\n    const setter = Object.getOwnPropertyDescriptor(proto, 'value')?.set;\n    if (setter) setter.call(el, value); else el.value = value;\n  }} else if (tag === 'select') {{\n    el.value = value;\n  }} else if (el.isContentEditable) {{\n    el.innerText = value;\n  }} else {{\n    return {{ ok: false, why: 'unsupported', tag: tag }};\n  }}\n  el.dispatchEvent(new Event('input', {{ bubbles: true }}));\n  el.dispatchEvent(new Event('change', {{ bubbles: true }}));\n  const actual = el.value === undefined ? String(el.innerText || '') : String(el.value);\n  return {{ ok: actual === value, value: actual, tag: tag }};"
        );
        let result = self
            .driver
            .evaluate(&locator::wrap(&body))
            .await
            .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
        let ok = result.get("ok").and_then(Value::as_bool).unwrap_or(false);
        if ok {
            return Ok((attempts, None));
        }
        let why = result
            .get("why")
            .and_then(Value::as_str)
            .map(String::from)
            .unwrap_or_else(|| {
                format!(
                    "value is {:?}",
                    result.get("value").and_then(Value::as_str).unwrap_or("")
                )
            });
        Err(ActionError::new(
            FailureKind::Verification,
            format!("fill {} left the wrong value: {why}", locator.describe()),
        )
        .with_attempts(attempts, steps))
    }

    async fn act_type(
        &self,
        locator: Option<&Locator>,
        text: &str,
        clear: bool,
        deadline: Instant,
        steps: &mut Vec<RecoveryStep>,
    ) -> Result<(u32, Option<String>), ActionError> {
        let mut attempts = 1;
        if let Some(locator) = locator {
            let (resolved, found) =
                recovery::locate(self.driver.as_ref(), locator, &self.policy, deadline, steps)
                    .await?;
            attempts = found;
            if !resolved.focused {
                EventDispatcher::click(self.driver.as_ref(), resolved.point())
                    .await
                    .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
            }
            if clear {
                if let Some(expression) = locator::element_expression(locator) {
                    let body = format!(
                        "  const el = {expression};\n  if (!el) return false;\n  if (el.select) {{ try {{ el.select(); }} catch (error) {{}} }}\n  return true;"
                    );
                    self.driver
                        .evaluate(&locator::wrap(&body))
                        .await
                        .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
                    EventDispatcher::press_combo(self.driver.as_ref(), "Delete")
                        .await
                        .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
                }
            }
        }
        EventDispatcher::type_text(self.driver.as_ref(), text)
            .await
            .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
        Ok((attempts, None))
    }

    async fn act_select(
        &self,
        locator: &Locator,
        value: &str,
        deadline: Instant,
        steps: &mut Vec<RecoveryStep>,
    ) -> Result<(u32, Option<String>), ActionError> {
        let (_, attempts) =
            recovery::locate(self.driver.as_ref(), locator, &self.policy, deadline, steps).await?;
        let Some(expression) = locator::element_expression(locator) else {
            return Err(ActionError::new(
                FailureKind::Unsupported,
                "select needs an element locator",
            ));
        };
        let value_json = Value::String(value.to_string()).to_string();
        let body = format!(
            "  const el = {expression};\n  const wanted = {value_json};\n  if (!el) return {{ ok: false, why: 'missing' }};\n  if (String(el.tagName || '').toLowerCase() !== 'select') return {{ ok: false, why: 'not_select' }};\n  const options = Array.from(el.options || []);\n  const option = options.find(item => String(item.value) === wanted || String(item.text || '').trim() === wanted);\n  if (!option) return {{ ok: false, why: 'no_option' }};\n  const setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value')?.set;\n  if (setter) setter.call(el, option.value); else el.value = option.value;\n  el.dispatchEvent(new Event('input', {{ bubbles: true }}));\n  el.dispatchEvent(new Event('change', {{ bubbles: true }}));\n  return {{ ok: String(el.value) === String(option.value), value: String(el.value) }};"
        );
        let result = self
            .driver
            .evaluate(&locator::wrap(&body))
            .await
            .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
        if result.get("ok").and_then(Value::as_bool).unwrap_or(false) {
            return Ok((attempts, None));
        }
        let why = result
            .get("why")
            .and_then(Value::as_str)
            .unwrap_or("selection did not stick");
        Err(ActionError::new(
            FailureKind::Unsupported,
            format!("select {value:?} on {} failed: {why}", locator.describe()),
        )
        .with_attempts(attempts, steps))
    }

    async fn act_scroll(
        &self,
        locator: Option<&Locator>,
        delta_y: f64,
        delta_x: f64,
        deadline: Instant,
        steps: &mut Vec<RecoveryStep>,
    ) -> Result<(u32, Option<String>), ActionError> {
        let (point, attempts) = match locator {
            Some(locator) => {
                let (resolved, attempts) =
                    recovery::locate(self.driver.as_ref(), locator, &self.policy, deadline, steps)
                        .await?;
                (resolved.point(), attempts)
            }
            None => {
                let value = self
                    .driver
                    .evaluate(
                        "({ x: Math.floor((window.innerWidth || 0) / 2), y: Math.floor((window.innerHeight || 0) / 2) })",
                    )
                    .await
                    .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
                let x = value.get("x").and_then(Value::as_f64).unwrap_or(400.0);
                let y = value.get("y").and_then(Value::as_f64).unwrap_or(300.0);
                (Point::new(x, y), 1)
            }
        };
        let before = self.scroll_position().await?;
        EventDispatcher::wheel(self.driver.as_ref(), point, delta_y, delta_x)
            .await
            .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
        let deadline_poll = Instant::now() + Duration::from_millis(300);
        while Instant::now() < deadline_poll {
            let now = self.scroll_position().await?;
            if (now.0 - before.0).abs() > 0.5 || (now.1 - before.1).abs() > 0.5 {
                return Ok((attempts, None));
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        if self.policy.dom_fallback && (delta_x != 0.0 || delta_y != 0.0) {
            let (dx, dy) = (delta_x, delta_y);
            let body = format!("  window.scrollBy({dx}, {dy});\n  return true;");
            self.driver
                .evaluate(&locator::wrap(&body))
                .await
                .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
            steps.push(RecoveryStep::new(
                "scroll_fallback",
                format!("wheel did not move the page; scrollBy({dx}, {dy})"),
            ));
            let after = self.scroll_position().await?;
            if (after.0 - before.0).abs() > 0.5 || (after.1 - before.1).abs() > 0.5 {
                return Ok((attempts, Some("scroll_fallback".to_string())));
            }
        }
        Ok((attempts, None))
    }

    async fn scroll_position(&self) -> Result<(f64, f64), ActionError> {
        let value = self
            .driver
            .evaluate("({ x: Number(window.scrollX || 0), y: Number(window.scrollY || 0) })")
            .await
            .map_err(|error| ActionError::new(FailureKind::Transport, error))?;
        Ok((
            value.get("x").and_then(Value::as_f64).unwrap_or(0.0),
            value.get("y").and_then(Value::as_f64).unwrap_or(0.0),
        ))
    }

    async fn act_wait(
        &self,
        ms: Option<u64>,
        locator: Option<&Locator>,
        selector: Option<&str>,
        deadline: Instant,
        steps: &mut Vec<RecoveryStep>,
    ) -> Result<(u32, Option<String>), ActionError> {
        if let Some(locator) = locator {
            let (_, attempts) =
                recovery::locate(self.driver.as_ref(), locator, &self.policy, deadline, steps)
                    .await?;
            return Ok((attempts, None));
        }
        if let Some(selector) = selector {
            let locator = Locator::Selector(selector.to_string());
            let (_, attempts) = recovery::locate(
                self.driver.as_ref(),
                &locator,
                &self.policy,
                deadline,
                steps,
            )
            .await?;
            return Ok((attempts, None));
        }
        if let Some(ms) = ms {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            return Ok((1, None));
        }
        Err(ActionError::new(
            FailureKind::Unsupported,
            "wait needs ms, locator or selector",
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PointerKind {
    Click,
    DoubleClick,
    RightClick,
    Hover,
}

async fn dispatch_pointer(
    driver: &dyn PageDriver,
    kind: PointerKind,
    point: Point,
) -> Result<(), ActionError> {
    let outcome = match kind {
        PointerKind::Click => EventDispatcher::click(driver, point).await,
        PointerKind::DoubleClick => EventDispatcher::double_click(driver, point).await,
        PointerKind::RightClick => EventDispatcher::right_click(driver, point).await,
        PointerKind::Hover => EventDispatcher::hover(driver, point).await,
    };
    outcome.map_err(|error| ActionError::new(FailureKind::Transport, error))
}
