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


def check_targets(binary):
    unwanted_visits = []

    class Site(Handler):
        def do_GET(self):
            if self.path == "/approved":
                self.reply(200, CONTENT_TYPE, STATIC.replace(b"</main>", b"<script>/* ignore */</script></main>"))
            elif self.path == "/dynamic":
                self.reply(200, CONTENT_TYPE, DYNAMIC.replace(b"</html>", b'<script src="/redirect"></script></html>'))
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

    with running_server(0, Site) as port, TemporaryDirectory() as directory:
        path = Path(directory) / "targets.json"
        url = f"http://127.0.0.1:{port}"
        baseline = json.loads((PROJECT.parent / "baseline.chromium.json").read_text())["static"]
        baseline["sha256"] = sha256(STATIC.replace(b"</main>", b"<script>/* ignore */</script></main>")).hexdigest()
        transform = """html => html.includes('Version 1') ? {snapshot: 'Transformed', refs: {}} : null"""
        path.write_text(json.dumps({
            "approved": {"url": url + "/approved", "approved": baseline},
            "transform": {"url": url + "/approved", "transform": transform},
            "browser": {"url": url + "/dynamic", "transform": "() => null"},
            "shell": {"url": url + "/shell"},
            "blocked": {"url": url + "/blocked", "transform": transform},
        }))
        args = ["--targets", str(path)]
        with run_service(binary, args) as origin:
            assert get(origin, "/render/approved") == (200, baseline["output"])
            assert get(origin, "/render/transform") == (200, {"snapshot": "Transformed", "refs": {}})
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

        for name, expected_fields in (
            ("approved", []),
            ("browser", ["main_region"]),
            ("blocked", ["access_denied"]),
        ):
            result = run([binary, *args, "record", "--target", name], capture_output=True, text=True, timeout=40)
            report = json.loads(result.stdout)
            assert report["matched"] == (not expected_fields), report
            assert report["different_fields"] == expected_fields, report
            assert result.returncode == bool(expected_fields), result.returncode
            assert url not in result.stdout and "Version 1" not in result.stdout
            if name == "approved":
                assert report["http_main_sha256"] == report["browser_main_sha256"]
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
        args = ["--engine", "camoufox", "--camoufox-executable", executable,
                "--worker-script", str(worker), "--targets", str(path)]
        with run_service(binary, args) as origin:
            assert get(origin, "/render/fallback") == (200, {"snapshot": "L4 result", "refs": {}})
            assert get(origin, "/render/denial")[0] == 422
            stats = get(origin, "/stats")[1]
            assert (stats["l3_engine"], stats["l4_camoufox"], stats["l4_ratio"]) == (2, 1, 0.5)
            assert 1 <= stats["browser"]["context_limit"] <= 2
            assert 1 <= stats["l3_browser"]["context_limit"] <= 4

        rejected = run([binary, *args, "--l4-cgroup-root", directory],
                       capture_output=True, text=True, timeout=8)
        assert rejected.returncode != 0 and "must be on cgroup v2" in rejected.stderr
        print("L4 fallback, terminal browser denials and invalid cgroup checks passed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--camoufox-executable", type=Path)
    args = parser.parse_args()
    binary = str(args.binary.resolve())
    executable = None if args.camoufox_executable is None else str(args.camoufox_executable.resolve())
    check(binary, executable)
    if executable is None:
        check_targets(binary)
    else:
        check_l4_route(binary, executable)
