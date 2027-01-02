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
        for name in ("denied", "busy"):
            assert get(origin, f"/render/{name}")[0] == 422
        assert get(origin, "/render/challenge")[0] == 409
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
        "requests", "l0_cache", "l1_http", "l1_5_js", "l2_cfsolve", "l3_engine",
        "l4_camoufox", "legacy_chromium_requests", "l4_ratio", "blocked",
        "http_hit_rate", "browser_share", "revalidated_304",
        "thin_http_responses", "avg_rss_mb", "peak_rss_mb",
        "peak_rss_with_l4_mb", "l4_peak_rss_mb",
    ]
    return {
        "after_quiet_samples": {key: quiet[key] for key in keys},
        "after_browser_samples": {key: busy[key] for key in keys},
        "after_idle_recycle": {key: final[key] for key in keys},
        "browser_launches": busy["browser"]["launches"],
        "browser_hits": busy["browser_hits"],
        "idle_closures": final["browser"]["idle_closures"],
    }


def l4_route_stats(binary):
    class Site(Handler):
        def do_GET(self):
            self.reply(200, CONTENT_TYPE, STATIC)

    directory = Path(mkdtemp(prefix="fastink-stats-"))
    try:
        worker = directory / "fallback_worker.py"
        worker.write_text(
            """import json
import sys

camoufox = "--camoufox-executable" in sys.argv
for line in sys.stdin:
    job = json.loads(line)
    denied = job["target"]["url"].endswith("/deny")
    status = 200 if camoufox else (422 if denied else 502)
    body = {"snapshot": "L4 result", "refs": {}} if status == 200 else {"error": "Fixture error"}
    print(json.dumps({"id": job["id"], "status": status, "body": body}), flush=True)
"""
        )
        with running_server(0, Site) as port:
            targets = directory / "targets.json"
            targets.write_text(json.dumps({
                "fallback": {"url": f"http://127.0.0.1:{port}/fallback"},
                "denial": {"url": f"http://127.0.0.1:{port}/deny"},
            }))
            args = ["--camoufox-executable", str(worker), "--enable-l4", "--worker-script", str(worker),
                    "--targets", str(targets)]
            with run_service(binary, args) as origin:
                assert get(origin, "/render/fallback") == (200, {"snapshot": "L4 result", "refs": {}})
                assert get(origin, "/render/denial")[0] == 422
                stats = get(origin, "/stats")[1]
    finally:
        for item in directory.iterdir():
            item.unlink(missing_ok=True)
        directory.rmdir()
    return {
        "requests": stats["requests"],
        "l3_engine": stats["l3_engine"],
        "l4_camoufox": stats["l4_camoufox"],
        "l4_ratio": stats["l4_ratio"],
        "avg_rss_mb": stats["avg_rss_mb"],
        "peak_rss_mb": stats["peak_rss_mb"],
        "l4_peak_rss_mb": stats["l4_peak_rss_mb"],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    default_name = "fastink-engine.exe" if sys.platform == "win32" else "fastink-engine"
    parser.add_argument("binary", nargs="?", default=str(PROJECT / "target/release" / default_name))
    args = parser.parse_args()
    binary = Path(args.binary).resolve()
    report = {
        "source": "local built-in fixtures with a mock L4 worker; not real traffic",
        "platform": sys.platform,
        "fixture_run": fixture_stats(binary),
        "l4_fallback_run": l4_route_stats(binary),
    }
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
