"""Fixture and configured-origin renderer for the Rust replay service, using private stdio."""

import argparse
import asyncio
from contextlib import suppress
from hashlib import sha256
import json
from pathlib import Path
import re
import sys
from urllib.parse import urlsplit

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from browser_runtime import BrowserRuntime, launch
from mvp import AccessUnavailable, FIXTURES, ReplayService, Reply


async def inspect_document(response):
    header = response.headers.get("cf-mitigated", "").lower()
    if header == "challenge" or Reply(response.status, "", b"").blocked:
        return True
    if response.status != 200 or "text/html" not in response.headers.get("content-type", "").lower():
        return False
    body = await response.body()
    if len(body) > 1_048_576:
        raise ValueError("Navigation response exceeded the HTML limit")
    return Reply(response.status, "", body).blocked


async def render(runtime, url, main_selector=None):
    parts = urlsplit(url)
    target = main_selector is not None
    inspector = inspect_document if target else None
    async with runtime.context((parts.scheme, parts.netloc), inspect_document=inspector) as context:
        page = await context.new_page()
        response = await page.goto(url, wait_until="domcontentloaded", timeout=15_000)
        if response is None:
            raise ValueError("Missing navigation response")
        if target:
            if await response.header_value("cf-mitigated") == "challenge":
                raise AccessUnavailable("The origin denied access")
            content_type = await response.header_value("content-type")
            if not content_type or content_type.split(";", 1)[0].strip().lower() != "text/html":
                raise ValueError("Expected an HTML document")
        elif Reply(response.status, "", await response.body()).blocked:
            raise AccessUnavailable("The fixture denied access during navigation")
        if response.status != 200:
            raise ValueError(f"Navigation returned HTTP {response.status}")

        # Match the reference Playwright output and its DOM ordering of refs.
        snapshot = await page.locator("body").aria_snapshot(timeout=5_000)
        if target and not snapshot.strip():
            raise ValueError("Empty browser snapshot")
        entries = await page.locator("a[href], button").evaluate_all(
            """elements => elements.map(element => ({
                role: element.tagName === 'A' ? 'link' : 'button',
                name: element.innerText.trim()
            }))"""
        )
        refs = {f"e{index}": entry for index, entry in enumerate(entries, start=1)}
        result = {"snapshot": snapshot, "refs": refs}
        if target:
            text = await page.evaluate(
                """selector => {
                    const node = document.querySelector(selector)?.cloneNode(true);
                    if (!node) return null;
                    node.querySelectorAll('script, style, template, noscript')
                        .forEach(element => element.remove());
                    return node.textContent;
                }""",
                main_selector,
            )
            normalized = re.sub(r"[ \t\n\r\f]+", " ", text).strip(" ") if text is not None else ""
            result["main_sha256"] = sha256(normalized.encode()).hexdigest() if normalized else None
        return result


def send(message):
    print(json.dumps(message, ensure_ascii=True, separators=(",", ":")), flush=True)


async def report(runtime):
    while True:
        send({"stats": runtime.stats()})
        await asyncio.sleep(0.25)


async def handle(runtime, origin, reference, request):
    target = request["target"]
    try:
        if target["kind"] == "target":
            operation = render(runtime, target["url"], target["main_selector"])
        else:
            fixture = target["fixture"]
            if fixture not in FIXTURES:
                raise ValueError("Unknown fixture")
            url = f"{origin}/{fixture}"
            operation = render(runtime, url) if reference is None else reference.render_browser(url)
        result = await asyncio.wait_for(operation, 20)
        send({"id": request["id"], "status": 200, "body": result, "stats": runtime.stats()})
    except AccessUnavailable as error:
        send({"id": request["id"], "status": 422, "body": {"error": str(error)}})
    except TimeoutError:
        send({"id": request["id"], "status": 504, "body": {"error": "Render timed out"}})
    except Exception as error:
        name = type(error).__name__
        if target["kind"] == "fixture":
            message = str(error).splitlines()
            if message:
                print(f"Fixture browser error: {message[0]}", file=sys.stderr, flush=True)
        send({"id": request["id"], "status": 502, "body": {"error": name}})


async def main(args):
    runtime = BrowserRuntime(
        lambda: launch(args.camoufox_executable, obscura_executable=args.obscura_executable),
        idle=args.idle_seconds,
        limit=args.rss_mib * 1024**2,
        poll=0.25,
        contexts=args.contexts,
        restart_contexts=args.restart_contexts,
        restart_seconds=args.restart_seconds,
    )
    loop = asyncio.get_running_loop()
    reader = asyncio.StreamReader(limit=16384)
    transport, _ = await loop.connect_read_pipe(
        lambda: asyncio.StreamReaderProtocol(reader), sys.stdin.buffer
    )
    origin = f"http://127.0.0.1:{args.fixture_port}"
    reference = ReplayService(origin, runtime, {}) if args.reference else None
    async with runtime:
        status_task = asyncio.create_task(report(runtime))
        active = set()
        try:
            while line := await reader.readline():
                request = json.loads(line)
                task = asyncio.create_task(handle(runtime, origin, reference, request))
                active.add(task)
                task.add_done_callback(active.discard)
        finally:
            transport.close()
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
    engines = parser.add_mutually_exclusive_group()
    engines.add_argument("--camoufox-executable", type=Path)
    engines.add_argument("--obscura-executable", type=Path)
    parser.add_argument("--reference", action="store_true")
    asyncio.run(main(parser.parse_args()))
