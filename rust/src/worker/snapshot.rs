//! Render a Chromium accessibility tree as a Playwright-style aria snapshot.

use std::collections::HashMap;

use serde_json::Value;

const TRANSPARENT: &[&str] = &[
    "generic",
    "none",
    "presentation",
    "GenericContainer",
    "RootWebArea",
    "WebArea",
    "InlineTextBox",
    "LineBreak",
    "Ignored",
];

const TEXT_ROLES: &[&str] = &["paragraph", "text", "code", "blockquote", "caption"];

pub fn render(nodes: &[Value], links: &HashMap<String, String>) -> String {
    let mut by_id: HashMap<&str, &Value> = HashMap::new();
    for node in nodes {
        if let Some(id) = node.get("nodeId").and_then(Value::as_str) {
            by_id.insert(id, node);
        }
    }
    let Some(root) = nodes.first() else {
        return String::new();
    };
    let mut lines = Vec::new();
    render_node(root, &by_id, links, 0, &mut lines);
    lines.join("\n")
}

fn render_node(
    node: &Value,
    by_id: &HashMap<&str, &Value>,
    links: &HashMap<String, String>,
    depth: usize,
    lines: &mut Vec<String>,
) {
    if node
        .get("ignored")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        for child in children(node, by_id) {
            render_node(child, by_id, links, depth, lines);
        }
        return;
    }
    let role = node
        .pointer("/role/value")
        .and_then(Value::as_str)
        .unwrap_or("");
    if TRANSPARENT.contains(&role) {
        for child in children(node, by_id) {
            render_node(child, by_id, links, depth, lines);
        }
        return;
    }
    let name = node
        .pointer("/name/value")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let mut text_parts: Vec<String> = Vec::new();
    let mut element_children: Vec<&Value> = Vec::new();
    for child in children(node, by_id) {
        let child_role = child
            .pointer("/role/value")
            .and_then(Value::as_str)
            .unwrap_or("");
        if child_role == "StaticText" || child_role == "InlineTextBox" {
            let text = child
                .pointer("/name/value")
                .and_then(Value::as_str)
                .unwrap_or("");
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                text_parts.push(trimmed.to_string());
            }
        } else if let Some(text) = text_only(child, by_id) {
            if !text.is_empty() {
                text_parts.push(text);
            }
        } else if child
            .get("ignored")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            collect_text(child, by_id, &mut text_parts);
        } else {
            element_children.push(child);
        }
    }
    let text = text_parts.join(" ");
    let indent = "  ".repeat(depth);
    let attributes = attributes(node);
    let quoted = if name.is_empty() {
        String::new()
    } else {
        format!(" \"{}\"", escape(name))
    };
    let head = format!("- {role}{quoted}{attributes}");

    if element_children.is_empty() {
        if name.is_empty() {
            if text.is_empty() {
                if !TEXT_ROLES.contains(&role) {
                    lines.push(format!("{indent}{head}"));
                }
                return;
            }
            lines.push(format!("{indent}- {role}: {}", text.replace('\n', " ")));
            return;
        }
        if role == "link" {
            if let Some(href) = links.get(name) {
                lines.push(format!("{indent}{head}:"));
                lines.push(format!("{indent}  - /url: \"{}\"", escape(href)));
                return;
            }
        }
        lines.push(format!("{indent}{head}"));
        return;
    }

    lines.push(format!("{indent}{head}:"));
    if name.is_empty() && !text.is_empty() {
        lines.push(format!("{indent}  - text: {}", text.replace('\n', " ")));
    }
    for child in element_children {
        render_node(child, by_id, links, depth + 1, lines);
    }
}

fn text_only(node: &Value, by_id: &HashMap<&str, &Value>) -> Option<String> {
    let role = node
        .pointer("/role/value")
        .and_then(Value::as_str)
        .unwrap_or("");
    if !matches!(role, "generic" | "GenericContainer" | "InlineTextBox") {
        return None;
    }
    let kids = children(node, by_id);
    if kids.is_empty() {
        return Some(String::new());
    }
    let mut parts = Vec::new();
    for child in kids {
        let child_role = child
            .pointer("/role/value")
            .and_then(Value::as_str)
            .unwrap_or("");
        if child_role == "StaticText" {
            let text = child
                .pointer("/name/value")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if !text.is_empty() {
                parts.push(text.to_string());
            }
        } else if let Some(nested) = text_only(child, by_id) {
            if !nested.is_empty() {
                parts.push(nested);
            }
        } else {
            return None;
        }
    }
    Some(parts.join(" "))
}

fn collect_text(node: &Value, by_id: &HashMap<&str, &Value>, parts: &mut Vec<String>) {
    for child in children(node, by_id) {
        let role = child
            .pointer("/role/value")
            .and_then(Value::as_str)
            .unwrap_or("");
        if role == "StaticText" {
            let text = child
                .pointer("/name/value")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if !text.is_empty() {
                parts.push(text.to_string());
            }
        } else {
            collect_text(child, by_id, parts);
        }
    }
}

fn children<'a>(node: &'a Value, by_id: &HashMap<&str, &'a Value>) -> Vec<&'a Value> {
    node.get("childIds")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|id| id.as_str())
        .filter_map(|id| by_id.get(id).copied())
        .collect()
}

fn attributes(node: &Value) -> String {
    let mut out = String::new();
    let Some(properties) = node.get("properties").and_then(Value::as_array) else {
        return out;
    };
    for property in properties {
        let name = property.get("name").and_then(Value::as_str).unwrap_or("");
        let value = property.pointer("/value/value").unwrap_or(&Value::Null);
        match name {
            "level" => {
                if let Some(level) = value.as_i64() {
                    out.push_str(&format!(" [level={level}]"));
                }
            }
            "checked" => match value.as_str() {
                Some("true") => out.push_str(" [checked]"),
                Some("mixed") => out.push_str(" [checked=mixed]"),
                _ => {}
            },
            "disabled" if value.as_bool() == Some(true) => out.push_str(" [disabled]"),
            "expanded" if value.as_bool() == Some(true) => out.push_str(" [expanded]"),
            "pressed" => match value.as_str() {
                Some("true") => out.push_str(" [pressed]"),
                Some("mixed") => out.push_str(" [pressed=mixed]"),
                _ => {}
            },
            "selected" if value.as_bool() == Some(true) => out.push_str(" [selected]"),
            "required" if value.as_bool() == Some(true) => out.push_str(" [required]"),
            "readonly" if value.as_bool() == Some(true) => out.push_str(" [readonly]"),
            _ => {}
        }
    }
    out
}

fn escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ")
}
