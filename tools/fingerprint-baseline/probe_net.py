#!/usr/bin/env python3
"""Sample the network-layer fingerprint of the fastink engine (--stealth).

Navigates to https://tls.peet.ws/api/all and records the TLS ClientHello
(JA3/JA4/ciphers/extensions), HTTP/2 SETTINGS + first HEADERS frame order, and
the User-Agent / Client Hints the browser sends.

  python3 probe_net.py --engine obscura --binary /path/to/fastink-engine
"""
from __future__ import annotations

import argparse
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


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", choices=["obscura"], required=True)
    ap.add_argument("--binary", required=True)
    ap.add_argument("--bare", action="store_true", help="obscura: no --stealth")
    ap.add_argument("--platform", default=None)
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    raw = run_obscura(args.binary, not args.bare, args.platform)
    out = summarize(raw)
    if args.out:
        Path(args.out).write_text(json.dumps(out, indent=1))
    print(json.dumps(out, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
