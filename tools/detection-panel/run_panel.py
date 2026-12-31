#!/usr/bin/env python3
"""Run third-party bot-detection panels against FastInk's Obscura engine over CDP.

Captures sannysoft (bot.sannysoft.com), pixelscan.net and the browserleaks
suites (canvas / webgl / fonts / tls / javascript / webrtc / http2) plus a local
AudioContext fingerprint probe into one JSON report.
"""
from __future__ import annotations

import argparse
import asyncio
import json
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from playwright.async_api import async_playwright  # noqa: E402

V8_FLAGS = "--max-old-space-size=1024 --max-semi-space-size=1 --optimize-for-size"

SITES = {
    "sannysoft": {"url": "https://bot.sannysoft.com/", "wait": 4.0},
    "pixelscan": {"url": "https://pixelscan.net/", "wait": 3.0, "scan": True},
    "canvas": {"url": "https://browserleaks.com/canvas", "wait": 4.0},
    "webgl": {"url": "https://browserleaks.com/webgl", "wait": 5.0},
    "fonts": {"url": "https://browserleaks.com/fonts", "wait": 6.0},
    "tls": {"url": "https://browserleaks.com/tls", "wait": 4.0},
    "javascript": {"url": "https://browserleaks.com/javascript", "wait": 4.0},
    "webrtc": {"url": "https://browserleaks.com/webrtc", "wait": 6.0},
    "http2": {"url": "https://browserleaks.com/http2", "wait": 4.0},
}

COMMON_PROBE = r"""
async () => {
  const out = {};
  out.ua = navigator.userAgent;
  out.platform = navigator.platform;
  out.webdriver = navigator.webdriver;
  out.languages = [...(navigator.languages || [])];
  out.plugins = navigator.plugins ? [...navigator.plugins].map(p => p.name) : [];
  out.mimeTypes = navigator.mimeTypes ? navigator.mimeTypes.length : -1;
  out.hardwareConcurrency = navigator.hardwareConcurrency;
  out.deviceMemory = navigator.deviceMemory;
  out.maxTouchPoints = navigator.maxTouchPoints;
  out.pdfViewerEnabled = navigator.pdfViewerEnabled;
  out.hasChrome = typeof window.chrome === 'object' && window.chrome !== null;
  out.timezone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  out.locale = Intl.DateTimeFormat().resolvedOptions().locale;
  try { out.permissions = (await navigator.permissions.query({name: 'notifications'})).state; }
  catch (e) { out.permissions = 'err:' + e.message; }
  try {
    const audio = new OfflineAudioContext(1, 44100, 44100);
    const osc = audio.createOscillator();
    osc.type = 'triangle'; osc.frequency.value = 10000;
    const comp = audio.createDynamicsCompressor();
    osc.connect(comp); comp.connect(audio.destination); osc.start(0);
    const buf = await audio.startRendering();
    const data = buf.getChannelData(0);
    let sum = 0;
    for (let i = 4500; i < 5000; i++) sum += Math.abs(data[i]);
    out.audioFingerprint = sum;
  } catch (e) { out.audioFingerprint = 'err:' + e.message; }
  try {
    const c = document.createElement('canvas');
    const gl = c.getContext('webgl') || c.getContext('experimental-webgl');
    if (gl) {
      const dbg = gl.getExtension('WEBGL_debug_renderer_info');
      out.webgl = {
        vendor: dbg ? gl.getParameter(dbg.UNMASKED_VENDOR_WEBGL) : gl.getParameter(gl.VENDOR),
        renderer: dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER),
        version: gl.getParameter(gl.VERSION),
      };
    } else out.webgl = null;
  } catch (e) { out.webgl = 'err:' + e.message; }
  try {
    const v = document.createElement('video');
    out.codecs = {
      h264: v.canPlayType('video/mp4; codecs="avc1.42E01E"'),
      webm: v.canPlayType('video/webm; codecs="vp8, vorbis"'),
      av1: v.canPlayType('video/mp4; codecs="av01.0.04M.08"'),
      mp3: v.canPlayType('audio/mpeg'),
      aac: v.canPlayType('audio/mp4; codecs="mp4a.40.2"'),
    };
  } catch (e) { out.codecs = 'err:' + e.message; }
  return out;
}
"""

SANNYSOFT_JS = r"""
() => {
  const rows = [...document.querySelectorAll('table tr')]
    .filter(tr => tr.children.length >= 2)
    .map(tr => {
      const tds = [...tr.children];
      const imgs = [...tr.querySelectorAll('img')].map(i => i.getAttribute('src') || '');
      return { name: tds[0].innerText.trim().replace(/\s+/g, ' '),
               result: tds[1].innerText.trim().replace(/\s+/g, ' '),
               color: tds[1].querySelector('span') ? getComputedStyle(tds[1].querySelector('span')).color : null,
               imgs };
    });
  const flagged = rows.filter(r => /fail|missing|warn|undefined|null|no webgl|unavailable|error/i.test(r.result));
  return { rows, flagged };
}
"""

PIXELSCAN_JS = r"""
() => {
  const text = document.body ? document.body.innerText : '';
  const lines = text.split('\n').map(l => l.trim()).filter(Boolean);
  const verdicts = [...new Set(lines.filter(l => /consistent|inconsistent|robot|detected|blocked|human|masked|check/i.test(l)))].slice(0, 60);
  return { text: text.slice(0, 12000), lines: lines.slice(0, 400), verdicts };
}
"""

BROWSERLEAKS_JS = r"""
() => {
  const text = document.body ? document.body.innerText : '';
  const hashes = [...new Set((text.match(/\b[0-9a-f]{32}\b/gi) || []).map(h => h.toLowerCase()))];
  const lines = text.split('\n').map(l => l.trim()).filter(Boolean);
  return { text: text.slice(0, 12000), hashes, lines: lines.slice(0, 260) };
}
"""

EXTRACTORS = {
    "sannysoft": SANNYSOFT_JS,
    "pixelscan": PIXELSCAN_JS,
    **{k: BROWSERLEAKS_JS for k in ("canvas", "webgl", "fonts", "tls", "javascript", "webrtc", "http2")},
}


async def launch_obscura(executable, stealth, platform, port_arg, storage):
    storage.mkdir(parents=True, exist_ok=True)
    ready = storage / "ready.json"
    if ready.exists():
        ready.unlink()
    arguments = [executable, "--v8-flags", V8_FLAGS, "serve",
                 "--host", "127.0.0.1", "--port", str(port_arg),
                 "--ready-file", str(ready), "--storage-dir", str(storage / "profile"),
                 "--allow-private-network"]
    if stealth:
        arguments.insert(1, "--stealth")
    if platform:
        arguments.insert(1, "--platform")
        arguments.insert(2, platform)
    process = await asyncio.create_subprocess_exec(
        *arguments, stdout=asyncio.subprocess.DEVNULL, stderr=asyncio.subprocess.DEVNULL)
    deadline = time.monotonic() + 15
    while not ready.is_file():
        if process.returncode is not None:
            raise RuntimeError("obscura exited before ready")
        if time.monotonic() > deadline:
            process.kill()
            raise RuntimeError("obscura did not become ready")
        await asyncio.sleep(0.05)
    port = json.loads(ready.read_text())["port"]
    return process, f"http://127.0.0.1:{port}"


async def run_pixelscan(page):
    await page.evaluate("""() => {
      const b = [...document.querySelectorAll('button,a')]
        .find(e => /scan my browser/i.test(e.innerText || ''));
      if (b) b.click();
    }""")
    deadline = time.monotonic() + 50
    while time.monotonic() < deadline:
        await page.wait_for_timeout(2500)
        try:
            text = await page.evaluate("() => document.body.innerText")
        except Exception:
            await page.wait_for_load_state("domcontentloaded")
            continue
        if "Collecting Data" in text:
            continue
        if "What Websites See" in text and "scanning" not in text:
            break
    await page.wait_for_timeout(2500)


async def run_sites(args, endpoint):
    results = {}
    driver = await async_playwright().start()
    try:
        browser = await driver.chromium.connect_over_cdp(endpoint, timeout=5000)
        context = await browser.new_context()
        if args.spoof:
            import camoufox_spoof
            identity = camoufox_spoof.generate_identity()
            await context.add_init_script(camoufox_spoof.init_script(identity))
        if args.bootstrap:
            await context.add_init_script(Path(args.bootstrap).read_text())
        for name in args.sites:
            spec = SITES[name]
            page = await context.new_page()
            entry = {"url": spec["url"]}
            try:
                await page.goto(spec["url"], wait_until="domcontentloaded", timeout=45000)
                await page.wait_for_timeout(int(spec["wait"] * 1000))
                if spec.get("scan"):
                    await run_pixelscan(page)
                entry["common"] = await page.evaluate(COMMON_PROBE)
                entry["extract"] = await page.evaluate(EXTRACTORS[name])
                entry["title"] = await page.title()
            except Exception as exc:  # noqa: BLE001
                entry["error"] = f"{type(exc).__name__}: {exc}"
            results[name] = entry
            await page.close()
        await browser.close()
    finally:
        await driver.stop()
    return results


async def main_async(args):
    process = None
    if args.cdp:
        endpoint = args.cdp
    else:
        storage = Path(args.storage)
        process, endpoint = await launch_obscura(args.obscura, not args.no_stealth, args.platform, args.port, storage)
    try:
        results = await run_sites(args, endpoint)
    finally:
        if process is not None:
            process.terminate()
            try:
                await asyncio.wait_for(process.wait(), 3)
            except Exception:
                process.kill()
    return {
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "engine": {"executable": args.obscura, "stealth": not args.no_stealth, "spoof": args.spoof,
                   "platform": args.platform, "bootstrap": args.bootstrap},
        "sites": results,
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--obscura", default="/opt/obscura/obscura")
    ap.add_argument("--cdp", default=None, help="connect to an existing CDP endpoint instead of launching")
    ap.add_argument("--port", type=int, default=0)
    ap.add_argument("--no-stealth", action="store_true")
    ap.add_argument("--spoof", action="store_true", help="inject camoufox_spoof bootstrap into the context")
    ap.add_argument("--bootstrap", default=None, help="extra init script file")
    ap.add_argument("--platform", default="linux")
    ap.add_argument("--storage", default="/root/.capy/work/detection-panel/profile")
    ap.add_argument("--sites", default="sannysoft,pixelscan,canvas,webgl,fonts,tls,javascript,webrtc,http2")
    ap.add_argument("--out", default="/root/.capy/work/detection-panel/latest.json")
    args = ap.parse_args()
    args.sites = [s.strip() for s in args.sites.split(",") if s.strip()]
    report = asyncio.run(main_async(args))
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2, ensure_ascii=False))
    print(f"wrote {out}")
    for name, entry in report["sites"].items():
        if "error" in entry:
            print(f"{name}: ERROR {entry['error']}")
        else:
            print(f"{name}: ok title={entry.get('title')!r}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
