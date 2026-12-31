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

pub const TURNSTILE_TOKEN_LENGTH: &str = r#"(() => {
    const fields = Array.from(document.querySelectorAll(
        'input[name="cf-turnstile-response"], textarea[name="cf-turnstile-response"], '
        + 'input[name="g-recaptcha-response"], textarea[name="g-recaptcha-response"], '
        + 'input[name="h-captcha-response"], textarea[name="h-captcha-response"]'
    ));
    if (!fields.length) return -1;
    return Math.max(...fields.map(field => (field.value || '').length));
})()"#;

pub const CHALLENGE_TITLE: &str =
    r#"(() => /just a moment|checking your browser|verify you are human/i.test(document.title || ''))()"#;

pub const CHALLENGE_FRAME: &str =
    r#"(() => Boolean(document.querySelector('iframe[src*="challenges.cloudflare.com"]')))()"#;

pub const DISMISS_CONSENT: &str = r#"(() => {
    const labels = ['got it', 'accept all', 'accept cookies', 'accept', 'i agree', 'agree',
        '同意', '我同意', '接受', '知道了'];
    for (const element of document.querySelectorAll('button, [role="button"], a')) {
        const text = (element.innerText || '').trim().toLowerCase();
        if (!text || text.length > 30 || element.offsetParent === null) continue;
        if (labels.some(label => text === label || text.includes(label))) {
            element.click();
            return text;
        }
    }
    return '';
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

pub fn click_any(selector: &str) -> String {
    format!(
        r#"(() => {{
    const element = document.querySelector({selector});
    if (!element) return false;
    element.click();
    return true;
}})()"#,
        selector = Value::String(selector.to_string()),
    )
}

pub const READY_STATE: &str = "document.readyState";

pub const NAVIGATION_STATUS: &str = r#"(() => {
    const entry = performance.getEntriesByType('navigation')[0];
    return entry && typeof entry.responseStatus === 'number' ? entry.responseStatus : 0;
})()"#;

pub const DOCUMENT_HTML: &str = "document.documentElement ? document.documentElement.outerHTML : ''";
