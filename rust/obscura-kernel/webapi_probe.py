#!/usr/bin/env python3
"""Run the Web API surface probe against an Obscura binary on a local HTTP page."""
import argparse, http.server, json, os, socket, subprocess, sys, tempfile, threading, urllib.parse, urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default="/opt/obscura/obscura")
    ap.add_argument("--probe", default=str(HERE / "webapi_probe.js"))
    ap.add_argument("--host", default="127.0.0.1")
    ap.add_argument("--stealth", action="store_true")
    ap.add_argument("--wait", default="2")
    args = ap.parse_args()
    js = Path(args.probe).read_text().strip().rstrip(";")
    html = "<!doctype html><html><body><script>window.__r='';try{(" + js + ").then(function(r){window.__r=r;},function(e){window.__r=JSON.stringify({promiseErr:String(e)});});}catch(e){window.__r=JSON.stringify({syncErr:String(e)});}</script></body></html>"
    directory = tempfile.mkdtemp(prefix="webapi-probe-")
    Path(directory, "probe.html").write_text(html)
    class Handler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *a, **kw): super().__init__(*a, directory=directory, **kw)
        def log_message(self, *a): pass
    server = http.server.ThreadingHTTPServer((args.host, 0), Handler)
    port = server.server_address[1]
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = f"http://{args.host}:{port}/probe.html"
    cmd = [args.binary]
    if args.stealth: cmd.append("--stealth")
    cmd += ["--allow-private-network", "fetch", "--quiet", "--wait", args.wait, "--eval", "window.__r", url]
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=90)
    server.shutdown()
    print("RC", proc.returncode)
    out = proc.stdout.strip()
    try:
        data = json.loads(out)
        print(json.dumps(data, indent=2, ensure_ascii=False))
    except Exception:
        print("RAW_OUT:", out[:6000])
        print("STDERR:", proc.stderr[-2000:])

if __name__ == "__main__":
    main()
