#[derive(Clone, PartialEq, Debug)]
pub enum Kind {
    H(u8),
    P,
    Li,
    Pre,
    Quote,
}

#[derive(Clone, Debug)]
pub enum Part {
    Text(String),
    Link(String, String),
}

#[derive(Clone, Debug)]
pub struct Block {
    pub kind: Kind,
    pub parts: Vec<Part>,
}

#[derive(Default)]
pub struct Doc {
    pub title: String,
    pub blocks: Vec<Block>,
}

const SKIP_TAGS: &[&str] = &[
    "script", "style", "noscript", "svg", "template", "canvas", "iframe", "select", "option",
];

fn is_block(tag: &str) -> bool {
    matches!(
        tag,
        "p" | "div"
            | "section"
            | "article"
            | "header"
            | "footer"
            | "aside"
            | "nav"
            | "main"
            | "ul"
            | "ol"
            | "li"
            | "table"
            | "tr"
            | "td"
            | "th"
            | "dl"
            | "dt"
            | "dd"
            | "figure"
            | "figcaption"
            | "blockquote"
            | "pre"
            | "hr"
            | "form"
            | "fieldset"
            | "details"
            | "summary"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "br"
    )
}

fn kind_of(tag: &str) -> Option<Kind> {
    match tag {
        "h1" => Some(Kind::H(1)),
        "h2" => Some(Kind::H(2)),
        "h3" => Some(Kind::H(3)),
        "h4" => Some(Kind::H(4)),
        "h5" => Some(Kind::H(5)),
        "h6" => Some(Kind::H(6)),
        "li" => Some(Kind::Li),
        "pre" => Some(Kind::Pre),
        "blockquote" => Some(Kind::Quote),
        _ => None,
    }
}

struct Parser<'a> {
    base: &'a str,
    doc: Doc,
    kind: Kind,
    stack: Vec<Kind>,
    parts: Vec<Part>,
    text: String,
    pending_space: bool,
    anchor: Option<(String, String)>,
    skip_depth: usize,
    in_title: bool,
}

impl<'a> Parser<'a> {
    fn new(base: &'a str) -> Self {
        Parser {
            base,
            doc: Doc::default(),
            kind: Kind::P,
            stack: Vec::new(),
            parts: Vec::new(),
            text: String::new(),
            pending_space: false,
            anchor: None,
            skip_depth: 0,
            in_title: false,
        }
    }

    fn push_char(&mut self, ch: char) {
        if self.in_title {
            self.doc.title.push(ch);
            return;
        }
        if let Some((_, text)) = self.anchor.as_mut() {
            if self.pending_space && !text.is_empty() {
                text.push(' ');
            }
            text.push(ch);
            self.pending_space = false;
            return;
        }
        if self.pending_space && !self.text.is_empty() {
            self.text.push(' ');
        } else if self.pending_space && !self.parts.is_empty() {
            self.text.push(' ');
        }
        self.pending_space = false;
        self.text.push(ch);
    }

    fn push_text(&mut self, raw: &str) {
        let decoded = decode_entities(raw);
        if self.in_title {
            for ch in decoded.chars() {
                if ch.is_whitespace() {
                    if !self.doc.title.ends_with(' ') && !self.doc.title.is_empty() {
                        self.doc.title.push(' ');
                    }
                } else {
                    self.doc.title.push(ch);
                }
            }
            return;
        }
        for ch in decoded.chars() {
            if ch.is_whitespace() {
                self.pending_space = true;
            } else {
                self.push_char(ch);
            }
        }
    }

    fn flush_text(&mut self) {
        let text = std::mem::take(&mut self.text);
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            if self.in_title {
                self.doc.title.push_str(trimmed);
            } else if let Some((_, atext)) = self.anchor.as_mut() {
                if !atext.is_empty() {
                    atext.push(' ');
                }
                atext.push_str(trimmed);
            } else {
                self.parts.push(Part::Text(trimmed.to_string()));
            }
        }
        self.pending_space = false;
    }

    fn flush_block(&mut self) {
        self.flush_text();
        if !self.parts.is_empty() {
            self.doc.blocks.push(Block {
                kind: self.kind.clone(),
                parts: std::mem::take(&mut self.parts),
            });
        }
    }

    fn resolve(&self, href: &str) -> Option<String> {
        let href = href.trim();
        if href.is_empty() {
            return None;
        }
        let lower = href.to_ascii_lowercase();
        if lower.starts_with("mailto:")
            || lower.starts_with("tel:")
            || lower.starts_with("javascript:")
            || lower.starts_with("data:")
        {
            return None;
        }
        if href.starts_with('#') {
            return Some(href.to_string());
        }
        if lower.starts_with("http://") || lower.starts_with("https://") {
            return Some(href.to_string());
        }
        let (scheme, rest) = match self.base.find("://") {
            Some(i) => (&self.base[..i], &self.base[i + 3..]),
            None => return None,
        };
        if href.starts_with("//") {
            return Some(format!("{scheme}:{href}"));
        }
        let host_len = rest.find('/').unwrap_or(rest.len());
        let origin_end = self.base.len() - rest.len() + host_len;
        let origin = &self.base[..origin_end];
        if href.starts_with('/') {
            return Some(format!("{origin}{href}"));
        }
        let base_path = if rest.contains('/') {
            let path = &self.base[origin_end..];
            match path.rfind('/') {
                Some(i) => &path[..=i],
                None => "/",
            }
        } else {
            "/"
        };
        let joined = format!("{origin}{base_path}{href}");
        Some(normalize_path(&joined))
    }

    fn start_tag(&mut self, name: &str, attrs: &[(String, String)], self_closing: bool) {
        if SKIP_TAGS.contains(&name) {
            if !self_closing {
                self.skip_depth += 1;
            }
            return;
        }
        if name == "title" {
            self.in_title = true;
            return;
        }
        if name == "a" {
            self.flush_text();
            let href = attrs
                .iter()
                .find(|(k, _)| k == "href")
                .map(|(_, v)| v.as_str())
                .unwrap_or("");
            let resolved = self.resolve(href).unwrap_or_default();
            self.anchor = Some((resolved, String::new()));
            return;
        }
        if name == "img" {
            if let Some((_, alt)) = attrs.iter().find(|(k, _)| k == "alt") {
                let alt = alt.trim();
                if !alt.is_empty() {
                    self.flush_text();
                    self.parts.push(Part::Text(format!("[图: {alt}]")));
                    self.pending_space = true;
                }
            }
            return;
        }
        if is_block(name) {
            self.flush_text();
            if let Some(kind) = kind_of(name) {
                self.flush_block();
                self.stack.push(kind.clone());
                self.kind = kind;
            }
        }
    }

    fn end_tag(&mut self, name: &str) {
        if SKIP_TAGS.contains(&name) {
            if self.skip_depth > 0 {
                self.skip_depth -= 1;
            }
            return;
        }
        if name == "title" {
            self.in_title = false;
            return;
        }
        if name == "a" {
            self.flush_text();
            if let Some((href, text)) = self.anchor.take() {
                let text = text.trim().to_string();
                if !text.is_empty() {
                    if href.is_empty() {
                        self.parts.push(Part::Text(text));
                    } else {
                        self.parts.push(Part::Link(text, href));
                    }
                } else if !href.is_empty() && !href.starts_with('#') {
                    let label = href.clone();
                    self.parts.push(Part::Link(label, href));
                }
            }
            return;
        }
        if is_block(name) {
            self.flush_text();
            if kind_of(name).is_some() {
                self.flush_block();
                if let Some(pos) = self.stack.iter().rposition(|k| Some(k) == kind_of(name).as_ref()) {
                    self.stack.truncate(pos);
                }
                self.kind = self.stack.last().cloned().unwrap_or(Kind::P);
            }
        }
    }
}

fn normalize_path(url: &str) -> String {
    let Some(scheme_end) = url.find("://") else {
        return url.to_string();
    };
    let after = &url[scheme_end + 3..];
    let Some(slash) = after.find('/') else {
        return url.to_string();
    };
    let origin = &url[..scheme_end + 3 + slash];
    let path = &after[slash..];
    let mut out: Vec<&str> = Vec::new();
    let mut trailing_slash = false;
    for seg in path.split('/') {
        match seg {
            "." => trailing_slash = true,
            ".." => {
                out.pop();
                trailing_slash = true;
            }
            "" => trailing_slash = true,
            other => {
                out.push(other);
                trailing_slash = false;
            }
        }
    }
    let mut joined = format!("{origin}/{}", out.join("/"));
    if trailing_slash && !joined.ends_with('/') {
        joined.push('/');
    }
    joined
}

pub fn parse_doc(html: &str, base_url: &str) -> Doc {
    let mut p = Parser::new(base_url);
    let bytes = html.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut text_start = 0usize;

    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if i > text_start {
            let chunk = &html[text_start..i];
            if p.skip_depth == 0 {
                p.push_text(chunk);
            }
        }
        if html[i..].starts_with("<!--") {
            match html[i + 4..].find("-->") {
                Some(off) => {
                    i = i + 4 + off + 3;
                    text_start = i;
                    continue;
                }
                None => {
                    i = len;
                    text_start = len;
                    break;
                }
            }
        }
        if i + 1 < len && (bytes[i + 1] == b'!' || bytes[i + 1] == b'?') {
            match html[i..].find('>') {
                Some(off) => {
                    i = i + off + 1;
                    text_start = i;
                    continue;
                }
                None => {
                    i = len;
                    text_start = len;
                    break;
                }
            }
        }
        if i + 1 < len && bytes[i + 1] == b'/' {
            // closing tag
            let mut j = i + 2;
            while j < len && bytes[j] != b'>' && !bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            let name = html[i + 2..j].to_ascii_lowercase();
            match html[j..].find('>') {
                Some(off) => {
                    i = j + off + 1;
                }
                None => {
                    i = len;
                }
            }
            if p.skip_depth == 0 || SKIP_TAGS.contains(&name.as_str()) {
                p.end_tag(&name);
            }
            text_start = i;
            continue;
        }
        // opening tag
        let tag_start = i + 1;
        let mut j = tag_start;
        while j < len && !bytes[j].is_ascii_whitespace() && bytes[j] != b'>' && bytes[j] != b'/' {
            j += 1;
        }
        let name = html[tag_start..j].to_ascii_lowercase();
        // scan attributes until '>'
        let mut attrs: Vec<(String, String)> = Vec::new();
        let mut end = len;
        let mut self_closing = false;
        let mut k = j;
        while k < len {
            while k < len && (bytes[k].is_ascii_whitespace() || bytes[k] == b'/') {
                if k + 1 < len && bytes[k] == b'/' && bytes[k + 1] == b'>' {
                    self_closing = true;
                }
                k += 1;
            }
            if k >= len {
                break;
            }
            if bytes[k] == b'>' {
                end = k + 1;
                break;
            }
            let name_start = k;
            while k < len && bytes[k] != b'=' && !bytes[k].is_ascii_whitespace() && bytes[k] != b'>' {
                k += 1;
            }
            let attr_name = html[name_start..k].to_ascii_lowercase();
            while k < len && bytes[k].is_ascii_whitespace() {
                k += 1;
            }
            let mut value = String::new();
            if k < len && bytes[k] == b'=' {
                k += 1;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && (bytes[k] == b'"' || bytes[k] == b'\'') {
                    let quote = bytes[k];
                    k += 1;
                    let vstart = k;
                    while k < len && bytes[k] != quote {
                        k += 1;
                    }
                    value = html[vstart..k].to_string();
                    if k < len {
                        k += 1;
                    }
                } else {
                    let vstart = k;
                    while k < len && !bytes[k].is_ascii_whitespace() && bytes[k] != b'>' {
                        k += 1;
                    }
                    value = html[vstart..k].to_string();
                }
            }
            if !attr_name.is_empty() {
                attrs.push((attr_name, decode_entities(&value)));
            }
        }
        i = end;
        text_start = i;
        if p.skip_depth == 0 || SKIP_TAGS.contains(&name.as_str()) {
            p.start_tag(&name, &attrs, self_closing);
        }
    }
    if text_start < len && p.skip_depth == 0 {
        let chunk = &html[text_start..];
        p.push_text(chunk);
    }
    p.flush_block();
    p.doc.title = p.doc.title.trim().to_string();
    p.doc
}

pub fn decode_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(semi) = input[i..].find(';') {
                if semi > 1 && semi <= 12 {
                    let entity = &input[i + 1..i + semi];
                    let replacement = if let Some(num) = entity.strip_prefix('#') {
                        if let Some(hex) = num.strip_prefix('x').or_else(|| num.strip_prefix('X')) {
                            u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
                        } else {
                            num.parse::<u32>().ok().and_then(char::from_u32)
                        }
                    } else {
                        match entity {
                            "amp" => Some('&'),
                            "lt" => Some('<'),
                            "gt" => Some('>'),
                            "quot" => Some('"'),
                            "apos" => Some('\''),
                            "nbsp" => Some(' '),
                            "mdash" => Some('—'),
                            "ndash" => Some('–'),
                            "hellip" => Some('…'),
                            "copy" => Some('©'),
                            "middot" => Some('·'),
                            "laquo" => Some('«'),
                            "raquo" => Some('»'),
                            "lsquo" => Some('‘'),
                            "rsquo" => Some('’'),
                            "ldquo" => Some('“'),
                            "rdquo" => Some('”'),
                            _ => None,
                        }
                    };
                    if let Some(ch) = replacement {
                        out.push(ch);
                        i += semi + 1;
                        continue;
                    }
                }
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hi = (bytes[i + 1] as char).to_digit(16);
                let lo = (bytes[i + 2] as char).to_digit(16);
                match (hi, lo) {
                    (Some(h), Some(l)) => {
                        out.push((h * 16 + l) as u8);
                        i += 3;
                    }
                    _ => {
                        out.push(b'%');
                        i += 1;
                    }
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn normalize_query_url(value: &str) -> String {
    let v = value.trim();
    if v.is_empty() {
        return String::new();
    }
    let lower = v.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return v.to_string();
    }
    if v.starts_with("//") {
        return format!("https:{}", v);
    }
    if v.contains('.') && !v.contains(' ') && !v.starts_with('/') {
        return format!("https://{}", v);
    }
    v.to_string()
}
