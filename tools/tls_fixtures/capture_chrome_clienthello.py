#!/usr/bin/env python3
"""Capture the raw TLS ClientHello of a real Chrome for Testing build.

A throwaway TCP listener reads the ClientHello record and closes the socket
right after it, so the browser sees a TLS error but the bytes are already on
the wire. Chrome is launched headless through Playwright with the Chrome for
Testing binary (same launch path as ``tools/fingerprint-baseline``), because a
bare ``chrome --headless`` adds a different set of TLS extensions.

  # capture one fixture (writes fixtures/tls/chrome-145.bin + .json)
  python3 tools/tls_fixtures/capture_chrome_clienthello.py \
      --chrome /path/to/chrome-linux64/chrome \
      --out fixtures/tls/chrome-145.bin

  # regenerate all three fixtures (Chrome for Testing 145/146/147)
  CHROME_145=/root/cft/c145/chrome-linux64/chrome \
  CHROME_146=/root/cft/c146/chrome-linux64/chrome \
  CHROME_147=/root/cft/c147/chrome-linux64/chrome \
  tools/tls_fixtures/regenerate.sh

Chrome shuffles TLS extension order and picks a fresh GREASE value, session
id, key_share and ECH-GREASE blob on every connection, so the fixture stores
one real sample; ``tools/tls_fixture_diff.py`` masks those random parts and
compares the rest byte for byte.
"""
from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import socket
import struct
import subprocess
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
sys.path.insert(0, str(REPO / "tools"))
import tls_fixture_diff as T  # noqa: E402


def chrome_version(chrome: str) -> str:
    out = subprocess.run([chrome, "--version"], capture_output=True, text=True, timeout=30)
    return (out.stdout or out.stderr).strip()


class Listener:
    def __init__(self) -> None:
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self.sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.sock.bind(("127.0.0.1", 0))
        self.sock.listen(16)
        self.sock.settimeout(0.2)
        self.port = self.sock.getsockname()[1]
        self.records: list[bytes] = []
        self._stop = threading.Event()
        self._thread = threading.Thread(target=self._serve, daemon=True)
        self._thread.start()

    def _read_record(self, conn: socket.socket) -> bytes:
        head = conn.recv(5)
        if len(head) < 5:
            return b""
        (length,) = struct.unpack(">H", head[3:5])
        body = b""
        while len(body) < length:
            chunk = conn.recv(length - len(body))
            if not chunk:
                break
            body += chunk
        return head + body

    def _serve(self) -> None:
        while not self._stop.is_set():
            try:
                conn, _ = self.sock.accept()
            except socket.timeout:
                continue
            except OSError:
                break
            try:
                conn.settimeout(2)
                rec = self._read_record(conn)
                if rec:
                    self.records.append(rec)
            except OSError:
                pass
            finally:
                conn.close()

    def close(self) -> None:
        self._stop.set()
        try:
            self.sock.close()
        except OSError:
            pass


def capture(chrome: str, runs: int) -> list[bytes]:
    from playwright.sync_api import sync_playwright

    listener = Listener()
    url = f"https://localhost:{listener.port}/"
    try:
        with sync_playwright() as p:
            browser = p.chromium.launch(
                executable_path=chrome,
                headless=True,
                args=["--no-sandbox", "--disable-gpu"],
            )
            try:
                for _ in range(runs):
                    ctx = browser.new_context(ignore_https_errors=True)
                    page = ctx.new_page()
                    try:
                        page.goto(url, timeout=8000)
                    except Exception:
                        pass
                    ctx.close()
            finally:
                browser.close()
        time.sleep(0.3)
    finally:
        listener.close()
    return listener.records


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--chrome", required=True, help="path to a Chrome for Testing binary")
    ap.add_argument("--major", type=int, help="Chrome major (default: parsed from --version)")
    ap.add_argument("--out", required=True, help="path of the .bin fixture")
    ap.add_argument("--runs", type=int, default=3, help="handshakes to observe (JA4 is asserted stable)")
    ap.add_argument(
        "--allow-unstable",
        action="store_true",
        help="accept old Chrome builds that emit two JA4 variants per capture: keep the majority variant "
        "and record every observed JA4 in the metadata",
    )
    args = ap.parse_args()

    version = chrome_version(args.chrome)
    major = args.major
    if major is None:
        digits = "".join(ch for ch in version.split()[-1] if ch.isdigit() or ch == ".")
        major = int(digits.split(".")[0])

    records = capture(args.chrome, args.runs)
    if not records:
        print("no ClientHello captured", file=sys.stderr)
        return 1
    hellos = [T.ClientHello(r) for r in records]
    ja4_counts: dict[str, int] = {}
    for h in hellos:
        ja4_counts[h.ja4()] = ja4_counts.get(h.ja4(), 0) + 1
    ja4s = set(ja4_counts)
    if len(ja4s) != 1 and not args.allow_unstable:
        print(f"JA4 unstable across {args.runs} handshakes: {sorted(ja4s)}", file=sys.stderr)
        return 1
    majority_ja4 = max(ja4_counts, key=lambda key: (ja4_counts[key], key))
    pick = next(i for i, h in enumerate(hellos) if h.ja4() == majority_ja4)

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    sample = records[pick]
    hello = hellos[pick]
    out.write_bytes(sample)
    meta = {
        "chrome_version": version,
        "chrome_major": major,
        "captured_at": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
        "capture_method": "headless Chrome for Testing (Playwright chromium.launch) -> local TCP listener, "
                          "first TLS record",
        "runs": args.runs,
        "ja4": hello.ja4(),
        "ja4_stable_across_runs": len(ja4s) == 1,
        "ja4_variants": dict(sorted(ja4_counts.items())),
        "ja4_majority": majority_ja4,
        "record_bytes": len(sample),
        "sha256": hashlib.sha256(sample).hexdigest(),
        "ciphers": [f"{c:04x}" for c in hello.ciphers],
        "extensions_in_capture_order": [f"{t:04x}" for t in hello.extension_order()],
        "extension_set_sorted": sorted(f"{t:04x}" for t in hello.extension_order()),
        "groups": [f"{g:04x}" for g in hello.groups],
        "sigalgs": [f"{s:04x}" for s in hello.sigalgs],
        "alpn": hello.alpn,
        "sni": hello.sni,
        "randomization_note": "Chrome shuffles extension order and picks fresh GREASE/session id/"
                              "key_share/ECH-GREASE bytes each handshake; tls_fixture_diff.py masks "
                              "exactly those bytes before the byte-level comparison.",
    }
    meta_path = out.with_suffix(".json")
    meta_path.write_text(json.dumps(meta, indent=1) + "\n")
    print(f"wrote {out} ({len(sample)} bytes, JA4 {meta['ja4']})")
    print(f"wrote {meta_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
