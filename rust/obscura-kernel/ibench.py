import os, time, statistics, subprocess, sys
probe = open('/root/fp_probe.js').read()
url = 'data:text/html,<html><body><p>probe</p></body></html>'
bins = {
  'base-plain': ['/root/obscura-base', 'fetch', '--quiet', '--eval', probe, url],
  'patched-plain': ['/root/obscura/target/release/obscura', 'fetch', '--quiet', '--eval', probe, url],
  'base-stealth': ['/root/obscura-base', '--stealth', 'fetch', '--quiet', '--eval', probe, url],
  'patched-stealth': ['/root/obscura/target/release/obscura', '--stealth', 'fetch', '--quiet', '--eval', probe, url],
}
cpu = {k: [] for k in bins}
rss = {k: [] for k in bins}
wall = {k: [] for k in bins}
n = 15
for i in range(n):
    for k, cmd in bins.items():
        t0 = time.time()
        p = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        _, status, ru = os.wait4(p.pid, 0)
        wall[k].append((time.time() - t0) * 1000.0)
        cpu[k].append((ru.ru_utime + ru.ru_stime) * 1000.0)
        rss[k].append(ru.ru_maxrss / 1024.0)
for k in bins:
    print("%-16s cpu_p50=%6.1f ms  cpu_min=%6.1f  wall_p50=%6.1f ms  rss_p50=%5.1f MB  rss_max=%5.1f MB" % (
        k, statistics.median(cpu[k]), min(cpu[k]), statistics.median(wall[k]),
        statistics.median(rss[k]), max(rss[k])))
