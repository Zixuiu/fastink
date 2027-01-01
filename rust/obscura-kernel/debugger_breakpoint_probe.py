import asyncio
import json
import os
import tempfile
from pathlib import Path

from playwright.async_api import async_playwright

BIN = os.environ.get("OBSCURA_BIN", "/root/obscura/target/release-dist/obscura")
STDERR = os.environ.get("PROBE_STDERR", "/root/fiwork/bp2-stderr.log")

PAGE = """<!doctype html><html><body><script src="/probe.js"></script></body></html>"""
PROBE_JS = """function pick(value) {
  var doubled = value * 2;
  return doubled + 1;
}
var total = 0;
for (var i = 0; i < 5; i++) { total += pick(i); }
window.total = total;
"""


async def main():
    directory = tempfile.mkdtemp(prefix="obscura-dbg-")
    ready = Path(directory, "ready.json")
    args = [
        BIN, "serve", "--host", "127.0.0.1", "--port", "0", "--max-connections", "8",
        "--ready-file", str(ready), "--storage-dir", str(Path(directory, "storage")),
        "--quiet", "--allow-private-network",
    ]
    proc = await asyncio.create_subprocess_exec(
        *args, stdout=asyncio.subprocess.DEVNULL, stderr=open(STDERR, "wb"))
    for _ in range(200):
        if ready.is_file():
            break
        await asyncio.sleep(0.05)
    port = json.loads(ready.read_text())["port"]
    try:
        async with async_playwright() as pw:
            browser = await pw.chromium.connect_over_cdp(f"http://127.0.0.1:{port}")
            ctx = browser.contexts[0]

            async def handle(route):
                url = route.request.url
                if url.endswith("/probe.js"):
                    await route.fulfill(status=200, content_type="application/javascript", body=PROBE_JS)
                else:
                    await route.fulfill(status=200, content_type="text/html", body=PAGE)

            await ctx.route("**/*", handle)
            page = await ctx.new_page()
            cdp = await ctx.new_cdp_session(page)
            parsed = []
            paused = []

            cdp.on("Debugger.scriptParsed",
                   lambda e: parsed.append((e.get("url"), e.get("scriptId"), e.get("length"))))
            cdp.on("Debugger.paused", lambda e: paused.append(e.get("reason")))

            print("enable:", json.dumps(await cdp.send("Debugger.enable"))[:100], flush=True)
            await page.goto("http://127.0.0.1/index.html", wait_until="load", timeout=30000)
            print("title", await page.title(), flush=True)
            for entry in parsed:
                print("parsed:", entry, flush=True)
            result = await cdp.send("Debugger.setBreakpointByUrl", {
                "url": "http://127.0.0.1/probe.js",
                "lineNumber": 1,
                "condition": "value === 3",
            })
            print("bp:", json.dumps(result)[:300], flush=True)
            await page.evaluate("() => pick(2)")
            await page.wait_for_timeout(200)
            print("after pick(2) paused:", paused, flush=True)
            await page.evaluate("() => pick(3)")
            await page.wait_for_timeout(300)
            print("after pick(3) paused:", paused, flush=True)
            print("total:", await page.evaluate("() => window.total"), flush=True)
            await browser.close()
    finally:
        if proc.returncode is None:
            proc.terminate()
        await proc.wait()
        print("returncode", proc.returncode)


asyncio.run(main())
