#!/usr/bin/env python3
"""browserleaks canvas-only probe with a longer wait budget."""
import argparse, asyncio, json, re, sys, time
from pathlib import Path
sys.path.insert(0, "/root/work/antidetect")
import bench

async def one(arm):
    from playwright.async_api import async_playwright
    driver = await async_playwright().start()
    closer = None
    if arm == "control":
        br = await driver.chromium.launch(headless=True)
        ctx = await br.new_context()
        closer = br.close
    elif arm in ("l3", "l4"):
        from browser_runtime import launch
        if arm == "l3":
            lb = await launch(obscura_executable=str(bench.FIDIR / "bin/obscura"), obscura_stealth=True, spoof="camoufox")
        else:
            lb = await launch(camoufox_executable=bench.CAMOUCAT_BIN)
        ctx, closer = await lb.new_context(), lb.close
    else:
        from camoufox.async_api import AsyncNewBrowser
        br = await AsyncNewBrowser(driver, headless=True, geoip=True)
        ctx = await br.new_context()
        closer = br.close
    t0 = time.time()
    rec = {}
    try:
        page = await ctx.new_page()
        await page.goto("https://browserleaks.com/canvas", wait_until="domcontentloaded", timeout=60000)
        text = await bench.wait_body(page, lambda t: re.search(r"\b[0-9a-fA-F]{32}\b", t) is not None, 90000, poll=1000)
        sig = re.search(r"\b([0-9a-fA-F]{32})\b", text)
        rec = {"signature": sig.group(1) if sig else None, "text_len": len(text),
               "ok": bool(sig), "tail": text[-400:]}
    except Exception as e:
        rec = {"ok": False, "error": repr(e)[:300]}
    rec["elapsed_ms"] = int((time.time() - t0) * 1000)
    try:
        await closer()
    except Exception:
        pass
    try:
        await driver.stop()
    except Exception:
        pass
    return rec

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--arm", required=True)
    ap.add_argument("--run", type=int, default=0)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    out = asyncio.run(one(a.arm))
    out["arm"] = a.arm; out["run"] = a.run
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(json.dumps(out, indent=1, ensure_ascii=False))
    print(a.arm, a.run, out.get("ok"), str(out.get("signature"))[:12], out.get("elapsed_ms"))
