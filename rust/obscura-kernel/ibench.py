#!/usr/bin/env python3
"""Interleaved CPU/RSS benchmark: base vs kernel-patched Obscura.

Runs the same fingerprint probe page (fp_probe.js) so canvas, audio, timezone,
fonts, voices and WebGL hooks are exercised. CPU time and max RSS come from
wait4(2); wall time includes page settle.
"""
import argparse
import os
import statistics
import sys
import time
import urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
PROBE = open(os.path.join(HERE, "fp_probe.js"), encoding="utf-8").read()
PAGE = (
    "<html><body><script>window.__fpResult='';(" + PROBE + ")"
    ".then(function(r){window.__fpResult=r;});"
    "</script></body></html>"
)
URL = "data:text/html," + urllib.parse.quote(PAGE)


def run_once(cmd, env):
    t0 = time.time()
    pid = os.fork()
    if pid == 0:
        devnull = os.open(os.devnull, os.O_WRONLY)
        os.dup2(devnull, 1)
        os.dup2(devnull, 2)
        os.execvpe(cmd[0], cmd, env)
    _, status, ru = os.wait4(pid, 0)
    wall = (time.time() - t0) * 1000.0
    cpu = (ru.ru_utime + ru.ru_stime) * 1000.0
    return wall, cpu, ru.ru_maxrss / 1024.0, status


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--base", required=True)
    ap.add_argument("--patched", required=True)
    ap.add_argument("--seeds", default="123")
    ap.add_argument("--n", type=int, default=10)
    ap.add_argument("--webgl", action="store_true", help="export preview WebGL runtime variables")
    ap.add_argument("--runtime", default="/root/work/webgl")
    args = ap.parse_args()

    base_env = dict(os.environ)
    base_env["OBSCURA_FINGERPRINT_SEED"] = args.seeds
    if args.webgl:
        base_env.update(webgl_env(args.runtime))

    def cmd(binary, stealth):
        c = [binary]
        if stealth:
            c.append("--stealth")
        c += ["fetch", "--quiet", "--wait", "1", "--eval", "window.__fpResult", URL]
        return c

    variants = {
        "base-plain": (args.base, False),
        "patched-plain": (args.patched, False),
        "base-stealth": (args.base, True),
        "patched-stealth": (args.patched, True),
    }
    samples = {k: [] for k in variants}
    for _ in range(args.n):
        for name, (binary, stealth) in variants.items():
            samples[name].append(run_once(cmd(binary, stealth), base_env))
    for name, rows in samples.items():
        wall = sorted(r[0] for r in rows)
        cpu = sorted(r[1] for r in rows)
        rss = sorted(r[2] for r in rows)
        print("%-16s cpu_p50=%6.1f ms  cpu_min=%6.1f  wall_p50=%6.1f ms  rss_p50=%5.1f MB  rss_max=%5.1f MB" % (
            name, statistics.median(cpu), cpu[0], statistics.median(wall),
            statistics.median(rss), rss[-1]))


def webgl_env(runtime):
    return {
        "OBSCURA_WEBGL_ENABLE": "1",
        "OBSCURA_WEBGL_HELPER": os.path.join(runtime, "obscura-webgl-helper"),
        "OBSCURA_WEBGL_RUNTIME_DIR": os.path.join(runtime, "runtime"),
    }


if __name__ == "__main__":
    sys.exit(main())
