#!/usr/bin/env python3
"""Capture the HTTP/2 wire side of one obscura-net connection.

Starts a tiny local TLS + HTTP/2 listener (self-signed CA, ALPN h2), points
the obscura-net ClientHello dump binary at it with the given User-Agent and
records the client's first frames:

* the SETTINGS entries in wire order,
* the connection-level WINDOW_UPDATE increment,
* the pseudo-header order of the request HEADERS frame,
* the request header names in wire order (so sec-ch-ua / -mobile / -platform
  are checked against the same profile that picked the TLS/HTTP2 preset).

    python3 tools/http2_wire_probe.py \
        --obscura-dump /path/to/clienthello_dump \
        --ua "Mozilla/5.0 ... Chrome/145.0.0.0 Safari/537.36"

Exit code 0 when SETTINGS / WINDOW_UPDATE / pseudo order match Chrome and the
three low-entropy Client Hints belong to the claimed Chrome major.
"""
from __future__ import annotations

import argparse
import json
import os
import socket
import ssl
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import tls_fixture_diff as T  # noqa: E402

PREFACE = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n"
CHROME_SETTINGS = "1:65536;2:0;4:6291456;6:262144"
CHROME_WINDOW_UPDATE = 15663105
CHROME_PSEUDO_ORDER = "masp"

SETTING_NAMES = {
    1: "HEADER_TABLE_SIZE",
    2: "ENABLE_PUSH",
    3: "MAX_CONCURRENT_STREAMS",
    4: "INITIAL_WINDOW_SIZE",
    5: "MAX_FRAME_SIZE",
    6: "MAX_HEADER_LIST_SIZE",
    8: "ENABLE_CONNECT_PROTOCOL",
    9: "NO_RFC7540_PRIORITIES",
}


def make_cert(tmpdir: Path) -> tuple[Path, Path]:
    ca_key, ca_cert = tmpdir / "ca.key", tmpdir / "ca.pem"
    srv_key, srv_csr, srv_cert = tmpdir / "srv.key", tmpdir / "srv.csr", tmpdir / "srv.pem"
    ext = tmpdir / "ext.cnf"
    ext.write_text("subjectAltName=DNS:localhost,IP:127.0.0.1\n")
    subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes",
                    "-keyout", str(ca_key), "-out", str(ca_cert), "-days", "2",
                    "-subj", "/CN=obscura-tls-probe-ca"], check=True,
                   capture_output=True)
    subprocess.run(["openssl", "req", "-newkey", "rsa:2048", "-nodes",
                    "-keyout", str(srv_key), "-out", str(srv_csr),
                    "-subj", "/CN=localhost"], check=True, capture_output=True)
    subprocess.run(["openssl", "x509", "-req", "-in", str(srv_csr), "-CA", str(ca_cert),
                    "-CAkey", str(ca_key), "-CAcreateserial", "-out", str(srv_cert),
                    "-days", "2", "-extfile", str(ext)], check=True, capture_output=True)
    return ca_cert, srv_cert


def read_exact(sock, n: int) -> bytes:
    buf = b""
    while len(buf) < n:
        chunk = sock.recv(n - len(buf))
        if not chunk:
            raise EOFError("connection closed")
        buf += chunk
    return buf


def read_frame(sock):
    head = read_exact(sock, 9)
    length = int.from_bytes(head[:3], "big")
    ftype = head[3]
    flags = head[4]
    stream = int.from_bytes(head[5:9], "big") & 0x7FFFFFFF
    payload = read_exact(sock, length) if length else b""
    return {"type": ftype, "flags": flags, "stream": stream, "payload": payload}


class H2Listener:
    def __init__(self) -> None:
        self.tmpdir = Path(tempfile.mkdtemp(prefix="h2-probe-"))
        self.ca_cert, srv_cert = make_cert(self.tmpdir)
        self.ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        self.ctx.load_cert_chain(str(srv_cert), str(srv_cert.with_suffix(".key")))
        self.ctx.set_alpn_protocols(["h2"])
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self.sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.sock.bind(("127.0.0.1", 0))
        self.sock.listen(4)
        self.sock.settimeout(0.2)
        self.port = self.sock.getsockname()[1]
        self.capture: dict | None = None
        self.error: str | None = None
        self._stop = threading.Event()
        self._thread = threading.Thread(target=self._serve, daemon=True)
        self._thread.start()

    def _serve(self) -> None:
        while not self._stop.is_set():
            try:
                raw, _ = self.sock.accept()
            except socket.timeout:
                continue
            except OSError:
                break
            try:
                raw.settimeout(3)
                conn = self.ctx.wrap_socket(raw, server_side=True)
                self._record(conn)
                conn.close()
            except Exception as exc:  # noqa: BLE001
                self.error = repr(exc)

    def _record(self, conn: ssl.SSLSocket) -> None:
        preface = read_exact(conn, len(PREFACE))
        if preface != PREFACE:
            raise ValueError("client did not send HTTP/2 preface")
        cap = {"alpn": conn.selected_alpn_protocol(), "settings": [],
               "window_update": None, "pseudo_order": [], "headers": [],
               "frame_order": [], "headers_flags": None, "headers_priority": None}
        from hpack import Decoder

        decoder = Decoder()
        deadline = time.time() + 3
        while time.time() < deadline:
            frame = read_frame(conn)
            cap["frame_order"].append(frame["type"])
            if frame["type"] == 0x04:  # SETTINGS
                data = frame["payload"]
                for i in range(0, len(data), 6):
                    sid, value = int.from_bytes(data[i:i + 2], "big"), int.from_bytes(data[i + 2:i + 6], "big")
                    cap["settings"].append((sid, value))
            elif frame["type"] == 0x08:  # WINDOW_UPDATE
                if frame["stream"] == 0:
                    cap["window_update"] = int.from_bytes(frame["payload"][:4], "big") & 0x7FFFFFFF
            elif frame["type"] == 0x01 and not cap["headers"]:  # HEADERS
                payload = frame["payload"]
                cap["headers_flags"] = frame["flags"]
                if frame["flags"] & 0x08:  # padded
                    pad = payload[0]
                    payload = payload[1:len(payload) - pad]
                if frame["flags"] & 0x20:  # priority
                    dep = int.from_bytes(payload[:4], "big")
                    cap["headers_priority"] = {
                        "exclusive": bool(dep & 0x80000000),
                        "depends_on": dep & 0x7FFFFFFF,
                        "weight": payload[4] + 1,
                    }
                    payload = payload[5:]
                headers = decoder.decode(payload)
                cap["headers"] = [
                    (name, value.decode("latin1") if isinstance(value, bytes) else value)
                    for name, value in headers
                ]
                cap["pseudo_order"] = [name for name, _ in headers if name.startswith(":")]
                cap["pseudo_order_tag"] = "".join(name[1] for name in cap["pseudo_order"])
                break
        self.capture = cap

    def close(self) -> None:
        self._stop.set()
        try:
            self.sock.close()
        except OSError:
            pass


def probe(dump_binary: str, ua: str, timeout: float = 25.0) -> dict:
    listener = H2Listener()
    env = dict(os.environ)
    env["SSL_CERT_FILE"] = str(listener.ca_cert)
    env["OBSCURA_ALLOW_PRIVATE_NETWORK"] = "1"
    proc = subprocess.Popen([dump_binary, "--url", f"https://localhost:{listener.port}/", "--ua", ua],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env)
    try:
        deadline = time.time() + timeout
        while time.time() < deadline and listener.capture is None and proc.poll() is None:
            time.sleep(0.05)
        if listener.capture is None:
            time.sleep(0.5)
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(3)
            except subprocess.TimeoutExpired:
                proc.kill()
        listener.close()
    if listener.capture is None:
        raise RuntimeError(f"no HTTP/2 capture (error={listener.error})")
    return listener.capture


def settings_string(settings: list[tuple[int, int]]) -> str:
    return ";".join(f"{sid}:{value}" for sid, value in settings)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--obscura-dump", required=True)
    ap.add_argument("--ua", required=True)
    ap.add_argument("--expected-major", type=int)
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()

    cap = probe(args.obscura_dump, args.ua)
    problems: list[str] = []
    if cap.get("alpn") != "h2":
        problems.append(f"ALPN negotiated {cap.get('alpn')!r}, expected h2")
    settings = settings_string(cap["settings"])
    if settings != CHROME_SETTINGS:
        problems.append(f"SETTINGS {settings!r} != Chrome {CHROME_SETTINGS!r}")
    if cap["window_update"] != CHROME_WINDOW_UPDATE:
        problems.append(f"WINDOW_UPDATE {cap['window_update']} != {CHROME_WINDOW_UPDATE}")
    if cap.get("pseudo_order_tag") != CHROME_PSEUDO_ORDER:
        problems.append(f"pseudo order {cap.get('pseudo_order_tag')!r} != {CHROME_PSEUDO_ORDER!r} (m,a,s,p)")
    # Chrome 143-148 first wave: SETTINGS, connection WINDOW_UPDATE, HEADERS
    # (flags 0x25 = END_STREAM|END_HEADERS|PRIORITY, no padding, exclusive
    # priority weight 256), no PRIORITY frame and no stream WINDOW_UPDATE.
    if cap["frame_order"][:3] != [0x04, 0x08, 0x01]:
        problems.append(f"first frames {cap['frame_order'][:3]} != [SETTINGS, WINDOW_UPDATE, HEADERS]")
    if 0x02 in cap["frame_order"]:
        problems.append("unexpected PRIORITY frame (Chrome sends the priority inside HEADERS)")
    if cap.get("headers_flags") != 0x25:
        problems.append(f"HEADERS flags 0x{cap.get('headers_flags', 0):02x} != 0x25 (no padding, END_STREAM|END_HEADERS|PRIORITY)")
    priority = cap.get("headers_priority") or {}
    if priority.get("exclusive") is not True or priority.get("depends_on") != 0 or priority.get("weight") != 256:
        problems.append(f"HEADERS priority {priority} != exclusive/depends_on 0/weight 256")

    import re
    m = re.search(r"Chrome/(\d+)\.0\.0\.0", args.ua)
    major = args.expected_major or (int(m.group(1)) if m else None)
    headers = dict((k.lower(), v) for k, v in cap["headers"])
    # Order of the three low-entropy hints (Chrome sends sec-ch-ua first for a navigation).
    names = [k.lower() for k, _ in cap["headers"] if not k.startswith(":")]
    hint_names = [n for n in names if n.startswith("sec-ch-ua")]
    if hint_names[:3] != ["sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-platform"]:
        problems.append(f"client hint order {hint_names} != sec-ch-ua, -mobile, -platform")
    brands = re.findall(r'"([^"]+)";v="([^"]+)"', headers.get("sec-ch-ua", ""))
    if not brands:
        problems.append("no sec-ch-ua header on the wire")
    else:
        for brand, version in brands:
            if brand in ("Chromium", "Google Chrome") and str(major) != version:
                problems.append(f"sec-ch-ua {brand} v{version} != Chrome/{major}")
    if headers.get("sec-ch-ua-mobile") != "?0":
        problems.append(f"sec-ch-ua-mobile {headers.get('sec-ch-ua-mobile')!r} != ?0")
    platform = (headers.get("sec-ch-ua-platform") or "").strip('"')
    expected_platform = ("Windows" if "Windows NT" in args.ua else
                         "macOS" if "Macintosh" in args.ua else "Linux")
    if platform != expected_platform:
        problems.append(f"sec-ch-ua-platform {platform!r} != {expected_platform!r}")
    if headers.get("user-agent") != args.ua:
        problems.append(f"wire user-agent {headers.get('user-agent')!r} != profile UA")

    result = {
        "alpn": cap.get("alpn"),
        "settings": settings,
        "window_update": cap["window_update"],
        "pseudo_order": cap.get("pseudo_order_tag"),
        "pseudo_headers": cap["pseudo_order"],
        "frame_order": cap["frame_order"],
        "headers_flags": cap.get("headers_flags"),
        "headers_priority": cap.get("headers_priority"),
        "header_order": names,
        "sec_ch_ua": headers.get("sec-ch-ua"),
        "sec_ch_ua_mobile": headers.get("sec-ch-ua-mobile"),
        "sec_ch_ua_platform": headers.get("sec-ch-ua-platform"),
        "user_agent": headers.get("user-agent"),
        "problems": problems,
        "pass": not problems,
    }
    if args.json:
        print(json.dumps(result, indent=1))
    else:
        print(f"[{'PASS' if result['pass'] else 'FAIL'}] HTTP/2 wire probe")
        print(f"  ALPN {result['alpn']} | SETTINGS {result['settings']} | "
              f"WINDOW_UPDATE {result['window_update']} | pseudo {result['pseudo_order']}")
        print(f"  header order: {', '.join(result['header_order'])}")
        print(f"  sec-ch-ua: {result['sec_ch_ua']} | mobile {result['sec_ch_ua_mobile']} | "
              f"platform {result['sec_ch_ua_platform']}")
        for p in problems:
            print(f"  problem: {p}")
    return 0 if result["pass"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
