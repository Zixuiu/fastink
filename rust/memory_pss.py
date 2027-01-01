#!/usr/bin/env python3
"""Memory gate: 10 profiles x 10 pages, 95th percentile PSS per engine instance.

One run = one fresh fastink-engine process (so one fresh session identity and
profile), one render through `/render?url=<target>&policy=<policy>`. The
service's process tree PSS (fastink-engine worker + its engine process) is
sampled every 50 ms with `/proc/<pid>/smaps_rollup` (or `smem -P fastink-engine`
when installed) and the report lists the steady value after each render, the
peak during each render, and the 95th percentile of the ten instances.

Example:
  python3 rust/memory_pss.py --binary rust/target/release/fastink-engine \
    --obscura-executable /opt/obscura/obscura \
    --pages https://example.com/,https://example.org/ --profiles 10
"""
from __future__ import annotations

import argparse
import http.server
import json
import math
import os
import socket
import subprocess
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.parse
import urllib.request
import functools
from pathlib import Path


def free_port() -> int:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def descendants(pid: int) -> list[int]:
    found = [pid]
    index = 0
    while index < len(found):
        try:
            out = subprocess.run(["pgrep", "-P", str(found[index])], capture_output=True, text=True).stdout.split()
        except OSError:
            out = []
        found.extend(int(child) for child in out)
        index += 1
    return found


def tree_pss_mib(pid: int) -> float:
    total = 0.0
    for entry in descendants(pid):
        try:
            with open(f"/proc/{entry}/smaps_rollup") as handle:
                for line in handle:
                    if line.startswith("Pss:"):
                        total += int(line.split()[1]) / 1024.0
                        break
        except OSError:
            continue
    return round(total, 1)


class Sampler(threading.Thread):
    def __init__(self, pid: int):
        super().__init__(daemon=True)
        self.pid = pid
        self.peak = 0.0
        self.stop_flag = False

    def run(self) -> None:
        while not self.stop_flag:
            pss = tree_pss_mib(self.pid)
            if pss > self.peak:
                self.peak = pss
            time.sleep(0.05)


def percentile(values: list[float], fraction: float) -> float:
    if not values:
        return 0.0
    ordered = sorted(values)
    index = min(len(ordered) - 1, max(0, math.ceil(fraction * len(ordered)) - 1))
    return round(ordered[index], 1)


def write_targets(pages: list[str], path: Path) -> dict[str, str]:
    targets = {}
    names = {}
    for index, url in enumerate(pages):
        name = f"p{index}"
        targets[name] = {"url": url, "main_selector": "body"}
        names[name] = url
    path.write_text(json.dumps(targets))
    return names


def serve_fixture(directory: Path, port: int) -> http.server.ThreadingHTTPServer:
    handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(directory))
    handler.log_message = lambda *a, **k: None
    server = http.server.ThreadingHTTPServer(("127.0.0.1", port), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def one_run(args, name: str, targets_path: Path | None, fixture_port: int | None) -> dict:
    port = free_port()
    command = [
        args.binary,
        "--port", str(port),
        "--policy", args.policy,
        "--obscura-workers", str(args.workers),
        "--no-prewarm",
    ]
    if targets_path is not None:
        command += ["--targets", str(targets_path)]
    if args.obscura_executable:
        command += ["--obscura-executable", args.obscura_executable]
    if args.engine_stealth:
        command += ["--obscura-stealth"]
    log = open(args.log_file, "a") if args.log_file else subprocess.DEVNULL
    process = subprocess.Popen(command, stdout=log, stderr=log)
    sampler = Sampler(process.pid)
    try:
        deadline = time.time() + args.startup_timeout
        base = f"http://127.0.0.1:{port}"
        while time.time() < deadline:
            try:
                with urllib.request.urlopen(base + "/api/health", timeout=1) as response:
                    if response.status == 200:
                        break
            except OSError:
                time.sleep(0.05)
        else:
            raise RuntimeError("service did not become healthy")
        sampler.start()
        url = base + "/render?" + urllib.parse.urlencode({"url": name, "policy": args.policy})
        start = time.time()
        with urllib.request.urlopen(url, timeout=args.timeout) as response:
            body = json.loads(response.read().decode())
        elapsed_ms = round((time.time() - start) * 1000, 1)
        time.sleep(args.settle)
        steady = tree_pss_mib(process.pid)
        sampler.stop_flag = True
        sampler.join(timeout=2)
        return {
            "target": name,
            "status": response.status,
            "ms": elapsed_ms,
            "backend_used": body.get("backend_used"),
            "challenge_detected": body.get("challenge_detected"),
            "session_id": body.get("session_id"),
            "steady_pss_mib": steady,
            "peak_pss_mib": round(sampler.peak, 1),
        }
    finally:
        sampler.stop_flag = True
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=5)
        if args.log_file:
            log.close()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--binary", default=str(Path(__file__).resolve().parent / "target" / "release" / "fastink-engine"))
    parser.add_argument("--obscura-executable")
    parser.add_argument("--policy", choices=["economy", "stealth"], default="economy")
    parser.add_argument("--workers", type=int, default=1)
    parser.add_argument("--engine-stealth", action="store_true")
    parser.add_argument("--profiles", type=int, default=10, help="one fresh session/profile per run")
    parser.add_argument("--pages", default="", help="comma separated URLs or fixture names; defaults to the local fixtures")
    parser.add_argument("--timeout", type=float, default=90.0)
    parser.add_argument("--startup-timeout", type=float, default=20.0)
    parser.add_argument("--settle", type=float, default=1.0)
    parser.add_argument("--log-file")
    parser.add_argument("--out")
    args = parser.parse_args()

    pages = [page.strip() for page in args.pages.split(",") if page.strip()]
    names = [f"p{index}" for index in range(len(pages))]
    targets_path = Path(tempfile.mkdtemp(prefix="memory-pss-")) / "targets.json"
    if pages:
        write_targets(pages, targets_path)
    else:
        names = ["static"]

    results = []
    for index in range(args.profiles):
        name = names[index % len(names)]
        result = one_run(args, name, targets_path if pages else None, None)
        results.append(result)
        print(f"profile {index + 1}/{args.profiles}: {result}", flush=True)

    steady = [row["steady_pss_mib"] for row in results]
    peak = [row["peak_pss_mib"] for row in results]
    report = {
        "policy": args.policy,
        "profiles": len(results),
        "pages": pages,
        "steady_pss_mib": steady,
        "peak_pss_mib": peak,
        "steady_p95_mib": percentile(steady, 0.95),
        "peak_p95_mib": percentile(peak, 0.95),
        "steady_max_mib": max(steady) if steady else None,
        "peak_max_mib": max(peak) if peak else None,
        "runs": results,
    }
    text = json.dumps(report, ensure_ascii=False, indent=2)
    if args.out:
        Path(args.out).write_text(text)
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
