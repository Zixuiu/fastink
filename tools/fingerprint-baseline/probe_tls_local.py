#!/usr/bin/env python3
"""Capture the TLS ClientHello a browser emits and compute JA3 / JA4 locally.

A single-process TCP listener reads the ClientHello record from each
connection, parses the cipher list / extensions / groups / signature
algorithms and prints the JA3 and JA4 fingerprints. The socket is closed right
after the handshake starts, so the browser sees a TLS error but the
fingerprint is already on the wire.

  python3 probe_tls_local.py --engine chrome  --binary /path/to/chrome --runs 3
  python3 probe_tls_local.py --engine obscura --binary /path/to/obscura --stealth
  python3 probe_tls_local.py --engine camoufox --binary /path/to/camoucat

JA4 follows the FoxIO specification: extensions sorted hex, GREASE, SNI
(0x0000) and ALPN (0x0010) removed, joined with '_' to the signature
algorithms in wire order.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import socket
import struct
import subprocess
import tempfile
import threading
import time
from pathlib import Path

GREASE_MASK_LOW = 0x0A0A
SNI_EXT = 0x0000
ALPN_EXT = 0x0010
SUPPORTED_GROUPS_EXT = 0x000A
SIGALGS_EXT = 0x000D
EC_POINT_FORMATS_EXT = 0x000B


def is_grease(value: int) -> bool:
    return (value & 0x0F0F) == GREASE_MASK_LOW


def _parse_extensions(data: bytes):
    exts = []
    i = 0
    while i + 4 <= len(data):
        etype, elen = struct.unpack(">HH", data[i:i + 4])
        body = data[i + 4:i + 4 + elen]
        exts.append((etype, body))
        i += 4 + elen
    return exts


def parse_client_hello(record: bytes) -> dict:
    """Parse a TLS ClientHello record (5 byte record header + handshake)."""
    if len(record) < 9 or record[0] != 0x16:
        raise ValueError("not a TLS handshake record")
    (rec_len,) = struct.unpack(">H", record[3:5])
    hs = record[5:5 + rec_len]
    if len(hs) < 4 or hs[0] != 0x01:
        raise ValueError("not a ClientHello")
    (body_len,) = struct.unpack(">I", b"\x00" + hs[1:4])
    body = hs[4:4 + body_len]
    pos = 0
    version = struct.unpack(">H", body[pos:pos + 2])[0]
    pos += 2 + 32
    sid_len = body[pos]
    pos += 1 + sid_len
    (cs_len,) = struct.unpack(">H", body[pos:pos + 2])
    pos += 2
    ciphers = list(struct.unpack(">%dH" % (cs_len // 2), body[pos:pos + cs_len]))
    pos += cs_len
    comp_len = body[pos]
    pos += 1 + comp_len
    exts = []
    if pos + 2 <= len(body):
        (ext_len,) = struct.unpack(">H", body[pos:pos + 2])
        pos += 2
        exts = _parse_extensions(body[pos:pos + ext_len])

    sni = None
    alpn = []
    groups = []
    sigalgs = []
    point_formats = []
    supported_versions = []
    for etype, ebody in exts:
        if etype == SNI_EXT and len(ebody) >= 5:
            sni_len = struct.unpack(">H", ebody[3:5])[0]
            sni = ebody[5:5 + sni_len].decode("ascii", "replace")
        elif etype == ALPN_EXT and len(ebody) >= 2:
            i = 2
            while i + 1 <= len(ebody):
                n = ebody[i]
                alpn.append(ebody[i + 1:i + 1 + n].decode("ascii", "replace"))
                i += 1 + n
        elif etype == SUPPORTED_GROUPS_EXT and len(ebody) >= 2:
            n = struct.unpack(">H", ebody[0:2])[0]
            groups = list(struct.unpack(">%dH" % (n // 2), ebody[2:2 + n]))
        elif etype == SIGALGS_EXT and len(ebody) >= 2:
            n = struct.unpack(">H", ebody[0:2])[0]
            sigalgs = list(struct.unpack(">%dH" % (n // 2), ebody[2:2 + n]))
        elif etype == EC_POINT_FORMATS_EXT and len(ebody) >= 1:
            n = ebody[0]
            point_formats = list(ebody[1:1 + n])
        elif etype == 0x002B and len(ebody) >= 1:
            n = ebody[0]
            supported_versions = list(struct.unpack(">%dH" % (n // 2), ebody[1:1 + n]))

    return {
        "legacy_version": version,
        "ciphers": ciphers,
        "extensions": [t for t, _ in exts],
        "ext_details": {t: b for t, b in exts},
        "groups": groups,
        "sigalgs": sigalgs,
        "point_formats": point_formats,
        "supported_versions": supported_versions,
        "alpn": alpn,
        "sni": sni,
    }


def ja3(hello: dict) -> tuple[str, str]:
    ciphers = [c for c in hello["ciphers"] if not is_grease(c)]
    exts = [e for e in hello["extensions"] if not is_grease(e)]
    groups = [g for g in hello["groups"] if not is_grease(g)]
    text = ",".join([
        str(hello["legacy_version"]),
        "-".join(str(c) for c in ciphers),
        "-".join(str(e) for e in exts),
        "-".join(str(g) for g in groups),
        "-".join(str(p) for p in hello["point_formats"]),
    ])
    return text, hashlib.md5(text.encode()).hexdigest()


def _alpn_tag(hello: dict) -> str:
    if not hello["alpn"]:
        return "00"
    first = hello["alpn"][0]
    alnum = [ch for ch in first if ch.isalnum()]
    if not alnum:
        return "00"
    if len(alnum) == 1:
        return alnum[0] * 2
    return alnum[0] + alnum[-1]


def ja4(hello: dict) -> str:
    ciphers = [c for c in hello["ciphers"] if not is_grease(c)]
    exts = [e for e in hello["extensions"] if not is_grease(e)]
    if hello["supported_versions"]:
        ver = "13" if 0x0304 in hello["supported_versions"] else "12"
    else:
        ver = "13" if hello["legacy_version"] == 0x0304 else "12"
    sni = "d" if hello["sni"] else "i"
    a = "t" + ver + sni + "%02d" % min(len(ciphers), 99) + "%02d" % min(len(exts), 99) + _alpn_tag(hello)
    b = hashlib.sha256(",".join("%04x" % c for c in sorted(ciphers)).encode()).hexdigest()[:12]
    hashed_exts = sorted(e for e in exts if e not in (SNI_EXT, ALPN_EXT))
    sig = [s for s in hello["sigalgs"] if not is_grease(s)]
    text = ",".join("%04x" % e for e in hashed_exts)
    if sig:
        text += "_" + ",".join("%04x" % s for s in sig)
    c = hashlib.sha256(text.encode()).hexdigest()[:12]
    return a + "_" + b + "_" + c


class CaptureServer:
    """Accept TLS connections, record each ClientHello, close the socket."""

    def __init__(self):
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self.sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.sock.bind(("127.0.0.1", 0))
        self.sock.listen(16)
        self.sock.settimeout(0.2)
        self.port = self.sock.getsockname()[1]
        self.hellos: list[dict] = []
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

    def _serve(self):
        while not self._stop.is_set():
            try:
                conn, _ = self.sock.accept()
            except socket.timeout:
                continue
            except OSError:
                break
            try:
                conn.settimeout(2)
                record = self._read_record(conn)
                if record:
                    try:
                        hello = parse_client_hello(record)
                        hello["ja3_text"], hello["ja3_hash"] = ja3(hello)
                        hello["ja4"] = ja4(hello)
                        self.hellos.append(hello)
                    except Exception as exc:  # noqa: BLE001
                        self.hellos.append({"error": str(exc)})
            finally:
                conn.close()

    def close(self):
        self._stop.set()
        try:
            self.sock.close()
        except OSError:
            pass


def run_chrome(binary: str, url: str, runs: int):
    from playwright.sync_api import sync_playwright

    out = []
    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path=binary, headless=True,
                                    args=["--no-sandbox", "--disable-gpu"])
        for _ in range(runs):
            page = browser.new_page(ignore_https_errors=True)
            try:
                page.goto(url, timeout=8000)
            except Exception:
                pass
            page.close()
        browser.close()
    return out


def run_obscura(binary: str, url: str, runs: int, stealth: bool):
    from playwright.sync_api import sync_playwright

    port = 0
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    tmp = tempfile.mkdtemp(prefix="probe-tls-")
    args = [binary, "serve", "--host", "127.0.0.1", "--port", str(port),
            "--quiet", "--allow-private-network", "--storage-dir", tmp + "/storage"]
    if stealth:
        args.append("--stealth")
    proc = subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        endpoint = f"http://127.0.0.1:{port}"
        deadline = time.time() + 15
        while time.time() < deadline:
            try:
                socket.create_connection(("127.0.0.1", port), 0.2).close()
                break
            except OSError:
                time.sleep(0.05)
        with sync_playwright() as p:
            browser = p.chromium.connect_over_cdp(endpoint)
            for _ in range(runs):
                ctx = browser.new_context(ignore_https_errors=True)
                page = ctx.new_page()
                try:
                    page.goto(url, timeout=8000)
                except Exception:
                    pass
                ctx.close()
            browser.close()
    finally:
        proc.terminate()
        try:
            proc.wait(3)
        except Exception:
            proc.kill()


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", choices=["chrome", "obscura"], required=True)
    ap.add_argument("--binary", required=True)
    ap.add_argument("--stealth", action="store_true")
    ap.add_argument("--runs", type=int, default=3)
    ap.add_argument("--out", default=None)
    ap.add_argument("--json", action="store_true", help="print full JSON")
    args = ap.parse_args()

    server = CaptureServer()
    url = f"https://localhost:{server.port}/"
    try:
        if args.engine == "chrome":
            run_chrome(args.binary, url, args.runs)
        else:
            run_obscura(args.binary, url, args.runs, args.stealth)
    finally:
        time.sleep(0.3)
        server.close()

    results = []
    for hello in server.hellos:
        if "error" in hello:
            results.append(hello)
            continue
        results.append({
            "ja3_hash": hello["ja3_hash"],
            "ja4": hello["ja4"],
            "ciphers": [("%04x" % c) for c in hello["ciphers"]],
            "extensions": [("%04x" % e) for e in hello["extensions"]],
            "groups": [("%04x" % g) for g in hello["groups"]],
            "sigalgs": [("%04x" % s) for s in hello["sigalgs"]],
            "alpn": hello["alpn"],
        })
    if args.json:
        print(json.dumps(results, indent=1))
    else:
        for item in results:
            print(item.get("ja3_hash"), item.get("ja4"), item.get("error", ""))
        unique_ja4 = sorted({r.get("ja4") for r in results if r.get("ja4")})
        print("unique JA4:", unique_ja4)
    if args.out:
        Path(args.out).write_text(json.dumps(results, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
