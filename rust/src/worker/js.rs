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
    const candidates = [];
    const seen = new Set();
    const add = (el, how, point) => {
        if (!el || seen.has(el)) return;
        seen.add(el);
        candidates.push({ el: el, how: how, point: point });
    };
    const walk = (root, depth) => {
        if (!root || depth > 6) return;
        let controls = [];
        try {
            controls = Array.from(root.querySelectorAll('input[type="checkbox"], [role="checkbox"], label, button'));
        } catch (error) {}
        for (const el of controls) add(el, 'dom', null);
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
            if (el.tagName === 'INPUT' && el.type === 'checkbox') {
                add(el, 'hit', { x: x, y: y });
            } else if (el.shadowRoot) {
                let inner = [];
                try {
                    inner = Array.from(el.shadowRoot.querySelectorAll('input[type="checkbox"], [role="checkbox"], label, button'));
                } catch (error) {}
                for (const node of inner) add(node, 'shadow', { x: x, y: y });
                if (!inner.length) add(el, 'hit-host', { x: x, y: y });
            } else {
                add(el, 'hit', { x: x, y: y });
            }
        }
    }
    const target = candidates[0];
    if (!target) return { clicked: false, why: 'no-target' };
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
        x: x,
        y: y,
        tag: (el.tagName || '').toLowerCase(),
        role: el.getAttribute ? (el.getAttribute('role') || '') : '',
    };
})()"#;

pub const REFS: &str = r#"(() => Array.from(document.querySelectorAll('a[href], button')).map(element => ({
    role: element.tagName === 'A' ? 'link' : 'button',
    name: (element.innerText || '').trim()
})))()"#;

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

pub const READY_STATE: &str = "document.readyState";

pub const NAVIGATION_STATUS: &str = r#"(() => {
    const entry = performance.getEntriesByType('navigation')[0];
    return entry && typeof entry.responseStatus === 'number' ? entry.responseStatus : 0;
})()"#;

pub const DOCUMENT_HTML: &str = "document.documentElement ? document.documentElement.outerHTML : ''";
