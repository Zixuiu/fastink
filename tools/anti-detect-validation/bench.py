#!/usr/bin/env python3
"""Anti-detection effectiveness benchmark: FastInk L3 / FastInk L4 / Camoufox standalone."""
import argparse
import asyncio
import json
import os
import sys
import time
from pathlib import Path

ROOT = Path("/root/work/fastink")
sys.path.insert(0, str(ROOT))

FIDIR = Path("/root/work/fi/fastink-linux-x64")
os.environ.setdefault("OBSCURA_WEBGL_ENABLE", "1")
os.environ.setdefault("OBSCURA_WEBGL_HELPER", str(FIDIR / "bin/obscura-webgl-helper"))
os.environ.setdefault("OBSCURA_WEBGL_RUNTIME_DIR", str(FIDIR / "obscura-webgl/runtime"))
os.environ.setdefault("OBSCURA_WEBGL_UNSANDBOXED", "1")
os.environ.setdefault("OBSCURA_WEBGL_AS_MIB", "2048")
os.environ.setdefault("OBSCURA_WEBGL_CPU_SECONDS", "120")

CAMOUCAT_BIN = os.environ.get(
    "CAMOUCAT_BIN",
    "/root/.cache/camoucat/browsers/official/159.0-beta.54-120c0be0/camoucat-bin",
)

TOKEN_JS = """() => {
  const sel = 'input[name="cf-turnstile-response"], textarea[name="cf-turnstile-response"]';
  const el = document.querySelector(sel);
  const v = el ? (el.value || '') : '';
  const challenge = !!(window._cf_chl_opt) || !!document.querySelector('script[src*="challenges.cloudflare.com"]');
  return {token_len: v.length, title: document.title, challenge: challenge,
          body: (document.body ? document.body.innerText : '').slice(0, 400)};
}"""

CLICK_JS = """() => {
  const marks = Array.from(document.querySelectorAll('input[type=checkbox], label, button'));
  for (const m of marks) {
    const r = m.getBoundingClientRect();
    if (r.width > 0 && r.height > 0) {
      m.click();
      return {clicked: true, tag: m.tagName, rect: [r.x, r.y, r.width, r.height]};
    }
  }
  return {clicked: false};
}"""


async def wait_body(page, predicate, timeout_ms, poll=500):
    deadline = time.time() + timeout_ms / 1000.0
    text = ""
    while time.time() < deadline:
        try:
            text = await page.evaluate("document.body ? document.body.innerText : ''")
        except Exception:
            text = ""
        if predicate(text or ""):
            return text or ""
        await asyncio.sleep(poll / 1000.0)
    return text or ""


async def probe_creepjs(page):
    text = await wait_body(page, lambda t: "FP ID" in t and "chromium:" in t, 40000)
    await asyncio.sleep(2)
    try:
        text = await page.evaluate("document.body ? document.body.innerText : ''") or text
    except Exception:
        pass
    import re
    m = re.search(r"chromium:\s*(true|false)", text)
    chromium = None if not m else (m.group(1) == "true")
    like = re.search(r"(\d+)% like headless", text)
    head = re.search(r"(\d+)% headless", text)
    stealth = re.search(r"(\d+)% stealth", text)
    fp = re.search(r"FP ID:\s*([0-9a-f]+)", text)
    res = {
        "chromium_flag": chromium,
        "like_headless_pct": int(like.group(1)) if like else None,
        "headless_pct": int(head.group(1)) if head else None,
        "stealth_pct": int(stealth.group(1)) if stealth else None,
        "fp_id": fp.group(1)[:16] if fp else None,
        "blocked_count": text.count("blocked"),
        "text_len": len(text),
    }
    ok = chromium is False and res["headless_pct"] is not None and res["headless_pct"] <= 50
    return ok, res, text[:600]


async def probe_browserleaks_canvas(page):
    import re
    text = await wait_body(page, lambda t: len(t) > 300 and re.search(r"\b[0-9a-f]{32}\b", t) is not None, 30000)
    await asyncio.sleep(1)
    try:
        text = await page.evaluate("document.body ? document.body.innerText : ''") or text
    except Exception:
        pass
    sig = re.search(r"\b([0-9a-f]{32})\b", text)
    res = {"signature": sig.group(1) if sig else None, "text_len": len(text)}
    return bool(sig), res, text[:300]


async def probe_browserleaks_webgl(page):
    text = await wait_body(page, lambda t: "Renderer" in t or "Vendor" in t or len(t) > 800, 30000)
    await asyncio.sleep(1)
    try:
        text = await page.evaluate("document.body ? document.body.innerText : ''") or text
    except Exception:
        pass
    blocked = "blocked" in text.lower() and "renderer" not in text.lower()
    res = {"text_len": len(text), "blocked": blocked,
           "mentions_renderer": "renderer" in text.lower()}
    return (not blocked) and res["mentions_renderer"], res, text[:300]


async def probe_sannysoft(page):
    text = await wait_body(page, lambda t: "WebDriver" in t and len(t) > 200, 25000)
    await asyncio.sleep(1)
    try:
        details = await page.evaluate(
            "() => Array.from(document.querySelectorAll('table tr')).map(tr => "
            "Array.from(tr.querySelectorAll('td')).map(td => ({t: td.innerText.trim(), c: td.className})))"
        )
    except Exception:
        details = []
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
                    failed_names.append(row[0]["t"])
            elif "warn" in c:
                warn += 1
    res = {"passed": passed, "failed": failed, "warn": warn,
           "failed_names": failed_names[:12], "text_len": len(text)}
    return failed == 0 and passed > 0, res, text[:300]


async def probe_turnstile(page, timeout_ms=22000, click=True):
    deadline = time.time() + timeout_ms / 1000.0
    clicked = 0
    state = {"token_len": 0, "title": "", "body": ""}
    while time.time() < deadline:
        try:
            state = await page.evaluate(TOKEN_JS)
        except Exception:
            state = {"token_len": 0, "title": "", "body": ""}
        if state.get("token_len"):
            break
        if click and clicked < 2:
            for frame in page.frames:
                if "challenges.cloudflare.com" in (frame.url or ""):
                    try:
                        r = await frame.evaluate(CLICK_JS)
                        if r.get("clicked"):
                            clicked += 1
                    except Exception:
                        pass
        await asyncio.sleep(0.5)
    if not state.get("token_len"):
        try:
            box = await page.evaluate(
                "() => { const el = document.querySelector('.cf-turnstile, iframe[src*=challenges]');"
                " if (!el) return null; const r = el.getBoundingClientRect();"
                " return [r.x, r.y, r.width, r.height]; }"
            )
            if box and box[2] > 0 and box[3] > 0 and clicked < 3:
                await page.mouse.click(box[0] + 30, box[1] + box[3] / 2)
                clicked += 1
                await asyncio.sleep(1.0)
                state = await page.evaluate(TOKEN_JS)
        except Exception:
            pass
    title = state.get("title") or ""
    body = state.get("body") or ""
    ok = bool(state.get("token_len"))
    frames = []
    try:
        frames = [f.url for f in page.frames][:5]
    except Exception:
        pass
    res = {"token_len": state.get("token_len"), "clicked": clicked,
           "title": title, "body_head": body[:200], "frames": frames}
    return ok, res, body[:400]


async def probe_cf_fullpage(page, timeout_ms=25000):
    deadline = time.time() + timeout_ms / 1000.0
    state = {}
    while time.time() < deadline:
        try:
            state = await page.evaluate(TOKEN_JS)
        except Exception:
            state = {}
        if state.get("title") and not state.get("challenge"):
            low = ((state.get("title") or "") + "\n" + (state.get("body") or "")).lower()
            markers = ("just a moment", "performing security verification", "checking your browser",
                       "sicherheitsüberprüfung", "セキュリティ検証", "vérification", "verificaci",
                       "verificatie", "verifica", "security verification", "ray id")
            if not any(m in low for m in markers):
                break
        await asyncio.sleep(0.5)
    state = state or {}
    title = state.get("title") or ""
    body = state.get("body") or ""
    low = (title + "\n" + body).lower()
    markers = ("just a moment", "performing security verification", "checking your browser",
               "sicherheitsüberprüfung", "セキュリティ検証", "vérification", "verificaci",
               "verificatie", "verifica", "security verification", "ray id")
    is_challenge = bool(state.get("challenge")) or any(m in low for m in markers)
    ok = bool(title) and not is_challenge
    res = {"title": title, "challenge": bool(state.get("challenge")), "body_head": body[:200]}
    return ok, res, body[:300]


PAGES = [
    ("creepjs", "https://abrahamjuliot.github.io/creepjs/", probe_creepjs),
    ("browserleaks_canvas", "https://browserleaks.com/canvas", probe_browserleaks_canvas),
    ("browserleaks_webgl", "https://browserleaks.com/webgl", probe_browserleaks_webgl),
    ("sannysoft", "https://bot.sannysoft.com", probe_sannysoft),
    ("turnstile_workers_dev", "https://demo.turnstile.workers.dev/", probe_turnstile),
    ("turnstile_captcha_test", "https://captcha-test.pages.dev/?type=turnstile", probe_turnstile),
    ("turnstile_nopecha", "https://nopecha.com/demo/turnstile", probe_turnstile),
    ("turnstile_solvegate", "https://solvegate.io/demo", probe_turnstile),
    ("cf_nopecha", "https://nopecha.com/demo/cloudflare", probe_cf_fullpage),
    ("cf_scrapingcourse", "https://www.scrapingcourse.com/cloudflare-challenge", probe_cf_fullpage),
]


async def run_arm(arm):
    from playwright.async_api import async_playwright
    driver = await async_playwright().start()
    closer = None
    new_context = None
    if arm == "l3":
        from browser_runtime import launch
        lb = await launch(
            obscura_executable=str(FIDIR / "bin/obscura"),
            obscura_stealth=True,
            spoof="camoufox",
        )
        new_context = lb.new_context
        closer = lb.close
    elif arm == "l4":
        from browser_runtime import launch
        lb = await launch(camoufox_executable=CAMOUCAT_BIN)
        new_context = lb.new_context
        closer = lb.close
    elif arm == "camoufox":
        from camoufox.async_api import AsyncNewBrowser
        browser = await AsyncNewBrowser(driver, headless=True, geoip=True)
        async def _new_context():
            return await browser.new_context()
        closer = lambda: browser.close()
        new_context = _new_context
    else:
        raise SystemExit("unknown arm")

    out = {"arm": arm, "started": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "pages": {}}
    try:
        ctx = await new_context()
        page = await ctx.new_page()
        for name, url, probe in PAGES:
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
            print(f"[{arm}] {name} ok={rec.get('ok')} {rec['elapsed_ms']}ms", flush=True)
            try:
                await page.goto("about:blank", timeout=10000)
            except Exception:
                try:
                    await page.close()
                    page = await ctx.new_page()
                except Exception:
                    pass
    finally:
        try:
            await closer()
        except Exception:
            pass
        try:
            await driver.stop()
        except Exception:
            pass
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--arm", required=True, choices=["l3", "l4", "camoufox"])
    ap.add_argument("--run", type=int, default=0)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    res = asyncio.run(run_arm(a.arm))
    res["run"] = a.run
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(json.dumps(res, indent=1, ensure_ascii=False))
    print("wrote", a.out)


if __name__ == "__main__":
    main()
