//! `fastink-engine mcp` and `fastink-engine render`: the same binary that
//! serves `/render` also speaks MCP on stdio and renders one URL from the
//! command line. Both are thin HTTP clients of a running service; they never
//! start a browser or an engine worker.

use std::error::Error;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const PROTOCOL_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];
const LATEST_PROTOCOL: &str = "2025-06-18";

const INSTRUCTIONS: &str = "\
Use the `render` tool to fetch a page through the local FastInk engine and get \
its readable content. The engine renders with one fixed browser identity; \
challenge pages come back as a tool error instead of content. For interactive \
work open a session with `page_open`, drive it with `page_navigate`, \
`page_snapshot`, `page_click`, `page_fill`, `page_type_text`, `page_press_key`, \
`page_scroll`, `page_wait`, `page_screenshot`, `page_upload` and `page_download`, then \
close it with \
`page_close`; when the worker or browser process dies mid-session, \
`page_recover` rebuilds the page under the same session_id (reopening the \
last URL, optionally restoring cookies/localStorage); run a natural-language \
task with `page_task`; every step returns an ActionResult with ok, reason, \
attempts and the error class (TimeoutError/Missing/Stale/Crashed/Failure). \
Any action accepts `wait_for` (selector, text, network_idle or js) to wait for \
a dynamic page condition; `page_scroll` can scroll a locator into view or \
scroll to the bottom waiting for lazy content. Use `dom_query` to locate \
elements on a page by CSS selector, id, text, XPath, ARIA role, snapshot ref, \
viewport point or layout box.";

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct Config {
    pub endpoint: String,
    pub policy: String,
}

fn client() -> Result<reqwest::Client, Box<dyn Error>> {
    Ok(reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()?)
}

async fn body_json(response: reqwest::Response) -> Value {
    match response.bytes().await {
        Ok(raw) => serde_json::from_slice(&raw).unwrap_or(Value::Null),
        Err(_) => Value::Null,
    }
}

fn render_url(config: &Config, url: &str) -> reqwest::Url {
    let base = config.endpoint.trim_end_matches('/');
    let mut target = reqwest::Url::parse(&format!("{base}/render")).expect("configured endpoint");
    target
        .query_pairs_mut()
        .append_pair("url", url)
        .append_pair("policy", &config.policy);
    target
}

/// `fastink-engine render <url>`: one `/render` call, printing the snapshot
/// text (or the JSON body with `--json`). A non-200 reply is an error.
pub async fn render(config: &Config, url: &str, as_json: bool) -> Result<(), Box<dyn Error>> {
    let response = client()?.get(render_url(config, url)).send().await?;
    let status = response.status();
    let body = body_json(response).await;
    if as_json {
        println!("{}", serde_json::to_string_pretty(&body)?);
    }
    if !status.is_success() {
        let name = body
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("render failed");
        return Err(format!("service returned {status}: {name}").into());
    }
    if !as_json {
        let text = body
            .get("snapshot")
            .and_then(Value::as_str)
            .unwrap_or_default();
        println!("{text}");
    }
    Ok(())
}

/// `fastink-engine mcp`: a stdio MCP server exposing one tool, `render`.
pub async fn serve(config: &Config) -> Result<(), Box<dyn Error>> {
    let http = client()?;
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut stdout = tokio::io::stdout();
    while let Some(line) = lines.next_line().await? {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(response) = handle(&http, config, &message).await else {
            continue;
        };
        stdout.write_all(response.to_string().as_bytes()).await?;
        stdout.write_all(b"\n").await?;
        stdout.flush().await?;
    }
    Ok(())
}

async fn handle(http: &reqwest::Client, config: &Config, message: &Value) -> Option<Value> {
    let method = message.get("method").and_then(Value::as_str)?;
    let id = message.get("id").cloned()?;
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => Ok(initialize(&params)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools()})),
        "tools/call" => call_tool(http, config, &params).await,
        other => Err((-32601, format!("method not found: {other}"))),
    };
    Some(match result {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err((code, message)) => {
            json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
        }
    })
}

fn initialize(params: &Value) -> Value {
    let requested = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or(LATEST_PROTOCOL);
    let version = if PROTOCOL_VERSIONS.contains(&requested) {
        requested
    } else {
        LATEST_PROTOCOL
    };
    json!({
        "protocolVersion": version,
        "capabilities": {"tools": {"listChanged": false}},
        "serverInfo": {"name": "fastink", "title": "FastInk", "version": VERSION},
        "instructions": INSTRUCTIONS,
    })
}

fn render_tool() -> Value {
    json!({
        "name": "render",
        "title": "Render a URL to text",
        "description": "Fetch an http(s) URL through the local FastInk engine and return the page content. Rendering uses the engine's fixed browser identity; a challenge or fetch failure is reported as a tool error.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "url": {"type": "string", "description": "Absolute http or https URL to render."}
            },
            "required": ["url"],
            "additionalProperties": false
        },
        "annotations": {"readOnlyHint": true, "openWorldHint": true}
    })
}

fn dom_query_tool() -> Value {
    json!({
        "name": "dom_query",
        "title": "Locate DOM elements",
        "description": "Locate elements on a page through the local FastInk engine. Query kinds: {\"kind\":\"css\",\"selector\":\"h1\",\"all\":false}, {\"kind\":\"id\",\"id\":\"go\"}, {\"kind\":\"text\",\"text\":\"Sign in\",\"exact\":false,\"tag\":\"button\"}, {\"kind\":\"xpath\",\"expression\":\"//li[@data-kind=\'b\']\",\"all\":false}, {\"kind\":\"role\",\"role\":\"button\",\"name\":\"Submit order\",\"exact\":false}, {\"kind\":\"ref\",\"ref_id\":\"e1\"}, {\"kind\":\"point\",\"x\":10,\"y\":20} (elementFromPoint hit-test) and {\"kind\":\"box\",\"selector\":\"h1\"} (layout box). Returns the matching elements with tag, id, classes, text and, on live pages, their rect.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "url": {"type": "string", "description": "Absolute http or https URL of the page to inspect."},
                "query": {"type": "object", "description": "Locator query, e.g. {\"kind\":\"css\",\"selector\":\"h1\"}."},
                "backend": {"type": "string", "enum": ["static", "live"], "description": "static (default) parses the fetched HTML; live renders the page so point and box queries have real layout."}
            },
            "required": ["url", "query"],
            "additionalProperties": false
        },
        "annotations": {"readOnlyHint": true, "openWorldHint": true}
    })
}

/// `POST /dom/query` on the running service; shared by the MCP tool and the
/// `dom` subcommand.
pub async fn post_dom_query(
    config: &Config,
    payload: &Value,
) -> Result<(reqwest::StatusCode, Value), Box<dyn Error>> {
    let base = config.endpoint.trim_end_matches('/');
    let response = client()?
        .post(format!("{base}/dom/query"))
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(serde_json::to_string(payload)?)
        .send()
        .await?;
    let status = response.status();
    let body = body_json(response).await;
    Ok((status, body))
}

fn page_tool(name: &str, title: &str, description: &str, schema: Value) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": description,
        "inputSchema": schema,
        "annotations": {"readOnlyHint": false, "openWorldHint": true}
    })
}

fn session_property() -> Value {
    json!({"type": "string", "description": "Session id returned by page_open."})
}

fn wait_for_property() -> Value {
    json!({
        "type": "object",
        "description": "Condition to wait for: {\"kind\":\"selector\",\"selector\":\"#app\",\"state\":\"present\"|\"absent\"|\"visible\"|\"hidden\"}, {\"kind\":\"text\",\"text\":\"Done\",\"state\":\"present\"|\"absent\"}, {\"kind\":\"network_idle\",\"idle_ms\":500} or {\"kind\":\"js\",\"expression\":\"window.ready === true\"}. Aliases appear/disappear are accepted for present/absent.",
        "properties": {
            "kind": {"type": "string", "enum": ["selector", "text", "network_idle", "js"]},
            "selector": {"type": "string", "description": "CSS selector for kind=selector."},
            "state": {"type": "string", "enum": ["present", "absent", "visible", "hidden", "appear", "disappear"], "description": "Desired state (default present)."},
            "text": {"type": "string", "description": "Page text for kind=text."},
            "idle_ms": {"type": "integer", "description": "Quiet window in ms for kind=network_idle (default 500)."},
            "expression": {"type": "string", "description": "JS expression for kind=js."}
        },
        "required": ["kind"],
        "additionalProperties": false
    })
}

fn scroll_locator_property() -> Value {
    json!({
        "type": "object",
        "description": "Element to scroll into view, using the same locator channels as page_click.",
        "properties": locator_fields(),
        "additionalProperties": false
    })
}

fn locator_fields() -> Value {
    json!({
        "selector": {"type": "string", "description": "CSS selector (alias: css)."},
        "css": {"type": "string", "description": "CSS selector alias for selector."},
        "ref": {"type": "string", "description": "Snapshot ref id (e1..eN) from page_snapshot (alias: element_ref)."},
        "element_ref": {"type": "string", "description": "Snapshot ref alias for ref."},
        "role": {"type": "string", "description": "ARIA role, e.g. button or link."},
        "name": {"type": "string", "description": "Accessible name to narrow the role match."},
        "text": {"type": "string", "description": "Visible text to match."},
        "exact": {"type": "boolean", "description": "Require exact role name / text match."},
        "tag": {"type": "string", "description": "Restrict the text channel to this tag name."},
        "xpath": {"type": "string", "description": "XPath expression."},
        "x": {"type": "number", "description": "Viewport x coordinate."},
        "y": {"type": "number", "description": "Viewport y coordinate."},
        "ambiguity": {"type": "string", "enum": ["error", "first"], "description": "Multi-match policy; default error."},
        "timeout_ms": {"type": "integer", "description": "Poll until an element appears, at most this many milliseconds."}
    })
}

fn locator_property() -> Value {
    json!({
        "type": "object",
        "description": "Multi-channel locator tried in priority order: ref > selector/css > role > text > xpath > x/y. Existing single-channel locators keep working; mixed channels are allowed.",
        "properties": locator_fields(),
        "additionalProperties": false
    })
}

fn with_flat_locator_properties(mut schema: Value) -> Value {
    if let (Some(properties), Some(fields)) = (
        schema.get_mut("properties").and_then(Value::as_object_mut),
        locator_fields().as_object().cloned(),
    ) {
        for (key, value) in fields {
            properties.entry(key).or_insert(value);
        }
    }
    schema
}

fn page_tools() -> Vec<Value> {
    vec![
        page_tool(
            "page_open",
            "Open a browser page",
            "Open a live browser page session and return its session_id. Close it with page_close when done.",
            json!({"type": "object", "properties": {}, "additionalProperties": false}),
        ),
        page_tool(
            "page_navigate",
            "Navigate a page session",
            "Navigate an open page session to an http(s) URL and report the resulting state change. Optionally wait for a dynamic condition (wait_for) with timeout_ms before reporting success; SPA pushState routes are reflected in snapshot.",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "url": {"type": "string", "description": "Absolute http or https URL."},
                    "wait_for": wait_for_property(),
                    "timeout_ms": {"type": "integer", "description": "Timeout in ms for wait_for (default 10000, max 120000)."}
                },
                "required": ["session_id", "url"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_snapshot",
            "Snapshot a page session",
            "Return the page state: url, title, readiness, aria tree, element refs and DOM hash.",
            json!({
                "type": "object",
                "properties": {"session_id": session_property()},
                "required": ["session_id"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_click",
            "Click an element",
            "Humanized click on the element resolved by the locator priority chain (ref > selector/css > role > text > xpath > x/y). Accepts a nested locator object or flat locator fields.",
            with_flat_locator_properties(json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "locator": locator_property()
                },
                "required": ["session_id"],
                "additionalProperties": false
            })),
        ),
        page_tool(
            "page_fill",
            "Fill a form field",
            "Click the field, replace its content with the given text via real key events and verify the read-back value.",
            with_flat_locator_properties(json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "locator": locator_property(),
                    "text": {"type": "string"}
                },
                "required": ["session_id", "text"],
                "additionalProperties": false
            })),
        ),
        page_tool(
            "page_type_text",
            "Type into the focused element",
            "Type text into the currently focused editable element using humanized key events.",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "text": {"type": "string"}
                },
                "required": ["session_id", "text"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_press_key",
            "Press a key",
            "Dispatch a key press such as Enter, Tab, Escape, ArrowDown or Control+a.",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "key": {"type": "string"}
                },
                "required": ["session_id", "key"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_scroll",
            "Scroll the page",
            "Scroll the page: humanized wheel scroll by delta_px (positive scrolls down), scroll a locator element into view, or scroll to the bottom waiting for lazy content with to_bottom (bounded by max_steps and timeout_ms).",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "delta_px": {"type": "integer", "description": "Wheel scroll delta; positive scrolls down."},
                    "locator": scroll_locator_property(),
                    "to_bottom": {"type": "boolean", "description": "Scroll to the bottom repeatedly, waiting for lazy content."},
                    "max_steps": {"type": "integer", "description": "Maximum scroll steps for to_bottom (default 10, max 100)."},
                    "block": {"type": "string", "enum": ["start", "center", "end", "nearest"], "description": "scrollIntoView block for a locator scroll (default center)."},
                    "timeout_ms": {"type": "integer", "description": "Total timeout in ms for to_bottom (default 10000, max 120000)."},
                    "wait_for": wait_for_property()
                },
                "required": ["session_id"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_wait",
            "Wait for a page condition",
            "Wait until a page condition holds: a CSS selector appears/disappears, page text appears/disappears, the network stays idle for N ms, or a JS expression is truthy. Times out with a Missing or TimeoutError classification.",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "wait_for": wait_for_property(),
                    "timeout_ms": {"type": "integer", "description": "Timeout in ms (default 10000, max 120000)."}
                },
                "required": ["session_id", "wait_for"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_screenshot",
            "Screenshot the page",
            "Capture the page as a PNG (base64) and report its byte size and dimensions.",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "full_page": {"type": "boolean"}
                },
                "required": ["session_id"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_cookies",
            "Manage session cookies",
            "Get, set or clear cookies in one page session's isolated cookie jar. Set needs name, value and a domain or url; every cookie is reported with domain, path, expires, http_only, secure and same_site.",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "action": {
                        "type": "string",
                        "enum": ["get", "set", "clear"],
                        "description": "get lists the session's cookies, set stores one cookie, clear drops them all."
                    },
                    "name": {"type": "string", "description": "Cookie name for set."},
                    "value": {"type": "string", "description": "Cookie value for set."},
                    "domain": {"type": "string", "description": "Cookie domain for set (alternative to url)."},
                    "url": {"type": "string", "description": "http(s) URL the cookie belongs to (alternative to domain)."},
                    "path": {"type": "string", "description": "Cookie path, defaults to `/`."},
                    "expires": {"type": "number", "description": "Expiry as unix seconds; omit for a session cookie."},
                    "httpOnly": {"type": "boolean"},
                    "secure": {"type": "boolean"},
                    "sameSite": {"type": "string", "enum": ["Lax", "Strict", "None"]}
                },
                "required": ["session_id", "action"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_state",
            "Save or restore login state",
            "Save, load or clear a named login state (cookies + localStorage) for one page session. Requires OBSCURA_STATE_DIR on the service; loading restores cookies and localStorage and reloads the saved page.",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "action": {"type": "string", "enum": ["save", "load", "clear"]},
                    "name": {"type": "string", "description": "State name (ASCII letters, digits, - _ . up to 64 chars)."}
                },
                "required": ["session_id", "action", "name"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_upload",
            "Upload files into a file input",
            "Set an <input type=file> to server-side files inside OBSCURA_UPLOAD_DIR via CDP DOM.setFileInputFiles and verify input.files read-back. Path policy: no `..` traversal or symlink escape, extension denylist and size caps; returns path, size and sha256 per file. Fails with 422 when OBSCURA_UPLOAD_DIR is unset.",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "locator": locator_property(),
                    "files": {
                        "type": "array",
                        "items": {"type": "string"},
                        "description": "Server-side file paths inside OBSCURA_UPLOAD_DIR (absolute or relative to it)."
                    }
                },
                "required": ["session_id", "locator", "files"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_download",
            "Download a file from the page",
            "Click the element resolved by selector or ref, capture the browser download into OBSCURA_DOWNLOAD_DIR (optional relative save_dir) and return the absolute path, byte size and sha256. Fails with 422 when OBSCURA_DOWNLOAD_DIR is unset or save_dir escapes it.",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "locator": locator_property(),
                    "save_dir": {
                        "type": "string",
                        "description": "Optional relative subdirectory inside OBSCURA_DOWNLOAD_DIR."
                    }
                },
                "required": ["session_id", "locator"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_close",
            "Close a page session",
            "Close the page session and release its browser slot.",
            json!({
                "type": "object",
                "properties": {"session_id": session_property()},
                "required": ["session_id"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_recover",
            "Recover a crashed page session",
            "Rebuild the page/context under the existing session_id after the worker or browser process died, reopening its last URL and optionally restoring cookies and localStorage.",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "url": {"type": "string", "description": "URL to reopen; defaults to the last URL the session visited."},
                    "reopen": {"type": "boolean", "description": "Reopen the last URL after rebuilding (default true)."},
                    "restore": {
                        "type": "object",
                        "description": "Cookie pairs (name=value) and localStorage entries to reinstate after recovery.",
                        "properties": {
                            "cookies": {"type": "array", "items": {"type": "string"}},
                            "local_storage": {"type": "object", "additionalProperties": {"type": "string"}}
                        },
                        "additionalProperties": false
                    }
                },
                "required": ["session_id"],
                "additionalProperties": false
            }),
        ),
        page_tool(
            "page_task",
            "Run a natural-language page task",
            "Plan and execute a natural-language task against a page (e.g. click a button, fill a field, take a screenshot). Returns every step with its action, resolution, result and error; a locate failure is retried once with a broader strategy. The built-in deterministic planner needs no model; failures fall back to it.",
            json!({
                "type": "object",
                "properties": {
                    "session_id": session_property(),
                    "task": {"type": "string", "description": "Natural-language task such as 点击登录按钮，在搜索框输入 Rust，然后截图."},
                    "url": {"type": "string", "description": "Optional absolute http(s) URL to navigate to before running the task."},
                    "limits": {
                        "type": "object",
                        "properties": {
                            "max_steps": {"type": "integer", "minimum": 1, "maximum": 50},
                            "timeout_ms": {"type": "integer", "minimum": 1, "maximum": 600000}
                        },
                        "additionalProperties": false
                    }
                },
                "required": ["task"],
                "additionalProperties": false
            }),
        ),
    ]
}

fn tools() -> Vec<Value> {
    let mut list = vec![render_tool(), dom_query_tool()];
    list.extend(page_tools());
    list
}

/// `POST /page/<op>` on the running service; shared by the MCP `page_*`
/// tools and the `page` CLI subcommand so both speak to the same BrowserPage.
pub async fn post_page(
    config: &Config,
    op: &str,
    payload: &Value,
) -> Result<(reqwest::StatusCode, Value), Box<dyn Error>> {
    let base = config.endpoint.trim_end_matches('/');
    let url = format!("{base}/page/{op}");
    let payload = if payload.is_object() {
        payload.clone()
    } else {
        json!({})
    };
    let response = client()?.post(url.as_str()).json(&payload).send().await?;
    let status = response.status();
    let body = body_json(response).await;
    Ok((status, body))
}

async fn call_page_tool(
    http: &reqwest::Client,
    config: &Config,
    name: &str,
    arguments: &Value,
) -> Result<Value, (i64, String)> {
    let _ = http;
    let op = name
        .strip_prefix("page_")
        .ok_or_else(|| (-32602, format!("unknown tool: {name}")))?;
    let (status, body) = match post_page(config, op, arguments).await {
        Ok(response) => response,
        Err(error) => {
            return Ok(tool_error(format!("{name} failed: {error}")));
        }
    };
    let ok = body.get("ok").and_then(Value::as_bool) == Some(true);
    let text = serde_json::to_string_pretty(&body).unwrap_or_else(|_| body.to_string());
    if ok {
        return Ok(json!({
            "content": [{"type": "text", "text": text}],
            "isError": false,
        }));
    }
    let reason = body
        .get("reason")
        .and_then(Value::as_str)
        .or_else(|| body.get("error").and_then(Value::as_str))
        .unwrap_or("action failed");
    let detail = match body.get("kind").and_then(Value::as_str) {
        Some(kind) => format!("{kind}: {reason}"),
        None => reason.to_string(),
    };
    Ok(tool_error(format!(
        "{name} failed ({status}): {detail}\n{text}"
    )))
}

async fn call_tool(
    http: &reqwest::Client,
    config: &Config,
    params: &Value,
) -> Result<Value, (i64, String)> {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    if name.starts_with("page_") {
        let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
        return call_page_tool(http, config, name, &arguments).await;
    }
    if name == "dom_query" {
        return call_dom_query(config, params).await;
    }
    if name != "render" {
        return Err((-32602, format!("unknown tool: {name}")));
    }
    let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
    let Some(url) = arguments.get("url").and_then(Value::as_str) else {
        return Err((-32602, "render needs a `url` string".into()));
    };
    let response = match http.get(render_url(config, url)).send().await {
        Ok(response) => response,
        Err(error) => {
            return Ok(tool_error(format!("render failed for {url}: {error}")));
        }
    };
    let status = response.status();
    let body = body_json(response).await;
    if status.is_success() && body.get("challenge_detected").and_then(Value::as_bool) != Some(true)
    {
        let text = body
            .get("snapshot")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        return Ok(json!({
            "content": [{"type": "text", "text": text}],
            "isError": false,
        }));
    }
    let detail = body
        .get("error")
        .and_then(Value::as_str)
        .unwrap_or("no error detail");
    if status.as_u16() == 409
        || body.get("challenge_detected").and_then(Value::as_bool) == Some(true)
    {
        return Ok(tool_error(format!(
            "challenge detected while rendering {url}: {detail}"
        )));
    }
    Ok(tool_error(format!(
        "render failed for {url}: HTTP {status}: {detail}"
    )))
}

async fn call_dom_query(config: &Config, params: &Value) -> Result<Value, (i64, String)> {
    let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
    if arguments.get("url").and_then(Value::as_str).is_none() {
        return Err((-32602, "dom_query needs a `url` string".into()));
    }
    if arguments.get("query").and_then(Value::as_object).is_none() {
        return Err((-32602, "dom_query needs a `query` object".into()));
    }
    let (status, body) = match post_dom_query(config, &arguments).await {
        Ok(response) => response,
        Err(error) => return Ok(tool_error(format!("dom_query failed: {error}"))),
    };
    if status.is_success() {
        let text = serde_json::to_string(&body).unwrap_or_default();
        return Ok(json!({
            "content": [{"type": "text", "text": text}],
            "isError": false,
        }));
    }
    let detail = body
        .get("error")
        .and_then(Value::as_str)
        .unwrap_or("no error detail");
    Ok(tool_error(format!(
        "dom_query failed: HTTP {status}: {detail}"
    )))
}

fn tool_error(message: String) -> Value {
    json!({
        "content": [{"type": "text", "text": message}],
        "isError": true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialize_echoes_supported_protocol_and_falls_back() {
        let reply = initialize(&json!({"protocolVersion": "2025-03-26"}));
        assert_eq!(reply["protocolVersion"], "2025-03-26");
        assert_eq!(reply["serverInfo"]["name"], "fastink");
        let reply = initialize(&json!({"protocolVersion": "1999-01-01"}));
        assert_eq!(reply["protocolVersion"], LATEST_PROTOCOL);
    }

    #[test]
    fn render_tool_requires_url() {
        let tool = render_tool();
        assert_eq!(tool["name"], "render");
        assert_eq!(tool["inputSchema"]["required"][0], "url");
    }

    #[test]
    fn render_url_carries_url_and_policy() {
        let config = Config {
            endpoint: "http://127.0.0.1:8793".into(),
            policy: "stealth".into(),
        };
        let url = render_url(&config, "https://example.com/a?b=1");
        assert_eq!(url.path(), "/render");
        let pairs: Vec<(String, String)> = url.query_pairs().into_owned().collect();
        assert!(pairs.contains(&("url".into(), "https://example.com/a?b=1".into())));
        assert!(pairs.contains(&("policy".into(), "stealth".into())));
    }

    #[test]
    fn tools_include_render_and_the_page_control_surface() {
        let listed = tools();
        let names: Vec<&str> = listed
            .iter()
            .filter_map(|tool| tool.get("name").and_then(Value::as_str))
            .collect();
        assert_eq!(names.first().copied(), Some("render"));
        for expected in [
            "dom_query",
            "page_open",
            "page_navigate",
            "page_snapshot",
            "page_click",
            "page_fill",
            "page_type_text",
            "page_press_key",
            "page_scroll",
            "page_wait",
            "page_screenshot",
            "page_cookies",
            "page_state",
            "page_upload",
            "page_download",
            "page_close",
            "page_recover",
            "page_task",
        ] {
            assert!(names.contains(&expected), "missing tool {expected}");
        }
        assert_eq!(names.len(), 19);
    }

    #[test]
    fn page_tool_schemas_require_a_session_and_locator_shape() {
        let listed = tools();
        let click = listed
            .iter()
            .find(|tool| tool["name"] == "page_click")
            .unwrap();
        assert_eq!(click["inputSchema"]["required"][0], "session_id");
        assert!(click["inputSchema"]["required"]
            .as_array()
            .unwrap()
            .iter()
            .all(|value| value != "locator"));
        assert_eq!(
            click["inputSchema"]["properties"]["locator"]["properties"]["ref"]["type"],
            "string"
        );
        for key in ["selector", "ref", "role", "text", "xpath", "x", "y"] {
            assert!(
                click["inputSchema"]["properties"].get(key).is_some(),
                "flat locator property {key} missing"
            );
        }
        let navigate = listed
            .iter()
            .find(|tool| tool["name"] == "page_navigate")
            .unwrap();
        assert_eq!(navigate["inputSchema"]["required"][1], "url");
        assert_eq!(
            navigate["inputSchema"]["properties"]["wait_for"]["properties"]["kind"]["enum"],
            json!(["selector", "text", "network_idle", "js"])
        );
        let scroll = listed
            .iter()
            .find(|tool| tool["name"] == "page_scroll")
            .unwrap();
        assert_eq!(scroll["inputSchema"]["required"], json!(["session_id"]));
        assert!(scroll["inputSchema"]["properties"]["to_bottom"].is_object());
        let wait = listed
            .iter()
            .find(|tool| tool["name"] == "page_wait")
            .unwrap();
        assert_eq!(wait["inputSchema"]["required"][1], "wait_for");
        let task = listed
            .iter()
            .find(|tool| tool["name"] == "page_task")
            .unwrap();
        assert_eq!(task["inputSchema"]["required"][0], "task");
        assert_eq!(
            task["inputSchema"]["properties"]["limits"]["properties"]["max_steps"]["type"],
            "integer"
        );
        let cookies = listed
            .iter()
            .find(|tool| tool["name"] == "page_cookies")
            .unwrap();
        assert_eq!(cookies["inputSchema"]["required"][0], "session_id");
        assert_eq!(cookies["inputSchema"]["required"][1], "action");
        assert_eq!(
            cookies["inputSchema"]["properties"]["action"]["enum"],
            json!(["get", "set", "clear"])
        );
        let state = listed
            .iter()
            .find(|tool| tool["name"] == "page_state")
            .unwrap();
        assert_eq!(state["inputSchema"]["required"][0], "session_id");
        assert_eq!(state["inputSchema"]["required"][1], "action");
        assert_eq!(state["inputSchema"]["required"][2], "name");
        assert_eq!(
            state["inputSchema"]["properties"]["action"]["enum"],
            json!(["save", "load", "clear"])
        );
    }
}
