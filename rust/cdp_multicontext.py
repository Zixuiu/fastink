#!/usr/bin/env python3
"""Obscura CDP-level experiment: parallel contexts on one connection vs many.

Spawns a local HTTP fixture (CPU-bound page / network-delay page) and an
`obscura serve` process, then renders N pages concurrently either:

  * single   : one CDP WebSocket, N BrowserContexts + pages on it
  * multi    : N CDP WebSockets, one BrowserContext + page on each

Measures wall time and per-page latency. Prints a JSON summary.
"""
from __future__ import annotations

import argparse
import base64
import http.server
import json
import os
import socket
import socketserver
import struct
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request
from urllib.parse import urlsplit


class WebSocketError(RuntimeError):
    pass


class WebSocket:
    def __init__(self, url: str, timeout: float = 30.0):
        parts = urlsplit(url)
        if parts.scheme != "ws":
            raise WebSocketError(f"unsupported scheme: {url}")
        host = parts.hostname or "127.0.0.1"
        port = parts.port or 80
        path = parts.path or "/"
        if parts.query:
            path = f"{path}?{parts.query}"
        self.sock = socket.create_connection((host, port), timeout=timeout)
        self.sock.settimeout(timeout)
        key = base64.b64encode(os.urandom(16)).decode()
        request = (
            f"GET {path} HTTP/1.1\r\n"
            f"Host: {host}:{port}\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {key}\r\n"
            "Sec-WebSocket-Version: 13\r\n\r\n"
        )
        self.sock.sendall(request.encode())
        buf = b""
        while b"\r\n\r\n" not in buf:
            chunk = self.sock.recv(4096)
            if not chunk:
                raise WebSocketError("connection closed during handshake")
            buf += chunk
        head, _, rest = buf.partition(b"\r\n\r\n")
        status = head.split(b"\r\n", 1)[0].decode(errors="replace")
        if " 101 " not in f"{status} ":
            raise WebSocketError(f"handshake failed: {status}")
        self._buf = bytearray(rest)
        self._closed = False

    def _read_exact(self, n: int) -> bytes:
        while len(self._buf) < n:
            chunk = self.sock.recv(max(4096, n - len(self._buf)))
            if not chunk:
                raise WebSocketError("connection closed")
            self._buf.extend(chunk)
        out = bytes(self._buf[:n])
        del self._buf[:n]
        return out

    def send(self, text: str) -> None:
        payload = text.encode("utf-8")
        header = bytearray([0x81])
        length = len(payload)
        if length < 126:
            header.append(0x80 | length)
        elif length < 65536:
            header.append(0x80 | 126)
            header.extend(struct.pack(">H", length))
        else:
            header.append(0x80 | 127)
            header.extend(struct.pack(">Q", length))
        mask = os.urandom(4)
        header.extend(mask)
        masked = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
        self.sock.sendall(bytes(header) + masked)

    def recv(self, timeout: float | None = None) -> str:
        if timeout is not None:
            self.sock.settimeout(timeout)
        fragments = []
        while True:
            b0, b1 = self._read_exact(2)
            fin = b0 & 0x80
            opcode = b0 & 0x0F
            masked = b1 & 0x80
            length = b1 & 0x7F
            if length == 126:
                length = struct.unpack(">H", self._read_exact(2))[0]
            elif length == 127:
                length = struct.unpack(">Q", self._read_exact(8))[0]
            mask = self._read_exact(4) if masked else None
            payload = self._read_exact(length)
            if mask:
                payload = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
            if opcode == 0x9:  # ping
                self._send_control(0xA, payload)
                continue
            if opcode == 0xA:  # pong
                continue
            if opcode == 0x8:  # close
                self._closed = True
                raise WebSocketError("peer closed")
            fragments.append(payload)
            if fin:
                return b"".join(fragments).decode("utf-8")

    def _send_control(self, opcode: int, payload: bytes) -> None:
        header = bytearray([0x80 | opcode])
        header.append(0x80 | len(payload))
        mask = os.urandom(4)
        header.extend(mask)
        masked = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
        self.sock.sendall(bytes(header) + masked)

    def close(self) -> None:
        if self._closed:
            return
        try:
            self._send_control(0x8, struct.pack(">H", 1000))
        except OSError:
            pass
        try:
            self.sock.close()
        except OSError:
            pass
        self._closed = True

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()





CPU_MS = 300
NET_MS = 300


class FixtureHandler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        if self.path == "/cpu":
            body = (
                "<html><body><h1>cpu</h1><script>"
                f"const t=performance.now(); while(performance.now()-t<{CPU_MS}){{}};"
                "document.title='done';"
                "</script></body></html>"
            ).encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/html")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        elif self.path == "/net":
            body = (
                "<html><body><script src='/slow.js'></script></body></html>"
            ).encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/html")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        elif self.path == "/slow.js":
            time.sleep(NET_MS / 1000.0)
            body = b"document.title='done';"
            self.send_response(200)
            self.send_header("Content-Type", "application/javascript")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        else:
            self.send_error(404)


class Server(socketserver.ThreadingTCPServer):
    allow_reuse_address = True
    daemon_threads = True


class Conn:
    def __init__(self, url, timeout=120.0):
        self.ws = WebSocket(url, timeout=timeout)
        self.lock = threading.Lock()
        self._id = 0
        self._pending = {}
        self._events = []
        self._event_cv = threading.Condition()
        threading.Thread(target=self._loop, daemon=True).start()

    def _loop(self):
        try:
            while True:
                raw = self.ws.recv(None)
                msg = json.loads(raw)
                mid = msg.get("id")
                if mid is not None:
                    with self.lock:
                        ev = self._pending.pop(mid, None)
                    if ev is not None:
                        ev["result"] = msg.get("result")
                        ev["error"] = msg.get("error")
                        ev["event"].set()
                else:
                    with self._event_cv:
                        self._events.append(msg)
                        self._event_cv.notify_all()
        except Exception:
            pass

    def call(self, method, params=None, session=None, timeout=60.0):
        with self.lock:
            self._id += 1
            mid = self._id
            ev = {"event": threading.Event()}
            self._pending[mid] = ev
        body = {"id": mid, "method": method, "params": params or {}}
        if session:
            body["sessionId"] = session
        self.ws.send(json.dumps(body))
        if not ev["event"].wait(timeout):
            raise TimeoutError(method)
        if ev.get("error"):
            raise RuntimeError(f"{method}: {ev['error']}")
        return ev.get("result") or {}

    def wait_event(self, method, session=None, timeout=30.0):
        deadline = time.time() + timeout
        with self._event_cv:
            while True:
                for i, msg in enumerate(self._events):
                    if msg.get("method") == method and (
                        session is None or msg.get("sessionId") == session
                    ):
                        return self._events.pop(i)
                remaining = deadline - time.time()
                if remaining <= 0:
                    raise TimeoutError(method)
                self._event_cv.wait(remaining)

    def close(self):
        self.ws.close()


def open_page(conn):
    ctx = conn.call("Target.createBrowserContext")
    target = conn.call(
        "Target.createTarget",
        {"url": "about:blank", "browserContextId": ctx["browserContextId"]},
    )
    attached = conn.call(
        "Target.attachToTarget", {"targetId": target["targetId"], "flatten": True}
    )
    session = attached["sessionId"]
    for method in ("Page.enable", "Runtime.enable"):
        conn.call(method, {}, session)
    return ctx["browserContextId"], session


def wait_done(conn, session, timeout=30.0):
    deadline = time.time() + timeout
    while time.time() < deadline:
        res = conn.call(
            "Runtime.evaluate",
            {"expression": "document.title", "returnByValue": True},
            session,
        )
        if res.get("result", {}).get("value") == "done":
            return True
        time.sleep(0.01)
    return False


def render(conn, session, url):
    t0 = time.perf_counter()
    conn.call("Page.navigate", {"url": url}, session)
    wait_done(conn, session)
    return (time.perf_counter() - t0) * 1000.0


def start_obscura(executable, connections, stealth=False):
    temp = tempfile.mkdtemp(prefix="cdp-multictx-")
    ready = os.path.join(temp, "ready.json")
    cmd = [
        executable,
        "serve",
        "--host", "127.0.0.1",
        "--port", "0",
        "--max-connections", str(connections),
        "--allow-private-network",
        "--quiet",
        "--ready-file", ready,
        "--storage-dir", os.path.join(temp, "storage"),
    ]
    if stealth:
        cmd.append("--stealth")
    proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    deadline = time.time() + 10
    port = None
    while time.time() < deadline:
        if os.path.exists(ready):
            try:
                port = json.load(open(ready))["port"]
                break
            except Exception:
                pass
        time.sleep(0.05)
    if port is None:
        proc.kill()
        raise RuntimeError("obscura did not become ready")
    version = json.load(urllib.request.urlopen(f"http://127.0.0.1:{port}/json/version"))
    return proc, version["webSocketDebuggerUrl"]


def scenario(url, conns, n, setup_conns=None):
    setup_conns = setup_conns or conns
    pages = []
    for i in range(n):
        conn = setup_conns[i % len(setup_conns)]
        ctx, session = open_page(conn)
        pages.append((conn, ctx, session))
    results = [None] * n
    barrier = threading.Barrier(n)

    def work(i):
        conn, _ctx, session = pages[i]
        barrier.wait()
        results[i] = render(conn, session, url)

    t0 = time.perf_counter()
    threads = [threading.Thread(target=work, args=(i,)) for i in range(n)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    wall = (time.perf_counter() - t0) * 1000.0
    return {"wall_ms": round(wall, 1), "latencies_ms": [round(r, 1) for r in results]}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--obscura", default="/root/deploy/obscura-new")
    ap.add_argument("--pages", type=int, default=4)
    ap.add_argument("--rounds", type=int, default=1)
    ap.add_argument("--json", default=None)
    args = ap.parse_args()

    httpd = Server(("127.0.0.1", 0), FixtureHandler)
    port = httpd.server_address[1]
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{port}"

    out = {"pages": args.pages, "cpu_ms": CPU_MS, "net_ms": NET_MS, "scenarios": {}}
    proc, ws_url = start_obscura(args.obscura, args.pages)
    try:
        conns = [Conn(ws_url) for _ in range(args.pages)]
        try:
            for route in ("cpu", "net"):
                url = f"{base}/{route}"
                ctx, session = open_page(conns[0])
                render(conns[0], session, url)  # warmup
                ctx2, session2 = open_page(conns[0])
                serial = [round(render(conns[0], session2, url), 1) for _ in range(args.pages)]
                out["scenarios"][route] = {"serial_ms": serial}
                for _ in range(args.rounds):
                    single = scenario(url, [conns[0]], args.pages)
                    multi = scenario(url, conns, args.pages, setup_conns=conns)
                    out["scenarios"][route].setdefault("single_conn", []).append(single)
                    out["scenarios"][route].setdefault("multi_conn", []).append(multi)
        finally:
            for c in conns:
                c.close()
    finally:
        proc.kill()
        proc.wait()
        httpd.shutdown()
    text = json.dumps(out, indent=2)
    print(text)
    if args.json:
        open(args.json, "w").write(text + "\n")


if __name__ == "__main__":
    main()
