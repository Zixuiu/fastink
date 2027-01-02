//! Page-side JavaScript snippets shared by the worker flows.

use serde_json::Value;

pub const TOKEN_FIELD_SELECTOR: &str = r#"input[name="cf-turnstile-response"], textarea[name="cf-turnstile-response"], input[name="g-recaptcha-response"], textarea[name="g-recaptcha-response"], input[name="h-captcha-response"], textarea[name="h-captcha-response"], input[id$="_response"], textarea[id$="_response"]"#;

pub fn prepare_token(token: &str) -> String {
    format!(
        r#"((token) => {{
    const fields = Array.from(document.querySelectorAll({selector}));
    for (const field of fields) {{
        field.value = token;
        field.dispatchEvent(new Event('input', {{bubbles: true}}));
        field.dispatchEvent(new Event('change', {{bubbles: true}}));
    }}
    const form = fields.map(field => field.form || field.closest('form')).find(Boolean) || null;
    return {{fields: fields.length, form: Boolean(form)}};
}})({token})"#,
        selector = Value::String(TOKEN_FIELD_SELECTOR.to_string()),
        token = Value::String(token.to_string()),
    )
}

pub fn submit_token() -> String {
    format!(
        r#"(() => {{
    const field = document.querySelector({selector});
    const form = field ? (field.form || field.closest('form')) : null;
    if (form) {{
        const button = form.querySelector('button[type="submit"], input[type="submit"], button:not([type])');
        if (button) form.requestSubmit(button);
        else if (typeof form.requestSubmit === 'function') form.requestSubmit();
        else form.submit();
        return 'form';
    }}
    const button = document.querySelector('button[type="submit"], input[type="submit"]');
    if (button) {{
        button.click();
        return 'button';
    }}
    return 'none';
}})()"#,
        selector = Value::String(TOKEN_FIELD_SELECTOR.to_string()),
    )
}

pub const CHALLENGE_REMAINING: &str = r#"(() => {
    const title = (document.title || '').toLowerCase();
    const text = (document.body ? document.body.innerText : '').toLowerCase();
    const markers = [
        'just a moment', 'checking your browser', 'verify you are human',
        'verifying you are human', 'cf-browser-verification', 'challenge-platform',
    ];
    if (markers.some(marker => title.includes(marker) || text.includes(marker))) return true;
    const fields = Array.from(document.querySelectorAll(
        '[name="cf-turnstile-response"], [name="g-recaptcha-response"], [name="h-captcha-response"]'
    ));
    return fields.length > 0 && fields.every(field => !field.value);
})()"#;

/// Snapshot of everything the challenge detector needs in one round trip:
/// the rendered HTML (marker scan), the title and the token field state.
pub const CHALLENGE_PROBE: &str = r#"(() => {
    const fields = Array.from(document.querySelectorAll(
        'input[name="cf-turnstile-response"], textarea[name="cf-turnstile-response"], '
        + 'input[name="g-recaptcha-response"], textarea[name="g-recaptcha-response"], '
        + 'input[name="h-captcha-response"], textarea[name="h-captcha-response"]'
    ));
    const token_length = fields.length ? Math.max(...fields.map(field => (field.value || '').length)) : -1;
    return {
        html: document.documentElement ? document.documentElement.outerHTML : '',
        title: document.title || '',
        token_length: token_length,
    };
})()"#;

/// Hits the Turnstile widget the way a person would: find the checkbox
/// (open shadow roots first, then hit test with elementFromPoint) and fire
/// the whole pointer sequence instead of a bare click. Layout dependent:
/// elementFromPoint needs real boxes (CAPY-317); without them the DOM lookup
/// is the fallback and the result reports clicked=false when nothing is hit.
pub const TURNSTILE_CLICK: &str = r#"(() => {
    const WIDGET = /turnstile|cf-chl|challenge/i;
    let inChallengeFrame = false;
    try {
        inChallengeFrame = /(^|\.)challenges\.cloudflare\.com$/.test(location.hostname || '');
    } catch (error) {}
    const checkboxes = [];
    const others = [];
    const hits = [];
    const seen = new Set();
    const add = (bucket, el, how, point) => {
        if (!el || seen.has(el)) return;
        seen.add(el);
        bucket.push({ el: el, how: how, point: point });
    };
    const isCheckbox = (el) => {
        try {
            if ((el.tagName || '').toUpperCase() === 'INPUT' && String(el.type || '').toLowerCase() === 'checkbox') return true;
            return el.getAttribute && el.getAttribute('role') === 'checkbox';
        } catch (error) { return false; }
    };
    const looksTurnstile = (el) => {
        try {
            const hint = String(el.id || '') + ' ' + (typeof el.className === 'string' ? el.className : '');
            if (WIDGET.test(hint)) return true;
            return (el.tagName || '').toUpperCase() === 'IFRAME' && /challenges\.cloudflare\.com/.test(String(el.src || ''));
        } catch (error) { return false; }
    };
    const walk = (root, depth) => {
        if (!root || depth > 6) return;
        let controls = [];
        try {
            controls = Array.from(root.querySelectorAll('input[type="checkbox"], [role="checkbox"], label, button'));
        } catch (error) {}
        for (const el of controls) {
            if (isCheckbox(el)) add(checkboxes, el, 'dom', null);
            else if (inChallengeFrame || looksTurnstile(el)) add(others, el, 'dom', null);
        }
        let all = [];
        try { all = Array.from(root.querySelectorAll('*')); } catch (error) {}
        for (const el of all) {
            if (el.shadowRoot) walk(el.shadowRoot, depth + 1);
        }
    };
    walk(document, 0);
    let width = 320, height = 120;
    try {
        width = Math.min(Math.max(window.innerWidth || 0, 320), 480);
        height = Math.min(Math.max(window.innerHeight || 0, 0), 160);
    } catch (error) {}
    for (let y = 8; y <= height; y += 8) {
        for (let x = 8; x <= width; x += 8) {
            let el = null;
            try { el = document.elementFromPoint(x, y); } catch (error) {}
            if (!el || el === document.documentElement || el === document.body) continue;
            if (isCheckbox(el)) { add(checkboxes, el, 'hit', { x: x, y: y }); continue; }
            if (el.shadowRoot) {
                let inner = [];
                try {
                    inner = Array.from(el.shadowRoot.querySelectorAll('input[type="checkbox"], [role="checkbox"], label, button'));
                } catch (error) {}
                const boxes = inner.filter(isCheckbox);
                for (const node of boxes) add(checkboxes, node, 'shadow', { x: x, y: y });
                if (!boxes.length && inner.length) add(others, inner[0], 'shadow-control', { x: x, y: y });
                if (!inner.length && (inChallengeFrame || looksTurnstile(el))) add(others, el, 'hit-host', { x: x, y: y });
                continue;
            }
            if (looksTurnstile(el)) { add(others, el, 'hit-widget', { x: x, y: y }); continue; }
            if (inChallengeFrame) add(hits, el, 'hit-frame', { x: x, y: y });
        }
    }
    const target = checkboxes[0] || others[0] || hits[0];
    if (!target) return { clicked: false, why: 'no-target', frame: inChallengeFrame };
    const el = target.el;
    let rect = null;
    try { rect = el.getBoundingClientRect ? el.getBoundingClientRect() : null; } catch (error) {}
    const x = target.point ? target.point.x : Math.round((rect ? rect.left + rect.width / 2 : 0));
    const y = target.point ? target.point.y : Math.round((rect ? rect.top + rect.height / 2 : 0));
    const base = {
        bubbles: true, cancelable: true, composed: true, view: window,
        clientX: x, clientY: y, screenX: x, screenY: y,
        button: 0, buttons: 1, detail: 1, pointerId: 1, pointerType: 'mouse',
        isPrimary: true, width: 1, height: 1, pressure: 0.5,
    };
    const fire = (type, Ctor, extra) => {
        let event = null;
        try {
            event = new Ctor(type, Object.assign({}, base, extra || {}));
        } catch (error) {
            event = new Event(type, { bubbles: true, cancelable: true, composed: true });
        }
        try { el.dispatchEvent(event); } catch (error) {}
    };
    try { if (el.focus) el.focus(); } catch (error) {}
    fire('pointerover', PointerEvent, null);
    fire('pointerenter', PointerEvent, null);
    fire('pointermove', PointerEvent, { buttons: 0, pressure: 0 });
    fire('pointerdown', PointerEvent, null);
    fire('mousedown', MouseEvent, null);
    fire('pointerup', PointerEvent, { buttons: 0 });
    fire('mouseup', MouseEvent, { buttons: 0 });
    fire('click', MouseEvent, { buttons: 0 });
    fire('pointerout', PointerEvent, { buttons: 0 });
    fire('pointerleave', PointerEvent, { buttons: 0 });
    return {
        clicked: true,
        how: target.how,
        frame: inChallengeFrame,
        found_checkboxes: checkboxes.length,
        x: x,
        y: y,
        tag: (el.tagName || '').toLowerCase(),
        role: el.getAttribute ? (el.getAttribute('role') || '') : '',
    };
})()"#;

/// Viewport point of the Turnstile widget in the top document (checkbox side
/// of the widget box), used by the CDP input fallback.
pub const TURNSTILE_WIDGET_POINT: &str = r#"(() => {
    const selectors = [
        '.cf-turnstile',
        '[class*="cf-turnstile"]',
        'iframe[src*="challenges.cloudflare.com"]',
        '[name="cf-turnstile-response"]',
    ];
    for (const selector of selectors) {
        let el = null;
        try { el = document.querySelector(selector); } catch (error) {}
        if (!el) continue;
        let rect = null;
        try { rect = el.getBoundingClientRect(); } catch (error) {}
        if (!rect || rect.width <= 0 || rect.height <= 0) continue;
        const offset = selector === '[name="cf-turnstile-response"]' ? 0 : Math.min(30, rect.width / 2);
        return { x: rect.left + offset, y: rect.top + rect.height / 2, width: rect.width, height: rect.height };
    }
    return null;
})()"#;

/// Interactive element list behind `refs()` (e1..eN) and ref locating in
/// `click`/`fill`. Both paths share this one selector so a ref from a
/// snapshot always resolves to the same node.
pub const REFS_SELECTOR: &str = "a[href], button, input:not([type=hidden]), textarea, select, [contenteditable=\"\"], [contenteditable=true], [role=button], [role=link], [role=textbox], [role=checkbox], [role=radio], [role=combobox], [role=searchbox], [role=switch]";

/// Semantic element extraction: every interactive element becomes a flat
/// record with normalized role, readable name, deterministic CSS selector,
/// candidate actions, visibility/enabled/clickable flags and owning form.
pub const REFS: &str = r#"(() => {
  const selector = "a[href], button, input:not([type=hidden]), textarea, select, [contenteditable=\"\"], [contenteditable=true], [role=button], [role=link], [role=textbox], [role=checkbox], [role=radio], [role=combobox], [role=searchbox], [role=switch]";
  const state = window.__fastinkRefs && typeof window.__fastinkRefs === 'object'
    ? window.__fastinkRefs
    : (window.__fastinkRefs = { gen: 0, refs: {} });
  for (const stale of document.querySelectorAll('[data-fastink-ref]')) {
    stale.removeAttribute('data-fastink-ref');
  }
  state.gen = (Number(state.gen) || 0) + 1;
  state.refs = {};
  const clean = (value) => String(value == null ? '' : value).replace(/\s+/g, ' ').trim();
  const escapeSel = (value) => String(value).replace(/[^a-zA-Z0-9_-]/g, (c) => '\\' + c);
  const escapeAttr = (value) => String(value).replace(/\\/g, '\\\\').replace(/"/g, '\\"');
  const labelFor = (el) => {
    if (el.id) {
      try {
        const labels = document.querySelectorAll('label[for="' + escapeAttr(el.id) + '"]');
        if (labels && labels.length) return clean(labels[0].innerText || labels[0].textContent);
      } catch (error) {}
    }
    try {
      const parent = el.closest ? el.closest('label') : null;
      if (parent) return clean(parent.innerText || parent.textContent);
    } catch (error) {}
    return '';
  };
  const roleOf = (el) => {
    const explicit = clean(el.getAttribute('role')).toLowerCase();
    if (explicit) {
      if (explicit === 'combobox' || explicit === 'listbox') return 'select';
      return explicit;
    }
    const tag = el.tagName.toLowerCase();
    if (tag === 'a') return 'link';
    if (tag === 'button') return 'button';
    if (tag === 'select') return 'select';
    if (tag === 'textarea') return 'textbox';
    if (tag === 'input') {
      const type = (el.getAttribute('type') || 'text').toLowerCase();
      if (type === 'submit' || type === 'button' || type === 'reset' || type === 'image') return 'button';
      if (type === 'checkbox') return 'checkbox';
      if (type === 'radio') return 'radio';
      if (type === 'range') return 'slider';
      if (type === 'file') return 'file';
      if (type === 'search') return 'searchbox';
      return 'textbox';
    }
    return 'button';
  };
  const nameOf = (el, tag) => {
    const aria = clean(el.getAttribute('aria-label'));
    if (aria) return aria;
    const labelledby = clean(el.getAttribute('aria-labelledby'));
    if (labelledby) {
      const parts = labelledby.split(' ').map((id) => {
        const node = document.getElementById(id);
        return node ? clean(node.innerText || node.textContent) : '';
      }).filter(Boolean);
      if (parts.length) return clean(parts.join(' ')).slice(0, 120);
    }
    const label = labelFor(el);
    if (label) return label.slice(0, 120);
    const text = clean(el.innerText || el.textContent);
    if (text) return text.slice(0, 120);
    const placeholder = clean(el.getAttribute('placeholder'));
    if (placeholder) return placeholder;
    const title = clean(el.getAttribute('title'));
    if (title) return title;
    if (tag === 'input') return clean(el.value || el.getAttribute('value'));
    return '';
  };
  const selectorOf = (el) => {
    if (el.id) return '#' + escapeSel(el.id);
    const name = el.getAttribute('name');
    if (name) return el.tagName.toLowerCase() + '[name="' + escapeAttr(name) + '"]';
    const aria = el.getAttribute('aria-label');
    if (aria) return el.tagName.toLowerCase() + '[aria-label="' + escapeAttr(aria) + '"]';
    if (el.tagName === 'A' && el.hasAttribute('href')) {
      try {
        if (document.querySelectorAll('a[href]').length === 1) return 'a[href]';
      } catch (error) {}
    }
    const parts = [];
    let cur = el;
    while (cur && cur.nodeType === 1 && cur !== document.documentElement) {
      if (cur.id) { parts.unshift('#' + escapeSel(cur.id)); break; }
      const tag = cur.tagName.toLowerCase();
      let nth = 1;
      let sib = cur.previousElementSibling;
      while (sib) {
        if (sib.tagName === cur.tagName) nth += 1;
        sib = sib.previousElementSibling;
      }
      parts.unshift(tag + ':nth-of-type(' + nth + ')');
      cur = cur.parentElement;
    }
    return parts.join(' > ');
  };
  const actionsOf = (role) => {
    if (role === 'textbox' || role === 'searchbox') return ['fill', 'type_text', 'press_key', 'click'];
    return ['click'];
  };
  const viewportW = window.innerWidth || 0;
  const viewportH = window.innerHeight || 0;
  const docWidth = document.documentElement ? document.documentElement.scrollWidth || viewportW : viewportW;
  const docHeight = document.documentElement ? document.documentElement.scrollHeight || viewportH : viewportH;
  return Array.from(document.querySelectorAll(selector)).map((el, index) => {
    const refId = 'e' + (index + 1);
    el.setAttribute('data-fastink-ref', refId);
    state.refs[refId] = { gen: state.gen };
    const tag = el.tagName.toLowerCase();
    const role = roleOf(el);
    let style = null;
    try { style = getComputedStyle(el); } catch (error) {}
    let box = null;
    try { box = el.getBoundingClientRect(); } catch (error) {}
    const left = box ? (box.left != null ? box.left : box.x || 0) : 0;
    const top = box ? (box.top != null ? box.top : box.y || 0) : 0;
    const width = box ? (box.width || 0) : 0;
    const height = box ? (box.height || 0) : 0;
    const styled = !style || (style.display !== 'none' && style.visibility !== 'hidden' && style.visibility !== 'collapse' && String(style.opacity) !== '0');
    const visible = !!box && width > 0 && height > 0 && styled;
    const enabled = el.disabled !== true && el.getAttribute('aria-disabled') !== 'true';
    const clickable = visible && enabled && (!style || style.pointerEvents !== 'none');
    const inViewport = visible && left < viewportW && left + width > 0 && top < viewportH && top + height > 0 && left < docWidth && top < docHeight;
    let form = null;
    try {
      const formEl = el.form || (el.closest ? el.closest('form') : null);
      if (formEl) {
        form = {
          id: formEl.id || null,
          name: formEl.getAttribute('name') || null,
          action: formEl.getAttribute('action') || null,
          method: (formEl.getAttribute('method') || 'get').toLowerCase()
        };
      }
    } catch (error) {}
    return {
      id: refId,
      role: role,
      name: nameOf(el, tag),
      text: clean(el.innerText || el.textContent).slice(0, 120),
      tag: tag,
      type: tag === 'input' ? (el.getAttribute('type') || 'text').toLowerCase() : null,
      dom_id: el.id || null,
      placeholder: el.getAttribute('placeholder') || null,
      href: tag === 'a' ? (el.getAttribute('href') || null) : null,
      selector: selectorOf(el),
      actions: actionsOf(role),
      visible: visible,
      enabled: enabled,
      clickable: clickable,
      in_viewport: inViewport,
      form: form
    };
  });
})()"#;

pub const LINK_HREFS: &str = r#"(() => Array.from(document.querySelectorAll('a[href]')).map(element => ({
    name: (element.innerText || '').trim(),
    href: element.getAttribute('href')
})))()"#;

pub fn main_text(selector: &str) -> String {
    format!(
        r#"((selector) => {{
    const node = document.querySelector(selector)?.cloneNode(true);
    if (!node) return null;
    node.querySelectorAll('script, style, template, noscript').forEach(element => element.remove());
    return node.textContent;
}})({selector})"#,
        selector = Value::String(selector.to_string()),
    )
}

pub fn exists(selector: &str) -> String {
    format!(
        "Boolean(document.querySelector({}))",
        Value::String(selector.to_string())
    )
}

pub fn fill(selector: &str, value: &str) -> String {
    format!(
        r#"((selector, value) => {{
    const element = document.querySelector(selector);
    if (!element) return false;
    if (element.focus) element.focus();
    const proto = element.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    const setter = Object.getOwnPropertyDescriptor(proto, 'value')?.set;
    if (setter) setter.call(element, value); else element.value = value;
    element.dispatchEvent(new Event('input', {{bubbles: true}}));
    element.dispatchEvent(new Event('change', {{bubbles: true}}));
    return true;
}})({selector}, {value})"#,
        selector = Value::String(selector.to_string()),
        value = Value::String(value.to_string()),
    )
}

pub fn click(selector: &str) -> String {
    format!(
        r#"((selector) => {{
    const element = document.querySelector(selector);
    if (!element) return false;
    element.click();
    return true;
}})({selector})"#,
        selector = Value::String(selector.to_string()),
    )
}

/// Viewport centre and box of an element, used to aim humanized clicks.
pub fn center(selector: &str) -> String {
    format!(
        r#"((selector) => {{
    const element = document.querySelector(selector);
    if (!element) return null;
    try {{ element.scrollIntoView({{block: 'center', inline: 'center'}}); }} catch (error) {{}}
    const rect = element.getBoundingClientRect();
    if (!rect || rect.width <= 0 || rect.height <= 0) return null;
    return {{
        x: rect.left + rect.width / 2,
        y: rect.top + rect.height / 2,
        width: rect.width,
        height: rect.height,
    }};
}})({selector})"#,
        selector = Value::String(selector.to_string()),
    )
}

/// Focus an input and select its contents so humanized typing replaces it.
pub fn focus_for_typing(selector: &str) -> String {
    format!(
        r#"((selector) => {{
    const element = document.querySelector(selector);
    if (!element) return false;
    if (element.focus) element.focus();
    if (typeof element.select === 'function') {{
        try {{ element.select(); }} catch (error) {{}}
    }}
    return true;
}})({selector})"#,
        selector = Value::String(selector.to_string()),
    )
}

pub const READY_STATE: &str = "document.readyState";

pub const NAVIGATION_STATUS: &str = r#"(() => {
    const entry = performance.getEntriesByType('navigation')[0];
    return entry && typeof entry.responseStatus === 'number' ? entry.responseStatus : 0;
})()"#;

pub const DOCUMENT_HTML: &str =
    "document.documentElement ? document.documentElement.outerHTML : ''";
