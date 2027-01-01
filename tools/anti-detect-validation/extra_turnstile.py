#!/usr/bin/env python3
"""Extra public Turnstile demo pages (bypass.so, projects.halit.org) for one arm."""
import argparse, asyncio, json, sys, time
from pathlib import Path
sys.path.insert(0, '/root/work/antidetect')
import bench

PAGES = [
    ('turnstile_bypassso', 'https://bypass.so/demo/cloudflare-turnstile'),
    ('turnstile_halit', 'https://projects.halit.org/nest-cloudflare-turnstile/demo/'),
]

async def main(arm):
    from playwright.async_api import async_playwright
    driver = await async_playwright().start()
    closer = None
    if arm == 'control':
        br = await driver.chromium.launch(headless=True)
        ctx = await br.new_context()
        closer = br.close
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
        ctx = await br.new_context()
        closer = br.close
    out = {'arm': arm, 'pages': {}}
    try:
        page = await ctx.new_page()
        for name, url in PAGES:
            rec = {'url': url}
            t0 = time.time()
            try:
                await page.goto(url, wait_until='domcontentloaded', timeout=45000)
                ok, metrics, excerpt = await bench.probe_turnstile(page)
                rec.update({'ok': ok, 'metrics': metrics, 'excerpt': excerpt})
            except Exception as e:
                rec.update({'ok': False, 'error': repr(e)[:300]})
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
    res = asyncio.run(main(a.arm))
    res['run'] = a.run
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(json.dumps(res, indent=1, ensure_ascii=False))
    print('wrote', a.out)
