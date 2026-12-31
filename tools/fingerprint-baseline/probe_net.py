#!/usr/bin/env python3
"""Sample the network-layer fingerprint of Obscura (--stealth) or Camoufox.

Navigates to https://tls.peet.ws/api/all and records the TLS ClientHello
(JA3/JA4/ciphers/extensions), HTTP/2 SETTINGS + first HEADERS frame order, and
the User-Agent / Client Hints the browser sends. Used to compare Obscura's
wreq transport against the Camoufox Firefox reference.

  python3 probe_net.py --engine obscura --binary /opt/obscura/obscura
  python3 probe_net.py --engine firefox --binary /path/to/camoucat --out ref.json
"""
from __future__ import annotations

import argparse
import asyncio
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))


def summarize(d: dict) -> dict:
    return {
        "user_agent": d.get("user_agent"),
        "http_version": d.get("http_version"),
        "ja3": d["tls"].get("ja3"),
        "ja3_hash": d["tls"].get("ja3_hash"),
        "ja4": d["tls"].get("ja4"),
        "peetprint_hash": d["tls"].get("peetprint_hash"),
        "ciphers": d["tls"].get("ciphers"),
        "extensions": d["tls"].get("extensions"),
        "http2": d.get("http2"),
        "tls_version": d["tls"].get("tls_version_negotiated"),
    }


def run_obscura(binary: str, stealth: bool, platform: str | None) -> dict:
    import run_baseline as rb

    engine = rb.ObscuraEngine(binary, stealth=stealth, platform_name=platform)
    engine.start()
    try:
        page = engine.new_page("https://tls.peet.ws/api/all")
        text = page.wait_text("ja3", 30)
        return json.loads(text)
    finally:
        engine.proc.terminate()
        try:
            engine.proc.wait(5)
        except Exception:
            engine.proc.kill()


async def _run_firefox(binary: str) -> dict:
    from camoufox.async_api import AsyncNewBrowser, AsyncNewContext
    from playwright.async_api import async_playwright

    async with async_playwright() as pw:
        browser = await AsyncNewBrowser(
            pw, executable_path=binary, headless=True, os="linux", geoip=False,
            i_know_what_im_doing=True,
        )
        try:
            ctx = await AsyncNewContext(browser, os="linux")
            page = await ctx.new_page()
            await page.goto("https://tls.peet.ws/api/all", wait_until="domcontentloaded", timeout=40000)
            await page.wait_for_timeout(1500)
            return json.loads(await page.evaluate("document.body ? document.body.innerText : ''"))
        finally:
            await browser.close()


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", choices=["obscura", "firefox"], required=True)
    ap.add_argument("--binary", required=True)
    ap.add_argument("--bare", action="store_true", help="obscura: no --stealth")
    ap.add_argument("--platform", default=None)
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    if args.engine == "obscura":
        raw = run_obscura(args.binary, not args.bare, args.platform)
    else:
        raw = asyncio.run(_run_firefox(args.binary))
    out = summarize(raw)
    if args.out:
        Path(args.out).write_text(json.dumps(out, indent=1))
    print(json.dumps(out, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
