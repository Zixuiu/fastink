#!/usr/bin/env python3
"""Control arm: stock Playwright Chromium (no stealth, no spoof) on the same pages.

Answers whether the Cloudflare / Turnstile failures are fingerprint-driven or simply
this host's egress IP being challenged for every browser.
"""
import argparse, asyncio, json, sys, time
from pathlib import Path
sys.path.insert(0, "/root/work/antidetect")
import bench


async def main():
    from playwright.async_api import async_playwright
    driver = await async_playwright().start()
    import os; browser = await driver.chromium.launch(headless=(os.environ.get("CONTROL_HEADFUL") != "1"))
    out = {"arm": "control", "started": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "pages": {}}
    ctx = await browser.new_context()
    page = await ctx.new_page()
    try:
        for name, url, probe in bench.PAGES:
            rec = {"url": url}
            t0 = time.time()
            try:
                await page.goto(url, wait_until="domcontentloaded", timeout=45000)
                ok, metrics, excerpt = await probe(page)
                rec.update({"ok": ok, "metrics": metrics, "excerpt": excerpt})
            except Exception as e:
                rec.update({"ok": False, "error": repr(e)[:300]})
            rec["elapsed_ms"] = int((time.time() - t0) * 1000)
            out["pages"][name] = rec
            print(f"[control] {name} ok={rec.get('ok')} {rec['elapsed_ms']}ms", flush=True)
            try:
                await page.goto("about:blank", timeout=10000)
            except Exception:
                pass
    finally:
        try:
            await browser.close()
        except Exception:
            pass
        await driver.stop()
    return out


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--run", type=int, default=0)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    res = asyncio.run(main())
    res["run"] = a.run
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(json.dumps(res, indent=1, ensure_ascii=False))
    print("wrote", a.out)
