#!/usr/bin/env python3
"""Sample the HTTP/1.1 wire headers Obscura sends for navigation, script,
image and scripted fetch/XHR, and diff them against the Firefox 159 (Camoufox)
reference order.

    python3 probe_headers.py --binary /root/obscura/target/release-dist/obscura \
        --out results/headers-obscura.json

Stdlib only. The local echo server records the request line, the header order
and every header exactly as received (no proxy in the middle), which is the
only way to see header casing and ordering the way a detector sees them.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

LOG: list[dict] = []
LOCK = threading.Lock()
PORT = 0

PAGE = """<!doctype html><html><head><meta charset="utf-8"><title>headers</title>
<script src="/a.js"></script></head><body><img src="/pic.png"><h1>headers</h1>
<script>
window.addEventListener('load', function () {
  setTimeout(function () {
    fetch('/api/fetch').then(function (r) { return r.text(); }).then(function () {
      return fetch('http://127.0.0.1:' + location.port + '/api/cors', {mode: 'cors'});
    }).then(function (r) { return r.text(); }).then(function () {
      var x = new XMLHttpRequest();
      x.open('GET', '/api/xhr');
      x.onload = function () { document.title = 'done'; };
      x.send();
    }).catch(function (e) { document.title = 'err ' + e; });
  }, 20);
});
</script></body></html>"""

SCRIPT = "fetch('/api/scriptfetch').then(function(r){return r.text();});"
PNG = bytes.fromhex(
    "89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4"
    "890000000d49444154789c6360000002000001e221bc330000000049454e44ae426082"
)


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *args):
        pass

    def _capture(self):
        with LOCK:
            LOG.append({
                "path": self.path,
                "method": self.command,
                "http_version": self.request_version,
                "header_order": list(self.headers.keys()),
                "headers": [[k, v] for k, v in self.headers.items()],
            })

    def do_GET(self):
        self._capture()
        path = self.path.split("?")[0]
        if path == "/page.html":
            body, ctype = PAGE.encode(), "text/html; charset=utf-8"
        elif path == "/a.js":
            body, ctype = SCRIPT.encode(), "text/javascript"
        elif path == "/pic.png":
            body, ctype = PNG, "image/png"
        else:
            body, ctype = b'{"ok":true}', "application/json"
        self.send_response(200)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Access-Control-Allow-Origin", "*")
        self.end_headers()
        self.wfile.write(body)

    def do_OPTIONS(self):
        self._capture()
        self.send_response(204)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Headers", "*")
        self.send_header("Content-Length", "0")
        self.end_headers()


def serve() -> int:
    global PORT
    srv = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    PORT = srv.server_address[1]
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return PORT


# Firefox 159 reference (Camoufox, measured 2027-01-01): the headers each
# request kind carries on HTTP/1.1, in wire order with their casing.
REFERENCE = {
    "nav": [
        "Host", "User-Agent", "Accept", "Accept-Language", "Accept-Encoding",
        "Connection", "Upgrade-Insecure-Requests", "Sec-Fetch-Dest",
        "Sec-Fetch-Mode", "Sec-Fetch-Site", "Sec-Fetch-User", "Priority",
    ],
    "script": [
        "Host", "User-Agent", "Accept", "Accept-Language", "Accept-Encoding",
        "Connection", "Referer", "Sec-Fetch-Dest", "Sec-Fetch-Mode", "Sec-Fetch-Site",
    ],
    "fetch": [
        "Host", "User-Agent", "Accept", "Accept-Language", "Accept-Encoding",
        "Referer", "Connection", "Sec-Fetch-Dest", "Sec-Fetch-Mode", "Sec-Fetch-Site",
        "Priority",
    ],
}

EXPECT_VALUES = {
    "nav": {
        "Accept": "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
        "Sec-Fetch-Dest": "document", "Sec-Fetch-Mode": "navigate",
        "Sec-Fetch-Site": "none", "Sec-Fetch-User": "?1",
        "Upgrade-Insecure-Requests": "1", "Priority": "u=0, i",
        "Connection": "keep-alive",
    },
    "script": {
        "Accept": "*/*", "Sec-Fetch-Dest": "script", "Sec-Fetch-Mode": "no-cors",
        "Sec-Fetch-Site": "same-origin", "Connection": "keep-alive",
    },
    "fetch": {
        "Accept": "*/*", "Sec-Fetch-Dest": "empty", "Sec-Fetch-Mode": "cors",
        "Sec-Fetch-Site": "same-origin", "Connection": "keep-alive",
        "Priority": "u=4",
    },
}

KIND_BY_PATH = {
    "/page.html": "nav",
    "/a.js": "script",
    "/pic.png": "image",
    "/api/fetch": "fetch",
    "/api/cors": "cors",
    "/api/xhr": "xhr",
    "/api/scriptfetch": "scriptfetch",
}


def classify(entry: dict) -> str:
    return KIND_BY_PATH.get(entry["path"], entry["path"])


def check(requests: list[dict]) -> dict:
    out = {}
    for entry in requests:
        kind = classify(entry)
        if kind not in REFERENCE:
            continue
        got = list(entry["header_order"])
        want = REFERENCE[kind]
        values = {k: v for k, v in entry["headers"]}
        value_mismatch = {
            k: {"got": values.get(k), "want": v}
            for k, v in EXPECT_VALUES[kind].items() if values.get(k) != v
        }
        out[kind] = {
            "order_match": got == want,
            "got_order": got,
            "want_order": want,
            "value_mismatch": value_mismatch,
            "forbidden_present": [
                h for h in ("sec-fetch-user", "upgrade-insecure-requests", "te")
                if h in [name.lower() for name in got]
                and kind in ("script", "fetch", "scriptfetch", "xhr", "cors")
            ],
        }
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default="/root/obscura/target/release-dist/obscura")
    ap.add_argument("--platform", default=None)
    ap.add_argument("--out", default=None)
    args = ap.parse_args()

    import run_baseline as rb

    port = serve()
    engine = rb.ObscuraEngine(args.binary, stealth=True, platform_name=args.platform)
    result: dict = {"requests": [], "checks": {}}
    try:
        engine.start()
        engine.new_page("http://127.0.0.1:%d/page.html" % port)
        deadline = time.time() + 25
        while time.time() < deadline:
            with LOCK:
                if any(r["path"] == "/api/xhr" for r in LOG):
                    break
            time.sleep(0.2)
        time.sleep(0.5)
        with LOCK:
            result["requests"] = list(LOG)
    finally:
        try:
            engine.proc.terminate()
            engine.proc.wait(5)
        except Exception:
            pass
    result["checks"] = check(result["requests"])
    text = json.dumps(result, indent=1)
    if args.out:
        Path(args.out).write_text(text)
        print("wrote", args.out)
    else:
        print(text)
    ok = all(c["order_match"] and not c["value_mismatch"] and not c["forbidden_present"]
             for c in result["checks"].values())
    print("header checks:", "PASS" if ok and result["checks"] else "FAIL")
    for kind, c in result["checks"].items():
        if not c["order_match"]:
            print("  order", kind, "got", c["got_order"], "want", c["want_order"])
        for k, v in c["value_mismatch"].items():
            print("  value", kind, k, v)
        if c["forbidden_present"]:
            print("  forbidden", kind, c["forbidden_present"])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
