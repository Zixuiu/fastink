"""Loopback fixture renderer for the Rust replay service, using private stdio."""

import argparse
import asyncio
from contextlib import suppress
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from browser_runtime import BrowserRuntime, launch
from mvp import AccessUnavailable, FIXTURES, ReplayService, Reply


async def render(runtime, origin, fixture):
    async with runtime.context(("http", origin.removeprefix("http://"))) as context:
        page = await context.new_page()
        response = await page.goto(
            f"{origin}/{fixture}", wait_until="domcontentloaded", timeout=15_000
        )
        if response is None:
            raise ValueError("Missing navigation response")
        reply = Reply(response.status, "", await response.body())
        if reply.blocked:
            raise AccessUnavailable("The fixture denied access during navigation")
        if reply.status != 200:
            raise ValueError(f"Navigation returned HTTP {reply.status}")

        # Match the reference Playwright output and its DOM ordering of refs.
        snapshot = await page.locator("body").aria_snapshot(timeout=5_000)
        entries = await page.locator("a[href], button").evaluate_all(
            """elements => elements.map(element => ({
                role: element.tagName === 'A' ? 'link' : 'button',
                name: element.innerText.trim()
            }))"""
        )
        refs = {f"e{index}": entry for index, entry in enumerate(entries, start=1)}
        return {"snapshot": snapshot, "refs": refs}


def send(message):
    print(json.dumps(message, ensure_ascii=True, separators=(",", ":")), flush=True)


async def report(runtime):
    while True:
        send({"stats": runtime.stats()})
        await asyncio.sleep(0.25)


async def handle(runtime, origin, reference, request):
    try:
        fixture = request["fixture"]
        if fixture not in FIXTURES:
            raise ValueError("Unknown fixture")
        if reference is None:
            operation = render(runtime, origin, fixture)
        else:
            operation = reference.render_browser(f"{origin}/{fixture}")
        result = await asyncio.wait_for(operation, 20)
        send({"id": request["id"], "status": 200, "body": result, "stats": runtime.stats()})
    except AccessUnavailable as error:
        send({"id": request["id"], "status": 422, "body": {"error": str(error)}})
    except TimeoutError:
        send({"id": request["id"], "status": 504, "body": {"error": "Render timed out"}})
    except Exception as error:
        name = type(error).__name__
        message = str(error).splitlines()
        if message:
            print(f"Fixture browser error: {message[0]}", file=sys.stderr, flush=True)
        send({"id": request["id"], "status": 502, "body": {"error": name}})


async def main(args):
    runtime = BrowserRuntime(
        lambda: launch(args.camoufox_executable),
        idle=args.idle_seconds,
        limit=args.rss_mib * 1024**2,
        poll=0.25,
        contexts=args.contexts,
    )
    loop = asyncio.get_running_loop()
    reader = asyncio.StreamReader(limit=4096)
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
    parser.add_argument("--camoufox-executable", type=Path)
    parser.add_argument("--reference", action="store_true")
    asyncio.run(main(parser.parse_args()))
