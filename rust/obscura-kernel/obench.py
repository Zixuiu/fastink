#!/usr/bin/env python3
import subprocess, time, sys, statistics, resource
cmd = sys.argv[1:]
n = 15
ts = []
for _ in range(n):
    t0 = time.time()
    subprocess.run(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    ts.append((time.time() - t0) * 1000.0)
ts.sort()
rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / 1024.0
print("n=%d p50=%.1fms min=%.1f p95=%.1f max=%.1f maxrss=%.1fMB" % (
    n, statistics.median(ts), ts[0], ts[int(0.95 * (n - 1))], ts[-1], rss))
