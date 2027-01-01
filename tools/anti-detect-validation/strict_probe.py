#!/usr/bin/env python3
"""Stricter detector pages: bot.incolumitas.com and pixelscan.net/fingerprint-check."""
import argparse, asyncio, json, re, sys, time
from pathlib import Path
sys.path.insert(0, '/root/work/antidetect')
import bench

PAGES = [
    ('incolumitas', 'https://bot.incolumitas.com/'),
    ('pixelscan', 'https://pixelscan.net/fingerprint-check'),
]

async def grab(page, url, wait_ms=35000):
    await page.goto(url, wait_until='domcontentloaded', timeout=60000)
    deadline = time.time() + wait_ms / 1000.0
    text = ''
    while time.time() < deadline:
        try:
            text = await page.evaluate("document.body ? document.body.innerText : ''") or ''
        except Exception:
            text = ''
        low = text.lower()
        if 'incolumitas' in url and ('webdriver' in low or 'automation' in low) and len(text) > 400:
            break
        if 'pixelscan' in url and ('consistent' in low or 'inconsistent' in low or 'result' in low) and len(text) > 400:
            break
        await asyncio.sleep(1.0)
    return text

async def main(arm):
    from playwright.async_api import async_playwright
    driver = await async_playwright().start()
    closer = None
    if arm == 'control':
        br = await driver.chromium.launch(headless=True)
        ctx = await br.new_context(); closer = br.close
    elif arm in ('l3', 'l4'):
        from browser_runtime import launch
        if arm == 'l3':
            lb = await launch(obscura_executable=str(bench.FIDIR / 'bin/obscura'), obscura_stealth=True, spoof='camoufox')
        else:
            lb = await launch(camoufox_executable=bench.CAMOUCAT_BIN)
        ctx, closer = await lb.new_context(), lb.close
    else:
        from camoufox.async_api import AsyncNewBrowser
        br = await AsyncNewBrowser(driver, headless=True, geoip=True)
        ctx = await br.new_context(); closer = br.close
    out = {'arm': arm, 'pages': {}}
    try:
        page = await ctx.new_page()
        for name, url in PAGES:
            t0 = time.time()
            try:
                text = await grab(page, url)
                keywords = {}
                for kw in ('webdriver', 'headless', 'chromium', 'firefox', 'automation', 'bot ', 'consistent', 'inconsistent', 'navigator', 'spoof', 'proxy', 'risk'):
                    keywords[kw] = text.lower().count(kw)
                rec = {'ok': len(text) > 400, 'text_len': len(text), 'keywords': keywords, 'text': text}
            except Exception as e:
                rec = {'ok': False, 'error': repr(e)[:300]}
            rec['elapsed_ms'] = int((time.time() - t0) * 1000)
            out['pages'][name] = rec
            print(f'[{arm}] {name} ok={rec.get("ok")} {rec["elapsed_ms"]}ms', flush=True)
            try:
                await page.goto('about:blank', timeout=10000)
            except Exception:
                pass
    finally:
        try:
            await closer()
        except Exception:
            pass
        await driver.stop()
    return out

if __name__ == '__main__':
    ap = argparse.ArgumentParser()
    ap.add_argument('--arm', required=True)
    ap.add_argument('--run', type=int, default=0)
    ap.add_argument('--out', required=True)
    a = ap.parse_args()
    res = asyncio.run(main(a.arm)); res['run'] = a.run
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(json.dumps(res, indent=1, ensure_ascii=False))
    print('wrote', a.out)
