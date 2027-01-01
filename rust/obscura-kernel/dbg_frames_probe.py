import asyncio
import json
import os
import tempfile
from pathlib import Path

from playwright.async_api import async_playwright

BIN = os.environ.get("OBSCURA_BIN", "/root/obscura/target/release-dist/obscura")
URL = os.environ.get("PROBE_URL", "https://free.pirten.com/login")
WAIT = float(os.environ.get("PROBE_WAIT", "12"))
OUT = os.environ.get("PROBE_OUT", "/root/fiwork/dbg_frames.json")
STDERR = os.environ.get("PROBE_STDERR", "/root/fiwork/obscura-frames-stderr.log")
FRAMES = int(os.environ.get("PROBE_FRAMES", "6"))


async def main():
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
    for _ in range(400):
        if ready.is_file():
            break
        await asyncio.sleep(0.05)
    port = json.loads(ready.read_text())["port"]
    print("port", port, flush=True)
    events = []
    scripts = {}
    try:
        async with async_playwright() as pw:
            browser = await pw.chromium.connect_over_cdp(f"http://127.0.0.1:{port}")
            ctx = browser.contexts[0]
            page = await ctx.new_page()
            errors = []
            page.on("console", lambda m: errors.append(m.text[:400]) if m.type == "error" else None)
            page.on("pageerror", lambda e: errors.append(str(e)[:400]))
            cdp = await ctx.new_cdp_session(page)

            def on_paused(event):
                frames = []
                for f in (event.get("callFrames") or [])[:FRAMES]:
                    loc = f.get("location") or {}
                    frames.append({
                        "fn": f.get("functionName"),
                        "url": f.get("url"),
                        "line": loc.get("lineNumber"),
                        "col": loc.get("columnNumber"),
                    })
                data = event.get("data") or {}
                events.append({
                    "reason": event.get("reason"),
                    "hitBreakpoints": event.get("hitBreakpoints"),
                    "data": {k: data.get(k) for k in ("description", "value", "type") if k in data},
                    "frames": frames,
                })
                top = frames[0] if frames else {}
                print("PAUSE", event.get("reason"), "frames", len(event.get("callFrames") or []),
                      "top", top.get("fn"), (top.get("url") or "")[-60:], top.get("line"), top.get("col"),
                      flush=True)

            def on_script(event):
                scripts[event.get("scriptId")] = {
                    "url": event.get("url"), "length": event.get("length"),
                    "startLine": event.get("startLine"), "startColumn": event.get("startColumn"),
                }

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
            try:
                token = await page.evaluate(
                    "() => (document.querySelector('input[name=cf-turnstile-response]')||{}).value || ''")
            except Exception as error:
                token = f"<eval failed: {error}>"
            print("token", repr(token), flush=True)
            print("pauses", len(events), flush=True)
            for line in errors[:5]:
                print("  ERR", line.splitlines()[0][:160], flush=True)
            if os.environ.get("OBSCURA_DUMP_SCRIPTS"):
                minimum = int(os.environ.get("OBSCURA_DUMP_MIN", "100000"))
                Path("/root/fiwork/scripts.json").write_text(json.dumps(list(scripts.items())))
                for script_id, meta in list(scripts.items()):
                    if (meta.get("length") or 0) < minimum:
                        continue
                    try:
                        source = await cdp.send("Debugger.getScriptSource", {"scriptId": script_id})
                    except Exception as error:
                        print("getScriptSource failed", script_id, error, flush=True)
                        continue
                    out = Path("/root/fiwork", f"script-{script_id}.js")
                    out.write_text(source.get("scriptSource") or "")
                    print("script", script_id, meta.get("url"), meta.get("length"), "->", out, flush=True)
            for ev in events[-6:]:
                print(json.dumps(ev, ensure_ascii=False)[:900], flush=True)
            Path(OUT).write_text(json.dumps({"token": token, "errors": errors, "pauses": events}, ensure_ascii=False, indent=1))
            await browser.close()
    finally:
        proc.terminate()
        await proc.wait()
        errf.close()


asyncio.run(main())
