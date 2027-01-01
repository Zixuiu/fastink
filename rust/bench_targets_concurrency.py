#!/usr/bin/env python3
"""Distinct-URL concurrency sweep for the L3 browser path.

`/render/dynamic` is a single URL, so concurrent requests for it all share one
L0 cache key and are serialized by the single-flight gate (by design). This
script registers N distinct targets pointing at a local fixture site, so every
concurrent request has its own cache key and the browser slots decide the
parallelism.

Example:
  python3 -B bench_targets_concurrency.py ./target/release/camoufox-replay \
    --obscura-executable /path/to/obscura --contexts 1,4 \
    --concurrency 1,2,4,8 --kind sleep
"""
from __future__ import annotations

import argparse
import http.server
import json
import socketserver
import subprocess
import sys
import tempfile
import threading
import time
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

PAGE_KINDS = {
    "sleep": "fetch('/slow?ms=300').then(r=>r.text()).then(()=>{window.__done=1;});",
    "cpu": "const t=performance.now(); while(performance.now()-t<300){};",
}


class FixtureHandler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        parsed = urllib.parse.urlparse(self.path)
        query = urllib.parse.parse_qs(parsed.query)
        if parsed.path == "/slow":
            ms = int(query.get("ms", ["300"])[0])
            time.sleep(ms / 1000.0)
            body = b"window.__slow_done=1;"
            ctype = "application/javascript"
        elif parsed.path == "/page":
            kind = query.get("kind", ["sleep"])[0]
            js = PAGE_KINDS.get(kind, PAGE_KINDS["sleep"])
            body = (
                "<html><body><main><h1>page</h1><p>hello</p></main>"
                f"<script>{js}</script></body></html>"
            ).encode()
            ctype = "text/html"
        else:
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


class Server(socketserver.ThreadingTCPServer):
    allow_reuse_address = True
    daemon_threads = True


def start_service(binary, args, targets_path):
    cmd = [
        str(binary), "--port", "0", "--engine", "obscura",
        "--worker", "rust", "--targets", str(targets_path),
        "--l3-contexts", str(args.contexts),
    ]
    if args.obscura_executable:
        cmd += ["--obscura-executable", args.obscura_executable]
    if args.obscura_stealth:
        cmd += ["--obscura-stealth"]
    if args.spoof:
        cmd += ["--spoof", args.spoof]
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, text=True)
    line = proc.stdout.readline().strip()
    prefix = "Serving local replay at "
    if not line.startswith(prefix):
        proc.kill()
        raise SystemExit(f"service failed to start: {line!r}")
    return proc, line.removeprefix(prefix).strip()


def request(opener, url, timeout):
    req = urllib.request.Request(url, headers={"Cache-Control": "no-cache"})
    start = time.perf_counter()
    with opener.open(req, timeout=timeout) as response:
        body = response.read()
        status = response.status
    return status, (time.perf_counter() - start) * 1000.0, len(body)


def percentile(values, p):
    ordered = sorted(values)
    rank = max(1, -(-p * len(ordered) // 100))
    return ordered[rank - 1]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("binary")
    ap.add_argument("--obscura-executable", default=None)
    ap.add_argument("--obscura-stealth", action="store_true")
    ap.add_argument("--spoof", default=None)
    ap.add_argument("--contexts", type=int, default=4)
    ap.add_argument("--concurrency", default="1,2,4,8")
    ap.add_argument("--kind", choices=sorted(PAGE_KINDS), default="sleep")
    ap.add_argument("--rounds", type=int, default=2)
    ap.add_argument("--timeout", type=float, default=60.0)
    ap.add_argument("--json", default=None)
    args = ap.parse_args()

    httpd = Server(("127.0.0.1", 0), FixtureHandler)
    port = httpd.server_address[1]
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    temp = Path(tempfile.mkdtemp(prefix="fastink-targets-"))
    targets = {
        f"t{i}": {
            "url": f"http://127.0.0.1:{port}/page?kind={args.kind}&i={i}",
            "main_selector": "h1",
        }
        for i in range(1, 33)
    }
    targets_path = temp / "targets.json"
    targets_path.write_text(json.dumps(targets))

    proc, origin = start_service(args.binary, args, targets_path)
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    rows = []
    try:
        request(opener, f"{origin}/render/t1", args.timeout)  # warmup
        for clients in [int(v) for v in args.concurrency.split(",")]:
            latencies, walls, ok = [], [], 0
            for _ in range(args.rounds):
                start = time.perf_counter()
                with ThreadPoolExecutor(max_workers=clients) as pool:
                    outcomes = list(pool.map(
                        lambda i: request(opener, f"{origin}/render/t{i + 1}", args.timeout),
                        range(clients),
                    ))
                walls.append((time.perf_counter() - start) * 1000.0)
                latencies += [item[1] for item in outcomes]
                ok += sum(1 for item in outcomes if item[0] == 200)
            rows.append({
                "clients": clients,
                "p50": round(percentile(latencies, 50), 1),
                "p95": round(percentile(latencies, 95), 1),
                "wall": round(sum(walls) / len(walls), 1),
                "ok": ok,
                "total": len(latencies),
            })
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=30)
        except subprocess.TimeoutExpired:
            proc.kill()
        httpd.shutdown()

    print(f"# l3-contexts={args.contexts} kind={args.kind}")
    print("| 客户端数 | p50 | p95 | 平均墙钟 | 成功 |")
    print("| --- | --- | --- | --- | --- |")
    for row in rows:
        print(f"| {row['clients']} | {row['p50']} ms | {row['p95']} ms | "
              f"{row['wall']} ms | {row['ok']}/{row['total']} |")
    if args.json:
        Path(args.json).write_text(json.dumps(rows, indent=2))


if __name__ == "__main__":
    main()
