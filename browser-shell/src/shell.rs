use crate::page;
use crate::snapshot::escape_html;
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

const SHELL_CSS: &str = r##"
:root { color-scheme: light dark; --bg:#faf9f7; --fg:#1c1b19; --muted:#6e6a63; --line:#e3e0d8;
        --accent:#0b6b4f; --card:#ffffff; --chip:#eef5f1; --tabbar:#eceae4; --hover:#e4e1d9; }
@media (prefers-color-scheme: dark) { :root { --bg:#161817; --fg:#e8e6e1; --muted:#9a968e;
        --line:#2c2f2d; --accent:#4cc79a; --card:#1d201f; --chip:#22322c; --tabbar:#1a1d1c; --hover:#282c2a; } }
* { box-sizing: border-box; }
html, body { height: 100%; }
body { margin:0; background:var(--bg); color:var(--fg);
       font: 15px/1.6 "Segoe UI", "Microsoft YaHei", system-ui, sans-serif;
       display:flex; flex-direction:column; overflow:hidden; }
#frame { flex: 0 0 auto; background: var(--tabbar); border-bottom: 1px solid var(--line); }
#tabs { display:flex; align-items:flex-end; gap:2px; padding: 6px 8px 0; overflow-x:auto; }
.tab { display:flex; align-items:center; gap:8px; max-width:220px; min-width:110px; padding:6px 10px;
       border-radius:8px 8px 0 0; background:transparent; color:var(--muted); cursor:default; font-size:13px; }
.tab:hover { background:var(--hover); }
.tab.active { background:var(--card); color:var(--fg); }
.tab .ttl { flex:1; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
.tab .x { border:none; background:transparent; color:inherit; font-size:13px; cursor:pointer; padding:0 4px; border-radius:4px; opacity:.55; }
.tab .x:hover { opacity:1; background:var(--hover); }
#newtab { border:none; background:transparent; color:var(--muted); font-size:16px; cursor:pointer; padding:4px 10px; border-radius:8px 8px 0 0; }
#newtab:hover { background:var(--hover); color:var(--fg); }
#toolbar { display:flex; align-items:center; gap:6px; padding:6px 10px 8px; background:var(--card); }
.nav { border:none; background:transparent; color:var(--fg); font-size:15px; cursor:pointer; width:32px; height:30px; border-radius:8px; }
.nav:hover:not(:disabled) { background:var(--hover); }
.nav:disabled { opacity:.3; cursor:default; }
.nav.wide { width:auto; padding:0 10px; font-size:13px; color:var(--accent); }
#omniform { flex:1; margin:0; }
#omnibox { width:100%; background:var(--bg); border:1px solid var(--line); border-radius:999px; color:var(--fg);
           padding:6px 14px; font: 13.5px/1.5 Consolas, "Cascadia Mono", "Segoe UI", monospace; outline:none; }
#omnibox:focus { border-color:var(--accent); box-shadow: 0 0 0 2px rgba(11,107,79,.15); }
.chip { background:var(--chip); color:var(--accent); border-radius:999px; padding:2px 10px; font-size:11.5px; white-space:nowrap; }
main { flex:1; overflow:auto; }
main .wrap { max-width: 860px; margin: 0 auto; padding: 24px 24px 72px; }
.meta { display:flex; gap:10px; flex-wrap:wrap; align-items:center; margin-bottom:16px; font-size:12px; color:var(--muted); }
article h1 { font-size:1.8rem; line-height:1.25; margin:.2em 0 .5em; }
article h2 { font-size:1.4rem; margin:1.4em 0 .4em; }
article h3 { font-size:1.15rem; margin:1.2em 0 .3em; }
article p { margin:.8em 0; }
article ul.items { margin:.6em 0; padding-left:1.4em; }
article pre { background:var(--card); border:1px solid var(--line); border-radius:8px; padding:14px 16px;
              overflow:auto; font-size:13px; line-height:1.55; white-space:pre-wrap; word-break:break-word; }
article blockquote { border-left:3px solid var(--line); margin:1em 0; padding:.2em 1em; color:var(--muted); }
a.snap { color:var(--accent); text-decoration:none; border-bottom:1px dotted var(--accent); cursor:pointer; }
a.snap:hover { border-bottom-style:solid; }
pre.snapshot { background:var(--card); border:1px solid var(--line); border-radius:10px; padding:16px 18px;
               white-space:pre-wrap; word-break:break-word; font: 13px/1.6 Consolas, "Cascadia Mono", monospace; }
.notice { background:var(--card); border:1px solid var(--line); border-radius:10px; padding:18px 20px; }
.notice h1 { font-size:1.2rem; margin:0 0 .4em; }
.notice a { color:var(--accent); }
.loading { color:var(--muted); padding:40px 0; text-align:center; font-size:13px; }
.home { max-width:680px; margin: 8vh auto 0; padding: 0 24px; text-align:center; }
.home h1 { font-size:2.2rem; margin:0 0 6px; letter-spacing:.02em; color:var(--accent); }
.home p { color:var(--muted); margin:0 0 26px; }
.home .quick { display:flex; gap:10px; justify-content:center; flex-wrap:wrap; margin-top:22px; }
.home .quick a { background:var(--card); border:1px solid var(--line); border-radius:10px; padding:8px 14px;
                 color:var(--fg); text-decoration:none; font-size:13px; cursor:pointer; }
.home .quick a:hover { border-color:var(--accent); color:var(--accent); }
.home ul { list-style:none; padding:0; color:var(--muted); font-size:12.5px; margin-top:22px; }
.home code { background:var(--chip); color:var(--accent); padding:1px 6px; border-radius:6px; }
"##;

const SHELL_JS: &str = r##"
(function () {
  var CFG = window.__FASTINK__ || {};
  var el = function (id) { return document.getElementById(id); };
  var tablist = el('tablist'), newtab = el('newtab'), back = el('back'), fwd = el('fwd'),
      reload = el('reload'), home = el('home'), omniform = el('omniform'), omnibox = el('omnibox'),
      chip = el('chip'), raw = el('raw'), content = el('content');

  var state = { tabs: [], active: null };
  var nextId = 1;
  var session = {};   // tab id -> {seq, loading}
  var loadSeq = 0;

  function normalize(input) {
    var v = (input || '').trim();
    if (!v) return '';
    if (/^https?:\/\//i.test(v)) return v;
    if (/\s/.test(v)) return 'https://www.bing.com/search?q=' + encodeURIComponent(v);
    if (/^[^\s\/]+\.[^\s\/]+/.test(v)) return 'https://' + v;
    if (/^localhost(:\d+)?(\/|$)/i.test(v) || /^127\.0\.0\.1(:\d+)?(\/|$)/.test(v)) return 'http://' + v;
    return 'https://www.bing.com/search?q=' + encodeURIComponent(v);
  }
  function hostOf(url) {
    try { return new URL(url).host || url; } catch (e) { return url; }
  }
  function newTab(url) {
    var t = { id: nextId++, hist: [url || ''], idx: 0, title: url ? hostOf(url) : '新标签页' };
    return t;
  }
  function activeTab() {
    for (var i = 0; i < state.tabs.length; i++) if (state.tabs[i].id === state.active) return state.tabs[i];
    if (!state.tabs.length) { var t = newTab(''); state.tabs.push(t); state.active = t.id; }
    return state.tabs[state.tabs.length - 1];
  }
  function currentUrl() { var t = activeTab(); return t.hist[t.idx] || ''; }
  function save() {
    try { sessionStorage.setItem('fastink.tabs', JSON.stringify(state)); } catch (e) {}
  }
  function restore() {
    try {
      var raw = sessionStorage.getItem('fastink.tabs');
      if (!raw) return false;
      var s = JSON.parse(raw);
      if (!s || !Array.isArray(s.tabs) || !s.tabs.length) return false;
      state = s;
      state.tabs.forEach(function (t) { if (t.id >= nextId) nextId = t.id + 1; });
      if (!state.tabs.some(function (t) { return t.id === state.active; })) state.active = state.tabs[0].id;
      return true;
    } catch (e) { return false; }
  }

  function renderTabs() {
    tablist.textContent = '';
    state.tabs.forEach(function (t) {
      var d = document.createElement('div');
      d.className = 'tab' + (t.id === state.active ? ' active' : '');
      d.title = t.hist[t.idx] || '新标签页';
      var s = document.createElement('span'); s.className = 'ttl'; s.textContent = t.title || hostOf(t.hist[t.idx] || '') || '新标签页';
      var x = document.createElement('button'); x.className = 'x'; x.textContent = '×'; x.title = '关闭标签页';
      x.addEventListener('click', function (ev) { ev.stopPropagation(); closeTab(t.id); });
      d.appendChild(s); d.appendChild(x);
      d.addEventListener('click', function () { state.active = t.id; save(); renderTabs(); renderToolbar(); show(); });
      tablist.appendChild(d);
    });
  }
  function renderToolbar() {
    var t = activeTab();
    var url = t.hist[t.idx] || '';
    if (document.activeElement !== omnibox) omnibox.value = url;
    back.disabled = t.idx <= 0;
    fwd.disabled = t.idx >= t.hist.length - 1;
    raw.disabled = !url;
  }
  function setChip(text) { chip.textContent = text || ''; chip.style.display = text ? '' : 'none'; }
  function setTabTitle(t, title) {
    t.title = title;
    document.title = title ? title + ' · FastInk' : 'FastInk 浏览器';
    renderTabs();
  }

  function newTabOpen(url) {
    var t = newTab(url || '');
    state.tabs.push(t); state.active = t.id;
    save(); renderTabs(); renderToolbar(); show();
    if (!url) omnibox.focus();
  }
  function closeTab(id) {
    var i = state.tabs.findIndex(function (t) { return t.id === id; });
    if (i < 0) return;
    state.tabs.splice(i, 1);
    if (!state.tabs.length) { state.tabs.push(newTab('')); }
    if (state.active === id) state.active = state.tabs[Math.min(i, state.tabs.length - 1)].id;
    save(); renderTabs(); renderToolbar(); show();
  }

  function navigate(url, opts) {
    opts = opts || {};
    var t = opts.tab || activeTab();
    var v = normalize(url);
    if (opts.replace) {
      t.hist[t.idx] = v;
    } else {
      t.hist = t.hist.slice(0, t.idx + 1);
      if (t.hist[t.hist.length - 1] !== v) t.hist.push(v);
      t.idx = t.hist.length - 1;
    }
    state.active = t.id;
    save(); renderTabs(); renderToolbar();
    show();
  }
  function goBack() {
    var t = activeTab();
    if (t.idx > 0) { t.idx--; save(); renderToolbar(); renderTabs(); show(); }
  }
  function goFwd() {
    var t = activeTab();
    if (t.idx < t.hist.length - 1) { t.idx++; save(); renderToolbar(); renderTabs(); show(); }
  }

  function show() {
    var t = activeTab();
    var url = t.hist[t.idx] || '';
    renderToolbar();
    renderTabs();
    if (!url) { renderHome(); setChip(''); return; }
    var mySeq = ++loadSeq;
    setChip('加载中…');
    content.textContent = '';
    var w = document.createElement('div'); w.className = 'wrap';
    var l = document.createElement('div'); l.className = 'loading'; l.textContent = '正在读取 ' + hostOf(url) + ' …';
    w.appendChild(l); content.appendChild(w);
    fetch('/api/snapshot?url=' + encodeURIComponent(url))
      .then(function (r) { return r.json(); })
      .then(function (data) {
        if (mySeq !== loadSeq) return;
        if (!data || !data.ok) { renderError(url, (data && data.error) || '快照服务没有返回内容'); return; }
        if (data.snapshot !== undefined) { renderSnapshot(data); return; }
        renderDoc(data, t);
      })
      .catch(function (e) { if (mySeq === loadSeq) renderError(url, '本地快照服务不可用：' + e); });
  }

  function renderDoc(data, tab) {
    var title = data.title || hostOf(data.url || currentUrl());
    setTabTitle(tab, title);
    setChip('FastInk 快照 · HTTP ' + data.status + ' · ' + (data.ms || 0) + ' ms' + (data.cached ? ' · 缓存' : ''));
    content.textContent = '';
    var w = document.createElement('div'); w.className = 'wrap';
    var meta = document.createElement('div'); meta.className = 'meta';
    var keys = ['内容块 ' + (data.blocks ? data.blocks.length : 0), (data.chars || 0) + ' 字符', data.url || ''];
    keys.forEach(function (k) { var sp = document.createElement('span'); sp.textContent = k; meta.appendChild(sp); });
    w.appendChild(meta);
    var article = document.createElement('article');
    var listOpen = false;
    (data.blocks || []).forEach(function (b) {
      var tag;
      if (b.k === 'li') {
        if (!listOpen) { article.appendChild(document.createElement('ul')).className = 'items'; listOpen = true; }
        tag = 'li';
        article.lastChild.appendChild(fill(document.createElement(tag), b.p || []));
        return;
      }
      if (listOpen) listOpen = false;
      if (b.k && /^h[1-6]$/.test(b.k)) tag = b.k;
      else if (b.k === 'pre') tag = 'pre';
      else if (b.k === 'quote') tag = 'blockquote';
      else tag = 'p';
      article.appendChild(fill(document.createElement(tag), b.p || []));
    });
    w.appendChild(article);
    content.appendChild(w);
  }
  function fill(node, parts) {
    parts.forEach(function (p) {
      if (p.t !== undefined) { node.appendChild(document.createTextNode(p.t)); return; }
      if (p.l !== undefined) {
        if (!p.h || p.h.charAt(0) === '#') { node.appendChild(document.createTextNode(p.l)); return; }
        var a = document.createElement('a'); a.className = 'snap'; a.textContent = p.l; a.title = p.h;
        a.addEventListener('click', function (ev) {
          ev.preventDefault();
          if (ev.ctrlKey || ev.metaKey || ev.button === 1) newTabOpen(p.h);
          else navigate(p.h);
        });
        a.addEventListener('auxclick', function (ev) {
          if (ev.button === 1) { ev.preventDefault(); newTabOpen(p.h); }
        });
        node.appendChild(a);
      }
    });
    return node;
  }
  function renderSnapshot(data) {
    setChip('FastInk /render');
    setTabTitle(activeTab(), data.base || 'FastInk 快照');
    content.textContent = '';
    var w = document.createElement('div'); w.className = 'wrap';
    var pre = document.createElement('pre'); pre.className = 'snapshot'; pre.textContent = data.snapshot || '';
    w.appendChild(pre);
    if (data.refs && data.refs.length) {
      var cap = document.createElement('p'); cap.textContent = 'refs'; cap.style.color = 'var(--muted)';
      w.appendChild(cap);
      var ul = document.createElement('ul');
      data.refs.forEach(function (kv) {
        var li = document.createElement('li');
        var c = document.createElement('code'); c.textContent = kv[0];
        li.appendChild(c); li.appendChild(document.createTextNode(' ' + kv[1]));
        ul.appendChild(li);
      });
      w.appendChild(ul);
    }
    content.appendChild(w);
  }
  function renderError(url, msg) {
    setChip('抓取失败');
    content.textContent = '';
    var w = document.createElement('div'); w.className = 'wrap';
    var n = document.createElement('div'); n.className = 'notice';
    var h = document.createElement('h1'); h.textContent = 'FastInk 没拿到这个页面';
    var p = document.createElement('p'); p.textContent = msg;
    var p2 = document.createElement('p');
    var a = document.createElement('a'); a.href = url; a.textContent = '用 Chromium 原生加载这个地址'; a.target = '_blank';
    p2.appendChild(a);
    n.appendChild(h); n.appendChild(p); n.appendChild(p2);
    w.appendChild(n); content.appendChild(w);
  }
  function renderHome() {
    setTabTitle(activeTab(), '新标签页');
    setChip('');
    content.textContent = '';
    var home = document.createElement('div'); home.className = 'home';
    var h1 = document.createElement('h1'); h1.textContent = 'FastInk';
    var p = document.createElement('p'); p.textContent = '在上方地址栏输入网址或搜索，Enter 打开 FastInk 快照。';
    home.appendChild(h1); home.appendChild(p);
    var quick = document.createElement('div'); quick.className = 'quick';
    [['example.com', 'https://example.com/'], ['python.org', 'https://www.python.org/'],
     ['FastInk 样本', 'http://127.0.0.1:8793/render/static']].forEach(function (q) {
      var a = document.createElement('a'); a.textContent = q[0];
      a.addEventListener('click', function () { navigate(q[1]); });
      quick.appendChild(a);
    });
    home.appendChild(quick);
    var ul = document.createElement('ul');
    fetch('/api/status').then(function (r) { return r.json(); }).then(function (s) {
      (s.services || []).forEach(function (svc) {
        var li = document.createElement('li');
        var c = document.createElement('code'); c.textContent = '127.0.0.1:' + svc.port;
        li.appendChild(c);
        li.appendChild(document.createTextNode(' ' + svc.name + ' · ' + (svc.alive ? '运行中' : '未运行')));
        ul.appendChild(li);
      });
    }).catch(function () {});
    home.appendChild(ul);
    content.appendChild(home);
    omnibox.focus();
  }

  omniform.addEventListener('submit', function (ev) {
    ev.preventDefault();
    var v = omnibox.value.trim();
    if (v) navigate(v);
    omnibox.blur();
  });
  omnibox.addEventListener('focus', function () { omnibox.select(); });
  back.addEventListener('click', goBack);
  fwd.addEventListener('click', goFwd);
  reload.addEventListener('click', function () { show(); });
  home.addEventListener('click', function () { navigate(''); });
  newtab.addEventListener('click', function () { newTabOpen(''); });
  raw.addEventListener('click', function () {
    var u = currentUrl();
    if (u) window.open(u, '_blank');
  });
  document.addEventListener('keydown', function (ev) {
    if (ev.ctrlKey && (ev.key === 't' || ev.key === 'T')) { ev.preventDefault(); newTabOpen(''); }
    else if (ev.ctrlKey && (ev.key === 'w' || ev.key === 'W')) { ev.preventDefault(); closeTab(state.active); }
    else if (ev.ctrlKey && (ev.key === 'l' || ev.key === 'L')) { ev.preventDefault(); omnibox.focus(); }
    else if (ev.key === 'F5') { ev.preventDefault(); show(); }
    else if (ev.altKey && ev.key === 'ArrowLeft') { ev.preventDefault(); goBack(); }
    else if (ev.altKey && ev.key === 'ArrowRight') { ev.preventDefault(); goFwd(); }
  });

  var restored = restore();
  var init = CFG.initial || '';
  if (!restored) {
    var t = newTab(init);
    state.tabs = [t]; state.active = t.id;
  } else if (init) {
    newTabOpen(init);
    return;
  }
  save(); renderTabs(); renderToolbar(); show();
})();
"##;

pub fn shell_page(initial_url: &str, port: u16) -> String {
    let initial_json = json_string(initial_url);
    format!(
        "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <title>FastInk 浏览器</title><style>{}</style></head><body>\
         <div id=\"frame\"><div id=\"tabs\"><div id=\"tablist\" style=\"display:flex;align-items:flex-end;gap:2px\"></div>\
         <button id=\"newtab\" title=\"新标签页 (Ctrl+T)\">＋</button></div>\
         <div id=\"toolbar\">\
         <button class=\"nav\" id=\"back\" title=\"后退 (Alt+←)\">←</button>\
         <button class=\"nav\" id=\"fwd\" title=\"前进 (Alt+→)\">→</button>\
         <button class=\"nav\" id=\"reload\" title=\"刷新 (F5)\">⟳</button>\
         <button class=\"nav\" id=\"home\" title=\"首页\">⌂</button>\
         <form id=\"omniform\"><input id=\"omnibox\" autocomplete=\"off\" spellcheck=\"false\" placeholder=\"搜索或输入网址\"></form>\
         <span id=\"chip\" class=\"chip\"></span>\
         <button class=\"nav wide\" id=\"raw\" title=\"用 Chromium 原生渲染打开当前页\">原始页面</button>\
         </div></div>\
         <main id=\"content\"></main>\
         <script>window.__FASTINK__={{initial:{},port:{}}};{}</script></body></html>",
        SHELL_CSS, initial_json, port, SHELL_JS
    )
}

pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn status_json() -> String {
    let mut services = String::new();
    for (i, (port, name)) in [(8793u16, "camoufox-replay"), (8792u16, "mvp")].iter().enumerate() {
        let addr = SocketAddr::from(([127, 0, 0, 1], *port));
        let alive = TcpStream::connect_timeout(&addr, Duration::from_millis(150)).is_ok();
        if i > 0 {
            services.push(',');
        }
        services.push_str(&format!(
            "{{\"port\":{},\"name\":{},\"alive\":{}}}",
            port, json_string(name), alive
        ));
    }
    format!("{{\"ok\":true,\"services\":[{}]}}", services)
}

pub fn snapshot_json(raw_url: &str, fixture: &str, base_port: u16) -> String {
    if !fixture.is_empty() {
        return page::fixture_json(fixture, base_port);
    }
    let url = crate::snapshot::normalize_query_url(raw_url);
    if let Some(rest) = url.strip_prefix("http://127.0.0.1:") {
        if let Some((p, name)) = rest.split_once("/render/") {
            if let Ok(p) = p.parse::<u16>() {
                if !name.is_empty() && !name.contains('/') {
                    return page::fixture_json(name, p);
                }
            }
        }
    }
    if url.starts_with("http://") || url.starts_with("https://") {
        page::page_json(&url)
    } else {
        format!("{{\"ok\":false,\"url\":{},\"error\":\"不是一个可打开的网址\"}}", json_string(&url))
    }
}

pub fn escape_msg(s: &str) -> String {
    escape_html(s)
}
