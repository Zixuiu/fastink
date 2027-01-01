#!/usr/bin/env python3
"""Minimal HTTP front for rust/browser_worker.py (the Rust /render?policy= route is not in main yet).

Exposes:
  GET /render?policy=economy|stealth&url=...&session_id=...
  GET /stats

Each session_id is pinned to one worker process for the life of the pool; a small pool of
workers gives a small set of distinct device identities (one per worker).
"""
from __future__ import annotations

import argparse
import http.server
import json
import os
from pathlib import Path
import queue
import signal
import subprocess
import sys
import threading
import time
import urllib.parse
import uuid

HERE = Path(__file__).resolve().parent
REPO = Path(__file__).resolve().parent.parent
WORKER = REPO / "rust" / "browser_worker.py"


class Worker:
    def __init__(self, index, policy, args):
        self.index = index
        self.policy = policy
        self.args = args
        self.proc = None
        self.pending = {}
        self.lock = threading.Lock()
        self.stats = {}
        self.alive = threading.Event()
        self.session_key = None

    def start(self):
        exe = []
        if self.policy == "stealth":
            exe = ["--camoufox-executable", str(self.args.camoufox_executable)]
        else:
            exe = ["--obscura-executable", str(self.args.obscura_executable)]
        cmd = [
            sys.executable,
            str(WORKER),
            "--fixture-port", "1",
            "--contexts", str(self.args.contexts),
            "--idle-seconds", "600",
            "--rss-mib", "8192",
            "--policy", self.policy,
            *exe,
        ]
        env = dict(os.environ)
        env["PYTHONUNBUFFERED"] = "1"
        env.setdefault("DISPLAY", ":99")
        self.proc = subprocess.Popen(
            cmd, cwd=str(REPO), stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=open(f"/tmp/shim-worker-{self.policy}-{self.index}.log", "ab"), env=env,
            start_new_session=True,
        )
        self.alive.set()
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        for line in self.proc.stdout:
            try:
                message = json.loads(line)
            except Exception:
                continue
            if message.get("stats"):
                self.stats = message["stats"]
            ident = message.get("id")
            if ident is None:
                continue
            with self.lock:
                waiter = self.pending.pop(ident, None)
            if waiter is not None:
                waiter.put(message)
        self.alive.clear()
        with self.lock:
            for waiter in self.pending.values():
                waiter.put({"status": 502, "body": {"error": "worker exited"}})
            self.pending.clear()

    def request(self, body, timeout):
        if self.proc is None or self.proc.poll() is not None:
            self.start()
        ident = uuid.uuid4().hex
        waiter = queue.Queue(maxsize=1)
        with self.lock:
            self.pending[ident] = waiter
        payload = dict(body)
        payload["id"] = ident
        try:
            self.proc.stdin.write((json.dumps(payload, ensure_ascii=False) + "\n").encode())
            self.proc.stdin.flush()
        except Exception as error:  # noqa: BLE001
            return 502, {"error": f"worker write failed: {error}"}
        try:
            message = waiter.get(timeout=timeout)
        except queue.Empty:
            return 504, {"error": "worker timeout"}
        return message.get("status", 502), message.get("body") or {}

    def stop(self):
        if self.proc is not None and self.proc.poll() is None:
            try:
                os.killpg(os.getpgid(self.proc.pid), signal.SIGTERM)
            except Exception:
                self.proc.terminate()
            try:
                self.proc.wait(timeout=10)
            except Exception:
                self.proc.kill()


class Pool:
    def __init__(self, policy, args):
        self.policy = policy
        self.args = args
        self.workers = [Worker(i, policy, args) for i in range(args.pool_size)]
        self.sessions = {}
        self.next_index = 0
        self.lock = threading.Lock()

    def for_session(self, session_id):
        with self.lock:
            worker = self.sessions.get(session_id)
            if worker is None:
                worker = self.workers[self.next_index % len(self.workers)]
                self.next_index += 1
                self.sessions[session_id] = worker
            if worker.session_key != session_id:
                worker.stop()
                worker.session_key = session_id
                worker.stats = {}
                worker.start()
            return worker

    def stats(self):
        out = {"workers": []}
        total = 0
        peak = 0
        for worker in self.workers:
            st = worker.stats or {}
            rss = st.get("process_tree_rss_bytes") or 0
            total += rss
            peak = max(peak, st.get("peak_rss_bytes") or 0)
            out["workers"].append({"index": worker.index, "rss_bytes": rss,
                                   "session": (st.get("session") or {}).get("session_id")})
        out["avg_rss_mb"] = round(total / (1024 * 1024), 1)
        out["peak_rss_mb"] = round(peak / (1024 * 1024), 1)
        out["browser"] = {"engine": self.policy, "context_limit": self.args.contexts}
        return out

    def stop(self):
        for worker in self.workers:
            worker.stop()


def make_handler(pool, policy, timeout):
    class Handler(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, *args):
            pass

        def _send(self, code, payload):
            body = json.dumps(payload, ensure_ascii=False).encode()
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self):
            parts = urllib.parse.urlparse(self.path)
            query = urllib.parse.parse_qs(parts.query)
            if parts.path == "/stats":
                self._send(200, pool.stats())
                return
            if parts.path != "/render":
                self._send(404, {"error": "not found"})
                return
            requested_policy = (query.get("policy") or [policy])[0]
            if requested_policy != policy:
                self._send(400, {"error": f"service runs policy {policy}, request asked for {requested_policy}"})
                return
            url = (query.get("url") or [""])[0]
            if not url:
                self._send(400, {"error": "missing url"})
                return
            session_id = (query.get("session_id") or ["default"])[0]
            settle = int((query.get("settle_ms") or ["0"])[0])
            if settle:
                target = {"kind": "target", "url": url, "main_selector": "body",
                          "actions": [{"wait_ms": settle}]}
            else:
                target = {"kind": "target", "url": url, "main_selector": None}
            body = {"policy": policy, "target": target}
            worker = pool.for_session(session_id)
            status, result = worker.request(body, timeout)
            result = result or {}
            result.setdefault("backend_used", "camoufox" if policy == "stealth" else "obscura_forged")
            result.setdefault("session_id", session_id)
            result["worker"] = worker.index
            self._send(status, result)

    return Handler


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--policy", choices=("economy", "stealth"), required=True)
    parser.add_argument("--port", type=int, default=8793)
    parser.add_argument("--pool-size", type=int, default=1)
    parser.add_argument("--contexts", type=int, default=1)
    parser.add_argument("--timeout", type=float, default=150.0)
    parser.add_argument("--obscura-executable", type=Path)
    parser.add_argument("--camoufox-executable", type=Path)
    parser.add_argument("--warm", action="store_true")
    args = parser.parse_args()
    pool = Pool(args.policy, args)
    if args.warm:
        for worker in pool.workers:
            worker.start()
    handler = make_handler(pool, args.policy, args.timeout)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", args.port), handler)
    server.daemon_threads = True
    print(f"shim policy={args.policy} on http://127.0.0.1:{args.port}", flush=True)
    try:
        server.serve_forever()
    finally:
        pool.stop()


if __name__ == "__main__":
    main()
