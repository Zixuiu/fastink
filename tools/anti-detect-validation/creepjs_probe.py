#!/usr/bin/env python3
"""creepjs-only probe with a longer wait budget than the main matrix run."""
import argparse, asyncio, json, re, sys, time
from pathlib import Path
sys.path.insert(0, "/root/work/antidetect")
import bench

async def one(arm):
    from playwright.async_api import async_playwright
    driver = await async_playwright().start()
    closer = None
    if arm == "l3":
        from browser_runtime import launch
        lb = await launch(obscura_executable=str(bench.FIDIR / "bin/obscura"), obscura_stealth=True, spoof="camoufox")
        ctx, closer = await lb.new_context(), lb.close
    elif arm == "l4":
        from browser_runtime import launch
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
        await page.goto("https://abrahamjuliot.github.io/creepjs/", wait_until="domcontentloaded", timeout=60000)
        text = await bench.wait_body(
            page, lambda t: "FP ID:" in t and "Computing" not in t and "chromium:" in t, 110000, poll=1000)
        await asyncio.sleep(2)
        try:
            text = await page.evaluate("document.body ? document.body.innerText : ''") or text
        except Exception:
            pass
        m = re.search(r"chromium:\s*(true|false)", text)
        rec = {
            "chromium_flag": None if not m else (m.group(1) == "true"),
            "like_headless_pct": int(x.group(1)) if (x := re.search(r"(\d+)% like headless", text)) else None,
            "headless_pct": int(x.group(1)) if (x := re.search(r"(\d+)% headless", text)) else None,
            "stealth_pct": int(x.group(1)) if (x := re.search(r"(\d+)% stealth", text)) else None,
            "fp_id": (x.group(1)[:16] if (x := re.search(r"FP ID:\s*([0-9a-f]+)", text)) else None),
            "blocked_count": text.count("blocked"),
            "text_len": len(text),
        }
        rec["ok"] = rec["chromium_flag"] is False and (rec["headless_pct"] or 100) <= 50
        rec["excerpt"] = text[:300]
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
    print(a.arm, a.run, out.get("ok"), out.get("chromium_flag"), out.get("headless_pct"), out.get("elapsed_ms"))
