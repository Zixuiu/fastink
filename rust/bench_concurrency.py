#!/usr/bin/env python3
"""Concurrency sweep for /render/dynamic (no-cache) and /render/static.

Runs `bench_render.py` once per `--l3-contexts` value against a locally spawned
service, then prints a single markdown table (serial + parallel tiers) and
optionally writes the raw JSON per config.

Example:
  python3 -B bench_concurrency.py ./target/release/camoufox-replay \
    --engine obscura --obscura-executable /path/to/obscura \
    --contexts 1,2,4,8 --tiers 2:16,4:16,8:16 --out /tmp/conc
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path


def run_one(args, contexts):
    out = Path(args.out) / f"ctx{contexts}.json" if args.out else None
    cmd = [
        sys.executable, "-B", str(Path(__file__).with_name("bench_render.py")),
        args.binary,
        "--engine", args.engine,
        "--routes", args.routes,
        "--dynamic-samples", str(args.dynamic_samples),
        "--static-samples", str(args.static_samples),
        "--parallel", args.tiers,
        "--timeout", str(args.timeout),
        "--service-arg=--l3-contexts", f"--service-arg={contexts}",
    ]
    for extra in args.service_arg:
        cmd.append(f"--service-arg={extra}")
    if args.obscura_executable:
        cmd += ["--service-arg=--obscura-executable", f"--service-arg={args.obscura_executable}"]
    if out:
        out.parent.mkdir(parents=True, exist_ok=True)
        cmd += ["--json", str(out)]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        sys.stderr.write(proc.stdout[-2000:] + proc.stderr[-2000:])
        raise SystemExit(f"bench_render failed for --l3-contexts {contexts}")
    if out:
        return json.loads(out.read_text())
    raise SystemExit("--out is required to collect results")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("binary")
    ap.add_argument("--engine", default="obscura")
    ap.add_argument("--obscura-executable", default=None)
    ap.add_argument("--routes", default="static,dynamic")
    ap.add_argument("--contexts", default="1,4")
    ap.add_argument("--tiers", default="2:16,4:16,8:16")
    ap.add_argument("--serial-samples", type=int, default=20)
    ap.add_argument("--dynamic-samples", type=int, default=20)
    ap.add_argument("--static-samples", type=int, default=30)
    ap.add_argument("--timeout", type=float, default=120.0)
    ap.add_argument("--service-arg", action="append", default=[])
    ap.add_argument("--out", default="/tmp/bench-concurrency")
    args = ap.parse_args()

    results = {}
    for value in [int(v) for v in args.contexts.split(",")]:
        results[value] = run_one(args, value)

    lines = [
        "| l3-contexts | 路由 | 模式 | 样本 | p50 | p95 | p99 | rps | context_limit |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- |",
    ]
    for value, result in results.items():
        limit = result.get("stats_after", {}).get("browser", {}).get("context_limit")
        for item in result["serial"]:
            mode = "串行(no-cache)" if item.get("no_cache") else "串行"
            lines.append(
                f"| {value} | `{item['route']}` | {mode} | {item['samples']} | "
                f"{item['p50_ms']} ms | {item['p95_ms']} ms | {item['p99_ms']} ms | – | {limit} |"
            )
        for item in result.get("cached_dynamic", []):
            lines.append(
                f"| {value} | `{item['route']}` | 串行(带缓存) | {item['samples']} | "
                f"{item['p50_ms']} ms | {item['p95_ms']} ms | {item['p99_ms']} ms | – | {limit} |"
            )
        for item in result["parallel"]:
            suffix = "(no-cache)" if item.get("no_cache") else ""
            lines.append(
                f"| {value} | `{item['route']}` | 并发 {item['clients']}{suffix} | {item['samples']} | "
                f"{item['p50_ms']} ms | {item['p95_ms']} ms | {item['p99_ms']} ms | "
                f"{item['rps']} | {limit} |"
            )
    print("\n".join(lines))


if __name__ == "__main__":
    main()
