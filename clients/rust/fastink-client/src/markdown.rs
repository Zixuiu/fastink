//! Turn the service's aria snapshot into Markdown.
//!
//! The snapshot is an indented list of `- role "name" [attrs]` lines, the same
//! shape `fastink-engine` returns from `/render`. Markdown keeps the document
//! readable: headings become `#`, lists become `-`, links become
//! `[name](href)`, and consecutive text nodes share one paragraph.

#[derive(Debug, Default, Clone)]
struct Node {
    role: String,
    name: String,
    text: String,
    attrs: Vec<String>,
    children: Vec<Node>,
}

impl Node {
    fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find_map(|attr| attr.strip_prefix(&format!("{key}=")))
    }

    fn label(&self) -> String {
        let name = self.name.trim();
        if !name.is_empty() {
            return name.to_owned();
        }
        let text = self.text.trim();
        if !text.is_empty() {
            return text.to_owned();
        }
        let mut parts = Vec::new();
        collect_text(self, &mut parts);
        parts.join(" ")
    }
}

fn collect_text(node: &Node, parts: &mut Vec<String>) {
    for child in &node.children {
        if child.role == "/url" {
            continue;
        }
        let label = child.name.trim();
        if !label.is_empty() {
            parts.push(label.to_owned());
        } else if !child.text.trim().is_empty() {
            parts.push(child.text.trim().to_owned());
        } else {
            collect_text(child, parts);
        }
    }
}

pub fn snapshot_to_markdown(snapshot: &str) -> String {
    let tree = parse(snapshot);
    let mut blocks = Vec::new();
    render_children(&tree, &mut blocks);
    let mut out = String::new();
    for block in blocks {
        let block = block.trim_end();
        if block.trim().is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(block);
    }
    out
}

fn parse(snapshot: &str) -> Vec<Node> {
    let mut roots: Vec<Node> = Vec::new();
    let mut stack: Vec<(usize, Node)> = Vec::new();
    for line in snapshot.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let spaces = line.len() - line.trim_start_matches(' ').len();
        let depth = spaces / 2;
        let Some(rest) = line.trim_start().strip_prefix("- ") else {
            continue;
        };
        let Some(node) = parse_node(rest) else {
            continue;
        };
        while stack.last().is_some_and(|(top, _)| *top >= depth) {
            let (_, finished) = stack.pop().expect("checked");
            attach(&mut stack, &mut roots, finished);
        }
        stack.push((depth, node));
    }
    while let Some((_, finished)) = stack.pop() {
        attach(&mut stack, &mut roots, finished);
    }
    roots
}

fn attach(stack: &mut Vec<(usize, Node)>, roots: &mut Vec<Node>, node: Node) {
    match stack.last_mut() {
        Some((_, parent)) => parent.children.push(node),
        None => roots.push(node),
    }
}

fn parse_node(rest: &str) -> Option<Node> {
    let rest = rest.trim_end();
    if let Some(value) = rest.strip_prefix("/url:") {
        return Some(Node {
            role: "/url".into(),
            name: unquote(value.trim()).to_owned(),
            ..Node::default()
        });
    }
    let role_end = rest
        .find(|candidate: char| candidate == ' ' || candidate == ':' || candidate == '[')
        .unwrap_or(rest.len());
    if role_end == 0 {
        return None;
    }
    let role = rest[..role_end].to_owned();
    let mut rest = &rest[role_end..];
    let mut node = Node {
        role,
        ..Node::default()
    };
    if let Some(stripped) = rest.strip_prefix(' ') {
        let stripped = stripped.trim_start();
        if stripped.starts_with('"') {
            let (name, tail) = take_quoted(stripped);
            node.name = name;
            rest = tail;
        } else {
            rest = stripped;
        }
    }
    while let Some(stripped) = rest.strip_prefix('[') {
        let Some(end) = stripped.find(']') else {
            break;
        };
        node.attrs.push(stripped[..end].trim().to_owned());
        rest = stripped[end + 1..].trim_start();
    }
    if let Some(stripped) = rest.strip_prefix(':') {
        let text = stripped.trim();
        if !text.is_empty() {
            node.text = unquote(text).to_owned();
        }
    }
    Some(node)
}

fn take_quoted(input: &str) -> (String, &str) {
    let mut out = String::new();
    let mut chars = input.char_indices().skip(1);
    while let Some((index, character)) = chars.next() {
        match character {
            '\\' => {
                if let Some((_, escaped)) = chars.next() {
                    out.push(escaped);
                }
            }
            '"' => return (out, &input[index + 1..]),
            other => out.push(other),
        }
    }
    (out, "")
}

fn unquote(input: &str) -> &str {
    input
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(input)
}

const TRANSPARENT: &[&str] = &[
    "banner",
    "navigation",
    "main",
    "article",
    "contentinfo",
    "region",
    "section",
    "complementary",
    "form",
    "document",
    "root",
    "generic",
    "none",
    "presentation",
    "group",
    "dialog",
    "alertdialog",
    "tabpanel",
    "table",
    "rowgroup",
    "row",
    "gridcell",
    "cell",
    "columnheader",
    "rowheader",
    "status",
    "alert",
];

const INLINE_CONTROLS: &[&str] = &[
    "button",
    "checkbox",
    "radio",
    "switch",
    "tab",
    "option",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "textbox",
    "searchbox",
    "combobox",
    "slider",
    "spinbutton",
    "progressbar",
];

fn render_children(nodes: &[Node], out: &mut Vec<String>) {
    let mut inline = String::new();
    for node in nodes {
        let role = node.role.as_str();
        match role {
            "/url" => {}
            "heading" => {
                flush(&mut inline, out);
                let level = node
                    .attr("level")
                    .and_then(|value| value.parse::<usize>().ok())
                    .unwrap_or(1)
                    .clamp(1, 6);
                let label = node.label();
                if !label.is_empty() {
                    out.push(format!("{} {label}", "#".repeat(level)));
                }
            }
            "StaticText" | "text" | "paragraph" | "caption" | "code" | "time" | "strong"
            | "emphasis" => {
                let label = node.label();
                if !label.is_empty() {
                    push_inline(&mut inline, &label);
                }
            }
            "link" => {
                let label = node.label();
                if !label.is_empty() {
                    let target = node
                        .children
                        .iter()
                        .find(|child| child.role == "/url")
                        .map(|child| child.name.clone())
                        .unwrap_or_default();
                    let piece = if target.is_empty() {
                        label
                    } else {
                        format!("[{label}]({target})")
                    };
                    push_inline(&mut inline, &piece);
                }
            }
            "image" => {}
            "list" | "listbox" | "menu" | "menubar" | "tree" => {
                flush(&mut inline, out);
                render_list(node, out, 0);
            }
            "listitem" | "treeitem" | "tab" => {
                flush(&mut inline, out);
                let wrapper = Node {
                    role: "list".into(),
                    children: vec![node.clone()],
                    ..Node::default()
                };
                render_list(&wrapper, out, 0);
            }
            "blockquote" => {
                flush(&mut inline, out);
                let mut inner = Vec::new();
                render_children(&node.children, &mut inner);
                let quoted: Vec<String> = inner
                    .join("\n")
                    .lines()
                    .map(|line| format!("> {line}"))
                    .collect();
                if !quoted.is_empty() {
                    out.push(quoted.join("\n"));
                }
            }
            "separator" => {
                flush(&mut inline, out);
                out.push("---".into());
            }
            role if INLINE_CONTROLS.contains(&role) => {
                let label = node.label();
                if !label.is_empty() {
                    push_inline(&mut inline, &format!("[{label}]"));
                }
            }
            role if TRANSPARENT.contains(&role) => {
                flush(&mut inline, out);
                render_children(&node.children, out);
            }
            _ => {
                let label = node.label();
                if !label.is_empty() {
                    push_inline(&mut inline, &label);
                }
                flush(&mut inline, out);
                render_children(&node.children, out);
            }
        }
    }
    flush(&mut inline, out);
}

fn render_list(node: &Node, out: &mut Vec<String>, depth: usize) {
    let pad = "  ".repeat(depth);
    let mut lines: Vec<String> = Vec::new();
    for child in &node.children {
        let mut inner = Vec::new();
        render_children(&child.children, &mut inner);
        let mut inline = Vec::new();
        let mut nested = Vec::new();
        for block in inner {
            if block.starts_with("- ") {
                nested.push(block);
            } else {
                inline.push(block);
            }
        }
        let text = if inline.is_empty() {
            child.label()
        } else {
            inline.join(" ")
        };
        let text = text.trim();
        if text.is_empty() && nested.is_empty() {
            continue;
        }
        let mut text_lines = text.lines();
        if let Some(first) = text_lines.next() {
            if !first.trim().is_empty() {
                lines.push(format!("{pad}- {}", first.trim()));
            }
        }
        for line in text_lines {
            lines.push(format!("{pad}  {}", line.trim()));
        }
        for block in nested {
            for line in block.lines() {
                lines.push(format!("{pad}  {line}"));
            }
        }
    }
    if !lines.is_empty() {
        out.push(lines.join("\n"));
    }
}

fn flush(inline: &mut String, out: &mut Vec<String>) {
    let text = inline.trim();
    if !text.is_empty() {
        out.push(text.to_owned());
    }
    inline.clear();
}

fn push_inline(inline: &mut String, piece: &str) {
    let piece = piece.trim();
    if piece.is_empty() {
        return;
    }
    let needs_space = match inline.chars().last() {
        None => false,
        Some(_) => !matches!(piece.chars().next(), Some('.' | ',' | ';' | ':' | '!' | '?' | ')' | ']')),
    };
    if needs_space {
        inline.push(' ');
    }
    inline.push_str(piece);
}

#[cfg(test)]
mod tests {
    use super::snapshot_to_markdown;

    #[test]
    fn headings_paragraphs_and_links() {
        let snapshot = "\
- banner:
  - link \"Homepage\":
    - image \"Homepage\"
  - list:
    - listitem:
      - link \"Domains\":
        - /url: \"/domains\"
- article:
  - main:
    - heading \"Example Domains\" [level=1]
    - StaticText \"A number of domains such as\"
    - StaticText \"example.com\"
    - StaticText \"are maintained for documentation purposes.\"
    - link \"Learn more\":
      - /url: \"https://iana.org/help/example-domains\"
";
        let markdown = snapshot_to_markdown(snapshot);
        assert_eq!(
            markdown,
            "- [Domains](/domains)\n\n# Example Domains\n\nA number of domains such as example.com are maintained for documentation purposes. [Learn more](https://iana.org/help/example-domains)"
        );
    }

    #[test]
    fn quotes_code_and_controls() {
        let snapshot = "\
- blockquote:
  - paragraph:
    - StaticText \"Quoted line\"
- code: fn main() {}
- button \"Submit\"
";
        let markdown = snapshot_to_markdown(snapshot);
        assert_eq!(markdown, "> Quoted line\n\nfn main() {}\n\n[Submit]");
    }

    #[test]
    fn nested_lists_keep_structure() {
        let snapshot = "\
- list:
  - listitem:
    - StaticText \"first\"
    - list:
      - listitem:
        - StaticText \"inner\"
  - listitem:
    - StaticText \"second\"
";
        let markdown = snapshot_to_markdown(snapshot);
        assert_eq!(markdown, "- first\n  - inner\n- second");
    }

    #[test]
    fn empty_snapshot_is_empty_markdown() {
        assert_eq!(snapshot_to_markdown(""), "");
    }
}
