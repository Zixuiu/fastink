"""Verify L3 Turnstile/reCAPTCHA token injection with local mocks."""

import argparse
import json
import os
from pathlib import Path
from subprocess import PIPE, Popen, TimeoutExpired
import sys
from contextlib import contextmanager
from tempfile import mkdtemp
from threading import Thread
from urllib.error import HTTPError
from urllib.parse import parse_qs
from urllib.request import ProxyHandler, build_opener

PROJECT = Path(__file__).resolve().parent
sys.path.insert(0, str(PROJECT.parent))

from mvp import CONTENT_TYPE, Handler, running_server

TOKEN = "mock-turnstile-token-1234567890"
VERIFIED = b"<!doctype html><html><body><main><h1>Verified</h1><p>Real content</p></main></body></html>"
CHALLENGE = b"<!doctype html><html><body><main><h1>Verify access</h1></main></body></html>"


def get(origin, route):
    opener = build_opener(ProxyHandler({}))
    try:
        response = opener.open(origin + route, timeout=28)
    except HTTPError as error:
        response = error
    with response:
        return response.status, json.load(response)


def wait_ready(process):
    lines = []
    reader = Thread(target=lambda: lines.append(process.stdout.readline()), daemon=True)
    reader.start()
    reader.join(8)
    assert lines, "service failed to start"
    line = lines[0].strip()
    prefix = "Serving local replay at "
    assert line.startswith(prefix), line
    return line.removeprefix(prefix)


def write_solver(directory):
    if os.name == "nt":
        solver = directory / "challenge.cmd"
        solver.write_text(f"@echo off\r\necho {TOKEN}\r\n")
    else:
        solver = directory / "challenge"
        solver.write_text(f"#!/bin/sh\necho {TOKEN}\n")
        solver.chmod(0o755)
    return solver


@contextmanager
def temp_directory():
    directory = Path(mkdtemp(prefix="fastink-l3-"))
    try:
        yield directory
    finally:
        for root, dirs, files in os.walk(directory, topdown=False):
            for name in files:
                os.remove(Path(root, name))
            for name in dirs:
                os.rmdir(Path(root, name))
        os.rmdir(directory)


def check(binary):
    seen = []

    class Site(Handler):
        def do_GET(self):
            if self.path in ("/turnstile", "/recaptcha"):
                field = (
                    "cf-turnstile-response"
                    if self.path == "/turnstile"
                    else "g-recaptcha-response"
                )
                body = f"""<!doctype html><html><head><title>Verify</title></head><body>
<main><h1>Verify access</h1>
<form method="POST" action="/verify">
<input type="hidden" name="{field}" value="">
<button type="submit">Continue</button>
</form></main></body></html>""".encode()
                self.reply(200, CONTENT_TYPE, body)
            elif self.path == "/verify":
                self.reply(200, CONTENT_TYPE, VERIFIED)
            else:
                self.reply(404, CONTENT_TYPE, b"")

        def do_POST(self):
            length = int(self.headers.get("Content-Length", "0"))
            values = parse_qs(self.rfile.read(length).decode("utf-8", "replace"))
            token = (
                values.get("cf-turnstile-response")
                or values.get("g-recaptcha-response")
                or [""]
            )[0]
            if self.path == "/verify" and token == TOKEN:
                seen.append(token)
                self.reply(200, CONTENT_TYPE, VERIFIED)
            else:
                self.reply(200, CONTENT_TYPE, CHALLENGE)

    with temp_directory() as directory:
        solver = write_solver(directory)
        profiles = directory / "profiles"
        profiles.mkdir()
        (profiles / "test.json").write_text(
            json.dumps({"transport": {"headers": {"User-Agent": "TestUA/1.0"}}})
        )
        targets = directory / "targets.json"

        with running_server(0, Site) as port:
            url = f"http://127.0.0.1:{port}"
            targets.write_text(json.dumps({
                "turnstile": {"url": url + "/turnstile", "main_selector": "main"},
                "recaptcha": {"url": url + "/recaptcha", "main_selector": "main"},
            }))
            process = Popen(
                [
                    binary, "--port", "0", "--engine", "chromium",
                    "--targets", str(targets),
                    "--cfsolve-bin", str(solver),
                    "--cfsolve-profiles", str(profiles),
                    "--cfsolve-unsolved-limit", "1",
                ],
                stdout=PIPE, stderr=PIPE, text=True,
            )
            try:
                origin = wait_ready(process)
                for name in ("turnstile", "recaptcha"):
                    status, body = get(origin, f"/render/{name}")
                    assert status == 200, (name, status, body)
                    assert "Verified" in body["snapshot"], (name, body)
                assert len(seen) >= 2, seen
                stats = get(origin, "/stats")[1]
                assert stats["l2"]["attempts"] >= 2, stats
                assert stats["l2_cfsolve"] >= 2, stats
                assert stats["engine_renders"] >= 2, stats
                print("L3 Turnstile/reCAPTCHA token injection passed.")
            finally:
                process.terminate()
                try:
                    process.wait(timeout=30)
                except TimeoutExpired:
                    process.kill()
                    process.wait()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    check(str(parser.parse_args().binary.resolve()))
