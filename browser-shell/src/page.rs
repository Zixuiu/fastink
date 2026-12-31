use crate::snapshot::{self, escape_html, percent_encode, Kind, Part};
use crate::winhttp;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const PAGE_CSS: &str = r#"
:root { color-scheme: light dark; --bg:#faf9f7; --fg:#1c1b19; --muted:#6e6a63; --line:#e3e0d8;
        --accent:#0b6b4f; --card:#ffffff; --chip:#eef5f1; }
@media (prefers-color-scheme: dark) { :root { --bg:#161817; --fg:#e8e6e1; --muted:#9a968e;
        --line:#2c2f2d; --accent:#4cc79a; --card:#1d201f; --chip:#22322c; } }
* { box-sizing: border-box; }
body { margin:0; background:var(--bg); color:var(--fg);
       font: 16px/1.7 "Segoe UI", "Microsoft YaHei", system-ui, sans-serif; }
.topbar { position: sticky; top:0; z-index:5; background:var(--card); border-bottom:1px solid var(--line);
          padding:10px 20px; display:flex; gap:14px; align-items:center; flex-wrap:wrap; }
.brand { font-weight:700; letter-spacing:.04em; color:var(--accent); white-space:nowrap; }
.brand small { color:var(--muted); font-weight:400; margin-left:6px; letter-spacing:0; }
.addr { flex:1 1 260px; min-width:200px; background:var(--bg); border:1px solid var(--line);
        border-radius:8px; padding:6px 12px; font: 13px/1.5 Consolas, "Cascadia Mono", monospace;
        white-space:nowrap; overflow:hidden; text-overflow:ellipsis; color:var(--muted); }
.actions { display:flex; gap:10px; align-items:center; font-size:13px; white-space:nowrap; }
.actions a { color:var(--accent); text-decoration:none; }
.actions a:hover { text-decoration:underline; }
main { max-width: 860px; margin: 0 auto; padding: 28px 24px 64px; }
.meta { display:flex; gap:10px; flex-wrap:wrap; align-items:center; margin-bottom:18px;
        font-size:12.5px; color:var(--muted); }
.chip { background:var(--chip); color:var(--accent); border-radius:999px; padding:3px 10px; }
article h1 { font-size:1.85rem; line-height:1.25; margin:.2em 0 .5em; }
article h2 { font-size:1.4rem; margin:1.4em 0 .4em; }
article h3 { font-size:1.15rem; margin:1.2em 0 .3em; }
article p { margin:.85em 0; }
article ul.items { margin:.6em 0; padding-left:1.4em; }
article pre { background:var(--card); border:1px solid var(--line); border-radius:8px;
              padding:14px 16px; overflow:auto; font-size:13px; line-height:1.55; }
article blockquote { border-left:3px solid var(--line); margin:1em 0; padding:.2em 1em; color:var(--muted); }
.snap-link { color:var(--accent); text-decoration:none; border-bottom:1px dotted var(--accent); }
.snap-link:hover { border-bottom-style:solid; }
.snapshot { background:var(--card); border:1px solid var(--line); border-radius:10px;
            padding:16px 18px; white-space:pre-wrap; word-break:break-word;
            font: 13px/1.6 Consolas, "Cascadia Mono", monospace; }
.notice { background:var(--card); border:1px solid var(--line); border-radius:10px; padding:18px 20px; }
.notice h1 { font-size:1.2rem; margin:0 0 .4em; }
.notice a { color:var(--accent); }
form.home { display:flex; gap:10px; margin-top:16px; }
form.home input { flex:1; padding:10px 12px; border-radius:8px; border:1px solid var(--line);
                  background:var(--card); color:var(--fg); font-size:15px; }
form.home button { padding:10px 18px; border-radius:8px; border:1px solid var(--accent);
                   background:var(--accent); color:#fff; font-size:15px; cursor:pointer; }
"#;

const CACHE_TTL: Duration = Duration::from_secs(120);
const CACHE_MAX: usize = 24;

pub struct View {
    pub url: String,
    pub title: String,
    pub meta: String,
    pub blocks: Vec<snapshot::Block>,
    pub notice: Option<String>,
    pub status: u32,
    pub ms: u64,
    pub chars: usize,
}

fn cache() -> &'static Mutex<HashMap<String, (Instant, Arc<View>)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (Instant, Arc<View>)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn cache_get(key: &str) -> Option<Arc<View>> {
    let guard = cache().lock().ok()?;
    let (at, view) = guard.get(key)?;
    if at.elapsed() <= CACHE_TTL {
        Some(view.clone())
    } else {
        None
    }
}

pub fn cache_put(key: &str, view: Arc<View>) {
    if let Ok(mut guard) = cache().lock() {
        if guard.len() >= CACHE_MAX {
            if let Some(oldest) = guard
                .iter()
                .min_by_key(|(_, (at, _))| *at)
                .map(|(k, _)| k.clone())
            {
                guard.remove(&oldest);
            }
        }
        guard.insert(key.to_string(), (Instant::now(), view));
    }
}

pub fn load_view(url: &str) -> Result<Arc<View>, String> {
    let key = format!("open:{url}");
    if let Some(view) = cache_get(&key) {
        return Ok(view);
    }
    let started = Instant::now();
    let fetched = winhttp::fetch(url, 15000)?;
    let ctype = fetched
        .content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let text = winhttp::decode_text(&fetched.body, &fetched.content_type);
    let is_html = ctype == "text/html"
        || ctype == "application/xhtml+xml"
        || (ctype.is_empty() && text.trim_start().starts_with('<'));
    let doc = if is_html {
        snapshot::parse_doc(&text, url)
    } else {
        snapshot::Doc::default()
    };
    let title = if doc.title.is_empty() {
        url.to_string()
    } else {
        doc.title.clone()
    };
    let mut blocks = doc.blocks.clone();
    let mut notice = None;
    if !is_html {
        let truncated: String = text.chars().take(120_000).collect();
        blocks = vec![snapshot::Block {
            kind: Kind::Pre,
            parts: vec![Part::Text(truncated)],
        }];
    } else if blocks.is_empty() {
        notice = Some("这个页面的内容可能由前端脚本生成，FastInk 的 HTTP 快照层拿不到正文。可以点右上角「原始页面」，用 Chromium 原生加载它。".into());
    }
    let chars = text.chars().count();
    let view = View {
        url: url.to_string(),
        title,
        meta: format!(
            "FastInk 快照 · HTTP 层   HTTP {}   {} 字符   {} 个内容块   {} ms",
            fetched.status,
            chars,
            blocks.len(),
            started.elapsed().as_millis()
        ),
        blocks,
        notice,
        status: fetched.status,
        ms: started.elapsed().as_millis() as u64,
        chars,
    };
    let arc = Arc::new(view);
    if fetched.status == 200 {
        cache_put(&key, arc.clone());
    }
    Ok(arc)
}

pub fn load_fixture(name: &str, base_port: u16) -> Result<Arc<View>, String> {
    let source = format!("http://127.0.0.1:{}/render/{}", base_port, percent_encode(name));
    let key = format!("fixture:{source}");
    if let Some(view) = cache_get(&key) {
        return Ok(view);
    }
    let fetched = winhttp::fetch(&source, 60000)
        .map_err(|err| format!("FastInk /render/{} 失败：{}", name, err))?;
    let text = winhttp::decode_text(&fetched.body, &fetched.content_type);
    if fetched.status != 200 {
        return Err(format!(
            "FastInk /render/{} 返回 HTTP {}：{}",
            name,
            fetched.status,
            text.trim()
        ));
    }
    let (snapshot_text, refs) = parse_fastink_json(&text);
    let mut blocks = vec![snapshot::Block {
        kind: Kind::Pre,
        parts: vec![Part::Text(snapshot_text)],
    }];
    for (k, v) in &refs {
        blocks.push(snapshot::Block {
            kind: Kind::Li,
            parts: vec![Part::Text(format!("{}: {}", k, v))],
        });
    }
    let view = Arc::new(View {
        url: source.clone(),
        title: format!("FastInk · {}", name),
        meta: format!("FastInk /render  服务端口 {}   {} 个引用", base_port, refs.len()),
        blocks,
        notice: None,
        status: 200,
        ms: 0,
        chars: text.chars().count(),
    });
    cache_put(&key, view.clone());
    Ok(view)
}

pub fn page_shell(title: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <title>{}</title><style>{}</style></head><body>{}</body></html>",
        escape_html(title),
        PAGE_CSS,
        body
    )
}

fn topbar(url: &str, subtitle: &str) -> String {
    let chars: Vec<char> = url.chars().collect();
    let short: String = if chars.len() > 110 {
        chars[..107].iter().collect::<String>() + "..."
    } else {
        url.to_string()
    };
    let mut s = String::new();
    s.push_str("<div class=\"topbar\"><div class=\"brand\">FastInk<small>");
    s.push_str(&escape_html(subtitle));
    s.push_str("</small></div><div class=\"addr\" title=\"");
    s.push_str(&escape_html(url));
    s.push_str("\">");
    s.push_str(&escape_html(&short));
    s.push_str("</div><div class=\"actions\"><a href=\"/\">首页</a><a href=\"/open?url=");
    s.push_str(&percent_encode(url));
    s.push_str("\">刷新</a>");
    if url.starts_with("http://") || url.starts_with("https://") {
        s.push_str("<a href=\"");
        s.push_str(&escape_html(url));
        s.push_str("\" title=\"跳出快照，用 Chromium 原生打开\">原始页面</a>");
    }
    s.push_str("</div></div>");
    s
}

fn render_parts(parts: &[snapshot::Part]) -> String {
    let mut out = String::new();
    for part in parts {
        match part {
            snapshot::Part::Text(text) => out.push_str(&escape_html(text)),
            snapshot::Part::Link(text, href) => {
                if href.starts_with('#') {
                    out.push_str(&escape_html(text));
                } else {
                    out.push_str("<a class=\"snap-link\" href=\"/open?url=");
                    out.push_str(&percent_encode(href));
                    out.push_str("\" title=\"");
                    out.push_str(&escape_html(href));
                    out.push_str("\">");
                    out.push_str(&escape_html(text));
                    out.push_str("</a>");
                }
            }
        }
    }
    out
}

fn render_blocks(doc: &[snapshot::Block]) -> String {
    let mut chunks: Vec<String> = Vec::new();
    let mut li_open = false;
    for block in doc {
        let inner = render_parts(&block.parts);
        match block.kind {
            Kind::H(level) => {
                if li_open {
                    chunks.push("</li>".into());
                    li_open = false;
                }
                chunks.push(format!("<h{0}>{1}</h{0}>", level, inner));
            }
            Kind::Li => {
                if !li_open {
                    chunks.push("<ul class=\"items\">".into());
                    li_open = true;
                }
                chunks.push(format!("<li>{}</li>", inner));
            }
            Kind::Pre => {
                if li_open {
                    chunks.push("</li>".into());
                    li_open = false;
                }
                chunks.push(format!("<pre>{}</pre>", inner));
            }
            Kind::Quote => {
                if li_open {
                    chunks.push("</li>".into());
                    li_open = false;
                }
                chunks.push(format!("<blockquote>{}</blockquote>", inner));
            }
            Kind::P => {
                if li_open {
                    chunks.push("</li>".into());
                    li_open = false;
                }
                chunks.push(format!("<p>{}</p>", inner));
            }
        }
    }
    if li_open {
        chunks.push("</li>".into());
    }
    chunks.join("\n")
}

pub fn render_html_page(view: &View) -> String {
    let body_html = if let Some(note) = &view.notice {
        format!(
            "<div class=\"notice\"><h1>快照里没有可读正文</h1><p>{}</p></div>",
            escape_html(note)
        )
    } else {
        render_blocks(&view.blocks)
    };
    let body = format!(
        "{}<main><div class=\"meta\"><span class=\"chip\">FastInk 快照</span><span>{}</span></div><article>{}</article></main>",
        topbar(&view.url, "snapshot"),
        escape_html(&view.meta),
        body_html
    );
    page_shell(&view.title, &body)
}

pub fn render_open_page(url: &str, port: u16) -> String {
    match load_view(url) {
        Ok(view) => render_html_page(&view),
        Err(err) => render_error_page(url, &err, port, None),
    }
}

pub fn render_error_page(url: &str, message: &str, _port: u16, started: Option<Instant>) -> String {
    let mut body = topbar(url, "error");
    body.push_str("<main><div class=\"notice\"><h1>FastInk 没拿到这个页面</h1><p>");
    body.push_str(&escape_html(message));
    body.push_str("</p>");
    if url.starts_with("http://") || url.starts_with("https://") {
        body.push_str("<p><a href=\"");
        body.push_str(&escape_html(url));
        body.push_str("\">用 Chromium 原生加载这个地址</a></p>");
    }
    if let Some(st) = started {
        body.push_str(&format!(
            "<div class=\"meta\"><span>{} ms</span></div>",
            st.elapsed().as_millis()
        ));
    }
    body.push_str("</div></main>");
    page_shell("FastInk · 抓取失败", &body)
}

pub fn render_fastink_snapshot(name: &str, port: u16, base_port: u16) -> String {
    match load_fixture(name, base_port) {
        Ok(view) => render_html_page(&view),
        Err(err) => render_error_page(
            &format!("http://127.0.0.1:{}/", base_port),
            &err,
            port,
            None,
        ),
    }
}

fn parse_fastink_json(text: &str) -> (String, Vec<(String, String)>) {
    let mut snapshot_text = String::new();
    let mut refs = Vec::new();
    let Some(snap_pos) = text.find("\"snapshot\"") else {
        return (text.to_string(), refs);
    };
    let after = &text[snap_pos + 10..];
    if let Some(colon) = after.find(':') {
        let value = beyond_ws(&after[colon + 1..]);
        if value.starts_with('"') {
            snapshot_text = unescape_json_string(value);
        }
    }
    if let Some(refs_pos) = text.find("\"refs\"") {
        let rest = &text[refs_pos..];
        if let Some(open) = rest.find('{') {
            let inner = &rest[open + 1..];
            let mut depth = 0usize;
            let mut end = inner.len();
            for (idx, ch) in inner.char_indices() {
                match ch {
                    '{' => depth += 1,
                    '}' => {
                        if depth == 0 {
                            end = idx;
                            break;
                        }
                        depth -= 1;
                    }
                    _ => {}
                }
            }
            let refs_body = &inner[..end];
            for entry in split_top_level(refs_body) {
                let Some(colon) = entry.find(':') else { continue };
                let key = entry[..colon].trim().trim_matches('"').to_string();
                let value = unescape_json_string(entry[colon + 1..].trim());
                if !key.is_empty() {
                    refs.push((key, value));
                }
            }
        }
    }
    (snapshot_text, refs)
}

fn beyond_ws(s: &str) -> &str {
    s.trim_start_matches([' ', '\n', '\r', '\t'])
}

fn unescape_json_string(raw: &str) -> String {
    let trimmed = raw.trim();
    let t = trimmed.strip_prefix('"').unwrap_or(trimmed);
    let mut out = String::new();
    let mut chars = t.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    if let Ok(code) = u32::from_str_radix(&hex, 16) {
                        if let Some(c) = char::from_u32(code) {
                            out.push(c);
                        }
                    }
                }
                Some(other) => out.push(other),
                None => break,
            },
            '"' => break,
            _ => out.push(ch),
        }
    }
    out
}

fn split_top_level(body: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut depth = 0usize;
    let mut in_str = false;
    let mut escaped = false;
    let bytes = body.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth = depth.saturating_sub(1),
            b',' if depth == 0 => {
                parts.push(body[start..i].to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < body.len() {
        parts.push(body[start..].to_string());
    }
    parts
}

pub fn render_home_page(port: u16) -> String {
    let mut body = topbar("fastink://home", "home");
    body.push_str("<main><div class=\"notice\"><h1>FastInk 浏览器</h1>");
    body.push_str("<p>输入网址，用 FastInk 快照打开。</p>");
    body.push_str("<form class=\"home\" action=\"/open\" method=\"get\">");
    body.push_str("<input name=\"url\" placeholder=\"https://example.com\" autofocus><button>打开快照</button></form>");
    body.push_str(&format!(
        "<div class=\"meta\"><span class=\"chip\">本地壳 127.0.0.1:{}</span><span>Chromium: {}</span></div>",
        port,
        escape_html(&crate::chrome_path().unwrap_or_else(|| "未找到".into()))
    ));
    body.push_str("<ul>");
    for (svc_port, svc_name) in [(8793u16, "camoufox-replay"), (8792u16, "mvp")] {
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], svc_port));
        let alive = std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok();
        body.push_str(&format!(
            "<li><code>127.0.0.1:{}</code> {} · {}</li>",
            svc_port,
            svc_name,
            if alive { "运行中" } else { "未运行" }
        ));
    }
    body.push_str("</ul></div></main>");
    page_shell("FastInk 浏览器", &body)
}


fn kind_str(kind: &Kind) -> &'static str {
    match kind {
        Kind::H(n) => match n {
            1 => "h1",
            2 => "h2",
            3 => "h3",
            4 => "h4",
            5 => "h5",
            _ => "h6",
        },
        Kind::P => "p",
        Kind::Li => "li",
        Kind::Pre => "pre",
        Kind::Quote => "quote",
    }
}

pub fn view_to_json(view: &View, cached: bool) -> String {
    use crate::shell::json_string;
    let mut s = String::with_capacity(4096);
    s.push_str("{\"ok\":true,\"url\":");
    s.push_str(&json_string(&view.url));
    s.push_str(",\"title\":");
    s.push_str(&json_string(&view.title));
    s.push_str(&format!(
        ",\"status\":{},\"ms\":{},\"cached\":{},\"chars\":{}",
        view.status, view.ms, cached, view.chars
    ));
    s.push_str(",\"notice\":");
    match &view.notice {
        Some(n) => s.push_str(&json_string(n)),
        None => s.push_str("null"),
    }
    s.push_str(",\"blocks\":[");
    for (bi, b) in view.blocks.iter().enumerate() {
        if bi > 0 {
            s.push(',');
        }
        s.push_str("{\"k\":\"");
        s.push_str(kind_str(&b.kind));
        s.push_str("\",\"p\":[");
        for (pi, part) in b.parts.iter().enumerate() {
            if pi > 0 {
                s.push(',');
            }
            match part {
                Part::Text(t) => {
                    s.push_str("{\"t\":");
                    s.push_str(&json_string(t));
                    s.push('}');
                }
                Part::Link(label, href) => {
                    s.push_str("{\"l\":");
                    s.push_str(&json_string(label));
                    s.push_str(",\"h\":");
                    s.push_str(&json_string(href));
                    s.push('}');
                }
            }
        }
        s.push_str("]}");
    }
    s.push_str("]}");
    s
}

pub fn page_json(url: &str) -> String {
    let key = format!("open:{url}");
    if let Some(view) = cache_get(&key) {
        return view_to_json(&view, true);
    }
    match load_view(url) {
        Ok(view) => view_to_json(&view, false),
        Err(err) => format!(
            "{{\"ok\":false,\"error\":{}}}",
            crate::shell::json_string(&err)
        ),
    }
}

pub fn fixture_json(name: &str, base_port: u16) -> String {
    use crate::shell::json_string;
    let source = format!("http://127.0.0.1:{}/render/{}", base_port, percent_encode(name));
    let fetched = match winhttp::fetch(&source, 60000) {
        Ok(f) => f,
        Err(err) => {
            return format!(
                "{{\"ok\":false,\"error\":{}}}",
                json_string(&format!("FastInk /render/{} 失败：{}", name, err))
            )
        }
    };
    let text = winhttp::decode_text(&fetched.body, &fetched.content_type);
    if fetched.status != 200 {
        return format!(
            "{{\"ok\":false,\"error\":{}}}",
            json_string(&format!(
                "FastInk /render/{} 返回 HTTP {}：{}",
                name,
                fetched.status,
                text.trim()
            ))
        );
    }
    let (snap, refs) = parse_fastink_json(&text);
    let refs_json: Vec<String> = refs
        .iter()
        .map(|(k, v)| format!("[{},{}]", json_string(k), json_string(v)))
        .collect();
    format!(
        "{{\"ok\":true,\"base\":{},\"snapshot\":{},\"refs\":[{}]}}",
        json_string(&source),
        json_string(&snap),
        refs_json.join(",")
    )
}
