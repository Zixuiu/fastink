"""Exercise the built binary and the original local replay contract."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from hashlib import sha256
import json
from pathlib import Path
import select
from subprocess import PIPE, Popen, TimeoutExpired, run
import sys
from tempfile import TemporaryDirectory
import time
from urllib.error import HTTPError
from urllib.request import ProxyHandler, build_opener


PROJECT = Path(__file__).resolve().parent
sys.path.insert(0, str(PROJECT.parent))

from mvp import CONTENT_TYPE, DYNAMIC, STATIC, Handler, running_server


@contextmanager
def run_service(binary, engine_args, *, rss_mib=2048, prewarm=False):
    extra = [] if prewarm else ["--no-prewarm"]
    with Popen(
        [binary, "--port", "0", "--cache-ttl-seconds", "1", "--idle-seconds", "2",
         "--rss-mib", str(rss_mib), *extra, *engine_args],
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


def check(binary, engine, engine_args):
    baseline_engine = "camoufox" if engine == "camoufox" else "chromium"
    baseline = json.loads((PROJECT.parent / f"baseline.{baseline_engine}.json").read_text())
    main_limit = 2048 if engine == "chromium" else 256
    with run_service(binary, engine_args, rss_mib=main_limit) as origin:
        assert get(origin, "/api/health")[0] == 200
        assert get(origin, "/fetch")[0] == 404
        assert get(origin, "/render/static?other=1")[0] == 404

        expected = (200, baseline["static"]["output"])
        assert get(origin, "/render/static") == expected
        assert get(origin, "/render/static") == expected
        stats = get(origin, "/stats")[1]
        assert (stats["l0_cache"], stats["l1_http"], stats["browser"]["launches"]) == (1, 1, 0)
        assert stats["browser"]["engine"] == engine
        time.sleep(1.12)
        assert get(origin, "/render/static") == expected
        for fixture in ("denied", "busy"):
            assert get(origin, f"/render/{fixture}") == (422, {"error": "The fixture denied access"})
        assert get(origin, "/render/challenge") == (
            409,
            {"error": "CHALLENGE_DETECTED", "challenge_detected": True},
        )
        quiet = get(origin, "/stats")[1]
        assert quiet["revalidated_304"] == 1
        assert quiet["blocked"] == 3 and quiet["browser"]["launches"] == 0
        assert quiet["avg_rss_mb"] > 0
        assert quiet["peak_rss_with_l4_mb"] == quiet["peak_rss_mb"]
        assert quiet["l4_peak_rss_mb"] == 0

        # A changed document and a script-driven one have no valid HTTP baseline.
        with ThreadPoolExecutor(max_workers=2) as clients:
            changed, dynamic = clients.map(lambda name: get(origin, f"/render/{name}"), ("changed", "dynamic"))
        assert changed[0] == 200 and "Version 2" in changed[1]["snapshot"], changed
        assert dynamic[0] == 200 and "Rendered by JavaScript" in dynamic[1]["snapshot"], dynamic
        assert dynamic[1]["refs"]["e1"] == {"role": "button", "name": "Refresh"}
        busy = get(origin, "/stats")[1]
        assert busy["browser_requests"] == 2 and busy["browser_hits"] == 2
        assert busy["browser"]["launches"] == 1 and busy["active_targets"] == 0
        assert busy["browser"]["rss_closures"] == 0
        assert busy["l3_engine"] == (2 if engine == "obscura" else 0)
        assert busy["l4_camoufox"] == (2 if engine == "camoufox" else 0)
        assert busy["legacy_chromium_requests"] == (2 if engine == "chromium" else 0)

        deadline = time.monotonic() + 9
        while time.monotonic() < deadline:
            drained = get(origin, "/stats")[1]
            if drained["browser"]["idle_closures"] == 1 and not drained["browser"]["running"]:
                break
            time.sleep(0.2)
        else:
            raise AssertionError("Browser failed to recycle after idle time")
        if engine != "camoufox":
            assert drained["peak_rss_with_l4_mb"] == drained["peak_rss_mb"]
            assert drained["l4_peak_rss_mb"] == 0
        else:
            assert drained["peak_rss_mb"] < 150, drained
            assert drained["l4_peak_rss_mb"] > main_limit, drained
            assert drained["peak_rss_with_l4_mb"] > drained["l4_peak_rss_mb"], drained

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
            "main_peak_rss_mib": drained["peak_rss_mb"],
            "combined_peak_rss_mib": drained["peak_rss_with_l4_mb"],
            "l4_peak_rss_mib": drained["l4_peak_rss_mb"],
            "idle_browser_closures": drained["browser"]["idle_closures"],
        }, indent=2))


def check_prewarm(binary, engine, engine_args):
    with run_service(binary, engine_args, prewarm=True) as origin:
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            stats = get(origin, "/stats")[1]
            if stats["browser"]["launches"] == 1 and stats["browser"]["running"]:
                break
            time.sleep(0.1)
        else:
            raise AssertionError("Startup prewarm did not launch the browser in time")
        status, rendered = get(origin, "/render/dynamic")
        assert status == 200 and "Rendered by JavaScript" in rendered["snapshot"], rendered
        stats = get(origin, "/stats")[1]
        assert stats["browser"]["launches"] == 1, stats
        assert stats["l3_engine"] == (1 if engine == "obscura" else 0), stats
        print("Startup prewarm prepared an idle browser before the first render.")


def check_targets(binary, engine_args):
    unwanted_visits = []
    approved_html = STATIC.replace(b"</main>", b"<script>/* ignore */</script></main>")

    class Site(Handler):
        def do_GET(self):
            if self.path == "/approved":
                self.reply(200, CONTENT_TYPE, approved_html)
            elif self.path == "/decorated":
                self.reply(200, CONTENT_TYPE, STATIC + b"<!-- Decorations changed. -->")
            elif self.path == "/edited":
                self.reply(200, CONTENT_TYPE, STATIC.replace(b"Version 1", b"Version 2"))
            elif self.path == "/dynamic":
                script = ('<script src="/redirect"></script><img src="/unwanted">'
                          f'<script src="http://127.0.0.1:{other_port}/unwanted"></script>')
                self.reply(200, CONTENT_TYPE, DYNAMIC.replace(b"</html>", script.encode() + b"</html>"))
            elif self.path == "/shell":
                self.reply(200, CONTENT_TYPE, b"<!doctype html><html><body></body></html>")
            elif self.path == "/redirect":
                self.send_response(302)
                self.send_header("Location", "/unwanted")
                self.end_headers()
            elif self.path == "/blocked":
                self.send_response(200)
                self.send_header("cf-mitigated", "challenge")
                self.end_headers()
            else:
                unwanted_visits.append(1)
                self.reply(404, CONTENT_TYPE, b"")

    with running_server(0, Site) as other_port, running_server(0, Site) as port, TemporaryDirectory() as directory:
        path = Path(directory) / "targets.json"
        url = f"http://127.0.0.1:{port}"
        baseline = json.loads((PROJECT.parent / "baseline.chromium.json").read_text())["static"]
        baseline["sha256"] = sha256(approved_html).hexdigest()
        baseline["main_sha256"] = sha256(b"Release notesVersion 1 is ready. Details").hexdigest()
        transform = f"() => ({json.dumps(baseline['output'])})"
        bad_output = {**baseline["output"], "refs": {}}
        path.write_text(json.dumps({
            "approved": {"url": url + "/approved", "approved": baseline},
            "transform": {"url": url + "/decorated", "approved": baseline, "transform": transform},
            "record-transform": {"url": url + "/approved", "approved": baseline, "transform": transform},
            "bad-transform": {"url": url + "/decorated", "approved": baseline,
                              "transform": f"() => ({json.dumps(bad_output)})"},
            "stale-main": {"url": url + "/edited", "approved": baseline, "transform": transform},
            "browser": {"url": url + "/dynamic", "transform": "() => null"},
            "shell": {"url": url + "/shell"},
            "blocked": {"url": url + "/blocked", "transform": transform},
        }))
        args = [*engine_args, "--targets", str(path)]
        with run_service(binary, args) as origin:
            assert get(origin, "/render/approved") == (200, baseline["output"])
            assert get(origin, "/render/transform") == (200, baseline["output"])
            assert get(origin, "/render/blocked")[0] == 422
            stats = get(origin, "/stats")[1]
            assert (stats["l1_http"], stats["l1_5_js"], stats["blocked"]) == (1, 1, 1), stats
            assert stats["browser"]["launches"] == 0
            status, rendered = get(origin, "/render/browser")
            assert status == 200 and "Rendered by JavaScript" in rendered["snapshot"], rendered
            assert set(rendered) == {"snapshot", "refs"}
            stats = get(origin, "/stats")[1]
            assert stats["l3_engine"] == 1 and stats["l4_camoufox"] == 0, stats
            assert 1 <= stats["l3_browser"]["context_limit"] <= 4
            assert get(origin, "/render/shell")[0] == 502
            stats = get(origin, "/stats")[1]
            assert (stats["l3_engine"], stats["browser_hits"]) == (2, 1)
            assert get(origin, "/render/bad-transform") == (200, baseline["output"])
            status, edited = get(origin, "/render/stale-main")
            assert status == 200 and "Version 2" in edited["snapshot"], edited
            stats = get(origin, "/stats")[1]
            assert (stats["l1_5_js"], stats["l3_engine"], stats["browser_hits"]) == (1, 4, 3), stats

        for name, expected_fields, transform_fields in (
            ("approved", [], None),
            ("record-transform", [], []),
            ("bad-transform", ["approved_sha256", "transform_output"], ["refs"]),
            ("browser", ["main_region"], ["no_candidate"]),
            ("blocked", ["access_denied"], None),
        ):
            result = run([binary, *args, "record", "--target", name], capture_output=True, text=True, timeout=40)
            report = json.loads(result.stdout)
            assert report["matched"] == (not expected_fields), report
            assert report["different_fields"] == expected_fields, report
            assert report.get("transform", {}).get("different_fields") == transform_fields, report
            assert result.returncode == bool(expected_fields), result.returncode
            assert url not in result.stdout and "Version 1" not in result.stdout
            if name == "approved":
                assert report["http_main_sha256"] == report["browser_main_sha256"]
            if "l3" in report:
                assert report["l3"]["matched"], report
        assert not unwanted_visits
        print("Configured targets passed L1, L1.5, L3, redirect and recording checks.")


def check_l4_route(binary, executable):
    class Site(Handler):
        def do_GET(self):
            self.reply(200, CONTENT_TYPE, STATIC)

    with running_server(0, Site) as port, TemporaryDirectory() as directory:
        path = Path(directory) / "targets.json"
        worker = Path(directory) / "fallback_worker.py"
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
        path.write_text(json.dumps({
            "fallback": {"url": f"http://127.0.0.1:{port}/fallback"},
            "denial": {"url": f"http://127.0.0.1:{port}/deny"},
        }))
        disabled = ["--camoufox-executable", executable, "--worker-script", str(worker), "--targets", str(path)]
        with run_service(binary, disabled) as origin:
            stats = get(origin, "/stats")[1]
            assert stats["l4_browser"] is None, stats
            assert stats["l4_camoufox"] == 0, stats
        args = [*disabled, "--enable-l4"]
        with run_service(binary, args) as origin:
            before = get(origin, "/stats")[1]
            assert before["browser"]["engine"] in ("obscura", "chromium"), before
            assert before["l4_browser"]["engine"] == "camoufox", before
            assert before["l4_browser"]["launches"] == 0, before
            assert get(origin, "/render/fallback") == (200, {"snapshot": "L4 result", "refs": {}})
            assert get(origin, "/render/denial")[0] == 422
            stats = get(origin, "/stats")[1]
            assert (stats["l3_engine"], stats["l4_camoufox"], stats["l4_ratio"]) == (2, 1, 0.5)
            assert 1 <= stats["l4_browser"]["context_limit"] <= 2
            assert 1 <= stats["l3_browser"]["context_limit"] <= 4

        rejected = run([binary, *args, "--l4-cgroup-root", directory],
                       capture_output=True, text=True, timeout=8)
        assert rejected.returncode != 0 and "must be on cgroup v2" in rejected.stderr
        rejected_main = run([binary, "--engine", "chromium", "--main-cgroup", directory],
                            capture_output=True, text=True, timeout=8)
        assert rejected_main.returncode != 0 and "must be on cgroup v2" in rejected_main.stderr
        print("L4 fallback, terminal browser denials and invalid cgroup checks passed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    engines = parser.add_mutually_exclusive_group()
    engines.add_argument("--camoufox-executable", type=Path)
    engines.add_argument("--obscura-executable", type=Path)
    args = parser.parse_args()
    binary = str(args.binary.resolve())
    if args.camoufox_executable is not None:
        executable = str(args.camoufox_executable.resolve())
        check(binary, "camoufox", ["--engine", "camoufox", "--camoufox-executable", executable])
        check_prewarm(binary, "camoufox", ["--engine", "camoufox", "--camoufox-executable", executable])
        check_l4_route(binary, executable)
    elif args.obscura_executable is not None:
        engine_args = ["--engine-executable", str(args.obscura_executable.resolve())]
        check(binary, "obscura", engine_args)
        check_prewarm(binary, "obscura", engine_args)
        check_targets(binary, engine_args)
    else:
        engine_args = ["--engine", "chromium"]
        check(binary, "chromium", engine_args)
        check_prewarm(binary, "chromium", engine_args)
        check_targets(binary, engine_args)
