import asyncio
import json
import os
import sys
import tempfile
from pathlib import Path

from playwright.async_api import async_playwright

BIN = os.environ.get("OBSCURA_BIN", "/root/obscura/target/release-dist/obscura")
URL = os.environ.get("PROBE_URL", "https://free.pirten.com/login")
WAIT = float(os.environ.get("PROBE_WAIT", "12"))
STDERR = os.environ.get("PROBE_STDERR", "/root/fiwork/obscura-stderr.log")


async def main():
    if os.environ.get("DUMP_EXPR"):
        os.environ["OBSCURA_DEBUG_PAUSE_EXPR"] = os.environ["DUMP_EXPR"]
    directory = tempfile.mkdtemp(prefix="obscura-dbg-")
    ready = Path(directory, "ready.json")
    args = [
        BIN, "--stealth", "serve",
        "--host", "127.0.0.1", "--port", "0", "--max-connections", "8",
        "--ready-file", str(ready), "--storage-dir", str(Path(directory, "storage")),
        "--quiet", "--allow-private-network",
    ]
    errf = open(STDERR, "wb")
    proc = await asyncio.create_subprocess_exec(
        *args, stdout=asyncio.subprocess.DEVNULL, stderr=errf)
    for _ in range(200):
        if ready.is_file():
            break
        await asyncio.sleep(0.05)
    port = json.loads(ready.read_text())["port"]
    print("port", port, flush=True)
    try:
        async with async_playwright() as pw:
            browser = await pw.chromium.connect_over_cdp(f"http://127.0.0.1:{port}")
            ctx = browser.contexts[0]
            page = await ctx.new_page()
            open("/root/fiwork/paused.log", "w").close()
            errors = []
            page.on("console", lambda m: errors.append(m.text[:300]) if m.type == "error" else None)
            page.on("pageerror", lambda e: errors.append(str(e)[:300]))
            cdp = await ctx.new_cdp_session(page)
            counts = {"paused": 0, "scripts": 0}

            paused_urls = {}

            def on_paused(event):
                counts["paused"] += 1
                frames = event.get("callFrames") or []
                top = frames[0] if frames else {}
                key = (event.get("reason"), (top.get("url") or "")[:90], top.get("functionName"),
                       (top.get("location") or {}).get("lineNumber"))
                paused_urls[key] = paused_urls.get(key, 0) + 1
                with open("/root/fiwork/paused.log", "a") as handle:
                    handle.write(json.dumps([key, len(frames)]) + "\n")

            def on_script(event):
                counts["scripts"] += 1
                if counts["scripts"] <= 8:
                    print("SCRIPT", event.get("scriptId"), (event.get("url") or "")[-70:],
                          event.get("length"), flush=True)

            cdp.on("Debugger.paused", on_paused)
            cdp.on("Debugger.scriptParsed", on_script)
            print("enable ->", json.dumps(await cdp.send("Debugger.enable"))[:200], flush=True)
            print("pauseOn ->", json.dumps(await cdp.send(
                "Debugger.setPauseOnExceptions", {"state": "all"})), flush=True)
            try:
                await page.goto(URL, wait_until="domcontentloaded", timeout=90000)
            except Exception as error:
                print("goto error", error, flush=True)
            await page.wait_for_timeout(int(WAIT * 1000))
            await page.wait_for_timeout(800)
            print("counts", counts, flush=True)
            for key, seen in sorted(paused_urls.items(), key=lambda item: -item[1])[:12]:
                print("  PAUSE", seen, key, flush=True)
            try:
                token = await page.evaluate(
                    "() => (document.querySelector('input[name=cf-turnstile-response]')||{}).value || ''")
            except Exception as error:
                token = f"<eval failed: {error}>"
            print("token", repr(token), flush=True)
            for line in errors[:5]:
                print("  ERR", line.splitlines()[0][:160], flush=True)
            await browser.close()
    finally:
        proc.terminate()
        await proc.wait()
        errf.close()
        text = Path(STDERR).read_text(errors="replace")
        dumps = [line for line in text.splitlines() if "OBSCURA_PAUSE_DUMP" in line]
        print("dumps", len(dumps))
        for line in dumps[:5]:
            print("  ", line[:400])


asyncio.run(main())
