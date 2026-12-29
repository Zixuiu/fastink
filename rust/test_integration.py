"""Exercise the built binary and the original local replay contract."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import json
from pathlib import Path
import select
from subprocess import PIPE, Popen, TimeoutExpired
import time
from urllib.error import HTTPError
from urllib.request import ProxyHandler, build_opener


PROJECT = Path(__file__).resolve().parent


@contextmanager
def run_service(binary, engine_args):
    with Popen(
        [binary, "--port", "0", "--cache-ttl-seconds", "1", "--idle-seconds", "2",
         "--rss-mib", "2048", *engine_args],
        stdout=PIPE,
        text=True,
    ) as process:
        try:
            ready, _, _ = select.select([process.stdout], [], [], 8)
            if not ready:
                raise AssertionError("The server failed to announce a listener")
            line = process.stdout.readline().strip()
            prefix = "Serving local replay at "
            assert line.startswith(prefix), line
            yield line.removeprefix(prefix)
        finally:
            process.terminate()
            try:
                process.wait(timeout=35)
            except TimeoutExpired:
                process.kill()
                process.wait()
            assert process.returncode == 0, process.returncode


def get(origin, route):
    opener = build_opener(ProxyHandler({}))
    try:
        response = opener.open(origin + route, timeout=28)
    except HTTPError as error:
        response = error
    with response:
        assert response.headers["Cache-Control"] == "no-store"
        return response.status, json.load(response)


def check(binary, executable):
    if executable is None:
        engine, engine_args = "chromium", []
    else:
        engine = "camoufox"
        engine_args = ["--engine", engine, "--camoufox-executable", executable]
    baseline = json.loads((PROJECT.parent / f"baseline.{engine}.json").read_text())
    with run_service(binary, engine_args) as origin:
        assert get(origin, "/api/health")[0] == 200
        assert get(origin, "/fetch")[0] == 404
        assert get(origin, "/render/static?other=1")[0] == 404

        expected = (200, baseline["static"]["output"])
        assert get(origin, "/render/static") == expected
        assert get(origin, "/render/static") == expected
        stats = get(origin, "/stats")[1]
        assert (stats["l0_cache"], stats["l1_http"], stats["browser"]["launches"]) == (1, 1, 0)
        time.sleep(1.12)
        assert get(origin, "/render/static") == expected
        for fixture in ("denied", "challenge", "busy"):
            assert get(origin, f"/render/{fixture}") == (422, {"error": "The fixture denied access"})
        quiet = get(origin, "/stats")[1]
        assert quiet["revalidated_304"] == 1
        assert quiet["blocked"] == 3 and quiet["browser"]["launches"] == 0
        assert quiet["avg_rss_mb"] > 0

        # A changed document and a script-driven one have no valid HTTP baseline.
        with ThreadPoolExecutor(max_workers=2) as clients:
            changed, dynamic = clients.map(lambda name: get(origin, f"/render/{name}"), ("changed", "dynamic"))
        assert changed[0] == 200 and "Version 2" in changed[1]["snapshot"], changed
        assert dynamic[0] == 200 and "Rendered by JavaScript" in dynamic[1]["snapshot"], dynamic
        assert dynamic[1]["refs"]["e1"] == {"role": "button", "name": "Refresh"}
        busy = get(origin, "/stats")[1]
        assert busy["browser_requests"] == 2 and busy["browser_hits"] == 2
        assert busy["browser"]["launches"] == 1 and busy["active_targets"] == 0
        assert busy["l4_camoufox"] == (2 if executable is not None else 0)
        assert busy["legacy_chromium_requests"] == (0 if executable is not None else 2)

        deadline = time.monotonic() + 9
        while time.monotonic() < deadline:
            drained = get(origin, "/stats")[1]
            if drained["browser"]["idle_closures"] == 1 and not drained["browser"]["running"]:
                break
            time.sleep(0.2)
        else:
            raise AssertionError("Browser failed to recycle after idle time")

        print(json.dumps({
            "engine": engine,
            "static_parity": True,
            "cache_hits": quiet["l0_cache"],
            "revalidated_304": quiet["revalidated_304"],
            "quiet_avg_rss_mib": quiet["avg_rss_mb"],
            "quiet_peak_rss_mib": quiet["peak_rss_mb"],
            "browser_launches": busy["browser"]["launches"],
            "browser_share": busy["browser_share"],
            "l4_ratio": busy["l4_ratio"],
            "mixed_peak_rss_mib": drained["peak_rss_mb"],
            "idle_browser_closures": drained["browser"]["idle_closures"],
        }, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--camoufox-executable", type=Path)
    args = parser.parse_args()
    check(str(args.binary.resolve()), None if args.camoufox_executable is None else str(args.camoufox_executable.resolve()))
