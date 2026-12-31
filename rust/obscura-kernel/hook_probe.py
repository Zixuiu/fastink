#!/usr/bin/env python3
"""End-to-end probe for the engine debug hooks (OBSCURA_HOOK_MODE=lite|full).

Starts a local HTTP page that exercises fetch/XHR, a 401 one-char body,
invalid UTF-8, sendBeacon, EventSource, WebSocket construction and the
Worker / MessagePort / BroadcastChannel postMessage entry points, then reads
globalThis.__obscuraHook.dumpJson() from the engine.
"""
import argparse
import base64
import gzip
import http.server
import json
import os
import subprocess
import sys
import tempfile
import threading
import zlib
from pathlib import Path

PAGE = r"""<!doctype html><html><body><script>
window.__sse = []; window.__bc = []; window.__port = []; window.__worker = [];
function go() {
  try {
    fetch('/data.json').then(function (r) { return r.text(); });
    fetch('/pat/', { method: 'POST', body: 'x' }).then(function (r) { return r.text(); });
    fetch('/bad').then(function (r) { return r.arrayBuffer(); });
    var x = new XMLHttpRequest();
    x.open('POST', '/pat/');
    x.send('x');
    navigator.sendBeacon('/beacon', 'beacon-body');
    var es = new EventSource('/events');
    es.onmessage = function (e) { window.__sse.push(e.data); };
    es.addEventListener('custom', function (e) { window.__sse.push('custom:' + e.data); });
    var ch = new MessageChannel();
    ch.port1.onmessage = function (e) { window.__port.push(e.data); };
    ch.port1.postMessage('port-hello');
    var bc = new BroadcastChannel('chan');
    bc.onmessage = function (e) { window.__bc.push(e.data); };
    bc.postMessage({ a: 1, b: 'two' });
    var w = new Worker('/worker.js');
    w.onmessage = function (e) { window.__worker.push(e.data); };
    w.postMessage('worker-hello');
    var ws = new WebSocket('ws://127.0.0.1:' + location.port + '/ws');
  } catch (e) { window.__err = String(e); }
}
go();
setTimeout(function () {
  window.__r = JSON.stringify({
    hook: typeof window.__obscuraHook !== 'undefined',
    mode: window.__obscuraHook ? window.__obscuraHook.mode() : null,
    records: window.__obscuraHook ? JSON.parse(window.__obscuraHook.dumpJson()) : [],
    sse: window.__sse, bc: window.__bc, port: window.__port, worker: window.__worker,
    err: window.__err || null
  });
}, 2500);
</script></body></html>"""
WORKER = "self.onmessage = function(e) { self.postMessage('echo:' + e.data); };"


def make_handler(log):
    class Handler(http.server.BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def _head(self, code, ctype, body, extra=None):
            self.send_response(code)
            self.send_header("Content-Type", ctype)
            self.send_header("Content-Length", str(len(body)))
            for k, v in (extra or {}).items():
                self.send_header(k, v)
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self):
            if self.path == "/page.html":
                return self._head(200, "text/html", PAGE.encode())
            if self.path == "/data.json":
                return self._head(200, "application/json", b'{"ok":true,"n":1}')
            if self.path == "/bad":
                return self._head(200, "text/plain", bytes([0xFF, 0xFE, 0x41, 0xC3, 0x28]))
            if self.path == "/events":
                return self._head(200, "text/event-stream", b"id: 1\ndata: hello-sse\n\nevent: custom\ndata: line1\ndata: line2\n\n")
            if self.path == "/worker.js":
                return self._head(200, "application/javascript", WORKER.encode())
            return self._head(404, "text/plain", b"nf")

        def do_POST(self):
            length = int(self.headers.get("Content-Length") or 0)
            body = self.rfile.read(length)
            log.append({"path": self.path, "headers": {k.lower(): v for k, v in self.headers.items()},
                        "body": body.decode("latin1")})
            if self.path.startswith("/pat/"):
                return self._head(401, "text/plain", b"J")
            return self._head(200, "text/plain", b"ok")

    return Handler


def run(binary, mode, wait):
    log = []
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), make_handler(log))
    port = server.server_address[1]
    threading.Thread(target=server.serve_forever, daemon=True).start()
    env = dict(os.environ, OBSCURA_HOOK_MODE=mode)
    cmd = [binary, "--stealth", "--allow-private-network", "fetch", "--quiet",
           "--wait", wait, "--eval", "window.__r", f"http://127.0.0.1:{port}/page.html"]
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=120, env=env)
    server.shutdown()
    if proc.returncode != 0:
        raise RuntimeError(f"engine exit {proc.returncode}: {proc.stderr[-800:]}")
    data = json.loads(proc.stdout.strip())
    return data, log


def check(mode, data, log):
    problems = []

    def need(cond, message):
        if not cond:
            problems.append(message)

    need(data.get("hook") is True, "hook global missing")
    need(data.get("mode") == mode, f"mode {data.get('mode')} != {mode}")
    records = data.get("records") or []
    need(data.get("sse") == ["hello-sse", "custom:line1\nline2"], f"eventsource messages {data.get('sse')}")
    need(data.get("port") == ["port-hello"], f"messageport {data.get('port')}")

    nets = [r for r in records if r.get("kind") == "net"]
    msgs = [r for r in records if r.get("kind") == "message"]
    pat = [r for r in nets if r.get("status") == 401 and r.get("channel") == "fetch"]
    pat_xhr = [r for r in nets if r.get("status") == 401 and r.get("channel") == "xhr"]
    need(len(pat) == 1, f"fetch 401 records: {len(pat)}")
    need(len(pat_xhr) == 1, f"xhr 401 records: {len(pat_xhr)}")
    if pat:
        resp = pat[0].get("response") or {}
        need(resp.get("length") == 1, f"pat length {resp.get('length')}")
        need(resp.get("shortChar") == "J", f"pat shortChar {resp.get('shortChar')}")
        need(resp.get("isJson") is False and resp.get("isText") is True, "pat classified as non-JSON text")
        need(base64.b64decode(resp.get("rawBase64", "")) == b"J", "pat raw bytes")
        need(resp.get("recorded") == "4xx-short" if mode == "lite" else resp.get("recorded") == "full",
             f"pat recorded mode {resp.get('recorded')}")
    ok = [r for r in nets if r.get("url", "").endswith("/data.json")]
    need(len(ok) == 1, f"json records: {len(ok)}")
    if ok:
        resp = ok[0].get("response") or {}
        need(resp.get("class") == "json", f"json class {resp.get('class')}")
        need(base64.b64decode(resp.get("rawBase64", "")) == b'{"ok":true,"n":1}', "json raw bytes")
        if mode == "full":
            packed = resp.get("rawGzipBase64")
            need(bool(packed), "full mode rawGzipBase64 missing")
            if packed:
                need(gzip.decompress(base64.b64decode(packed)) == b'{"ok":true,"n":1}', "gzip raw bytes mismatch")
            need(resp.get("text") == '{"ok":true,"n":1}', "full text mismatch")
        else:
            need(resp.get("recorded") == "meta", f"lite recorded {resp.get('recorded')}")
            need("rawBase64" not in resp, "lite mode must not store raw bytes")
    bad = [r for r in nets if r.get("url", "").endswith("/bad")]
    need(len(bad) == 1, f"bad utf8 records: {len(bad)}")
    if bad:
        resp = bad[0].get("response") or {}
        if mode == "full":
            need(bool(resp.get("decodeError")), "decodeError missing for invalid utf8")
            need(resp.get("class") == "binary", f"bad class {resp.get('class')}")
        else:
            need(resp.get("decodeError") is not None or resp.get("class") == "binary", "bad metadata")
    channels = {r.get("channel") for r in msgs}
    need({"worker", "messageport", "broadcastchannel"} <= channels, f"message channels {channels}")
    for r in msgs:
        need(isinstance(r.get("message", {}).get("length"), int), "message length")
        need(bool((r.get("stack") or {}).get("summary")), "message stack summary")
    ws = [r for r in nets if r.get("channel") == "websocket"]
    need(len(ws) == 1, f"websocket records {len(ws)}")
    if ws:
        hdrs = (ws[0].get("request") or {}).get("headersSemantics") or {}
        need(hdrs.get("upgrade") == "websocket" and hdrs.get("sec-websocket-version") == "13"
             and bool(hdrs.get("sec-websocket-key")), f"websocket headers {hdrs}")
    es = [r for r in nets if r.get("channel") == "eventsource"]
    need(len(es) == 1, f"eventsource records {len(es)}")
    if es:
        hdrs = (es[0].get("request") or {}).get("headersSemantics") or {}
        need(hdrs.get("accept") == "text/event-stream" and hdrs.get("cache-control") == "no-cache",
             f"eventsource headers {hdrs}")
    beacon_posts = [l for l in log if l["path"] == "/beacon"]
    need(len(beacon_posts) == 1, f"beacon requests {len(beacon_posts)}")
    if beacon_posts:
        h = beacon_posts[0]["headers"]
        need(h.get("sec-fetch-mode") == "no-cors" and h.get("sec-fetch-dest") == "empty",
             f"beacon fetch headers {h}")
        need(h.get("content-type", "").startswith("text/plain"), f"beacon content-type {h.get('content-type')}")
    return problems


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default="/root/obscura/target/release-dist/obscura")
    ap.add_argument("--wait", default="4")
    args = ap.parse_args()
    failed = False
    for mode in ("lite", "full"):
        data, log = run(args.binary, mode, args.wait)
        problems = check(mode, data, log)
        if problems:
            failed = True
            print(f"{mode}: FAIL")
            for item in problems:
                print(" -", item)
        else:
            print(f"{mode}: PASS ({len(data.get('records') or [])} records)")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
