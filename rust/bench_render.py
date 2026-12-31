"""Cross-platform render benchmark for FastInk (Linux and Windows).

Implements the standard described in docs/perf-standard.md:
  * 1 warmup request per route (not counted)
  * serial sampling: /render/static 30 samples, /render/dynamic 20 samples
  * concurrent tiers: 4 clients x 12 requests, 8 clients x 16 requests per route
  * per-request status + snapshot content check
  * /stats before/after snapshot (layer counters, RSS, browser launches, context_limit)

Either point at a running service with --base-url, or spawn a built binary on an
ephemeral port (default) so the benchmark never needs a fixed port.
"""

import argparse
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import json
import math
from pathlib import Path
import statistics
import sys
import time
from urllib.error import HTTPError
from urllib.request import ProxyHandler, Request, build_opener

PROJECT = Path(__file__).resolve().parent

ROUTES = {
    "static": {"path": "/render/static", "expect": "Version 1"},
    "dynamic": {"path": "/render/dynamic", "expect": "Rendered by JavaScript"},
}

COUNTER_KEYS = [
    "requests", "l0_cache", "l1_http", "l1_5_js", "l2_cfsolve", "l3_engine",
    "l4_camoufox", "legacy_chromium_requests", "blocked", "failed",
    "revalidated_304", "thin_http_responses", "l4_ratio", "http_hit_rate",
    "browser_share",
]

RSS_KEYS = ["avg_rss_mb", "peak_rss_mb", "peak_rss_with_l4_mb", "l4_peak_rss_mb"]


def default_binary():
    name = "camoufox-replay.exe" if sys.platform == "win32" else "camoufox-replay"
    return PROJECT / "target" / "release" / name


def percentile(sorted_values, pct):
    if not sorted_values:
        return 0.0
    rank = max(1, math.ceil(pct / 100.0 * len(sorted_values)))
    return sorted_values[min(rank, len(sorted_values)) - 1]


def summarize(latencies):
    ordered = sorted(latencies)
    return {
        "samples": len(ordered),
        "p50_ms": round(percentile(ordered, 50), 1),
        "p95_ms": round(percentile(ordered, 95), 1),
        "p99_ms": round(percentile(ordered, 99), 1),
        "min_ms": round(ordered[0], 1) if ordered else 0.0,
        "max_ms": round(ordered[-1], 1) if ordered else 0.0,
        "mean_ms": round(statistics.mean(ordered), 1) if ordered else 0.0,
    }


def request_once(opener, origin, route_name, timeout, no_cache=False):
    route = ROUTES[route_name]
    start = time.perf_counter()
    code = None
    body = b""
    headers = {"Cache-Control": "no-cache", "Pragma": "no-cache"} if no_cache else {}
    try:
        with opener.open(Request(origin + route["path"], headers=headers), timeout=timeout) as response:
            code = response.status
            body = response.read()
    except HTTPError as error:
        with error:
            code = error.code
            body = error.read()
    except Exception as error:  # noqa: BLE001 - network failures count as failed samples
        return code, (time.perf_counter() - start) * 1000.0, False, str(error)
    elapsed = (time.perf_counter() - start) * 1000.0
    ok = False
    try:
        payload = json.loads(body)
        ok = code == 200 and route["expect"] in payload.get("snapshot", "")
    except Exception:  # noqa: BLE001 - non-JSON body is a content-check failure
        ok = False
    return code, elapsed, ok, None


def read_stats(opener, origin, timeout):
    with opener.open(origin + "/stats", timeout=timeout) as response:
        return json.load(response)


def stats_snapshot(stats):
    snapshot = {key: stats.get(key) for key in COUNTER_KEYS}
    snapshot.update({key: stats.get(key) for key in RSS_KEYS})
    browser = stats.get("browser") or {}
    snapshot["browser"] = {
        "engine": browser.get("engine"),
        "launches": browser.get("launches"),
        "context_limit": browser.get("context_limit"),
        "idle_closures": browser.get("idle_closures"),
    }
    return snapshot


@contextmanager
def service(binary, extra_args):
    from subprocess import PIPE, Popen, TimeoutExpired

    process = Popen([str(binary), "--port", "0", *extra_args], stdout=PIPE, text=True)
    try:
        line = process.stdout.readline().strip()
        prefix = "Serving local replay at "
        if not line.startswith(prefix):
            raise AssertionError(f"service failed to start: {line!r}")
        yield line.removeprefix(prefix)
    finally:
        process.terminate()
        try:
            process.wait(timeout=35)
        except TimeoutExpired:
            process.kill()
            process.wait()


def run_serial(opener, origin, route_name, samples, timeout, no_cache=False):
    warm_code, warm_ms, _, warm_error = request_once(opener, origin, route_name, timeout, no_cache=no_cache)
    latencies = []
    codes = []
    passed = 0
    for _ in range(samples):
        code, elapsed, ok, _ = request_once(opener, origin, route_name, timeout, no_cache=no_cache)
        codes.append(code)
        latencies.append(elapsed)
        passed += int(ok)
    result = summarize(latencies)
    result.update({
        "route": ROUTES[route_name]["path"],
        "no_cache": no_cache,
        "warmup_ms": round(warm_ms, 1),
        "warmup_code": warm_code,
        "responses_200": sum(1 for c in codes if c == 200),
        "content_ok": passed,
    })
    if warm_error:
        result["warmup_error"] = warm_error
    return result


def run_parallel(opener, origin, route_name, clients, total, timeout, no_cache=False):
    start = time.perf_counter()
    with ThreadPoolExecutor(max_workers=clients) as pool:
        outcomes = list(pool.map(
            lambda _: request_once(opener, origin, route_name, timeout, no_cache=no_cache),
            range(total),
        ))
    elapsed = time.perf_counter() - start
    latencies = [item[1] for item in outcomes]
    result = summarize(latencies)
    result.update({
        "route": ROUTES[route_name]["path"],
        "no_cache": no_cache,
        "clients": clients,
        "requests": total,
        "rps": round(total / elapsed, 2) if elapsed else 0.0,
        "responses_200": sum(1 for item in outcomes if item[0] == 200),
        "content_ok": sum(1 for item in outcomes if item[2]),
    })
    return result


def parse_parallel(spec):
    tiers = []
    for part in spec.split(","):
        part = part.strip()
        if not part:
            continue
        clients, total = part.split(":")
        tiers.append((int(clients), int(total)))
    return tiers


def markdown(result):
    lines = [
        f"platform: {result['platform']} | engine: {result['engine']} | "
        f"warmup: {result['warmup']} | serial samples: {result['serial_samples']}",
        "",
        "| 路由 | 模式 | 样本数 | p50 | p95 | p99 | min / max | 成功率 | 内容校验 |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- |",
    ]
    for item in result["serial"]:
        mode = "串行(no-cache)" if item.get("no_cache") else "串行"
        lines.append(
            f"| `{item['route']}` | {mode} | {item['samples']} | {item['p50_ms']} ms | "
            f"{item['p95_ms']} ms | {item['p99_ms']} ms | {item['min_ms']} / {item['max_ms']} ms | "
            f"{item['responses_200']}/{item['samples']} 200 | {item['content_ok']}/{item['samples']} |"
        )
    for item in result.get("cached_dynamic", []):
        lines.append(
            f"| `{item['route']}` | 串行(带缓存) | {item['samples']} | {item['p50_ms']} ms | "
            f"{item['p95_ms']} ms | {item['p99_ms']} ms | {item['min_ms']} / {item['max_ms']} ms | "
            f"{item['responses_200']}/{item['samples']} 200 | {item['content_ok']}/{item['samples']} |"
        )
    for item in result["parallel"]:
        mode = "并发 " + str(item['clients']) + ("(no-cache)" if item.get("no_cache") else "")
        lines.append(
            f"| `{item['route']}` | {mode} | {item['requests']} | "
            f"{item['p50_ms']} ms | {item['p95_ms']} ms | {item['p99_ms']} ms | "
            f"{item['min_ms']} / {item['max_ms']} ms | {item['responses_200']}/{item['requests']} 200 | "
            f"{item['content_ok']}/{item['requests']} |"
        )
    stats_after = result["stats_after"]
    delta = result["stats_delta"]
    lines += [
        "",
        f"/stats：requests +{delta.get('requests')}，l0_cache +{delta.get('l0_cache')}，"
        f"l1_http +{delta.get('l1_http')}，l3_engine +{delta.get('l3_engine')}，"
        f"l4_camoufox +{delta.get('l4_camoufox')}，failed +{delta.get('failed')}；"
        f"avg_rss_mb {stats_after.get('avg_rss_mb')}，peak_rss_mb {stats_after.get('peak_rss_mb')}，"
        f"l4_ratio {stats_after.get('l4_ratio')}，browser.launches {stats_after['browser'].get('launches')}，"
        f"context_limit {stats_after['browser'].get('context_limit')}",
    ]
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", nargs="?", default=None,
                        help="built service binary; ignored when --base-url is set")
    parser.add_argument("--base-url", default=None,
                        help="benchmark an already running service, e.g. http://127.0.0.1:8793")
    parser.add_argument("--engine", default="chromium",
                        help="engine passed to the spawned service (default: chromium)")
    parser.add_argument("--service-arg", action="append", default=[],
                        help="extra argument passed to the spawned service; repeatable")
    parser.add_argument("--static-samples", type=int, default=30)
    parser.add_argument("--dynamic-samples", type=int, default=20)
    parser.add_argument("--warmup", type=int, default=1,
                        help="warmup requests per route before serial sampling")
    parser.add_argument("--parallel", default="4:12,8:16",
                        help="concurrency tiers as clients:requests per route (empty disables)")
    parser.add_argument("--routes", default="static,dynamic")
    parser.add_argument("--timeout", type=float, default=120.0)
    parser.add_argument("--json", dest="json_path", default=None,
                        help="write the full JSON result to this path")
    args = parser.parse_args()

    routes = [route.strip() for route in args.routes.split(",") if route.strip()]
    unknown = [route for route in routes if route not in ROUTES]
    if unknown:
        parser.error(f"unknown routes: {', '.join(unknown)}")
    if args.warmup != 1:
        parser.error("the standard fixes warmup at 1 request per route")
    parallel_tiers = parse_parallel(args.parallel) if args.parallel else []

    opener = build_opener(ProxyHandler({}))

    @contextmanager
    def origin_source():
        if args.base_url:
            yield args.base_url.rstrip("/")
            return
        binary = Path(args.binary) if args.binary else default_binary()
        if not binary.is_file():
            raise SystemExit(f"service binary not found: {binary}")
        extra = ["--engine", args.engine, *args.service_arg]
        with service(binary, extra) as origin:
            yield origin

    with origin_source() as origin:
        stats_before = stats_snapshot(read_stats(opener, origin, args.timeout))
        serial = []
        for route in routes:
            samples = args.dynamic_samples if route == "dynamic" else args.static_samples
            serial.append(run_serial(opener, origin, route, samples, args.timeout, no_cache=route == "dynamic"))
        cached_dynamic = []
        if "dynamic" in routes:
            cached_dynamic.append(run_serial(opener, origin, "dynamic", args.dynamic_samples, args.timeout))
        parallel = []
        for clients, total in parallel_tiers:
            for route in routes:
                parallel.append(run_parallel(opener, origin, route, clients, total, args.timeout, no_cache=route == "dynamic"))
        stats_after = stats_snapshot(read_stats(opener, origin, args.timeout))

    delta = {}
    for key in [*COUNTER_KEYS, "browser"]:
        before, after = stats_before.get(key), stats_after.get(key)
        if isinstance(before, dict) and isinstance(after, dict):
            delta[key] = {
                sub: (after[sub] - before[sub]) if isinstance(after.get(sub), (int, float)) else None
                for sub in after
            }
        elif isinstance(before, (int, float)) and isinstance(after, (int, float)):
            delta[key] = round(after - before, 4)

    result = {
        "platform": sys.platform,
        "engine": stats_after["browser"].get("engine") or args.engine,
        "warmup": args.warmup,
        "serial_samples": {"static": args.static_samples, "dynamic": args.dynamic_samples},
        "parallel_tiers": [{"clients": c, "requests": t} for c, t in parallel_tiers],
        "serial": serial,
        "cached_dynamic": cached_dynamic,
        "parallel": parallel,
        "stats_before": stats_before,
        "stats_after": stats_after,
        "stats_delta": delta,
    }

    if args.json_path:
        Path(args.json_path).write_text(json.dumps(result, indent=2, ensure_ascii=False))
    print(markdown(result))
    print(json.dumps(result, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
