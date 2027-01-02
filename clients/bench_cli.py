#!/usr/bin/env python3
"""Time the `fastink render` CLI end to end.

Two numbers, both measured from `subprocess` start to exit:

* cold  — the first invocation of a freshly built binary against a URL the
          service already has in its L0 cache (page cache cold, process cold);
* warm  — the median of N back-to-back invocations of the same command.

A URL the service has never rendered is reported separately: that time is the
engine's, not the CLI's, and it is dominated by the network fetch + render.

    python3 clients/bench_cli.py --fastink clients/rust/target/release/fastink \
        --endpoint http://127.0.0.1:8793 --url https://example.com
"""

import argparse
import shutil
import statistics
import subprocess
import sys
import tempfile
import time


def run(binary: str, endpoint: str, url: str) -> tuple[float, str]:
    started = time.perf_counter()
    process = subprocess.run(
        [binary, "render", url, "--endpoint", endpoint],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    elapsed = time.perf_counter() - started
    if process.returncode != 0:
        raise SystemExit(f"fastink render failed: {process.stderr.strip()}")
    return elapsed, process.stdout


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--fastink", default="clients/rust/target/release/fastink")
    parser.add_argument("--endpoint", default="http://127.0.0.1:8793")
    parser.add_argument("--url", default="https://example.com")
    parser.add_argument("--runs", type=int, default=20)
    parser.add_argument("--fresh-url", default="")
    args = parser.parse_args()

    warm_up = run(args.fastink, args.endpoint, args.url)
    print(f"captured {len(warm_up[1])} chars of markdown for {args.url}")

    cold_binary = tempfile.NamedTemporaryFile(delete=False).name
    shutil.copy2(args.fastink, cold_binary)
    cold, _ = run(cold_binary, args.endpoint, args.url)
    print(f"cold   (fresh binary copy, cached URL): {cold * 1000:.1f} ms")

    samples = []
    for _ in range(args.runs):
        elapsed, _ = run(args.fastink, args.endpoint, args.url)
        samples.append(elapsed)
    samples.sort()
    warm_median = statistics.median(samples)
    p95 = samples[min(len(samples) - 1, int(len(samples) * 0.95))]
    print(
        f"warm   ({args.runs} runs, cached URL): median {warm_median * 1000:.1f} ms, "
        f"p95 {p95 * 1000:.1f} ms, min {samples[0] * 1000:.1f} ms, max {samples[-1] * 1000:.1f} ms"
    )

    if args.fresh_url:
        fresh, _ = run(args.fastink, args.endpoint, args.fresh_url)
        print(f"uncached render of {args.fresh_url}: {fresh * 1000:.1f} ms (engine bound)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
