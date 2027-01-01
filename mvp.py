"""Read-only, loopback replay of HTTP and browser rendering."""

import argparse
import asyncio
from collections import Counter
from contextlib import contextmanager, suppress
from dataclasses import dataclass
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
from threading import Thread
from urllib.error import HTTPError
from urllib.parse import urlsplit
from urllib.request import HTTPRedirectHandler, ProxyHandler, build_opener

from playwright.async_api import Error as PlaywrightError

from browser_runtime import BrowserRuntime, launch


CONTENT_TYPE = "text/html; charset=utf-8"
MAX_HTML_BYTES = 1_048_576
DENIED_STATUSES = {401, 403, 407, 429, 451}
CHALLENGE_MARKERS = (b"cf-browser-verification", b"just a moment", b"turnstile", b"captcha")

STATIC = b"""<!doctype html><html lang="en"><title>Release</title>
<main><h1>Release notes</h1><p>Version 1 is ready.</p>
<a href="#details">Details</a></main></html>"""
DYNAMIC = b"""<!doctype html><html lang="en"><title>Runtime</title>
<main><h1 id="title">Loading</h1><button>Refresh</button></main>
<script>document.querySelector('#title').textContent = 'Rendered by JavaScript';</script>
</html>"""

FIXTURES = {
    "static": (200, STATIC),
    "changed": (200, STATIC.replace(b"Version 1", b"Version 2")),
    "dynamic": (200, DYNAMIC),
    "denied": (403, b"<h1>Access denied</h1>"),
    "challenge": (200, b"<title>Just a moment</title><h1>Verify access</h1>"),
    "busy": (429, b"<h1>Rate limit</h1>"),
}


@dataclass(frozen=True)
class Reply:
    status: int
    content_type: str
    body: bytes

    @property
    def blocked(self):
        body = self.body.lower()
        return self.status in DENIED_STATUSES or any(marker in body for marker in CHALLENGE_MARKERS)

    def fingerprint(self):
        if self.status != 200 or self.content_type.lower() != CONTENT_TYPE or not self.body:
            return None
        return sha256(self.body).hexdigest()


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *_args, **_kwargs):
        return None


def fetch(url, *, timeout=3):
    opener = build_opener(ProxyHandler({}), NoRedirect())
    try:
        response = opener.open(url, timeout=timeout)
    except HTTPError as error:
        response = error
    with response:
        body = response.read(MAX_HTML_BYTES + 1)
        if len(body) > MAX_HTML_BYTES:
            raise ValueError("Fixture exceeded the maximum HTML size")
        return Reply(response.status, response.headers.get("Content-Type", ""), body)


class AccessUnavailable(RuntimeError):
    pass


class ReplayService:
    def __init__(self, fixtures_url, runtime, baseline):
        self.fixtures_url = fixtures_url
        parts = urlsplit(fixtures_url)
        self.origin = (parts.scheme, parts.netloc)
        self.runtime = runtime
        self.baseline = baseline
        self.counts = Counter()

    async def render(self, fixture):
        self.counts["requests"] += 1
        try:
            url = f"{self.fixtures_url}/{fixture}"
            reply = await asyncio.to_thread(fetch, url)
            if reply.blocked:
                raise AccessUnavailable("The fixture denied access")
            if reply.status != 200:
                raise ValueError(f"Fixture returned HTTP {reply.status}")

            # 'changed' models new bytes at a previously approved URL.
            sample = self.baseline.get("static" if fixture == "changed" else fixture)
            if sample and reply.fingerprint() == sample["sha256"]:
                self.counts["http_hits"] += 1
                return 200, sample["output"]

            self.counts["browser_requests"] += 1
            output = await self.render_browser(url)
            self.counts["browser_hits"] += 1
            return 200, output
        except AccessUnavailable as error:
            self.counts["blocked"] += 1
            return 422, {"error": str(error)}
        except (PlaywrightError, RuntimeError, ValueError, OSError) as error:
            self.counts["failed"] += 1
            return 502, {"error": type(error).__name__}

    async def render_browser(self, url):
        async with self.runtime.context(self.origin) as context:
            page = await context.new_page()
            response = await page.goto(url, timeout=10_000)
            if response is None:
                raise ValueError("Missing navigation response")
            reply = Reply(response.status, "", await response.body())
            if reply.blocked:
                raise AccessUnavailable("The fixture denied access during navigation")
            if reply.status != 200:
                raise ValueError(f"Navigation returned HTTP {reply.status}")
            snapshot = await page.locator("body").aria_snapshot(timeout=5_000)
            entries = await page.locator("a[href], button").evaluate_all(
                """elements => elements.map(element => ({
                    role: element.tagName === 'A' ? 'link' : 'button',
                    name: element.innerText.trim()
                }))"""
            )
            refs = {f"e{index}": entry for index, entry in enumerate(entries, start=1)}
            return {"snapshot": snapshot, "refs": refs}

    async def capture(self):
        url = f"{self.fixtures_url}/static"
        reply = await asyncio.to_thread(fetch, url)
        digest = reply.fingerprint()
        if digest is None or reply.blocked:
            raise ValueError("The static fixture failed capture validation")
        return {"static": {"sha256": digest, "output": await self.render_browser(url)}}

    def stats(self):
        keys = ("requests", "http_hits", "browser_requests", "browser_hits", "blocked", "failed")
        result = {key: self.counts[key] for key in keys}
        total = result["requests"]
        result["http_hit_rate"] = result["http_hits"] / total if total else 0.0
        result["browser_share"] = result["browser_requests"] / total if total else 0.0
        result["browser"] = self.runtime.stats()
        return result


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def reply(self, status, content_type, payload):
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(payload)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        with suppress(BrokenPipeError, ConnectionResetError):
            self.wfile.write(payload)


def fixture_handler(fixtures):
    class FixtureHandler(Handler):
        def do_GET(self):
            status, body = fixtures.get(self.path.removeprefix("/"), (404, b""))
            self.reply(status, CONTENT_TYPE, body)

    return FixtureHandler


def api_handler(service, event_loop):
    async def dispatch(path):
        if path == "/stats":
            return 200, service.stats()
        fixture = path.removeprefix("/render/")
        if path.startswith("/render/") and fixture in FIXTURES:
            return await service.render(fixture)
        return 404, {"error": "Unknown fixture or endpoint"}

    class ApiHandler(Handler):
        def do_GET(self):
            future = asyncio.run_coroutine_threadsafe(dispatch(self.path), event_loop)
            try:
                status, result = future.result(timeout=25)
            except TimeoutError:
                future.cancel()
                status, result = 504, {"error": "Render timed out"}
            self.reply(status, "application/json", json.dumps(result).encode("utf-8"))

    return ApiHandler


@contextmanager
def running_server(port, handler):
    with ThreadingHTTPServer(("127.0.0.1", port), handler) as server:
        thread = Thread(target=server.serve_forever, kwargs={"poll_interval": 0.05}, daemon=True)
        thread.start()
        try:
            yield server.server_port
        finally:
            server.shutdown()
            thread.join()


async def main(args):
    base = Path(__file__).with_name(f"baseline.{args.engine}.json")
    baseline = json.loads(base.read_text()) if base.is_file() and not args.capture else {}
    policy = "stealth" if args.camoufox_executable is not None else "chromium"
    runtime = BrowserRuntime(
        lambda: launch(policy, executable=args.camoufox_executable),
        idle=args.idle,
        limit=args.rss_mib * 1024**2,
    )
    async with runtime:
        with running_server(0, fixture_handler(FIXTURES)) as port:
            service = ReplayService(f"http://127.0.0.1:{port}", runtime, baseline)
            if args.capture:
                baseline = await service.capture()
                base.write_text(json.dumps(baseline, ensure_ascii=False, indent=2) + "\n")
                print(f"Recorded {base.name}", flush=True)
                return

            api = api_handler(service, asyncio.get_running_loop())
            with running_server(args.port, api) as service_port:
                print(f"Serving local replay at http://127.0.0.1:{service_port}", flush=True)
                await asyncio.Event().wait()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", choices=("chromium", "camoufox"), default="chromium")
    parser.add_argument("--camoufox-executable", type=Path, help="path to an installed Camoufox executable")
    parser.add_argument("--capture", action="store_true", help="record the approved static fixture")
    parser.add_argument("--port", type=int, default=8792)
    parser.add_argument("--idle", type=float, default=120, help="idle time in seconds")
    parser.add_argument("--rss-mib", type=int, default=256, help="recycle threshold in MiB")
    options = parser.parse_args()
    if (options.engine == "camoufox") != (options.camoufox_executable is not None):
        parser.error("--engine camoufox and --camoufox-executable must be supplied together")
    if options.camoufox_executable is not None:
        options.camoufox_executable = options.camoufox_executable.resolve()
        if not options.camoufox_executable.is_file():
            parser.error("Camoufox executable does not exist")
    if options.idle <= 0 or options.rss_mib <= 0:
        parser.error("--idle and --rss-mib must be positive")
    try:
        asyncio.run(main(options))
    except KeyboardInterrupt:
        pass
