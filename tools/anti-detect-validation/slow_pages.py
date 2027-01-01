#!/usr/bin/env python3
"""browserleaks canvas + webgl + bot.sannysoft with generous 90s waits (loaded-host fallback)."""
import argparse, asyncio, json, re, sys, time
from pathlib import Path
sys.path.insert(0, "/root/work/antidetect")
import bench

async def one(arm):
    from playwright.async_api import async_playwright
    driver = await async_playwright().start()
    closer = None
    if arm in ("l3", "l4"):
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
    out = {}
    try:
        page = await ctx.new_page()
        t0 = time.time()
        await page.goto("https://browserleaks.com/canvas", wait_until="domcontentloaded", timeout=60000)
        text = await bench.wait_body(page, lambda t: re.search(r"\b[0-9a-f]{32}\b", t) is not None, 90000, poll=1000)
        sig = re.search(r"\b([0-9a-f]{32})\b", text)
        out["canvas"] = {"ok": bool(sig), "signature": sig.group(1) if sig else None,
                         "text_len": len(text), "elapsed_ms": int((time.time()-t0)*1000)}
        t0 = time.time()
        await page.goto("https://browserleaks.com/webgl", wait_until="domcontentloaded", timeout=60000)
        text = await bench.wait_body(page, lambda t: ("Renderer" in t or "Vendor" in t) and len(t) > 800, 90000, poll=1000)
        blocked = "blocked" in text.lower() and "renderer" not in text.lower()
        out["webgl"] = {"ok": (not blocked) and ("renderer" in text.lower()), "blocked": blocked,
                        "text_len": len(text), "elapsed_ms": int((time.time()-t0)*1000)}
        t0 = time.time()
        await page.goto("https://bot.sannysoft.com", wait_until="domcontentloaded", timeout=60000)
        text = await bench.wait_body(page, lambda t: "WebDriver" in t and len(t) > 200, 90000, poll=1000)
        await asyncio.sleep(1)
        details = await page.evaluate(
            "() => Array.from(document.querySelectorAll('table tr')).map(tr => "
            "Array.from(tr.querySelectorAll('td')).map(td => ({t: td.innerText.trim(), c: td.className})))")
        passed = failed = warn = 0
        failed_names = []
        for row in details or []:
            for cell in row:
                c = (cell.get("c") or "").lower()
                if "passed" in c:
                    passed += 1
                elif "failed" in c:
                    failed += 1
                    if row and row[0].get("t"):
                        failed_names.append(row[0]["t"].replace("\n", " "))
                elif "warn" in c:
                    warn += 1
        out["sannysoft"] = {"ok": failed == 0 and passed > 0, "passed": passed, "failed": failed,
                            "warn": warn, "failed_names": failed_names[:12],
                            "elapsed_ms": int((time.time()-t0)*1000)}
    except Exception as e:
        out["error"] = repr(e)[:300]
    try:
        await closer()
    except Exception:
        pass
    try:
        await driver.stop()
    except Exception:
        pass
    return out

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--arm", required=True)
    ap.add_argument("--run", type=int, default=0)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    res = asyncio.run(one(a.arm))
    res["arm"] = a.arm; res["run"] = a.run
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(json.dumps(res, indent=1, ensure_ascii=False))
    print(a.arm, a.run, json.dumps({k: v.get("ok") for k, v in res.items() if isinstance(v, dict)}))
