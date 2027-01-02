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
challenge pages come back as a tool error instead of content.";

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
        "tools/list" => Ok(json!({"tools": [render_tool()]})),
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

async fn call_tool(
    http: &reqwest::Client,
    config: &Config,
    params: &Value,
) -> Result<Value, (i64, String)> {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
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
    if status.is_success() && body.get("challenge_detected").and_then(Value::as_bool) != Some(true) {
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
}
