use std::path::PathBuf;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;

use serde_json::{json, Value};

use super::action::{Action, ActionEngine};
use super::input::{EventDispatcher, KeySpec, Point};
use super::locator::{self, Locator};
use super::recovery::{self, FailureKind, RecoveryPolicy};
use super::verify::{Baseline, Check, Verifier};
use super::PageDriver;
use crate::browser::BoxFuture;

// ---------------------------------------------------------------- mock page

#[derive(Clone)]
struct MockElement {
    selector: String,
    found: bool,
    visible: bool,
    occluded: bool,
    enabled: bool,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    tag: String,
    text: String,
    value: Option<String>,
    checked: Option<bool>,
    focused: bool,
}

impl MockElement {
    fn new(selector: &str) -> MockElement {
        MockElement {
            selector: selector.to_string(),
            found: true,
            visible: true,
            occluded: false,
            enabled: true,
            x: 100.0,
            y: 50.0,
            width: 40.0,
            height: 20.0,
            tag: "button".to_string(),
            text: String::new(),
            value: None,
            checked: None,
            focused: false,
        }
    }

    fn at(mut self, x: f64, y: f64, width: f64, height: f64) -> MockElement {
        self.x = x;
        self.y = y;
        self.width = width;
        self.height = height;
        self
    }

    fn text(mut self, text: &str) -> MockElement {
        self.text = text.to_string();
        self
    }

    fn tag(mut self, tag: &str) -> MockElement {
        self.tag = tag.to_string();
        self
    }

    fn occluded(mut self) -> MockElement {
        self.occluded = true;
        self
    }

    fn hidden(mut self) -> MockElement {
        self.visible = false;
        self
    }

    fn disabled(mut self) -> MockElement {
        self.enabled = false;
        self
    }

    fn value(mut self, value: &str) -> MockElement {
        self.value = Some(value.to_string());
        self
    }

    fn checked(mut self, checked: bool) -> MockElement {
        self.checked = Some(checked);
        self
    }

    fn focused(mut self) -> MockElement {
        self.focused = true;
        self
    }

    fn to_value(&self) -> Value {
        if !self.found {
            return json!({"found": false});
        }
        json!({
            "found": true,
            "visible": self.visible,
            "enabled": self.enabled,
            "occluded": self.occluded,
            "in_viewport": self.visible,
            "x": self.x + self.width / 2.0,
            "y": self.y + self.height / 2.0,
            "width": self.width,
            "height": self.height,
            "tag": self.tag,
            "text": self.text,
            "value": self.value,
            "checked": self.checked,
            "focused": self.focused,
        })
    }
}

struct MockInner {
    url: String,
    title: String,
    scroll_x: f64,
    scroll_y: f64,
    dom_hash: String,
    elements: Vec<MockElement>,
    /// Resolve calls that still fail before every element becomes present.
    missing_polls: usize,
    /// Ready-state polls that still answer "loading".
    loading_polls: usize,
    /// Wheel events move the scroll position.
    wheel_scrolls: bool,
    /// Scripted polls before an occluded element clears itself.
    occluded_polls: usize,
    /// Whether scrollIntoView also removes an occluding overlay.
    scroll_clears_occlusion: bool,
    dom_clicks: Vec<String>,
    scroll_into_view_calls: usize,
    options: Vec<String>,
}

pub struct MockPage {
    inner: StdMutex<MockInner>,
    calls: StdMutex<Vec<(String, Value)>>,
    fail_input: StdMutex<bool>,
}

impl MockPage {
    fn new() -> Arc<MockPage> {
        Arc::new(MockPage {
            inner: StdMutex::new(MockInner {
                url: "https://example.test/page".to_string(),
                title: "mock".to_string(),
                scroll_x: 0.0,
                scroll_y: 0.0,
                dom_hash: "1:100".to_string(),
                elements: Vec::new(),
                missing_polls: 0,
                loading_polls: 0,
                wheel_scrolls: true,
                occluded_polls: 0,
                scroll_clears_occlusion: true,
                dom_clicks: Vec::new(),
                scroll_into_view_calls: 0,
                options: vec!["a".to_string(), "b".to_string()],
            }),
            calls: StdMutex::new(Vec::new()),
            fail_input: StdMutex::new(false),
        })
    }

    fn add(self: &Arc<Self>, element: MockElement) -> Arc<MockPage> {
        self.inner.lock().unwrap().elements.push(element);
        Arc::clone(self)
    }

    fn input_calls(&self) -> Vec<(String, Value)> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|(method, _)| method.starts_with("Input."))
            .cloned()
            .collect()
    }

    fn dom_clicks(&self) -> Vec<String> {
        self.inner.lock().unwrap().dom_clicks.clone()
    }

    fn scroll_into_view_calls(&self) -> usize {
        self.inner.lock().unwrap().scroll_into_view_calls
    }
}

fn selector_in(expression: &str) -> Option<String> {
    let marker = "document.querySelector(";
    let start = expression.find(marker)? + marker.len();
    let rest = &expression[start..];
    let end = rest.find(')')?;
    serde_json::from_str(rest[..end].trim()).ok()
}

fn json_literal_after(expression: &str, marker: &str) -> Option<String> {
    let start = expression.find(marker)? + marker.len();
    let rest = &expression[start..];
    let end = rest.find(';')?;
    serde_json::from_str(rest[..end].trim()).ok()
}

impl MockPage {
    fn evaluate_expression(&self, expression: &str) -> Result<Value, String> {
        let mut inner = self.inner.lock().unwrap();
        if expression == "document.readyState" {
            if inner.loading_polls > 0 {
                inner.loading_polls -= 1;
                return Ok(json!("loading"));
            }
            return Ok(json!("complete"));
        }
        if expression.contains("dom_hash") {
            return Ok(json!({
                "url": inner.url,
                "title": inner.title,
                "scroll_x": inner.scroll_x,
                "scroll_y": inner.scroll_y,
                "dom_hash": inner.dom_hash,
            }));
        }
        if expression.contains("Number(window.scrollX") {
            return Ok(json!({"x": inner.scroll_x, "y": inner.scroll_y}));
        }
        if expression.contains("Math.floor((window.innerWidth") {
            return Ok(json!({"x": 400.0, "y": 300.0}));
        }
        if expression.contains("return __fd_describe(") {
            if inner.missing_polls > 0 {
                inner.missing_polls -= 1;
                return Ok(json!({"found": false}));
            }
            let selector = selector_in(expression).ok_or("mock: no selector in describe")?;
            let value = inner
                .elements
                .iter()
                .find(|element| element.selector == selector)
                .map(|element| element.to_value())
                .unwrap_or_else(|| json!({"found": false}));
            return Ok(value);
        }
        if expression.contains("scrollIntoView") {
            let selector = selector_in(expression).ok_or("mock: no selector in scroll")?;
            inner.scroll_into_view_calls += 1;
            let clears = inner.scroll_clears_occlusion;
            if let Some(element) = inner.elements.iter_mut().find(|e| e.selector == selector) {
                if clears {
                    element.occluded = false;
                }
                element.visible = true;
                return Ok(json!(true));
            }
            return Ok(json!(false));
        }
        if expression.contains("HTMLTextAreaElement") {
            let selector = selector_in(expression).ok_or("mock: no selector in fill")?;
            let value =
                json_literal_after(expression, "const value = ").ok_or("mock: no value in fill")?;
            if let Some(element) = inner.elements.iter_mut().find(|e| e.selector == selector) {
                element.value = Some(value.clone());
                return Ok(json!({"ok": true, "value": value}));
            }
            return Ok(json!({"ok": false, "why": "missing"}));
        }
        if expression.contains("not_select") {
            let selector = selector_in(expression).ok_or("mock: no selector in select")?;
            let wanted = json_literal_after(expression, "const wanted = ")
                .ok_or("mock: no wanted in select")?;
            if !inner.options.contains(&wanted) {
                return Ok(json!({"ok": false, "why": "no_option"}));
            }
            if let Some(element) = inner.elements.iter_mut().find(|e| e.selector == selector) {
                element.value = Some(wanted.clone());
                return Ok(json!({"ok": true, "value": wanted}));
            }
            return Ok(json!({"ok": false, "why": "missing"}));
        }
        if expression.contains("try { el.focus(); }") {
            if inner.occluded_polls > 0 {
                inner.occluded_polls -= 1;
                if inner.occluded_polls == 0 {
                    for element in inner.elements.iter_mut() {
                        element.occluded = false;
                    }
                }
            }
            let selector = selector_in(expression).ok_or("mock: no selector in focus")?;
            for element in inner.elements.iter_mut() {
                element.focused = element.selector == selector;
            }
            return Ok(json!(true));
        }
        if expression.contains("el.click()") {
            let selector = selector_in(expression).ok_or("mock: no selector in dom click")?;
            inner.dom_clicks.push(selector);
            return Ok(json!(true));
        }
        if expression.contains("window.scrollBy") {
            let marker = "window.scrollBy(";
            let start = expression.find(marker).unwrap() + marker.len();
            let end = expression[start..].find(')').unwrap() + start;
            let parts: Vec<f64> = expression[start..end]
                .split(',')
                .filter_map(|part| part.trim().parse().ok())
                .collect();
            if parts.len() == 2 {
                inner.scroll_x += parts[0];
                inner.scroll_y += parts[1];
            }
            return Ok(json!(true));
        }
        Err(format!(
            "mock: unhandled expression {}",
            &expression[..expression.len().min(80)]
        ))
    }
}

impl PageDriver for MockPage {
    fn evaluate<'a>(&'a self, expression: &'a str) -> BoxFuture<'a, Result<Value, String>> {
        Box::pin(async move { self.evaluate_expression(expression) })
    }

    fn input<'a>(&'a self, method: &'a str, params: Value) -> BoxFuture<'a, Result<Value, String>> {
        Box::pin(async move {
            if *self.fail_input.lock().unwrap() {
                return Err("mock: input channel closed".to_string());
            }
            let scroll = if method == "Input.dispatchMouseEvent"
                && params.get("type").and_then(Value::as_str) == Some("mouseWheel")
            {
                Some((
                    params.get("deltaX").and_then(Value::as_f64).unwrap_or(0.0),
                    params.get("deltaY").and_then(Value::as_f64).unwrap_or(0.0),
                ))
            } else {
                None
            };
            self.calls
                .lock()
                .unwrap()
                .push((method.to_string(), params));
            if let Some((dx, dy)) = scroll {
                let mut inner = self.inner.lock().unwrap();
                if inner.wheel_scrolls {
                    inner.scroll_x += dx;
                    inner.scroll_y += dy;
                }
            }
            Ok(json!({}))
        })
    }
}

fn check(value: Value) -> Check {
    serde_json::from_value(value).expect("valid check")
}

fn actions(value: Value) -> Vec<Action> {
    serde_json::from_value(value).expect("valid actions")
}

// ------------------------------------------------------------ event dispatcher

#[tokio::test]
async fn click_dispatches_move_press_release_sequences() {
    let page = MockPage::new();
    EventDispatcher::click(page.as_ref(), Point::new(10.0, 20.0))
        .await
        .unwrap();
    let calls = page.input_calls();
    assert_eq!(calls.len(), 3);
    let types: Vec<&str> = calls
        .iter()
        .map(|(_, params)| params["type"].as_str().unwrap())
        .collect();
    assert_eq!(types, ["mouseMoved", "mousePressed", "mouseReleased"]);
    assert_eq!(calls[1].1["button"], "left");
    assert_eq!(calls[1].1["buttons"], 1);
    assert_eq!(calls[1].1["clickCount"], 1);
    assert_eq!(calls[2].1["buttons"], 0);
    assert_eq!(calls[0].1["x"], 10.0);
    assert_eq!(calls[0].1["y"], 20.0);
}

#[tokio::test]
async fn double_click_uses_click_count_one_then_two() {
    let page = MockPage::new();
    EventDispatcher::double_click(page.as_ref(), Point::new(5.0, 5.0))
        .await
        .unwrap();
    let calls = page.input_calls();
    assert_eq!(calls.len(), 5);
    assert_eq!(calls[2].1["clickCount"], 1);
    assert_eq!(calls[3].1["clickCount"], 2);
    assert_eq!(calls[4].1["clickCount"], 2);
}

#[tokio::test]
async fn right_click_presses_the_right_button() {
    let page = MockPage::new();
    EventDispatcher::right_click(page.as_ref(), Point::new(1.0, 2.0))
        .await
        .unwrap();
    let calls = page.input_calls();
    let pressed = &calls[1].1;
    assert_eq!(pressed["button"], "right");
    assert_eq!(pressed["buttons"], 2);
}

#[tokio::test]
async fn wheel_dispatches_mouse_wheel_deltas() {
    let page = MockPage::new();
    EventDispatcher::wheel(page.as_ref(), Point::new(3.0, 4.0), 600.0, -12.0)
        .await
        .unwrap();
    let calls = page.input_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].1["type"], "mouseWheel");
    assert_eq!(calls[0].1["deltaY"], 600.0);
    assert_eq!(calls[0].1["deltaX"], -12.0);
}

#[test]
fn key_spec_parses_names_and_combos() {
    let enter = KeySpec::parse("Enter").unwrap();
    assert_eq!(enter.key, "Enter");
    assert_eq!(enter.code, "Enter");
    assert_eq!(enter.windows_virtual_key_code, 13);
    assert_eq!(enter.text.as_deref(), Some("\r"));

    let arrow = KeySpec::parse("ArrowDown").unwrap();
    assert_eq!(arrow.windows_virtual_key_code, 40);
    assert!(arrow.text.is_none());

    let letter = KeySpec::parse("a").unwrap();
    assert_eq!(letter.key, "a");
    assert_eq!(letter.code, "KeyA");
    assert_eq!(letter.text.as_deref(), Some("a"));

    let (key, modifiers) = KeySpec::parse_combo("Control+Shift+a").unwrap();
    assert_eq!(key.key, "a");
    assert_eq!(
        modifiers,
        super::input::MODIFIER_CONTROL | super::input::MODIFIER_SHIFT
    );
    assert!(KeySpec::parse_combo("Bogus+a").is_none());
    assert!(KeySpec::parse("NotAKey").is_none());
    assert!(KeySpec::parse("F13").is_none());
}

#[tokio::test]
async fn press_combo_sends_modifiers_and_key_pair() {
    let page = MockPage::new();
    EventDispatcher::press_combo(page.as_ref(), "Control+a")
        .await
        .unwrap();
    let calls = page.input_calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].0, "Input.dispatchKeyEvent");
    assert_eq!(calls[0].1["type"], "keyDown");
    assert_eq!(calls[0].1["key"], "a");
    assert_eq!(calls[0].1["modifiers"], super::input::MODIFIER_CONTROL);
    assert_eq!(calls[1].1["type"], "keyUp");
}

#[tokio::test]
async fn type_text_sends_one_key_pair_per_character() {
    let page = MockPage::new();
    EventDispatcher::type_text(page.as_ref(), "hi!")
        .await
        .unwrap();
    let calls = page.input_calls();
    assert_eq!(calls.len(), 6);
    assert_eq!(calls[0].1["text"], "h");
    assert_eq!(calls[2].1["text"], "i");
    assert_eq!(calls[4].1["text"], "!");
    assert_eq!(calls[5].1["type"], "keyUp");
}

#[tokio::test]
async fn insert_text_uses_the_cdp_text_channel() {
    let page = MockPage::new();
    EventDispatcher::insert_text(page.as_ref(), "hello")
        .await
        .unwrap();
    let calls = page.input_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "Input.insertText");
    assert_eq!(calls[0].1["text"], "hello");
}

// ------------------------------------------------------------------- locator

#[test]
fn locator_deserializes_all_three_routes() {
    let selector: Locator = serde_json::from_value(json!("#app")).unwrap();
    assert_eq!(selector, Locator::Selector("#app".into()));
    let reference: Locator = serde_json::from_value(json!({"ref": "e2"})).unwrap();
    assert_eq!(reference, Locator::Ref("e2".into()));
    let prefixed: Locator = serde_json::from_value(json!("ref:e3")).unwrap();
    assert_eq!(prefixed, Locator::Ref("e3".into()));
    let point: Locator = serde_json::from_value(json!({"x": 10, "y": 20})).unwrap();
    assert_eq!(point, Locator::Point { x: 10.0, y: 20.0 });
    assert!(serde_json::from_value::<Locator>(json!({"nope": 1})).is_err());
}

#[test]
fn ref_locator_looks_up_the_stamped_ref_token() {
    let expression = locator::element_expression(&Locator::Ref("e2".into())).unwrap();
    assert_eq!(expression, "__fd_ref(\"e2\")");
    assert!(locator::element_expression(&Locator::Ref("x".into())).is_none());
    assert!(locator::resolve_script(&Locator::Ref("e2".into())).contains("'removed'"));
}

#[tokio::test]
async fn resolve_reads_element_state() {
    let page = MockPage::new();
    page.add(
        MockElement::new("#go")
            .at(10.0, 20.0, 30.0, 40.0)
            .text("Go"),
    );
    let resolved = locator::resolve(page.as_ref(), &Locator::Selector("#go".into()))
        .await
        .unwrap();
    assert!(resolved.found);
    assert!(resolved.visible);
    assert!(resolved.enabled);
    assert!(!resolved.occluded);
    assert_eq!(resolved.x, 25.0);
    assert_eq!(resolved.y, 40.0);
    assert_eq!(resolved.text, "Go");
}

// ------------------------------------------------------------------ verifier

#[tokio::test]
async fn verifier_checks_text_value_state_and_url() {
    let page = MockPage::new();
    page.add(
        MockElement::new("#out")
            .text("clicked")
            .value("hello")
            .checked(true)
            .focused(),
    );
    let baseline = Baseline::capture(page.as_ref()).await.unwrap();
    let passing = check(json!({
        "selector": "#out",
        "text": "click",
        "text_equals": "clicked",
        "value": "hello",
        "checked": true,
        "focused": true,
        "visible": true,
        "enabled": true,
        "url_contains": "example.test",
        "url_equals": "https://example.test/page",
        "title_contains": "mock",
        "dom_changed": false,
        "scroll_changed": false,
    }));
    let verdict = Verifier::wait(
        page.as_ref(),
        &passing,
        &baseline,
        Duration::from_millis(50),
    )
    .await;
    assert!(verdict.passed, "{}", verdict.detail);

    let failing = check(json!({"selector": "#out", "text_equals": "nope"}));
    let verdict = Verifier::wait(
        page.as_ref(),
        &failing,
        &baseline,
        Duration::from_millis(80),
    )
    .await;
    assert!(!verdict.passed);
    assert!(verdict.detail.contains("does not contain") || verdict.detail.contains("is not"));
    assert!(verdict.attempts >= 2);
}

#[tokio::test]
async fn verifier_polls_until_the_dom_changes() {
    let page = MockPage::new();
    page.inner.lock().unwrap().dom_hash = "1:100".to_string();
    let baseline = Baseline::capture(page.as_ref()).await.unwrap();
    let polled = Arc::clone(&page);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(80)).await;
        polled.inner.lock().unwrap().dom_hash = "2:140".to_string();
    });
    let expect = check(json!({"dom_changed": true, "timeout_ms": 1500}));
    let verdict = Verifier::wait(page.as_ref(), &expect, &baseline, Duration::from_secs(1)).await;
    assert!(verdict.passed, "{}", verdict.detail);
    assert!(verdict.attempts > 1);
}

#[tokio::test]
async fn verifier_reports_scroll_and_hidden_checks() {
    let page = MockPage::new();
    page.add(MockElement::new("#ghost").hidden());
    let baseline = Baseline::capture(page.as_ref()).await.unwrap();
    page.inner.lock().unwrap().scroll_y = 420.0;
    let expect = check(
        json!({"scroll_changed": true, "hidden": "#ghost", "visible": false, "selector": "#ghost"}),
    );
    let verdict =
        Verifier::wait(page.as_ref(), &expect, &baseline, Duration::from_millis(50)).await;
    assert!(verdict.passed, "{}", verdict.detail);

    page.add(MockElement::new("#shown"));
    let failing = check(json!({"selector": "#shown", "visible": false}));
    let verdict = Verifier::wait(
        page.as_ref(),
        &failing,
        &baseline,
        Duration::from_millis(50),
    )
    .await;
    assert!(!verdict.passed);
}

// ------------------------------------------------------------------ recovery

#[tokio::test]
async fn recovery_waits_for_a_late_element() {
    let page = MockPage::new();
    page.add(MockElement::new("#late"));
    page.inner.lock().unwrap().missing_polls = 3;
    let locator = Locator::Selector("#late".into());
    let policy = RecoveryPolicy {
        retry_delay: Duration::from_millis(10),
        ..RecoveryPolicy::default()
    };
    let mut steps = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let (resolved, attempts) =
        recovery::locate(page.as_ref(), &locator, &policy, deadline, &mut steps)
            .await
            .unwrap();
    assert!(resolved.found);
    assert_eq!(attempts, 4);
}

#[tokio::test]
async fn recovery_scrolls_an_occluded_element_into_view() {
    let page = MockPage::new();
    page.add(MockElement::new("#covered").occluded());
    let locator = Locator::Selector("#covered".into());
    let mut steps = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let (resolved, _) = recovery::locate(
        page.as_ref(),
        &locator,
        &RecoveryPolicy::default(),
        deadline,
        &mut steps,
    )
    .await
    .unwrap();
    assert!(!resolved.occluded);
    assert_eq!(page.scroll_into_view_calls(), 1);
    assert!(steps.iter().any(|step| step.strategy == "scroll_into_view"));
}

#[tokio::test]
async fn recovery_fails_missing_elements_with_a_timeout_kind() {
    let page = MockPage::new();
    let locator = Locator::Selector("#never".into());
    let policy = RecoveryPolicy {
        retry_delay: Duration::from_millis(10),
        ..RecoveryPolicy::default()
    };
    let deadline = std::time::Instant::now() + Duration::from_millis(60);
    let mut steps = Vec::new();
    let error = recovery::locate(page.as_ref(), &locator, &policy, deadline, &mut steps)
        .await
        .unwrap_err();
    assert_eq!(error.kind, FailureKind::Missing);
    assert!(error.message.contains("#never"));
}

#[tokio::test]
async fn recovery_waits_out_an_in_flight_navigation() {
    let page = MockPage::new();
    page.inner.lock().unwrap().loading_polls = 2;
    let mut steps = Vec::new();
    let settled =
        recovery::settle_navigation(page.as_ref(), Duration::from_secs(1), &mut steps).await;
    assert!(settled);
    assert!(steps.iter().any(|step| step.strategy == "wait_navigation"));
}

// -------------------------------------------------------------- action engine

#[tokio::test]
async fn action_click_uses_cdp_input_and_verifies_the_change() {
    let page = MockPage::new();
    page.add(MockElement::new("#go").at(50.0, 60.0, 20.0, 10.0));
    page.add(MockElement::new("#out").text("before"));
    let engine = ActionEngine::new(page.clone());
    let steps = actions(json!([
        {"action": "click", "locator": "#go"},
        {"action": "assert", "check": {"selector": "#out", "text": "before"}},
    ]));
    let outcomes = engine.run(&steps).await.unwrap();
    assert_eq!(outcomes.len(), 2);
    assert_eq!(outcomes[0].action, "click");
    let calls = page.input_calls();
    assert_eq!(calls.len(), 3);
    assert_eq!(calls[0].1["x"], 60.0);
    assert_eq!(calls[0].1["y"], 65.0);
}

#[tokio::test]
async fn action_click_falls_back_to_dom_when_the_target_stays_occluded() {
    let page = MockPage::new();
    page.add(MockElement::new("#covered").occluded());
    page.inner.lock().unwrap().scroll_clears_occlusion = false;
    let engine = ActionEngine::new(page.clone()).with_policy(RecoveryPolicy {
        max_attempts: 1,
        retry_delay: Duration::from_millis(5),
        ..RecoveryPolicy::default()
    });
    let steps = actions(json!([{"action": "click", "locator": "#covered"}]));
    let outcomes = engine.run(&steps).await.unwrap();
    assert_eq!(outcomes[0].detail.as_deref(), Some("dom_fallback"));
    assert_eq!(page.dom_clicks(), vec!["#covered".to_string()]);
}

#[tokio::test]
async fn action_click_with_point_skips_element_lookup() {
    let page = MockPage::new();
    let engine = ActionEngine::new(page.clone());
    let steps = actions(json!([{"action": "click", "locator": {"x": 33, "y": 44}}]));
    engine.run(&steps).await.unwrap();
    let calls = page.input_calls();
    assert_eq!(calls.len(), 3);
    assert_eq!(calls[0].1["x"], 33.0);
}

#[tokio::test]
async fn action_double_and_right_click_and_hover_dispatch_cdp_input() {
    let page = MockPage::new();
    page.add(MockElement::new("#go"));
    let engine = ActionEngine::new(page.clone());
    let steps = actions(json!([
        {"action": "double_click", "locator": "#go"},
        {"action": "right_click", "locator": "#go"},
        {"action": "hover", "locator": "#go"},
    ]));
    engine.run(&steps).await.unwrap();
    let calls = page.input_calls();
    assert_eq!(calls.len(), 5 + 3 + 1);
    let right_press = calls
        .iter()
        .find(|(_, params)| params["button"] == "right" && params["type"] == "mousePressed")
        .expect("right press dispatched");
    assert_eq!(right_press.1["buttons"], 2);
}

#[tokio::test]
async fn action_fill_writes_the_value_and_verifies_it() {
    let page = MockPage::new();
    page.add(MockElement::new("#q").tag("input"));
    let engine = ActionEngine::new(page.clone());
    let steps = actions(json!([
        {"action": "fill", "locator": "#q", "value": "hello world", "verify": {"selector": "#q", "value": "hello world"}}
    ]));
    let outcomes = engine.run(&steps).await.unwrap();
    assert!(outcomes[0].verified.is_some());
    let value = page.evaluate_expression(
        "(() => { const el = document.querySelector(\"#q\"); return el.value; })()",
    );
    // exercise the mock's own view of the input without adding JS support
    assert!(value.is_err());
    let inner = page.inner.lock().unwrap();
    assert_eq!(inner.elements[0].value.as_deref(), Some("hello world"));
}

#[tokio::test]
async fn action_select_checks_the_option_and_rejects_unknown_ones() {
    let page = MockPage::new();
    page.add(MockElement::new("#sel").tag("select"));
    let engine = ActionEngine::new(page.clone());
    let steps = actions(json!([
        {"action": "select", "locator": "#sel", "value": "b", "verify": {"selector": "#sel", "value": "b"}}
    ]));
    engine.run(&steps).await.unwrap();
    assert_eq!(
        page.inner.lock().unwrap().elements[0].value.as_deref(),
        Some("b")
    );

    let bad = actions(json!([{"action": "select", "locator": "#sel", "value": "zzz"}]));
    let error = engine.run(&bad).await.unwrap_err();
    assert_eq!(error.kind, FailureKind::Unsupported);
    assert!(error.message.contains("no_option"));
}

#[tokio::test]
async fn action_focus_marks_the_element_focused() {
    let page = MockPage::new();
    page.add(MockElement::new("#box").tag("input"));
    let engine = ActionEngine::new(page.clone());
    let steps = actions(json!([{"action": "focus", "locator": "#box"}]));
    engine.run(&steps).await.unwrap();
    assert!(page.inner.lock().unwrap().elements[0].focused);
}

#[tokio::test]
async fn action_type_focuses_then_keeps_typing() {
    let page = MockPage::new();
    page.add(MockElement::new("#q").tag("input"));
    let engine = ActionEngine::new(page.clone());
    let steps = actions(json!([{"action": "type", "locator": "#q", "text": "ab"}]));
    engine.run(&steps).await.unwrap();
    let calls = page.input_calls();
    let key_downs: Vec<&Value> = calls
        .iter()
        .filter(|(method, params)| {
            method == "Input.dispatchKeyEvent" && params["type"] == "keyDown"
        })
        .map(|(_, params)| params)
        .collect();
    assert_eq!(key_downs.len(), 2);
    assert_eq!(key_downs[0]["text"], "a");
    assert_eq!(key_downs[1]["text"], "b");
}

#[tokio::test]
async fn action_press_dispatches_the_chord() {
    let page = MockPage::new();
    let engine = ActionEngine::new(page.clone());
    let steps = actions(json!([{"action": "press", "key": "Enter"}]));
    engine.run(&steps).await.unwrap();
    let calls = page.input_calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].1["key"], "Enter");
}

#[tokio::test]
async fn action_scroll_uses_the_wheel_and_falls_back_to_scroll_by() {
    let page = MockPage::new();
    let engine = ActionEngine::new(page.clone());
    let steps = actions(json!([{"action": "scroll", "delta_y": 300}]));
    let outcomes = engine.run(&steps).await.unwrap();
    assert!(outcomes[0].detail.is_none());
    assert_eq!(page.inner.lock().unwrap().scroll_y, 300.0);

    page.inner.lock().unwrap().wheel_scrolls = false;
    let outcomes = engine.run(&steps).await.unwrap();
    assert_eq!(outcomes[0].detail.as_deref(), Some("scroll_fallback"));
    assert_eq!(page.inner.lock().unwrap().scroll_y, 600.0);
}

#[tokio::test]
async fn action_wait_and_submit_handle_forms_and_enter_fallback() {
    let page = MockPage::new();
    page.add(MockElement::new("#go"));
    let engine = ActionEngine::new(page.clone()).with_policy(RecoveryPolicy {
        retry_delay: Duration::from_millis(5),
        ..RecoveryPolicy::default()
    });
    let steps = actions(json!([
        {"action": "wait", "ms": 10},
        {"action": "wait", "selector": "#go", "timeout_ms": 500},
    ]));
    let outcomes = engine.run(&steps).await.unwrap();
    assert_eq!(outcomes.len(), 2);
    let _ = outcomes;

    let page = MockPage::new();
    page.add(MockElement::new("#go"));
    let engine = ActionEngine::new(page.clone());
    let steps = actions(json!([{"action": "submit", "locator": "#go"}]));
    engine.run(&steps).await.unwrap();
    let calls = page.input_calls();
    assert!(calls
        .iter()
        .any(|(method, params)| method == "Input.dispatchKeyEvent" && params["key"] == "Enter"));
}

#[tokio::test]
async fn action_engine_stops_the_script_at_the_first_failure() {
    let page = MockPage::new();
    page.add(MockElement::new("#out").text("still here"));
    let engine = ActionEngine::new(page.clone());
    let steps = actions(json!([
        {"action": "assert", "check": {"selector": "#out", "text": "still here"}},
        {"action": "assert", "check": {"selector": "#out", "text_equals": "gone"}, "timeout_ms": 60},
        {"action": "wait", "ms": 1000},
    ]));
    let report = engine.script(&steps).await;
    assert_eq!(report.completed, 1);
    assert_eq!(report.total, 3);
    let error = report.error.unwrap();
    assert_eq!(error["kind"], "verification");
    assert_eq!(error["attempts"], 1);
}

#[tokio::test]
async fn action_verification_failure_reports_the_last_detail() {
    let page = MockPage::new();
    page.add(MockElement::new("#out").text("one"));
    let engine = ActionEngine::new(page.clone()).with_verify_timeout(Duration::from_millis(80));
    let steps = actions(json!([
        {"action": "click", "locator": "#out", "verify": {"selector": "#out", "text": "two"}}
    ]));
    let error = engine.run(&steps).await.unwrap_err();
    assert_eq!(error.kind, FailureKind::Verification);
    assert!(error.message.contains("verification failed"));
}

#[tokio::test]
async fn action_timeout_error_carries_recovery_steps() {
    let page = MockPage::new();
    page.add(MockElement::new("#slow").disabled());
    let engine = ActionEngine::new(page.clone()).with_policy(RecoveryPolicy {
        max_attempts: 2,
        retry_delay: Duration::from_millis(5),
        ..RecoveryPolicy::default()
    });
    let steps = actions(json!([{"action": "click", "locator": "#slow", "timeout_ms": 50}]));
    let error = engine.run(&steps).await.unwrap_err();
    assert_eq!(error.kind, FailureKind::Disabled);
    assert!(error.attempts >= 1);
}

// ------------------------------------------------- real engine integration

fn obscura_binary() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("FASTINK_ENGINE_BIN") {
        let path = PathBuf::from(path);
        return path.is_file().then_some(path);
    }
    let default = PathBuf::from("/root/bin/obscura");
    default.is_file().then_some(default)
}

const FIXTURE_PAGE: &str = r#"<!doctype html>
<html>
<head><title>action fixture</title></head>
<body>
<button id="inc" onclick="document.getElementById('out').textContent = String(Number(document.getElementById('out').textContent) + 1)">inc</button>
<div id="out">0</div>
<button id="dbl" ondblclick="this.textContent = 'double-clicked'">dbl</button>
<button id="ctx" onmousedown="if (event.button === 2) { event.preventDefault(); this.textContent = 'context-menu'; }">ctx</button>
<div id="hover" onmouseover="this.textContent = 'hovered'">hover</div>
<input id="name" />
<form id="form" action="/done" method="get">
  <input id="q" name="q" />
  <select id="sel" name="sel" onchange="document.getElementById('picked').textContent = this.value">
    <option value="a">Alpha</option>
    <option value="b">Beta</option>
  </select>
  <button id="go" type="submit">Go</button>
</form>
<div id="picked"></div>
<button id="late-slot"></button>
<div id="cover-wrap" style="position:relative">
  <button id="covered" onclick="document.getElementById('covered-out').textContent = 'clicked'">covered</button>
  <div id="overlay" style="position:absolute;inset:0;background:rgba(0,0,0,.2)"></div>
</div>
<div id="covered-out"></div>
<div id="focusable" tabindex="0">focus target</div>
<div style="height: 2400px"></div>
<div id="bottom">bottom</div>
<script>
setTimeout(function () {
  var slot = document.getElementById('late-slot');
  slot.textContent = 'late';
  var button = document.createElement('button');
  button.id = 'late';
  button.textContent = 'late';
  button.onclick = function () { document.getElementById('out').textContent = 'late-clicked'; };
  slot.replaceWith(button);
}, 250);
setTimeout(function () {
  var overlay = document.getElementById('overlay');
  if (overlay) overlay.remove();
}, 400);
</script>
</body>
</html>"#;

const DONE_PAGE: &str = r#"<!doctype html>
<html><head><title>done</title></head>
<body><h1>done</h1><div id="result"></div>
<script>document.getElementById('result').textContent = location.search;</script>
</body></html>"#;

async fn spawn_fixture_server() -> String {
    use axum::routing::get;
    use axum::Router;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind fixture listener");
    let addr = listener.local_addr().expect("fixture address");
    let app = Router::new()
        .route(
            "/page",
            get(|| async { axum::response::Html(FIXTURE_PAGE) }),
        )
        .route("/done", get(|| async { axum::response::Html(DONE_PAGE) }));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://127.0.0.1:{}/page", addr.port())
}

struct RealPage {
    _launched: crate::worker::engine::Launched,
    context: crate::worker::page::PageContext,
    page: crate::worker::page::Page,
    driver: Arc<dyn PageDriver>,
}

impl RealPage {
    async fn open(binary: &PathBuf, url: &str) -> RealPage {
        let launched = crate::worker::engine::Launched::launch_obscura(binary, 1, false)
            .await
            .expect("launch obscura");
        let cdp = launched.cdps[0].clone();
        let context = crate::worker::page::PageContext::new(&cdp)
            .await
            .expect("browser context");
        let page = context.new_page().await.expect("page");
        let handle = crate::worker::runtime::TargetPage::cdp(page.clone());
        handle
            .goto(url, Duration::from_secs(15))
            .await
            .expect("navigate fixture");
        let driver: Arc<dyn PageDriver> = Arc::new(handle);
        RealPage {
            _launched: launched,
            context,
            page,
            driver,
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_engine_click_changes_text_and_recovers_late_and_covered_targets() {
    let Some(binary) = obscura_binary() else {
        eprintln!("skipping real engine test: no obscura binary");
        return;
    };
    let url = spawn_fixture_server().await;
    let real = RealPage::open(&binary, &url).await;
    let engine = ActionEngine::new(Arc::clone(&real.driver)).with_timeout(Duration::from_secs(6));

    let steps = actions(json!([
        {
            "action": "click",
            "locator": "#inc",
            "verify": {"selector": "#out", "text_equals": "1", "timeout_ms": 4000}
        },
        {
            "action": "double_click",
            "locator": "#dbl",
            "verify": {"selector": "#dbl", "text_equals": "double-clicked", "timeout_ms": 4000}
        },
        {
            "action": "right_click",
            "locator": "#ctx",
            "verify": {"selector": "#ctx", "text_equals": "context-menu", "timeout_ms": 4000}
        },
        {
            "action": "hover",
            "locator": "#hover",
            "verify": {"selector": "#hover", "text_equals": "hovered", "timeout_ms": 4000}
        },
        {
            "action": "click",
            "locator": "#late",
            "verify": {"selector": "#out", "text_equals": "late-clicked", "timeout_ms": 4000}
        },
        {
            "action": "click",
            "locator": "#bottom"
        }
    ]));
    let report = engine.script(&steps).await;
    assert_eq!(report.completed, 6, "script failed: {:?}", report.error);
    assert!(report.outcomes.iter().any(|outcome| outcome
        .recovered
        .iter()
        .any(|step| step.strategy == "scroll_into_view")));
    real.page.close().await;
    real.context.close().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_engine_fill_select_submit_and_assert_flow() {
    let Some(binary) = obscura_binary() else {
        eprintln!("skipping real engine test: no obscura binary");
        return;
    };
    let url = spawn_fixture_server().await;
    let real = RealPage::open(&binary, &url).await;
    let engine = ActionEngine::new(Arc::clone(&real.driver)).with_timeout(Duration::from_secs(6));

    let steps = actions(json!([
        {
            "action": "fill",
            "locator": "#q",
            "value": "hello world",
            "verify": {"selector": "#q", "value": "hello world", "timeout_ms": 3000}
        },
        {
            "action": "select",
            "locator": "#sel",
            "value": "b",
            "verify": {"selector": "#picked", "text_equals": "b", "timeout_ms": 3000}
        },
        {
            "action": "type",
            "locator": "#name",
            "text": "ada",
            "verify": {"selector": "#name", "value": "ada", "timeout_ms": 3000}
        },
        {"action": "focus", "locator": "#focusable"},
        {
            "action": "submit",
            "locator": "#go",
            "verify": {"url_contains": "/done", "timeout_ms": 5000}
        }
    ]));
    let report = engine.script(&steps).await;
    assert_eq!(report.completed, 5, "script failed: {:?}", report.error);
    let assert_step = actions(json!([
        {"action": "assert", "check": {"selector": "#result", "text": "q=hello", "timeout_ms": 3000}}
    ]));
    let outcome = engine.execute(&assert_step[0]).await;
    assert!(outcome.is_ok(), "assert failed: {:?}", outcome.err());
    real.page.close().await;
    real.context.close().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_engine_scroll_moves_the_page_and_assert_sees_it() {
    let Some(binary) = obscura_binary() else {
        eprintln!("skipping real engine test: no obscura binary");
        return;
    };
    let url = spawn_fixture_server().await;
    let real = RealPage::open(&binary, &url).await;
    let engine = ActionEngine::new(Arc::clone(&real.driver)).with_timeout(Duration::from_secs(6));
    let steps = actions(json!([
        {
            "action": "scroll",
            "delta_y": 600,
            "verify": {"scroll_changed": true, "timeout_ms": 3000}
        },
        {"action": "assert", "check": {"selector": "#bottom", "visible": true}}
    ]));
    let report = engine.script(&steps).await;
    assert_eq!(report.completed, 2, "script failed: {:?}", report.error);
    let scroll_y = real
        .driver
        .evaluate("Number(window.scrollY || 0)")
        .await
        .unwrap()
        .as_f64()
        .unwrap_or(0.0);
    assert!(scroll_y > 0.0, "page did not scroll: {scroll_y}");
    real.page.close().await;
    real.context.close().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_engine_reports_missing_element_as_an_action_error() {
    let Some(binary) = obscura_binary() else {
        eprintln!("skipping real engine test: no obscura binary");
        return;
    };
    let url = spawn_fixture_server().await;
    let real = RealPage::open(&binary, &url).await;
    let engine = ActionEngine::new(Arc::clone(&real.driver)).with_policy(RecoveryPolicy {
        retry_delay: Duration::from_millis(50),
        ..RecoveryPolicy::default()
    });
    let steps = actions(json!([
        {"action": "click", "locator": "#does-not-exist", "timeout_ms": 250}
    ]));
    let error = engine.run(&steps).await.unwrap_err();
    assert_eq!(error.kind, FailureKind::Missing);
    real.page.close().await;
    real.context.close().await;
}
