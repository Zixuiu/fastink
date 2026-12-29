"""Verify L2 cfsolve integration with a local mock solver and site."""

import json
import os
from pathlib import Path
import select
from subprocess import PIPE, Popen, TimeoutExpired
import sys
from tempfile import TemporaryDirectory
import time
from urllib.error import HTTPError
from urllib.request import ProxyHandler, build_opener

PROJECT = Path(__file__).resolve().parent
sys.path.insert(0, str(PROJECT.parent))

from mvp import CONTENT_TYPE, Handler, running_server

PROTECTED = b"<!doctype html><html><body><main><h1>Protected</h1><p>Real content</p></main></body></html>"
CHALLENGE = b"<title>Just a moment</title><h1>cf-browser-verification</h1>"


def get(origin, route):
    opener = build_opener(ProxyHandler({}))
    try:
        response = opener.open(origin + route, timeout=28)
    except HTTPError as error:
        response = error
    with response:
        return response.status, json.load(response)


def wait_ready(process):
    ready, _, _ = select.select([process.stdout], [], [], 8)
    assert ready, "service failed to start"
    line = process.stdout.readline().strip()
    prefix = "Serving local replay at "
    assert line.startswith(prefix), line
    return line.removeprefix(prefix)


def check(binary):
    with TemporaryDirectory() as directory:
        directory = Path(directory)
        calls = directory / "calls.jsonl"

        class Site(Handler):
            def do_GET(self):
                if self.path == "/blocked":
                    self.reply(200, CONTENT_TYPE, CHALLENGE)
                elif self.headers.get("Cookie", "").find("cf_clearance=good") >= 0:
                    self.reply(200, CONTENT_TYPE, PROTECTED)
                else:
                    self.reply(200, CONTENT_TYPE, CHALLENGE)

        solver = directory / "challenge"
        solver.write_text(
            "#!/bin/sh\n"
            f"printf '%s\\n' \"$*\" >> {calls}\n"
            "case \"$*\" in\n"
            "  *'/blocked'*) echo 'unsolved' >&2; exit 1 ;;\n"
            "esac\n"
            "echo 'cf_clearance=good'\n"
        )
        solver.chmod(0o755)
        profiles = directory / "profiles"
        profiles.mkdir()
        (profiles / "test.json").write_text(
            json.dumps({"transport": {"headers": {"User-Agent": "TestUA/1.0"}}})
        )
        from hashlib import sha256

        targets = directory / "targets.json"
        targets.write_text(json.dumps({
            "protected": {
                "url": "http://127.0.0.1:PORT/protected",
                "approved": {
                    "sha256": sha256(PROTECTED).hexdigest(),
                    "output": {"snapshot": "solved", "refs": {}},
                },
            },
            "blocked": {"url": "http://127.0.0.1:PORT/blocked"},
        }))

        with running_server(0, Site) as port:
            targets.write_text(targets.read_text().replace("PORT", str(port)))
            process = Popen(
                [
                    binary, "--port", "0", "--cache-ttl-seconds", "0",
                    "--targets", str(targets),
                    "--cfsolve-bin", str(solver),
                    "--cfsolve-profiles", str(profiles),
                    "--cfsolve-unsolved-limit", "1",
                ],
                stdout=PIPE, stderr=PIPE, text=True,
            )
            try:
                origin = wait_ready(process)
                status, body = get(origin, "/render/protected")
                assert status == 200 and body == {"snapshot": "solved", "refs": {}}, (status, body)
                stats = get(origin, "/stats")[1]
                assert stats["l2_cfsolve"] == 1, stats
                assert stats["l2"]["attempts"] == 1, stats
                assert stats["l2"]["solver"]["cached_clearances"] == 1, stats
                assert len(calls.read_text().splitlines()) == 1

                # Cached clearance is reused without another solver subprocess.
                status, body = get(origin, "/render/protected")
                assert status == 200 and body == {"snapshot": "solved", "refs": {}}, (status, body)
                stats = get(origin, "/stats")[1]
                assert stats["l2_cfsolve"] == 2, stats
                assert stats["l2"]["attempts"] == 1, stats
                assert len(calls.read_text().splitlines()) == 1
                assert "--solve" in calls.read_text()
                assert "--fingerprint" in calls.read_text()

                # An unsolved challenge degrades to L3, which also denies it.
                status, _ = get(origin, "/render/blocked")
                assert status == 422, status
                stats = get(origin, "/stats")[1]
                assert stats["l2"]["unsolved"] >= 1, stats
                assert stats["l2"]["solver"]["profiles"][0]["needs_recording"] is True, stats
                assert stats["browser_requests"] >= 1, stats
                print("L2 cfsolve integration passed.")
            finally:
                process.terminate()
                try:
                    process.wait(timeout=30)
                except TimeoutExpired:
                    process.kill()
                    process.wait()


if __name__ == "__main__":
    check(sys.argv[1])
