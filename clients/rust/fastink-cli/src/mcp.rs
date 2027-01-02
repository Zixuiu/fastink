//! `fastink mcp`: a stdio Model Context Protocol server exposing one tool,
//! `render(url) -> markdown`.

use std::io::{BufRead, Write};

use fastink_client::Client;
use serde_json::{json, Value};

use crate::VERSION;

const PROTOCOL_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];
const LATEST_PROTOCOL: &str = "2025-06-18";

const INSTRUCTIONS: &str = "\
Use the `render` tool to fetch a page through the local FastInk engine and get \
its readable content as Markdown. The engine renders with one fixed browser \
identity; challenge pages come back as a tool error instead of HTML.";

pub fn serve(args: &[String]) -> Result<(), String> {
    let mut endpoint = None;
    let mut policy = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-e" | "--endpoint" => endpoint = iter.next().cloned(),
            "-p" | "--policy" => policy = iter.next().cloned(),
            "-h" | "--help" => {
                println!("fastink mcp [--endpoint http://127.0.0.1:8793] [--policy economy|stealth]");
                return Ok(());
            }
            other => return Err(format!("unknown option {other:?}")),
        }
    }
    let endpoint = endpoint.or_else(|| std::env::var("FASTINK_ENDPOINT").ok());
    let mut client = match endpoint {
        Some(endpoint) => Client::new(&endpoint).map_err(|error| error.to_string())?,
        None => Client::from_env().map_err(|error| error.to_string())?,
    };
    if let Some(policy) = policy.as_deref() {
        client = client.with_policy(policy).map_err(|error| error.to_string())?;
    }
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line.map_err(|error| error.to_string())?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(response) = handle(&client, &message) else {
            continue;
        };
        writeln!(stdout, "{response}").map_err(|error| error.to_string())?;
        stdout.flush().map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn handle(client: &Client, message: &Value) -> Option<Value> {
    let method = message.get("method").and_then(Value::as_str)?;
    let id = message.get("id").cloned();
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    if id.is_none() {
        // Notification (notifications/initialized, notifications/cancelled, ...).
        return None;
    }
    let id = id.expect("checked");
    let result = match method {
        "initialize" => Ok(initialize(&params)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": [render_tool()]})),
        "tools/call" => call_tool(client, &params),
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
        "title": "Render a URL to Markdown",
        "description": "Fetch an http(s) URL through the local FastInk engine and return the page content as Markdown. Rendering uses the engine's fixed browser identity; a challenge or fetch failure is reported as a tool error.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Absolute http or https URL to render."
                }
            },
            "required": ["url"],
            "additionalProperties": false
        },
        "annotations": {"readOnlyHint": true, "openWorldHint": true}
    })
}

fn call_tool(client: &Client, params: &Value) -> Result<Value, (i64, String)> {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    if name != "render" {
        return Err((-32602, format!("unknown tool: {name}")));
    }
    let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
    let Some(url) = arguments.get("url").and_then(Value::as_str) else {
        return Err((-32602, "render needs a `url` string".into()));
    };
    match client.render(url) {
        Ok(page) => {
            if page.challenge_detected {
                return Ok(tool_error(format!(
                    "challenge detected while rendering {url}: the page is a bot check, not content"
                )));
            }
            Ok(json!({
                "content": [{"type": "text", "text": page.markdown}],
                "isError": false,
            }))
        }
        Err(error) => Ok(tool_error(format!("render failed for {url}: {error}"))),
    }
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

    fn client() -> Client {
        Client::new("http://127.0.0.1:9").unwrap()
    }

    #[test]
    fn initialize_echoes_supported_versions() {
        let response = handle(
            &client(),
            &json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2024-11-05"}}),
        )
        .unwrap();
        assert_eq!(response["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(response["result"]["serverInfo"]["name"], "fastink");
        assert!(response["result"]["capabilities"]["tools"].is_object());
    }

    #[test]
    fn notifications_get_no_response() {
        let response = handle(
            &client(),
            &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        );
        assert!(response.is_none());
    }

    #[test]
    fn tools_list_exposes_render() {
        let response = handle(&client(), &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap();
        let tool = &response["result"]["tools"][0];
        assert_eq!(tool["name"], "render");
        assert_eq!(tool["inputSchema"]["required"][0], "url");
    }

    #[test]
    fn render_requires_url() {
        let response = handle(
            &client(),
            &json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "render", "arguments": {}}}),
        )
        .unwrap();
        assert_eq!(response["error"]["code"], -32602);
    }

    #[test]
    fn unknown_method_is_an_error() {
        let response = handle(&client(), &json!({"jsonrpc": "2.0", "id": 4, "method": "nope"})).unwrap();
        assert_eq!(response["error"]["code"], -32601);
    }
}
