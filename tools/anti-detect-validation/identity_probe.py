#!/usr/bin/env python3
"""Sample the identity each FastInk path hands out across 5 fresh contexts."""
import asyncio, json, sys
sys.path.insert(0, "/root/work/antidetect")
sys.path.insert(0, "/root/work/fastink")
import bench

SAMPLE = """() => ({
  ua: navigator.userAgent,
  platform: navigator.platform,
  tz: Intl.DateTimeFormat().resolvedOptions().timeZone,
  lang: navigator.language,
  screen: [screen.width, screen.height, window.devicePixelRatio],
  cores: navigator.hardwareConcurrency,
})"""

async def main(arm, n=5):
    from playwright.async_api import async_playwright
    driver = await async_playwright().start()
    if arm in ("l3", "l4"):
        from browser_runtime import launch
        if arm == "l3":
            lb = await launch(obscura_executable=str(bench.FIDIR / "bin/obscura"), obscura_stealth=True, spoof="camoufox")
        else:
            lb = await launch(camoufox_executable=bench.CAMOUCAT_BIN)
        new_ctx, close = lb.new_context, lb.close
    else:
        from camoufox.async_api import AsyncNewBrowser
        br = await AsyncNewBrowser(driver, headless=True, geoip=True)
        async def new_ctx():
            return await br.new_context()
        close = br.close
    out = []
    try:
        for _ in range(n):
            ctx = await new_ctx()
            page = await ctx.new_page()
            await page.goto("https://example.com", wait_until="domcontentloaded", timeout=30000)
            out.append(await page.evaluate(SAMPLE))
            await ctx.close()
    finally:
        try:
            await close()
        except Exception:
            pass
        await driver.stop()
    print(json.dumps(out, indent=1))

if __name__ == "__main__":
    asyncio.run(main(sys.argv[1] if len(sys.argv) > 1 else "l3"))
