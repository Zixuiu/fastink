//! Real CDP implementations of the `upload` and `download` page actions.
//!
//! Upload calls `DOM.setFileInputFiles` on the resolved `<input type=file>`
//! and reads `input.files` back to verify the browser accepted every file.
//! Download sets `Browser.setDownloadBehavior` to a directory inside
//! `OBSCURA_DOWNLOAD_DIR`, clicks the resolved element and watches the CDP
//! download events until the file lands on disk. Server-side path policy
//! (root containment, traversal/symlink rejection, size caps, denylist) lives
//! in `control::file_transfer`; failures carry a concrete reason.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{json, Value};

use super::page::Page;
use super::page_ops::{self, Seed};
use crate::control::file_transfer;
use crate::control::{ActionResult, Locator, StateChange};

const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(35);

async fn query_node_id(page: &Page, selector: &str) -> Result<u64, String> {
    let document = page
        .cdp
        .call("DOM.getDocument", json!({"depth": 0}), Some(&page.session))
        .await
        .map_err(|error| format!("DOM.getDocument failed: {error}"))?;
    let root = document
        .get("root")
        .and_then(|root| root.get("nodeId"))
        .and_then(Value::as_u64)
        .ok_or_else(|| "DOM.getDocument returned no root".to_string())?;
    let matched = page
        .cdp
        .call(
            "DOM.querySelector",
            json!({"nodeId": root, "selector": selector}),
            Some(&page.session),
        )
        .await
        .map_err(|error| format!("DOM.querySelector failed: {error}"))?;
    let node_id = matched.get("nodeId").and_then(Value::as_u64).unwrap_or(0);
    if node_id == 0 {
        return Err(format!("selector `{selector}` matched no element"));
    }
    Ok(node_id)
}

pub async fn upload(
    page: &Page,
    session: &str,
    locator: &Locator,
    files: &[String],
    dom: &mut page_ops::PageRefs,
) -> ActionResult {
    let action = "upload";
    let before = page_ops::digest(page).await;
    let fail = |reason: String, before: Option<crate::control::StateDigest>| {
        ActionResult::failure(action, reason)
            .with_session(session)
            .with_state(StateChange::between(before.clone(), before))
    };
    let root = match file_transfer::upload_root() {
        Ok(root) => root,
        Err(reason) => return fail(reason, before),
    };
    if files.is_empty() {
        return fail("upload needs a non-empty `files` array".into(), before);
    }
    if files.len() > file_transfer::MAX_UPLOAD_FILES {
        return fail(
            format!(
                "upload accepts at most {} files per call",
                file_transfer::MAX_UPLOAD_FILES
            ),
            before,
        );
    }
    let max_single = file_transfer::max_upload_bytes();
    let max_total = file_transfer::max_upload_total_bytes();
    let mut resolved: Vec<(PathBuf, u64)> = Vec::with_capacity(files.len());
    let mut total = 0u64;
    for raw in files {
        match file_transfer::resolve_upload_file(&root, raw, max_single) {
            Ok((path, size)) => {
                total = total.saturating_add(size);
                if total > max_total {
                    return fail(
                        format!(
                            "upload total size {total} bytes exceeds the {max_total} byte limit"
                        ),
                        before,
                    );
                }
                resolved.push((path, size));
            }
            Err(reason) => return fail(reason, before),
        }
    }
    let resolved_target = match page_ops::resolve(page, locator, dom).await {
        Ok(resolved) => resolved,
        Err(error) => return fail(error.to_string(), before),
    };
    let token = format!(
        "u-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    );
    let handle = match browser_core::dom::script::element_script(&resolved_target.query) {
        Ok(handle) => handle,
        Err(error) => return fail(error.to_string(), before),
    };
    let tag_script = format!(
        r#"(() => {{
            const el = {handle};
            if (!el) return 'missing';
            if (!(el instanceof HTMLInputElement) || el.type !== 'file') return 'not-file-input';
            el.setAttribute('data-fastink-upload-target', {token});
            return 'ok';
        }})()"#,
        handle = handle,
        token = Value::String(token.clone())
    );
    match page.evaluate(&tag_script).await {
        Ok(Value::String(value)) if value == "ok" => {}
        Ok(Value::String(value)) if value == "not-file-input" => {
            return fail("locator target is not an <input type=file>".into(), before)
        }
        Ok(_) => return fail("locator matched no element".into(), before),
        Err(error) => return fail(format!("target check failed: {error}"), before),
    }
    let selector = format!("[data-fastink-upload-target=\"{token}\"]");
    let node_id = match query_node_id(page, &selector).await {
        Ok(node_id) => node_id,
        Err(reason) => return fail(reason, before),
    };
    let paths: Vec<String> = resolved
        .iter()
        .map(|(path, _)| path.to_string_lossy().into_owned())
        .collect();
    let _ = page
        .cdp
        .call("DOM.enable", json!({}), Some(&page.session))
        .await;
    if let Err(error) = page
        .cdp
        .call(
            "DOM.setFileInputFiles",
            json!({"files": paths, "nodeId": node_id}),
            Some(&page.session),
        )
        .await
    {
        return fail(format!("setFileInputFiles failed: {error}"), before);
    }
    let read_script = format!(
        r#"(() => {{
            const el = document.querySelector({selector});
            if (!el || !el.files) return [];
            const files = Array.from(el.files).map(file => ({{
                name: file.name,
                size: file.size,
                type: file.type || ''
            }}));
            el.removeAttribute('data-fastink-upload-target');
            return files;
        }})()"#,
        selector = Value::String(selector.clone())
    );
    let input_files = match page.evaluate(&read_script).await {
        Ok(Value::Array(items)) => items,
        Ok(_) => Vec::new(),
        Err(error) => return fail(format!("reading input.files failed: {error}"), before),
    };
    if input_files.len() != resolved.len() {
        return fail(
            format!(
                "upload verification failed: input.files has {} entries, expected {}",
                input_files.len(),
                resolved.len()
            ),
            before,
        );
    }
    let mut uploaded = Vec::with_capacity(resolved.len());
    for ((path, size), entry) in resolved.iter().zip(input_files.iter()) {
        let expected_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_string();
        let browser_name = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let browser_size = entry
            .get("size")
            .and_then(Value::as_u64)
            .unwrap_or(u64::MAX);
        if browser_name != expected_name || browser_size != *size {
            return fail(
                format!(
                    "upload verification failed: browser reports `{browser_name}` ({browser_size} bytes), expected `{expected_name}` ({size} bytes)"
                ),
                before,
            );
        }
        let (sha256, _) = match file_transfer::sha256_file(path) {
            Ok(digest) => digest,
            Err(reason) => return fail(reason, before),
        };
        uploaded.push(json!({
            "name": expected_name,
            "path": path.to_string_lossy(),
            "size": size,
            "sha256": sha256,
        }));
    }
    let after = page_ops::digest(page).await;
    let change = StateChange::between(before, after);
    let count = uploaded.len();
    ActionResult::success(action)
        .with_session(session)
        .with_state(change)
        .with_data(json!({
            "count": count,
            "files": uploaded,
            "input_files": input_files,
            "target": resolved_target.element,
        }))
}

type FileSnapshot = Vec<(PathBuf, u64, SystemTime)>;

fn file_snapshot(dir: &Path) -> FileSnapshot {
    let mut snapshot = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Ok(metadata) = entry.metadata() {
                if metadata.is_file() {
                    snapshot.push((
                        entry.path(),
                        metadata.len(),
                        metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    ));
                }
            }
        }
    }
    snapshot
}

fn changed_file_after(
    dir: &Path,
    baseline: &FileSnapshot,
    since: SystemTime,
) -> Option<(PathBuf, u64)> {
    let entries = std::fs::read_dir(dir).ok()?;
    let mut best: Option<(SystemTime, PathBuf, u64)> = None;
    for entry in entries.flatten() {
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        let size = metadata.len();
        if size == 0 {
            continue;
        }
        let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        if modified + Duration::from_millis(500) < since {
            continue;
        }
        let path = entry.path();
        let known = baseline
            .iter()
            .any(|(path0, size0, time0)| path0 == &path && *size0 == size && *time0 == modified);
        if known {
            continue;
        }
        if best
            .as_ref()
            .map(|(time, _, _)| modified > *time)
            .unwrap_or(true)
        {
            best = Some((modified, path, size));
        }
    }
    best.map(|(_, path, size)| (path, size))
}

async fn download_element_info(page: &Page, handle: &str) -> Option<(String, String)> {
    let script = format!(
        r#"(() => {{
            const el = {handle};
            if (!el) return null;
            const anchor = el.closest ? (el.closest('a') || el) : el;
            const href = anchor && anchor.href ? String(anchor.href) : '';
            const download = el.getAttribute ? String(el.getAttribute('download') || '') : '';
            return {{ href: href, download: download }};
        }})()"#,
        handle = handle
    );
    match page.evaluate(&script).await {
        Ok(value) if value.is_object() => {
            let href = value
                .get("href")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let download = value
                .get("download")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            if href.is_empty() {
                None
            } else {
                Some((href, download))
            }
        }
        _ => None,
    }
}

fn content_disposition_filename(
    headers: &std::collections::HashMap<String, String>,
) -> Option<String> {
    let value = headers.get("content-disposition")?;
    let lower = value.to_ascii_lowercase();
    for marker in ["filename*=utf-8''", "filename*=", "filename="] {
        if let Some(index) = lower.find(marker) {
            let rest = &value[index + marker.len()..];
            let trimmed = rest.trim_start();
            let name = if let Some(stripped) = trimmed.strip_prefix('"') {
                stripped.split('"').next().unwrap_or_default().to_string()
            } else {
                trimmed
                    .split(';')
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_string()
            };
            let name = name.rsplit('/').next().unwrap_or_default().to_string();
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    None
}

fn unique_download_path(dir: &Path, name: &str) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let stem = Path::new(name)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("download");
    let extension = Path::new(name).extension().and_then(|value| value.to_str());
    for index in 1..1000 {
        let next = match extension {
            Some(extension) => format!("{stem} ({index}).{extension}"),
            None => format!("{stem} ({index})"),
        };
        let path = dir.join(next);
        if !path.exists() {
            return path;
        }
    }
    dir.join(name)
}

pub async fn download(
    page: &Page,
    session: &str,
    locator: &Locator,
    save_dir: Option<&str>,
    seed: &Seed,
    dom: &mut page_ops::PageRefs,
) -> ActionResult {
    let action = "download";
    let root = match file_transfer::download_root() {
        Ok(root) => root,
        Err(reason) => return ActionResult::failure(action, reason).with_session(session),
    };
    let target_dir = match file_transfer::resolve_download_dir(&root, save_dir) {
        Ok(dir) => dir,
        Err(reason) => return ActionResult::failure(action, reason).with_session(session),
    };
    let max_bytes = file_transfer::max_download_bytes();
    let element_info = match page_ops::resolve(page, locator, dom).await {
        Ok(resolved) => match browser_core::dom::script::element_script(&resolved.query) {
            Ok(handle) => download_element_info(page, &handle).await,
            Err(_) => None,
        },
        Err(error) => {
            return ActionResult::failure(action, error.to_string()).with_session(session)
        }
    };
    let before_url = page_ops::digest(page).await.map(|digest| digest.url);
    let download_path = target_dir.to_string_lossy().into_owned();
    let mut configured = page
        .cdp
        .call(
            "Page.setDownloadBehavior",
            json!({"behavior": "allow", "downloadPath": download_path}),
            Some(&page.session),
        )
        .await
        .is_ok();
    configured |= page
        .cdp
        .call(
            "Browser.setDownloadBehavior",
            json!({
                "behavior": "allow",
                "downloadPath": download_path,
                "eventsEnabled": true,
            }),
            None,
        )
        .await
        .is_ok();
    if !configured {
        return ActionResult::failure(action, "cannot configure the download directory")
            .with_session(session);
    }
    let baseline = file_snapshot(&target_dir);
    let mut events = page.cdp.subscribe();
    let started_at = SystemTime::now();
    let clicked = page_ops::click(page, session, locator, seed, dom).await;
    if !clicked.ok {
        return ActionResult::failure(
            action,
            format!(
                "click to start download failed: {}",
                clicked.reason.unwrap_or_default()
            ),
        )
        .with_session(session);
    }
    // Engines that support browser downloads announce a download event; give
    // that a short window, then fall back to the link target below.
    let mut deadline = Instant::now() + Duration::from_millis(1000);
    let mut guid: Option<String> = None;
    let mut suggested: Option<String> = None;
    let mut completed = false;
    let mut failure: Option<String> = None;
    let mut last_seen: Option<(PathBuf, u64)> = None;
    let mut landed: Option<PathBuf> = None;
    while Instant::now() < deadline {
        if let Some((path, size)) = changed_file_after(&target_dir, &baseline, started_at) {
            if last_seen.as_ref() == Some(&(path.clone(), size)) {
                landed = Some(path);
                completed = true;
                break;
            }
            last_seen = Some((path, size));
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        let slice = remaining.min(Duration::from_millis(120));
        match tokio::time::timeout(slice, events.recv()).await {
            Ok(Ok(event)) => {
                let method = event.method.as_str();
                if method.ends_with("downloadWillBegin") {
                    deadline = Instant::now() + DOWNLOAD_TIMEOUT;
                    let event_guid = event
                        .params
                        .get("guid")
                        .and_then(Value::as_str)
                        .map(str::to_string);
                    if guid.is_none() || event_guid == guid {
                        guid = event_guid;
                        suggested = event
                            .params
                            .get("suggestedFilename")
                            .and_then(Value::as_str)
                            .map(str::to_string);
                    }
                } else if method.ends_with("downloadProgress") {
                    deadline = Instant::now() + DOWNLOAD_TIMEOUT;
                    let event_guid = event
                        .params
                        .get("guid")
                        .and_then(Value::as_str)
                        .map(str::to_string);
                    if guid.is_some() && event_guid != guid {
                        continue;
                    }
                    let state = event
                        .params
                        .get("state")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let received = event
                        .params
                        .get("receivedBytes")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    if received > max_bytes {
                        if let Some(guid) = &guid {
                            let _ = page
                                .cdp
                                .call("Browser.cancelDownload", json!({"guid": guid}), None)
                                .await;
                        }
                        failure = Some(format!(
                            "download is {received} bytes, above the {max_bytes} byte limit"
                        ));
                        break;
                    }
                    if state == "completed" {
                        completed = true;
                        break;
                    }
                    if state == "canceled" {
                        failure = Some("download was canceled before completing".into());
                        break;
                    }
                }
            }
            Ok(Err(tokio::sync::broadcast::error::RecvError::Lagged(_))) => continue,
            Ok(Err(_)) => {
                failure = Some("download event stream closed".into());
                break;
            }
            Err(_) => {}
        }
    }
    if !completed {
        if let Some((path, _)) = changed_file_after(&target_dir, &baseline, started_at) {
            let _ = std::fs::remove_file(path);
        }
        if failure.is_none() {
            // Engine has no browser download manager: fetch the link target
            // over the page's CDP session and land it in the download dir.
            if let Some((href, download_attr)) = element_info {
                if href.starts_with("http://") || href.starts_with("https://") {
                    if let Some(before) = before_url.as_deref() {
                        let current = page_ops::digest(page)
                            .await
                            .map(|digest| digest.url)
                            .unwrap_or_default();
                        if current != before {
                            let _ = page.goto(before, Duration::from_secs(10)).await;
                        }
                    }
                    match page.goto(&href, Duration::from_secs(20)).await {
                        Ok(response) => {
                            if response.status >= 400 {
                                failure =
                                    Some(format!("download URL returned HTTP {}", response.status));
                            } else {
                                let body = response.body.unwrap_or_default();
                                if body.len() as u64 > max_bytes {
                                    failure = Some(format!(
                                        "downloaded file is {} bytes, above the {max_bytes} byte limit",
                                        body.len()
                                    ));
                                } else {
                                    let preferred =
                                        file_transfer::sanitize_download_name(download_attr.trim())
                                            .ok()
                                            .map(str::to_string)
                                            .or_else(|| {
                                                content_disposition_filename(&response.headers)
                                                    .and_then(|name| {
                                                        file_transfer::sanitize_download_name(&name)
                                                            .ok()
                                                            .map(str::to_string)
                                                    })
                                            })
                                            .or_else(|| {
                                                url::Url::parse(&href).ok().and_then(|url| {
                                                    url.path_segments().and_then(|mut segments| {
                                                        segments
                                                            .next_back()
                                                            .map(str::to_string)
                                                            .filter(|name| !name.is_empty())
                                                    })
                                                })
                                            })
                                            .unwrap_or_else(|| "download.bin".to_string());
                                    let name =
                                        match file_transfer::sanitize_download_name(&preferred) {
                                            Ok(name) => name.to_string(),
                                            Err(reason) => {
                                                return ActionResult::failure(action, reason)
                                                    .with_session(session)
                                            }
                                        };
                                    let path = unique_download_path(&target_dir, &name);
                                    if let Err(error) = std::fs::write(&path, &body) {
                                        return ActionResult::failure(
                                            action,
                                            format!("cannot write downloaded file: {error}"),
                                        )
                                        .with_session(session);
                                    }
                                    if let Some(before) = before_url.as_deref() {
                                        let current = page_ops::digest(page)
                                            .await
                                            .map(|digest| digest.url)
                                            .unwrap_or_default();
                                        if current != before {
                                            let _ =
                                                page.goto(before, Duration::from_secs(10)).await;
                                        }
                                    }
                                    let (sha256, bytes) = match file_transfer::sha256_file(&path) {
                                        Ok(digest) => digest,
                                        Err(reason) => {
                                            return ActionResult::failure(action, reason)
                                                .with_session(session)
                                        }
                                    };
                                    let final_name = path
                                        .file_name()
                                        .map(|value| value.to_string_lossy().into_owned())
                                        .unwrap_or_default();
                                    return ActionResult::success(action)
                                        .with_session(session)
                                        .with_data(json!({
                                            "path": path.to_string_lossy(),
                                            "name": final_name,
                                            "bytes": bytes,
                                            "sha256": sha256,
                                            "save_dir": target_dir.to_string_lossy(),
                                        }));
                                }
                            }
                        }
                        Err(error) => {
                            failure = Some(format!("cannot fetch download target: {error:?}"));
                        }
                    }
                }
            }
        }
        return ActionResult::failure(
            action,
            failure.unwrap_or_else(|| "download did not start or complete".into()),
        )
        .with_session(session);
    }
    let path = if let Some(path) = landed {
        path
    } else if let Some(name) = suggested
        .as_deref()
        .and_then(|name| file_transfer::sanitize_download_name(name).ok())
    {
        let candidate = target_dir.join(name);
        if candidate.is_file() {
            candidate
        } else if let Some((path, _)) = changed_file_after(&target_dir, &baseline, started_at) {
            path
        } else {
            return ActionResult::failure(
                action,
                format!("downloaded file `{name}` was not found in the download directory"),
            )
            .with_session(session);
        }
    } else {
        match changed_file_after(&target_dir, &baseline, started_at) {
            Some((path, _)) => path,
            None => {
                return ActionResult::failure(
                    action,
                    "download completed but no file appeared in the download directory",
                )
                .with_session(session)
            }
        }
    };
    let metadata = match std::fs::metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) => {
            return ActionResult::failure(action, format!("cannot stat downloaded file: {error}"))
                .with_session(session)
        }
    };
    if metadata.len() > max_bytes {
        let _ = std::fs::remove_file(&path);
        return ActionResult::failure(
            action,
            format!(
                "downloaded file is {} bytes, above the {max_bytes} byte limit",
                metadata.len()
            ),
        )
        .with_session(session);
    }
    let (sha256, bytes) = match file_transfer::sha256_file(&path) {
        Ok(digest) => digest,
        Err(reason) => return ActionResult::failure(action, reason).with_session(session),
    };
    let final_name = path
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_default();
    ActionResult::success(action)
        .with_session(session)
        .with_data(json!({
            "path": path.to_string_lossy(),
            "name": final_name,
            "bytes": bytes,
            "sha256": sha256,
            "save_dir": target_dir.to_string_lossy(),
        }))
}
