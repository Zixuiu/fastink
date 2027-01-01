"""Measure local-sample /stats counters and memory fields from the built binary."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import json
from pathlib import Path
import sys
from tempfile import mkdtemp
import time
from urllib.error import HTTPError
from urllib.request import ProxyHandler, build_opener

PROJECT = Path(__file__).resolve().parent
sys.path.insert(0, str(PROJECT.parent))

from mvp import CONTENT_TYPE, Handler, STATIC, running_server


def get(origin, route):
    opener = build_opener(ProxyHandler({}))
    try:
        response = opener.open(origin + route, timeout=28)
    except HTTPError as error:
        response = error
    with response:
        return response.status, json.load(response)


@contextmanager
def run_service(binary, extra_args, rss_mib=2048):
    from subprocess import PIPE, Popen, TimeoutExpired

    process = Popen(
        [str(binary), "--port", "0", "--cache-ttl-seconds", "1", "--idle-seconds", "2",
         "--rss-mib", str(rss_mib), *extra_args],
        stdout=PIPE,
        text=True,
    )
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


def fixture_stats(binary):
    with run_service(binary, ["--engine", "chromium"]) as origin:
        assert get(origin, "/render/static")[0] == 200
        assert get(origin, "/render/static")[0] == 200
        time.sleep(1.12)
        assert get(origin, "/render/static")[0] == 200
        for name in ("denied", "challenge", "busy"):
            assert get(origin, f"/render/{name}")[0] == 422
        quiet = get(origin, "/stats")[1]
        with ThreadPoolExecutor(max_workers=2) as clients:
            statuses = list(clients.map(
                lambda name: get(origin, f"/render/{name}")[0], ("changed", "dynamic")
            ))
        assert statuses == [200, 200]
        busy = get(origin, "/stats")[1]
        deadline = time.monotonic() + 9
        while time.monotonic() < deadline:
            drained = get(origin, "/stats")[1]
            if drained["browser"]["idle_closures"] == 1 and not drained["browser"]["running"]:
                break
            time.sleep(0.2)
        final = get(origin, "/stats")[1]
    keys = [
        "requests", "l0_cache", "l1_http", "static_extract", "l2_cfsolve",
        "engine_renders", "blocked", "http_hit_rate", "browser_share",
        "revalidated_304", "thin_http_responses", "avg_rss_mb", "peak_rss_mb",
        "peak_rss_with_backend_mb", "backend_peak_rss_mb",
    ]
    return {
        "after_quiet_samples": {key: quiet[key] for key in keys},
        "after_browser_samples": {key: busy[key] for key in keys},
        "after_idle_recycle": {key: final[key] for key in keys},
        "browser_launches": busy["browser"]["launches"],
        "browser_hits": busy["browser_hits"],
        "idle_closures": final["browser"]["idle_closures"],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    default_name = "fastink-engine.exe" if sys.platform == "win32" else "fastink-engine"
    parser.add_argument("binary", nargs="?", default=str(PROJECT / "target/release" / default_name))
    args = parser.parse_args()
    binary = Path(args.binary).resolve()
    report = {
        "source": "local built-in fixtures; not real traffic",
        "platform": sys.platform,
        "fixture_run": fixture_stats(binary),
    }
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
