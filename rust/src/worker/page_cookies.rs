//! Real CDP implementations of the `cookies` and `state` page actions.
//!
//! Cookies live in the session's own browser-context jar
//! (`Network.getCookies` / `setCookie` / `clearBrowserCookies` scoped to the
//! page's CDP session), so two page sessions never share a jar. Saved login
//! state (cookies + localStorage) is written to `OBSCURA_STATE_DIR` through
//! `control::session_store`; cookie values are never logged and save replies
//! carry only counts.

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Map, Value};

use super::page::Page;
use crate::control::session_store;
use crate::control::{ActionResult, CookieRequest, CookieSpec, StateAction};

const LOCAL_STORAGE_PROBE: &str = r#"(() => {
    const items = {};
    try {
        for (let index = 0; index < localStorage.length; index += 1) {
            const key = localStorage.key(index);
            if (key !== null) {
                const value = localStorage.getItem(key);
                if (value !== null) items[key] = value;
            }
        }
    } catch (error) {}
    return { url: location.href, origin: location.origin, items: items };
})()"#;

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn text_field(raw: &Value, key: &str) -> String {
    raw.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// Normalises a CDP cookie into the snake_case shape this API returns.
fn cookie_view(raw: &Value) -> Value {
    let same_site = text_field(raw, "sameSite");
    json!({
        "name": text_field(raw, "name"),
        "value": text_field(raw, "value"),
        "domain": text_field(raw, "domain"),
        "path": text_field(raw, "path"),
        "expires": raw.get("expires").and_then(Value::as_f64).unwrap_or(-1.0),
        "http_only": raw.get("httpOnly").and_then(Value::as_bool).unwrap_or(false),
        "secure": raw.get("secure").and_then(Value::as_bool).unwrap_or(false),
        "same_site": if same_site.is_empty() { Value::Null } else { json!(same_site) },
    })
}

/// Converts a stored cookie record back into the CDP `setCookies` shape.
fn cookie_to_cdp(cookie: &Value) -> Value {
    let path = text_field(cookie, "path");
    let path = if path.is_empty() {
        "/".to_string()
    } else {
        path
    };
    let mut out = json!({
        "name": text_field(cookie, "name"),
        "value": text_field(cookie, "value"),
        "domain": text_field(cookie, "domain"),
        "path": path,
        "secure": cookie.get("secure").and_then(Value::as_bool).unwrap_or(false),
        "httpOnly": cookie.get("http_only").and_then(Value::as_bool).unwrap_or(false),
    });
    if let Some(same_site) = cookie.get("same_site").and_then(Value::as_str) {
        if !same_site.is_empty() {
            out["sameSite"] = json!(same_site);
        }
    }
    if let Some(expires) = cookie.get("expires").and_then(Value::as_f64) {
        if expires > 0.0 {
            out["expires"] = json!(expires);
        }
    }
    out
}

fn origin_of(url: &str) -> String {
    url::Url::parse(url)
        .map(|parsed| parsed.origin().ascii_serialization())
        .unwrap_or_default()
}

async fn read_cookies(page: &Page) -> Result<Vec<Value>, String> {
    let reply = page
        .cdp
        .call("Network.getAllCookies", json!({}), Some(&page.session))
        .await
        .map_err(|error| format!("getCookies failed: {error}"))?;
    let raw = reply
        .get("cookies")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(raw.iter().map(cookie_view).collect())
}

pub async fn cookies(page: &Page, session: &str, request: &CookieRequest) -> ActionResult {
    let action = "cookies";
    match request {
        CookieRequest::Get => match read_cookies(page).await {
            Ok(cookies) => ActionResult::success(action)
                .with_session(session)
                .with_data(json!({"count": cookies.len(), "cookies": cookies})),
            Err(reason) => ActionResult::failure(action, reason).with_session(session),
        },
        CookieRequest::Set { cookie } => set_cookie(page, session, cookie).await,
        CookieRequest::Clear => clear_cookies(page, session).await,
    }
}

async fn set_cookie(page: &Page, session: &str, cookie: &CookieSpec) -> ActionResult {
    let action = "cookies";
    if let Err(reason) = cookie.validate() {
        return ActionResult::failure(action, reason).with_session(session);
    }
    let mut params = json!({
        "name": cookie.name.trim(),
        "value": cookie.value,
        "httpOnly": cookie.http_only,
        "secure": cookie.secure,
    });
    if let Some(domain) = cookie
        .domain
        .as_deref()
        .map(str::trim)
        .filter(|domain| !domain.is_empty())
    {
        params["domain"] = json!(domain);
    } else if let Some(url) = cookie
        .url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
    {
        params["url"] = json!(url);
    }
    if let Some(path) = cookie
        .path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
    {
        params["path"] = json!(path);
    }
    if let Some(same_site) = cookie.normalized_same_site() {
        params["sameSite"] = json!(same_site);
    }
    if let Some(expires) = cookie.expires {
        if expires > 0.0 {
            params["expires"] = json!(expires);
        }
    }
    if let Err(error) = page
        .cdp
        .call("Network.setCookie", params, Some(&page.session))
        .await
    {
        return ActionResult::failure(action, format!("setCookie failed: {error}"))
            .with_session(session);
    }
    match read_cookies(page).await {
        Ok(cookies) => {
            let name = cookie.name.trim();
            let matched = cookies
                .iter()
                .find(|entry| {
                    entry.get("name").and_then(Value::as_str) == Some(name)
                        && entry.get("value").and_then(Value::as_str) == Some(cookie.value.as_str())
                })
                .or_else(|| {
                    cookies
                        .iter()
                        .find(|entry| entry.get("name").and_then(Value::as_str) == Some(name))
                })
                .cloned();
            match matched {
                Some(stored) => ActionResult::success(action)
                    .with_session(session)
                    .with_data(json!({"stored": true, "cookie": stored, "count": cookies.len()})),
                None => ActionResult::failure(action, "cookie was not stored in the session jar")
                    .with_session(session),
            }
        }
        Err(reason) => ActionResult::failure(action, reason).with_session(session),
    }
}

async fn clear_cookies(page: &Page, session: &str) -> ActionResult {
    let action = "cookies";
    let before = match read_cookies(page).await {
        Ok(cookies) => cookies.len(),
        Err(reason) => return ActionResult::failure(action, reason).with_session(session),
    };
    if let Err(error) = page
        .cdp
        .call(
            "Network.clearBrowserCookies",
            json!({}),
            Some(&page.session),
        )
        .await
    {
        return ActionResult::failure(action, format!("clearBrowserCookies failed: {error}"))
            .with_session(session);
    }
    match read_cookies(page).await {
        Ok(cookies) if cookies.is_empty() => ActionResult::success(action)
            .with_session(session)
            .with_data(json!({"cleared": before, "remaining": 0})),
        Ok(cookies) => ActionResult::failure(
            action,
            format!("{} cookie(s) remained after clear", cookies.len()),
        )
        .with_session(session),
        Err(reason) => ActionResult::failure(action, reason).with_session(session),
    }
}

pub async fn state(page: &Page, session: &str, action: &StateAction) -> ActionResult {
    let name = match action {
        StateAction::Save { name } | StateAction::Load { name } | StateAction::Clear { name } => {
            name
        }
    };
    if let Err(reason) = session_store::validate_name(name) {
        return ActionResult::failure("state", reason).with_session(session);
    }
    let dir = match session_store::state_dir() {
        Ok(dir) => dir,
        Err(reason) => return ActionResult::failure("state", reason).with_session(session),
    };
    match action {
        StateAction::Save { name } => save_state(page, session, &dir, name).await,
        StateAction::Load { name } => load_state(page, session, &dir, name).await,
        StateAction::Clear { name } => match session_store::clear(&dir, name) {
            Ok(removed) => ActionResult::success("state")
                .with_session(session)
                .with_data(json!({"name": name.trim(), "removed": removed})),
            Err(reason) => ActionResult::failure("state", reason).with_session(session),
        },
    }
}

async fn save_state(page: &Page, session: &str, dir: &Path, name: &str) -> ActionResult {
    let action = "state";
    let cookies = match read_cookies(page).await {
        Ok(cookies) => cookies,
        Err(reason) => return ActionResult::failure(action, reason).with_session(session),
    };
    let probe = match page.evaluate(LOCAL_STORAGE_PROBE).await {
        Ok(probe) if probe.is_object() => probe,
        Ok(_) => Value::Null,
        Err(reason) => {
            return ActionResult::failure(action, format!("localStorage probe failed: {reason}"))
                .with_session(session)
        }
    };
    let current_url = text_field(&probe, "url");
    let origin = text_field(&probe, "origin");
    let items = probe
        .get("items")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut origins = Map::new();
    if !origin.is_empty() && origin != "null" && !items.is_empty() {
        origins.insert(origin.clone(), Value::Object(items.clone()));
    }
    let cookie_count = cookies.len();
    let key_count = items.len();
    let origin_names: Vec<String> = origins.keys().cloned().collect();
    let state = json!({
        "version": 1,
        "name": name.trim(),
        "saved_at": unix_now(),
        "url": current_url,
        "origins": origins,
        "cookies": cookies,
    });
    match session_store::save(dir, name, &state) {
        Ok((path, bytes)) => ActionResult::success(action)
            .with_session(session)
            .with_data(json!({
                "name": name.trim(),
                "cookies": cookie_count,
                "local_storage_keys": key_count,
                "origins": origin_names,
                "url": current_url,
                "file": path.file_name().map(|file| file.to_string_lossy().into_owned()).unwrap_or_default(),
                "bytes": bytes,
            })),
        Err(reason) => ActionResult::failure(action, reason).with_session(session),
    }
}

async fn load_state(page: &Page, session: &str, dir: &Path, name: &str) -> ActionResult {
    let action = "state";
    let state = match session_store::load(dir, name) {
        Ok(state) => state,
        Err(reason) => return ActionResult::failure(action, reason).with_session(session),
    };
    let cookies = state
        .get("cookies")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if !cookies.is_empty() {
        let payload: Vec<Value> = cookies.iter().map(cookie_to_cdp).collect();
        if let Err(error) = page
            .cdp
            .call(
                "Network.setCookies",
                json!({"cookies": payload}),
                Some(&page.session),
            )
            .await
        {
            return ActionResult::failure(action, format!("setCookies failed: {error}"))
                .with_session(session);
        }
    }
    let saved_url = text_field(&state, "url");
    let origins = state
        .get("origins")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut restored_keys = 0usize;
    let mut navigated = false;
    if !saved_url.is_empty() {
        let target_origin = origin_of(&saved_url);
        let current_url = page
            .evaluate("location.href")
            .await
            .ok()
            .and_then(|value| value.as_str().map(str::to_string))
            .unwrap_or_default();
        if origin_of(&current_url) != target_origin || target_origin.is_empty() {
            if let Err(error) = page.goto(&saved_url, Duration::from_secs(30)).await {
                return ActionResult::failure(
                    action,
                    format!("navigation to saved page failed: {error:?}"),
                )
                .with_session(session);
            }
            navigated = true;
        }
        if let Some(items) = origins.get(&target_origin).and_then(Value::as_object) {
            for (key, value) in items {
                let text = value.as_str().unwrap_or_default();
                let script = format!("localStorage.setItem({}, {})", json!(key), json!(text));
                if let Err(error) = page.evaluate(&script).await {
                    return ActionResult::failure(
                        action,
                        format!("restoring localStorage failed: {error}"),
                    )
                    .with_session(session);
                }
            }
            match page.evaluate(LOCAL_STORAGE_PROBE).await {
                Ok(probe) => {
                    restored_keys = probe
                        .get("items")
                        .and_then(Value::as_object)
                        .map(|items| items.len())
                        .unwrap_or(0);
                }
                Err(error) => {
                    return ActionResult::failure(
                        action,
                        format!("verifying localStorage failed: {error}"),
                    )
                    .with_session(session)
                }
            }
        }
        let needs_reload = restored_keys > 0;
        if needs_reload || navigated {
            tokio::time::sleep(Duration::from_millis(60)).await;
            if let Err(error) = page.goto(&saved_url, Duration::from_secs(30)).await {
                return ActionResult::failure(
                    action,
                    format!("reloading the restored page failed: {error:?}"),
                )
                .with_session(session);
            }
        }
    }
    ActionResult::success(action)
        .with_session(session)
        .with_data(json!({
            "name": name.trim(),
            "cookies": cookies.len(),
            "local_storage_keys": restored_keys,
            "url": saved_url,
            "reloaded": !saved_url.is_empty(),
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cookie_view_maps_cdp_fields() {
        let view = cookie_view(&json!({
            "name": "session",
            "value": "abc",
            "domain": "127.0.0.1",
            "path": "/",
            "expires": 1_900_000_000.0,
            "httpOnly": true,
            "secure": true,
            "sameSite": "Lax"
        }));
        assert_eq!(view["name"], "session");
        assert_eq!(view["http_only"], true);
        assert_eq!(view["secure"], true);
        assert_eq!(view["same_site"], "Lax");
        assert_eq!(view["expires"], 1_900_000_000.0);
        let session_cookie = cookie_view(&json!({"name": "s", "value": "v", "expires": -1}));
        assert_eq!(session_cookie["same_site"], Value::Null);
        assert_eq!(session_cookie["path"], "");
    }

    #[test]
    fn cookie_to_cdp_restores_the_set_cookies_shape() {
        let cdp = cookie_to_cdp(&json!({
            "name": "session",
            "value": "abc",
            "domain": "127.0.0.1",
            "path": "/",
            "expires": 1_900_000_000.0,
            "http_only": true,
            "secure": false,
            "same_site": "Strict"
        }));
        assert_eq!(cdp["httpOnly"], true);
        assert_eq!(cdp["sameSite"], "Strict");
        assert_eq!(cdp["expires"], 1_900_000_000.0);
        let session_cookie = cookie_to_cdp(&json!({"name": "s", "value": "v", "expires": -1}));
        assert!(session_cookie.get("expires").is_none());
        assert_eq!(session_cookie["path"], "/");
    }

    #[test]
    fn origin_of_extracts_serialized_origins() {
        assert_eq!(
            origin_of("http://127.0.0.1:8080/login?x=1"),
            "http://127.0.0.1:8080"
        );
        assert_eq!(origin_of("about:blank"), "null");
        assert_eq!(origin_of("not a url"), "");
    }
}
