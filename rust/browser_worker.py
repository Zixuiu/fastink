"""Fixture and configured-origin renderer for the Rust replay service, using private stdio."""

import argparse
import asyncio
from collections import Counter
from contextlib import asynccontextmanager, suppress
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import sys
from urllib.parse import urlsplit

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from playwright.async_api import Error as PlaywrightError
from playwright.async_api import TimeoutError as PlaywrightTimeoutError

from browser_runtime import BrowserRuntime, launch
from mvp import AccessUnavailable, FIXTURES, ReplayService, Reply
from session import BLOCKED_CHALLENGE, BlockedChallenge, SessionManager

TOKEN_FIELD_SELECTOR = (
    'input[name="cf-turnstile-response"], textarea[name="cf-turnstile-response"], '
    'input[name="g-recaptcha-response"], textarea[name="g-recaptcha-response"], '
    'input[name="h-captcha-response"], textarea[name="h-captcha-response"], '
    'input[id$="_response"], textarea[id$="_response"]'
)

PREPARE_TOKEN_JS = f"""token => {{
    const fields = Array.from(document.querySelectorAll({json.dumps(TOKEN_FIELD_SELECTOR)}));
    for (const field of fields) {{
        field.value = token;
        field.dispatchEvent(new Event('input', {{bubbles: true}}));
        field.dispatchEvent(new Event('change', {{bubbles: true}}));
    }}
    const form = fields.map(field => field.form || field.closest('form')).find(Boolean) || null;
    return {{fields: fields.length, form: Boolean(form)}};
}}"""

SUBMIT_TOKEN_JS = f"""() => {{
    const field = document.querySelector({json.dumps(TOKEN_FIELD_SELECTOR)});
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
}}"""

CHALLENGE_HOSTS = {"challenges.cloudflare.com", "challenge.cloudflare.com"}
CHALLENGE_DOCUMENT_MARKERS = (
    b"just a moment",
    b"cf-browser-verification",
    b"checking your browser",
    b"verify you are human",
    b"verifying you are human",
    b"attention required",
    b"enable javascript and cookies to continue",
)

TURNSTILE_TOKEN_JS = """() => {
    const fields = Array.from(document.querySelectorAll(
        'input[name="cf-turnstile-response"], textarea[name="cf-turnstile-response"], '
        + 'input[name="g-recaptcha-response"], textarea[name="g-recaptcha-response"], '
        + 'input[name="h-captcha-response"], textarea[name="h-captcha-response"]'
    ));
    if (!fields.length) return -1;
    return Math.max(...fields.map(field => (field.value || '').length));
}"""

DISMISS_CONSENT_JS = """() => {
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
}"""

CHALLENGE_REMAINING_JS = """() => {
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
}"""


async def inject_token(page, token):
    prepared = await page.evaluate(PREPARE_TOKEN_JS, token)
    if not prepared["fields"]:
        raise AccessUnavailable("The challenge has no token field to inject")
    if prepared["form"]:
        try:
            async with page.expect_navigation(wait_until="domcontentloaded", timeout=8_000):
                await page.evaluate(SUBMIT_TOKEN_JS)
        except PlaywrightTimeoutError:
            pass
    else:
        submitted = await page.evaluate(SUBMIT_TOKEN_JS)
        if submitted != "none":
            try:
                await page.wait_for_load_state("domcontentloaded", timeout=3_000)
            except PlaywrightTimeoutError:
                pass
    if await page.evaluate(CHALLENGE_REMAINING_JS):
        raise AccessUnavailable("The origin denied access")


BLOCKS = Counter()

TRACKER_DOMAINS = (
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "doubleclick.net",
    "googleadservices.com",
    "googlesyndication.com",
    "adservice.google.com",
    "connect.facebook.net",
    "facebook.net",
    "analytics.twitter.com",
    "ads-twitter.com",
    "static.ads-twitter.com",
    "hotjar.com",
    "mixpanel.com",
    "segment.com",
    "segment.io",
    "amplitude.com",
    "sentry.io",
    "newrelic.com",
    "nr-data.net",
    "clarity.ms",
    "hm.baidu.com",
    "eclick.baidu.com",
    "pos.baidu.com",
    "cpro.baidu.com",
    "cnzz.com",
    "umeng.com",
    "plausible.io",
    "matomo.cloud",
    "statcounter.com",
    "quantserve.com",
    "scorecardresearch.com",
    "mc.yandex.ru",
    "top-fwz1.mail.ru",
    "branch.io",
    "appsflyer.com",
    "adjust.com",
    "kochava.com",
    "flurry.com",
    "criteo.com",
    "criteo.net",
    "taboola.com",
    "outbrain.com",
    "adnxs.com",
    "adsafeprotected.com",
    "cloudflareinsights.com",
    "bugsnag.com",
    "rollbar.com",
    "logrocket.com",
    "fullstory.com",
    "mouseflow.com",
    "crazyegg.com",
    "luckyorange.com",
    "hs-analytics.net",
    "hsforms.com",
    "hubspot.com",
    "marketo.net",
    "pardot.com",
    "onesignal.com",
    "intercom.io",
    "gdt.qq.com",
    "e.qq.com",
    "log.snssdk.com",
    "mcs.zijieapi.com",
    "mon.snssdk.com",
    "51.la",
    "aldwx.com",
)

TRACKER_LABELS = {
    "analytics",
    "telemetry",
    "tracking",
    "tracker",
    "adservice",
    "adserver",
    "advertising",
    "beacon",
}

BINARY_CONTENT_TYPES = {
    "application/pdf",
    "application/octet-stream",
    "application/zip",
    "application/x-zip-compressed",
    "application/gzip",
    "application/x-gzip",
    "application/x-tar",
    "application/x-7z-compressed",
    "application/x-rar-compressed",
    "application/vnd.rar",
    "application/x-bzip2",
    "application/x-xz",
    "application/x-msdownload",
    "application/x-msdos-program",
    "application/x-apple-diskimage",
    "application/x-iso9660-image",
    "application/vnd.android.package-archive",
    "application/vnd.amazon.ebook",
    "application/epub+zip",
    "application/msword",
    "application/vnd.ms-excel",
    "application/vnd.ms-powerpoint",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    "application/font-woff",
    "font/woff",
    "font/woff2",
    "font/ttf",
    "font/otf",
}

BINARY_EXTENSIONS = {
    ".pdf",
    ".zip",
    ".gz",
    ".tgz",
    ".tar",
    ".rar",
    ".7z",
    ".bz2",
    ".xz",
    ".exe",
    ".msi",
    ".dmg",
    ".pkg",
    ".iso",
    ".bin",
    ".apk",
    ".deb",
    ".rpm",
    ".mp4",
    ".m4v",
    ".webm",
    ".mkv",
    ".mov",
    ".avi",
    ".wmv",
    ".flv",
    ".mp3",
    ".wav",
    ".flac",
    ".ogg",
    ".m4a",
    ".aac",
    ".woff",
    ".woff2",
    ".ttf",
    ".otf",
    ".eot",
    ".doc",
    ".docx",
    ".xls",
    ".xlsx",
    ".ppt",
    ".pptx",
}

BINARY_SIZE_LIMIT = 1_048_576
TEXTUAL_CONTENT_TYPES = (
    "text/",
    "application/json",
    "application/javascript",
    "application/x-javascript",
    "application/xml",
    "application/xhtml+xml",
    "application/rss+xml",
    "application/atom+xml",
)
ALWAYS_INSPECT_RESOURCES = {"document", "fetch", "xhr", "other", "eventsource"}


def is_tracker_url(url):
    parts = urlsplit(url)
    host = (parts.hostname or "").lower().rstrip(".")
    if not host:
        return False
    if any(host == domain or host.endswith("." + domain) for domain in TRACKER_DOMAINS):
        return True
    return any(label in TRACKER_LABELS for label in host.split("."))


def wants_binary(headers):
    accept = headers.get("accept", "").lower()
    return any(
        marker in accept
        for marker in ("application/pdf", "application/octet-stream", "video/", "audio/")
    )


def is_binary_url(url):
    path = urlsplit(url).path.lower()
    name = path.rsplit("/", 1)[-1]
    return "." in name and name[name.rfind("."):] in BINARY_EXTENSIONS


def is_binary_content_type(value):
    media = value.split(";", 1)[0].strip().lower()
    if not media:
        return False
    if media.startswith(("video/", "audio/", "image/")):
        return True
    return media in BINARY_CONTENT_TYPES


def is_large_binary(response, content_type):
    media = content_type.split(";", 1)[0].strip().lower()
    if media.startswith(TEXTUAL_CONTENT_TYPES):
        return False
    length = response.headers.get("content-length", "")
    try:
        return int(length) > BINARY_SIZE_LIMIT
    except ValueError:
        return False


def same_websocket_origin(parts, origin):
    scheme, netloc = origin
    schemes = {"http": {"http", "ws"}, "https": {"https", "wss"}}.get(scheme, {scheme})
    return parts.netloc == netloc and parts.scheme in schemes


async def inspect_document(response):
    header = response.headers.get("cf-mitigated", "").lower()
    if header == "challenge" or response.status in {401, 403, 407, 429, 451}:
        return True
    if response.status != 200 or "text/html" not in response.headers.get("content-type", "").lower():
        return False
    body = await response.body()
    if len(body) > 1_048_576:
        raise ValueError("Navigation response exceeded the HTML limit")
    lowered = body.lower()
    return any(marker in lowered for marker in CHALLENGE_DOCUMENT_MARKERS)


TURNSTILE_READY_JS = f"() => ({TURNSTILE_TOKEN_JS})() > 0"

CHALLENGE_TITLE_JS = (
    "() => /just a moment|checking your browser|verify you are human/i.test(document.title || '')"
)


def turnstile_present(page):
    return any("challenges.cloudflare.com" in frame.url for frame in page.frames)


async def wait_for_turnstile_token(page, timeout_ms):
    try:
        await page.wait_for_function(
            TURNSTILE_READY_JS, polling=100, timeout=max(1, int(timeout_ms))
        )
        return True
    except PlaywrightTimeoutError:
        return False
    except PlaywrightError:
        return False


async def solve_turnstile(page, timeout_seconds=40.0):
    """Wait for an embedded Turnstile widget to issue a token, clicking it when needed."""
    loop = asyncio.get_running_loop()
    started = loop.time()
    deadline = started + timeout_seconds
    consent_dismissed = False
    next_click = started + 1.2
    absent_since = None
    while loop.time() < deadline:
        try:
            length = await page.evaluate(TURNSTILE_TOKEN_JS)
        except PlaywrightError:
            length = -1
        if isinstance(length, int) and length > 0:
            return True
        frame = next(
            (f for f in page.frames if "challenges.cloudflare.com" in f.url), None
        )
        challenge_title = await page.evaluate(CHALLENGE_TITLE_JS)
        if (isinstance(length, int) and length >= 0) or frame is not None or challenge_title:
            absent_since = None
        elif absent_since is None:
            absent_since = loop.time()
        elif loop.time() - absent_since >= 1.5:
            return False
        if not consent_dismissed and loop.time() >= started + 1.2:
            try:
                consent_dismissed = bool(await page.evaluate(DISMISS_CONSENT_JS))
            except PlaywrightError:
                consent_dismissed = False
            if consent_dismissed:
                next_click = max(next_click, loop.time() + 0.5)
        if frame is not None and loop.time() >= next_click:
            handled = False
            for selector in (
                'input[type="checkbox"]',
                '[role="checkbox"]',
                'button',
                'label',
            ):
                try:
                    locator = frame.locator(selector)
                    if await locator.count():
                        await locator.first.click(timeout=1_500)
                        handled = True
                        break
                except PlaywrightError:
                    pass
            if not handled:
                try:
                    element = await frame.frame_element()
                    box = await element.bounding_box()
                    if box and box["width"] > 2 and box["height"] > 2:
                        x = box["x"] + min(22, box["width"] / 4)
                        y = box["y"] + box["height"] / 2
                        await page.mouse.move(x - 40, y - 12, steps=4)
                        await page.mouse.move(x, y, steps=8)
                        await page.mouse.click(x, y)
                except PlaywrightError:
                    pass
            next_click = loop.time() + 2.0
        remaining = deadline - loop.time()
        if remaining <= 0:
            break
        if frame is not None and next_click > loop.time():
            wait_seconds = min(next_click - loop.time(), remaining)
        elif frame is not None:
            wait_seconds = min(0.05, remaining)
        else:
            wait_seconds = min(0.5, remaining)
        if await wait_for_turnstile_token(page, wait_seconds * 1000):
            return True
    return False


async def wait_challenge_clear(page, timeout_seconds=10.0):
    loop = asyncio.get_running_loop()
    deadline = loop.time() + timeout_seconds
    while loop.time() < deadline:
        try:
            if not await page.evaluate(CHALLENGE_REMAINING_JS):
                return True
        except PlaywrightError:
            pass
        await page.wait_for_timeout(300)
    return False


@asynccontextmanager
async def resource_guard(runtime, context, origin, inspect, allow_challenge=False, allow_images=False):
    request_context = None
    if runtime.instance is not None and runtime.instance.policy == "economy":
        request_context = await runtime.instance.driver.request.new_context()

    async def abort(route, reason):
        BLOCKS[reason] += 1
        with suppress(PlaywrightError):
            await route.abort()

    async def decoded_fulfill(route, response):
        headers = {
            key: value
            for key, value in response.headers.items()
            if key.lower() not in ("content-encoding", "content-length")
        }
        await route.fulfill(status=response.status, headers=headers, body=await response.body())

    async def guard_request(route):
        request = route.request
        parts = urlsplit(request.url)
        host = (parts.hostname or "").lower()
        if allow_challenge and host in CHALLENGE_HOSTS:
            await route.continue_()
            return
        if is_tracker_url(request.url):
            await abort(route, "blocked_trackers")
            return
        if (parts.scheme, parts.netloc) != origin:
            await abort(route, "blocked_external")
            return
        resource = request.resource_type
        if resource == "image" and allow_images:
            await route.continue_()
            return
        if resource in {"image", "media", "font"}:
            reason = {"image": "blocked_images", "media": "blocked_media", "font": "blocked_fonts"}
            await abort(route, reason[resource])
            return
        if is_binary_url(request.url) or wants_binary(request.headers):
            await abort(route, "blocked_binary")
            return
        if (
            inspect is None
            and request_context is None
            and resource not in ALWAYS_INSPECT_RESOURCES
        ):
            await route.continue_()
            return
        try:
            if request_context is None:
                response = await route.fetch(
                    max_redirects=0,
                    headers={**request.headers, "accept-encoding": "identity"},
                )
            else:
                response = await request_context.fetch(
                    request, max_redirects=0, timeout=12_000
                )
            try:
                content_type = response.headers.get("content-type", "")
                if is_binary_content_type(content_type) or is_large_binary(response, content_type):
                    await abort(route, "blocked_binary")
                elif 300 <= response.status < 400 and response.status != 304:
                    await abort(route, "blocked_redirect")
                elif (
                    inspect is not None
                    and resource == "document"
                    and await inspect(response)
                ):
                    runtime.burn_session("challenge")
                    await route.fulfill(
                        status=response.status,
                        headers={"cf-mitigated": "challenge"},
                        body="",
                    )
                else:
                    await decoded_fulfill(route, response)
            finally:
                await response.dispose()
        except (PlaywrightError, ValueError):
            with suppress(PlaywrightError):
                await route.abort()

    async def guard_socket(socket):
        parts = urlsplit(socket.url)
        socket_host = (parts.hostname or "").lower()
        if (
            (same_websocket_origin(parts, origin) and not is_tracker_url(socket.url))
            or (allow_challenge and socket_host in CHALLENGE_HOSTS)
        ):
            socket.connect_to_server()
        else:
            BLOCKS["blocked_websockets"] += 1
            await socket.close()

    try:
        try:
            await context.route_web_socket("**/*", guard_socket)
        except PlaywrightError:
            # Camoufox contexts run under world isolation, where Playwright cannot mock
            # WebSockets; the route would do nothing, so the guard is skipped there.
            pass
        await context.route("**/*", guard_request)
        yield context
    finally:
        if request_context is not None:
            await request_context.dispose()


def stats(runtime):
    snapshot = runtime.stats()
    snapshot.update(BLOCKS)
    return snapshot


async def run_actions(page, actions):
    for action in actions:
        timeout = int(action.get("timeout_ms") or 5_000)
        if action.get("fill") is not None:
            value = action.get("value")
            if value is None and action.get("value_env"):
                value = os.environ.get(action["value_env"])
                if value is None:
                    raise AccessUnavailable(
                        f"Missing environment variable {action['value_env']}"
                    )
            await page.fill(action["fill"], str(value), timeout=timeout)
        elif action.get("click") is not None:
            await page.click(action["click"], timeout=timeout)
        elif action.get("wait_selector") is not None:
            await page.wait_for_selector(action["wait_selector"], timeout=timeout)
        elif action.get("wait_ms") is not None:
            await page.wait_for_timeout(int(action["wait_ms"]))


SNAPSHOT_JS = r"""selector => {
  const SKIP = new Set(['SCRIPT','STYLE','NOSCRIPT','TEMPLATE','META','LINK','HEAD','TITLE','BASE']);
  const ROLES = {
    MAIN:'main',NAV:'navigation',ASIDE:'complementary',ARTICLE:'article',SECTION:'region',FORM:'form',
    HEADER:'banner',FOOTER:'contentinfo',H1:'heading',H2:'heading',H3:'heading',H4:'heading',H5:'heading',
    H6:'heading',P:'paragraph',A:'link',BUTTON:'button',TEXTAREA:'textbox',SELECT:'combobox',IMG:'img',
    UL:'list',OL:'list',LI:'listitem',TABLE:'table',TR:'row',TD:'cell',TH:'columnheader',HR:'separator',
    DIALOG:'dialog',
  };
  const TEXT_ROLES = new Set(['paragraph','code','blockquote','caption']);
  const clean = value => (value || '').replace(/\s+/g, ' ').trim();
  const hidden = element => {
    if (element.getAttribute('aria-hidden') === 'true') return true;
    const style = getComputedStyle(element);
    return style.display === 'none' || style.visibility === 'hidden';
  };
  const roleOf = element => {
    const explicit = element.getAttribute('role');
    if (explicit) return explicit.trim().split(/\s+/)[0];
    if (element.tagName === 'INPUT') {
      const type = (element.getAttribute('type') || 'text').toLowerCase();
      if (type === 'hidden') return '';
      if (['button','submit','reset'].includes(type)) return 'button';
      if (type === 'checkbox') return 'checkbox';
      if (type === 'radio') return 'radio';
      return 'textbox';
    }
    return ROLES[element.tagName] || '';
  };
  const nameOf = (element, role) => {
    const aria = element.getAttribute('aria-label');
    if (aria && clean(aria)) return clean(aria);
    const labelledby = element.getAttribute('aria-labelledby');
    if (labelledby) {
      const text = clean(labelledby.split(/\s+/).map(id => {
        const node = document.getElementById(id);
        return node ? node.innerText : '';
      }).join(' '));
      if (text) return text;
    }
    if (element.tagName === 'IMG') return clean(element.getAttribute('alt'));
    if (role === 'link' || role === 'button' || role === 'heading') return clean(element.innerText);
    return '';
  };
  const attrsOf = element => {
    let out = '';
    const level = element.getAttribute('aria-level')
      || (/^H[1-6]$/.test(element.tagName) ? element.tagName.slice(1) : null);
    if (level) out += ' [level=' + level + ']';
    const checked = element.getAttribute('aria-checked')
      || (element.tagName === 'INPUT' && element.checked ? 'true' : null);
    if (checked === 'true') out += ' [checked]';
    else if (checked === 'mixed') out += ' [checked=mixed]';
    if (element.disabled) out += ' [disabled]';
    if (element.getAttribute('aria-expanded') === 'true') out += ' [expanded]';
    if (element.getAttribute('aria-pressed') === 'true') out += ' [pressed]';
    else if (element.getAttribute('aria-pressed') === 'mixed') out += ' [pressed=mixed]';
    return out;
  };
  const esc = value => value.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\n/g, ' ');
  const lines = [];
  const render = (element, depth) => {
    if (SKIP.has(element.tagName) || hidden(element)) return;
    const role = roleOf(element);
    if (!role) {
      for (const child of element.childNodes) {
        if (child.nodeType === 3) {
          const text = clean(child.textContent);
          if (text) lines.push('  '.repeat(depth) + '- text: ' + text);
        } else if (child.nodeType === 1) {
          render(child, depth);
        }
      }
      return;
    }
    const textParts = [];
    const elementChildren = [];
    const collect = node => {
      for (const child of node.childNodes) {
        if (child.nodeType === 3) {
          const text = clean(child.textContent);
          if (text) textParts.push(text);
        } else if (child.nodeType === 1) {
          if (SKIP.has(child.tagName) || hidden(child)) continue;
          if (!roleOf(child)) collect(child);
          else elementChildren.push(child);
        }
      }
    };
    collect(element);
    const name = nameOf(element, role);
    const text = textParts.join(' ');
    const indent = '  '.repeat(depth);
    const quoted = name ? ' "' + esc(name) + '"' : '';
    const head = '- ' + role + quoted + attrsOf(element);
    if (!elementChildren.length) {
      if (!name) {
        let leafText = text;
        if (!leafText && (element.tagName === 'INPUT' || element.tagName === 'TEXTAREA') && typeof element.value === 'string') leafText = clean(element.value);
        if (!leafText) {
          if (!TEXT_ROLES.has(role)) lines.push(indent + head);
          return;
        }
        lines.push(indent + '- ' + role + ': ' + leafText);
        return;
      }
      if (role === 'link') {
        const href = element.getAttribute('href');
        if (href !== null) {
          lines.push(indent + head + ':');
          lines.push(indent + '  - /url: "' + esc(href) + '"');
          return;
        }
      }
      lines.push(indent + head);
      return;
    }
    lines.push(indent + head + ':');
    if (!name && text) lines.push(indent + '  - text: ' + text);
    for (const child of elementChildren) render(child, depth + 1);
  };
  if (document.body) render(document.body, 0);
  let main = null;
  if (selector) {
    const node = document.querySelector(selector)?.cloneNode(true);
    if (node) {
      node.querySelectorAll('script, style, template, noscript').forEach(element => element.remove());
      main = node.textContent;
    }
  }
  const entries = Array.from(document.querySelectorAll('a[href], button')).map(element => ({
    role: element.tagName === 'A' ? 'link' : 'button',
    name: element.innerText.trim()
  }));
  return {snapshot: lines.join('\n'), entries, main};
}"""


async def render(runtime, url, main_selector=None, token=None, actions=None, allow_images=False):
    parts = urlsplit(url)
    origin = (parts.scheme, parts.netloc)
    target = main_selector is not None
    inspector = (
        inspect_document
        if target and token is None and runtime.policy == "economy"
        else None
    )
    async with runtime.context(origin, inspect_document=inspector) as context:
        async with resource_guard(runtime, context, origin, inspector, allow_challenge=target, allow_images=bool(allow_images)):
            page = await context.new_page()
            try:
                response = await page.goto(url, wait_until="domcontentloaded", timeout=15_000)
            except PlaywrightError as error:
                if "interrupted by another navigation" not in str(error):
                    raise
                await page.wait_for_load_state("domcontentloaded", timeout=8_000)
                response = await page.goto(page.url, wait_until="domcontentloaded", timeout=15_000)
            if response is None:
                raise ValueError("Missing navigation response")
            if target:
                if token is None and await response.header_value("cf-mitigated") == "challenge":
                    runtime.burn_session("challenge")
                    raise AccessUnavailable("The origin denied access")
                content_type = await response.header_value("content-type")
                if not content_type or content_type.split(";", 1)[0].strip().lower() != "text/html":
                    raise ValueError("Expected an HTML document")
            elif Reply(response.status, "", await response.body()).blocked:
                runtime.burn_session("challenge")
                raise AccessUnavailable("The fixture denied access during navigation")
            if response.status != 200:
                runtime.observe(status=response.status)
                raise ValueError(f"Navigation returned HTTP {response.status}")
            if target and token is not None:
                await inject_token(page, token)
            elif target:
                if runtime.policy == "economy":
                    # Obscura cannot solve Turnstile; only give the widget its
                    # short window when the page really rendered one.
                    fields = await page.evaluate(TURNSTILE_TOKEN_JS)
                    if (
                        (isinstance(fields, int) and fields >= 0)
                        or turnstile_present(page)
                        or await page.evaluate(CHALLENGE_TITLE_JS)
                    ):
                        await solve_turnstile(page, 1.0)
                else:
                    await solve_turnstile(page, 40.0)
                if await page.evaluate(CHALLENGE_REMAINING_JS):
                    if runtime.policy == "stealth":
                        await wait_challenge_clear(page, 12.0)
                    if await page.evaluate(CHALLENGE_REMAINING_JS):
                        runtime.burn_session("challenge")
                        raise AccessUnavailable("The origin denied access")
            if target and actions:
                await run_actions(page, actions)

            # One in-page pass builds the snapshot, the refs and the target text.
            found = await page.evaluate(SNAPSHOT_JS, main_selector if target else None)
            snapshot = found["snapshot"]
            if target and not snapshot.strip():
                raise ValueError("Empty browser snapshot")
            entries = found["entries"]
            refs = {f"e{index}": entry for index, entry in enumerate(entries, start=1)}
            result = {"snapshot": snapshot, "refs": refs}
            if target:
                text = found["main"]
                normalized = re.sub(r"[ \t\n\r\f]+", " ", text).strip(" ") if text is not None else ""
                result["main_sha256"] = sha256(normalized.encode()).hexdigest() if normalized else None
            return result


async def fixture_snapshot(page, url):
    response = await page.goto(url, wait_until="domcontentloaded", timeout=15_000)
    if response is None:
        raise ValueError("Missing navigation response")
    if Reply(response.status, "", await response.body()).blocked:
        raise AccessUnavailable("The fixture denied access during navigation")
    if response.status != 200:
        raise ValueError(f"Navigation returned HTTP {response.status}")
    found = await page.evaluate(SNAPSHOT_JS, None)
    entries = found["entries"]
    refs = {f"e{index}": entry for index, entry in enumerate(entries, start=1)}
    return {"snapshot": found["snapshot"], "refs": refs}


PAGE_RENDERS = 64


class FixturePool:
    """Keep one warm context per concurrency slot for repeated fixture renders."""

    def __init__(self, runtime, origin):
        self.runtime = runtime
        parts = urlsplit(origin)
        self.origin = (parts.scheme, parts.netloc)
        self.instance = None
        self.generation = None
        self.channels = []
        self.available = None
        self.limit = 1
        self.lock = asyncio.Lock()

    async def channel(self, instance):
        async with self.lock:
            generation = self.runtime.sessions.generation if self.runtime.sessions is not None else None
            if self.instance is not instance or self.generation != generation:
                self.instance = instance
                self.generation = generation
                self.channels = []
                self.available = asyncio.Queue()
                limit = self.runtime.contexts
                if instance.context_limit is not None:
                    limit = min(limit, instance.context_limit)
                self.limit = max(1, limit)
            if not self.available.empty():
                return self.available.get_nowait()
            if len(self.channels) < self.limit:
                session = self.runtime.sessions.current() if self.runtime.sessions is not None else None
                context = await instance.new_context(
                    session=session, service_workers="block", no_viewport=instance.no_viewport
                )
                guard = resource_guard(self.runtime, context, self.origin, None)
                await guard.__aenter__()
                channel = {"context": context, "guard": guard, "idle": []}
                self.channels.append(channel)
                return channel
        return await self.available.get()

    async def page(self, channel):
        if channel["idle"]:
            return channel["idle"].pop()
        return await channel["context"].new_page(), 0

    async def warm(self):
        async with self.runtime.slot() as instance:
            channel = await self.channel(instance)
            try:
                if not channel["idle"]:
                    page, uses = await self.page(channel)
                    channel["idle"].append((page, uses))
            finally:
                self.available.put_nowait(channel)

    async def render(self, url):
        async with self.runtime.slot() as instance:
            channel = await self.channel(instance)
            try:
                page, uses = await self.page(channel)
                try:
                    result = await fixture_snapshot(page, url)
                except BaseException:
                    with suppress(PlaywrightError):
                        await page.close()
                    raise
                else:
                    uses += 1
                    if uses >= PAGE_RENDERS:
                        with suppress(PlaywrightError):
                            await page.close()
                    else:
                        channel["idle"].append((page, uses))
                    return result
            finally:
                self.available.put_nowait(channel)
                self.runtime.contexts_closed += 1


def send(message):
    print(json.dumps(message, ensure_ascii=True, separators=(",", ":")), flush=True)


async def report(runtime):
    while True:
        send({"stats": stats(runtime)})
        await asyncio.sleep(0.25)


async def handle(runtime, origin, reference, pool, request):
    target = request["target"]
    requested = request.get("policy")
    if requested is not None and requested != runtime.policy:
        send({
            "id": request["id"],
            "status": 400,
            "body": {"error": f"Worker runs policy {runtime.policy}, request asked for {requested}"},
        })
        return
    try:
        if target["kind"] == "warmup":
            if pool is not None:
                await asyncio.wait_for(pool.warm(), 40)
            else:
                await asyncio.wait_for(runtime.warm(), 40)
            send({
                "id": request["id"],
                "status": 200,
                "body": {"snapshot": "", "refs": {}},
                "stats": stats(runtime),
            })
            return
        if target["kind"] == "target":
            if runtime.sessions is not None and runtime.sessions.needs_warmup():
                await asyncio.wait_for(runtime.warmup(target["url"]), 40)
            operation = render(
                runtime,
                target["url"],
                target["main_selector"],
                token=target.get("token"),
                actions=target.get("actions"),
                allow_images=target.get("allow_images", False),
            )
        else:
            fixture = target["fixture"]
            if fixture not in FIXTURES:
                raise ValueError("Unknown fixture")
            url = f"{origin}/{fixture}"
            if reference is not None:
                operation = reference.render_browser(url)
            elif pool is not None:
                operation = pool.render(url)
            else:
                operation = render(runtime, url)
        result = await asyncio.wait_for(operation, 50)
        session = runtime.sessions.session if runtime.sessions is not None else None
        challenge = bool(session is not None and session.burned is not None)
        if session is not None and isinstance(result, dict):
            result = {**result, **session.result_fields(challenge_detected=challenge)}
        send({"id": request["id"], "status": 200, "body": result, "stats": stats(runtime)})
    except BlockedChallenge as error:
        session = runtime.sessions.session if runtime.sessions is not None else None
        body = {"error": BLOCKED_CHALLENGE, "code": BLOCKED_CHALLENGE}
        if session is not None:
            body.update(session.result_fields(challenge_detected=True))
        send({"id": request["id"], "status": 409, "body": body, "stats": stats(runtime)})
    except AccessUnavailable as error:
        session = runtime.sessions.session if runtime.sessions is not None else None
        body = {"error": str(error)}
        if session is not None:
            body.update(session.result_fields(challenge_detected=True))
        send({"id": request["id"], "status": 422, "body": body, "stats": stats(runtime)})
    except TimeoutError:
        send({"id": request["id"], "status": 504, "body": {"error": "Render timed out"}})
    except Exception as error:
        import traceback; traceback.print_exc()
        name = type(error).__name__
        if target["kind"] == "fixture":
            message = str(error).splitlines()
            if message:
                print(f"Fixture browser error: {message[0]}", file=sys.stderr, flush=True)
        send({"id": request["id"], "status": 502, "body": {"error": name}})


async def main(args):
    policy = args.policy
    if policy is None:
        policy = "stealth" if args.camoufox_executable is not None else "economy"
    executable = args.camoufox_executable if policy == "stealth" else args.obscura_executable
    sessions = SessionManager(policy)
    runtime = BrowserRuntime(
        lambda: launch(policy, executable=executable, connections=args.contexts),
        idle=args.idle_seconds,
        limit=args.rss_mib * 1024**2,
        poll=0.25,
        contexts=args.contexts,
        restart_contexts=args.restart_contexts,
        restart_seconds=args.restart_seconds,
        sessions=sessions,
        policy=policy,
    )
    origin = f"http://127.0.0.1:{args.fixture_port}"
    reference = ReplayService(origin, runtime, {}) if args.reference else None
    pool = FixturePool(runtime, origin) if reference is None else None
    async with runtime:
        status_task = asyncio.create_task(report(runtime))
        active = set()

        worker_idle = args.worker_idle_seconds or (60 if policy == "stealth" else 0)

        async def exit_when_idle():
            idle_since = None
            while True:
                await asyncio.sleep(min(worker_idle, 5.0))
                if runtime.instance is not None or runtime.active or active:
                    idle_since = None
                elif idle_since is None:
                    idle_since = asyncio.get_running_loop().time()
                elif asyncio.get_running_loop().time() - idle_since >= worker_idle:
                    os._exit(0)

        if worker_idle > 0:
            asyncio.create_task(exit_when_idle())
        try:
            while True:
                line = await asyncio.to_thread(sys.stdin.buffer.readline)
                if not line:
                    break
                request = json.loads(line)
                task = asyncio.create_task(handle(runtime, origin, reference, pool, request))
                active.add(task)
                task.add_done_callback(active.discard)
        finally:
            if active:
                await asyncio.gather(*active, return_exceptions=True)
            status_task.cancel()
            with suppress(asyncio.CancelledError, BrokenPipeError):
                await status_task


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fixture-port", type=int, required=True)
    parser.add_argument("--contexts", type=int, required=True)
    parser.add_argument("--idle-seconds", type=float, required=True)
    parser.add_argument("--rss-mib", type=int, required=True)
    parser.add_argument("--restart-contexts", type=int, default=0)
    parser.add_argument("--restart-seconds", type=float, default=0)
    parser.add_argument("--worker-idle-seconds", type=float, default=0)
    parser.add_argument("--policy", choices=("economy", "stealth"), default=None)
    engines = parser.add_mutually_exclusive_group()
    engines.add_argument("--camoufox-executable", type=Path)
    engines.add_argument("--obscura-executable", type=Path)
    # Accepted for older callers; the session identity is always applied.
    parser.add_argument("--obscura-stealth", action="store_true", help=argparse.SUPPRESS)
    parser.add_argument("--spoof", choices=("none", "camoufox"), default="camoufox", help=argparse.SUPPRESS)
    parser.add_argument("--reference", action="store_true")
    asyncio.run(main(parser.parse_args()))
