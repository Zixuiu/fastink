//! Event dispatcher: mouse, wheel and keyboard events through the engine's
//! CDP `Input` domain (`Input.dispatchMouseEvent`, `Input.dispatchKeyEvent`,
//! `Input.insertText`).

use serde_json::{json, Map, Value};

use super::PageDriver;

pub const MODIFIER_ALT: i64 = 1;
pub const MODIFIER_CONTROL: i64 = 2;
pub const MODIFIER_META: i64 = 4;
pub const MODIFIER_SHIFT: i64 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Middle,
    Right,
}

impl MouseButton {
    pub fn cdp(self) -> &'static str {
        match self {
            MouseButton::Left => "left",
            MouseButton::Middle => "middle",
            MouseButton::Right => "right",
        }
    }

    fn pressed_bits(self) -> i64 {
        match self {
            MouseButton::Left => 1,
            MouseButton::Right => 2,
            MouseButton::Middle => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Point {
        Point { x, y }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeySpec {
    pub key: String,
    pub code: String,
    pub text: Option<String>,
    pub windows_virtual_key_code: i64,
}

impl KeySpec {
    /// Parse a named key (`Enter`, `Tab`, `ArrowUp`, `F5`, …) or a single
    /// printable character.
    pub fn parse(name: &str) -> Option<KeySpec> {
        let lower = name.to_ascii_lowercase();
        if let Some(digits) = lower.strip_prefix('f') {
            if let Ok(number) = digits.parse::<i64>() {
                if (1..=12).contains(&number) {
                    let code = format!("F{number}");
                    return Some(KeySpec {
                        key: code.clone(),
                        code,
                        text: None,
                        windows_virtual_key_code: 111 + number,
                    });
                }
            }
        }
        let named = match lower.as_str() {
            "enter" | "return" => Some(("Enter", "Enter", 13, Some("\r"))),
            "tab" => Some(("Tab", "Tab", 9, None)),
            "escape" | "esc" => Some(("Escape", "Escape", 27, None)),
            "backspace" => Some(("Backspace", "Backspace", 8, None)),
            "delete" | "del" => Some(("Delete", "Delete", 46, None)),
            "space" => Some((" ", "Space", 32, Some(" "))),
            "arrowup" | "up" => Some(("ArrowUp", "ArrowUp", 38, None)),
            "arrowdown" | "down" => Some(("ArrowDown", "ArrowDown", 40, None)),
            "arrowleft" | "left" => Some(("ArrowLeft", "ArrowLeft", 37, None)),
            "arrowright" | "right" => Some(("ArrowRight", "ArrowRight", 39, None)),
            "home" => Some(("Home", "Home", 36, None)),
            "end" => Some(("End", "End", 35, None)),
            "pageup" => Some(("PageUp", "PageUp", 33, None)),
            "pagedown" => Some(("PageDown", "PageDown", 34, None)),
            "insert" => Some(("Insert", "Insert", 45, None)),
            "shift" => Some(("Shift", "ShiftLeft", 16, None)),
            "control" | "ctrl" => Some(("Control", "ControlLeft", 17, None)),
            "alt" | "option" => Some(("Alt", "AltLeft", 18, None)),
            "meta" | "cmd" | "command" | "super" => Some(("Meta", "MetaLeft", 91, None)),
            _ => None,
        };
        if let Some((key, code, vk, text)) = named {
            return Some(KeySpec {
                key: key.to_string(),
                code: code.to_string(),
                text: text.map(String::from),
                windows_virtual_key_code: vk,
            });
        }
        let mut chars = name.chars();
        let ch = chars.next()?;
        if chars.next().is_some() {
            return None;
        }
        let (key, code, vk) = crate::humanize::key_descriptor(ch);
        let text = if ch.is_control() {
            None
        } else if ch == ' ' {
            Some(" ".to_string())
        } else {
            Some(ch.to_string())
        };
        Some(KeySpec {
            key,
            code,
            text,
            windows_virtual_key_code: vk,
        })
    }

    /// Parse a key or chord (`Enter`, `Control+a`, `Shift+Tab`).
    pub fn parse_combo(combo: &str) -> Option<(KeySpec, i64)> {
        let mut parts: Vec<&str> = combo.split('+').collect();
        let key_name = parts.pop()?;
        let mut modifiers = 0;
        for part in parts {
            modifiers |= match part.trim().to_ascii_lowercase().as_str() {
                "alt" | "option" => MODIFIER_ALT,
                "control" | "ctrl" => MODIFIER_CONTROL,
                "meta" | "cmd" | "command" | "super" => MODIFIER_META,
                "shift" => MODIFIER_SHIFT,
                _ => return None,
            };
        }
        let key = KeySpec::parse(key_name)?;
        Some((key, modifiers))
    }
}

pub struct EventDispatcher;

impl EventDispatcher {
    pub async fn mouse_move(driver: &dyn PageDriver, point: Point) -> Result<(), String> {
        dispatch_mouse(driver, "mouseMoved", point, "none", 0, 0).await
    }

    pub async fn mouse_down(
        driver: &dyn PageDriver,
        point: Point,
        button: MouseButton,
    ) -> Result<(), String> {
        dispatch_mouse(
            driver,
            "mousePressed",
            point,
            button.cdp(),
            button.pressed_bits(),
            1,
        )
        .await
    }

    pub async fn mouse_up(
        driver: &dyn PageDriver,
        point: Point,
        button: MouseButton,
    ) -> Result<(), String> {
        dispatch_mouse(driver, "mouseReleased", point, button.cdp(), 0, 1).await
    }

    /// Move, press and release with `clickCount` 1.
    pub async fn click(driver: &dyn PageDriver, point: Point) -> Result<(), String> {
        Self::click_button(driver, point, MouseButton::Left).await
    }

    pub async fn click_button(
        driver: &dyn PageDriver,
        point: Point,
        button: MouseButton,
    ) -> Result<(), String> {
        Self::mouse_move(driver, point).await?;
        dispatch_mouse(
            driver,
            "mousePressed",
            point,
            button.cdp(),
            button.pressed_bits(),
            1,
        )
        .await?;
        dispatch_mouse(driver, "mouseReleased", point, button.cdp(), 0, 1).await
    }

    /// Two press/release pairs with `clickCount` 1 then 2 so the page sees a
    /// real `dblclick`.
    pub async fn double_click(driver: &dyn PageDriver, point: Point) -> Result<(), String> {
        Self::mouse_move(driver, point).await?;
        dispatch_mouse(driver, "mousePressed", point, "left", 1, 1).await?;
        dispatch_mouse(driver, "mouseReleased", point, "left", 0, 1).await?;
        dispatch_mouse(driver, "mousePressed", point, "left", 1, 2).await?;
        dispatch_mouse(driver, "mouseReleased", point, "left", 0, 2).await
    }

    pub async fn right_click(driver: &dyn PageDriver, point: Point) -> Result<(), String> {
        Self::click_button(driver, point, MouseButton::Right).await
    }

    /// Hover: a single move to the point (the page receives mouseover /
    /// pointerover from the engine's hit test).
    pub async fn hover(driver: &dyn PageDriver, point: Point) -> Result<(), String> {
        Self::mouse_move(driver, point).await
    }

    pub async fn wheel(
        driver: &dyn PageDriver,
        point: Point,
        delta_y: f64,
        delta_x: f64,
    ) -> Result<(), String> {
        driver
            .input(
                "Input.dispatchMouseEvent",
                json!({
                    "type": "mouseWheel",
                    "x": point.x,
                    "y": point.y,
                    "deltaX": delta_x,
                    "deltaY": delta_y,
                    "pointerType": "mouse",
                }),
            )
            .await
            .map(|_| ())
    }

    pub async fn key_down(
        driver: &dyn PageDriver,
        key: &KeySpec,
        modifiers: i64,
    ) -> Result<(), String> {
        let mut params = Map::new();
        params.insert("type".into(), json!("keyDown"));
        params.insert("key".into(), json!(key.key));
        params.insert("code".into(), json!(key.code));
        params.insert(
            "windowsVirtualKeyCode".into(),
            json!(key.windows_virtual_key_code),
        );
        params.insert(
            "nativeVirtualKeyCode".into(),
            json!(key.windows_virtual_key_code),
        );
        params.insert("modifiers".into(), json!(modifiers));
        if let Some(text) = &key.text {
            params.insert("text".into(), json!(text));
            params.insert("unmodifiedText".into(), json!(text));
        }
        driver
            .input("Input.dispatchKeyEvent", Value::Object(params))
            .await
            .map(|_| ())
    }

    pub async fn key_up(
        driver: &dyn PageDriver,
        key: &KeySpec,
        modifiers: i64,
    ) -> Result<(), String> {
        driver
            .input(
                "Input.dispatchKeyEvent",
                json!({
                    "type": "keyUp",
                    "key": key.key,
                    "code": key.code,
                    "windowsVirtualKeyCode": key.windows_virtual_key_code,
                    "nativeVirtualKeyCode": key.windows_virtual_key_code,
                    "modifiers": modifiers,
                }),
            )
            .await
            .map(|_| ())
    }

    pub async fn press_key(driver: &dyn PageDriver, key: &KeySpec) -> Result<(), String> {
        Self::key_down(driver, key, 0).await?;
        Self::key_up(driver, key, 0).await
    }

    /// Press a single key or a chord such as `Control+a`.
    pub async fn press_combo(driver: &dyn PageDriver, combo: &str) -> Result<(), String> {
        let (key, modifiers) =
            KeySpec::parse_combo(combo).ok_or_else(|| format!("unknown key combo: {combo}"))?;
        Self::key_down(driver, &key, modifiers).await?;
        Self::key_up(driver, &key, modifiers).await
    }

    /// Text insertion through `Input.insertText` (IME-style, no key events).
    pub async fn insert_text(driver: &dyn PageDriver, text: &str) -> Result<(), String> {
        if text.is_empty() {
            return Ok(());
        }
        driver
            .input("Input.insertText", json!({"text": text}))
            .await
            .map(|_| ())
    }

    /// Type text as one keyDown/keyUp pair per character.
    pub async fn type_text(driver: &dyn PageDriver, text: &str) -> Result<(), String> {
        for ch in text.chars() {
            let spec = if ch == '\n' {
                KeySpec::parse("Enter").expect("Enter is a known key")
            } else if ch == '\t' {
                KeySpec::parse("Tab").expect("Tab is a known key")
            } else {
                let (key, code, vk) = crate::humanize::key_descriptor(ch);
                KeySpec {
                    key,
                    code,
                    text: Some(ch.to_string()),
                    windows_virtual_key_code: vk,
                }
            };
            Self::key_down(driver, &spec, 0).await?;
            Self::key_up(driver, &spec, 0).await?;
        }
        Ok(())
    }
}

async fn dispatch_mouse(
    driver: &dyn PageDriver,
    kind: &str,
    point: Point,
    button: &str,
    buttons: i64,
    click_count: i64,
) -> Result<(), String> {
    driver
        .input(
            "Input.dispatchMouseEvent",
            json!({
                "type": kind,
                "x": point.x,
                "y": point.y,
                "button": button,
                "buttons": buttons,
                "clickCount": click_count,
                "pointerType": "mouse",
            }),
        )
        .await
        .map(|_| ())
}
