#!/usr/bin/env python3
"""Fetch the latest Chrome Stable identity (UA / Client Hints / TLS fixture).

The loop needs to know which Chrome version FastInk must look like right now.
This script pulls the current Stable version, builds the matching UA-reduced
User-Agent and `sec-ch-ua*` Client Hints, and pairs them with the TLS / HTTP/2
fixture pinned in `bench/detection/fixtures/chrome-stable.json`.

TLS output is never guessed: Chrome 143–146 share one ClientHello, so the
fixture carries `tls.measured_versions` and `tls.ja4`. When Stable moves past
the measured set the script marks `tls.verified=false`; aggregate.py turns that
into a `chrome-stable:tls-unverified` red item and a human re-measures with
`tools/fingerprint-baseline/probe_tls_local.py` (or tls.peet.ws/api/all).

Usage:
    python3 tools/ai-loop/chrome_fixture.py \
        --out bench/detection/results/2027-01-02/raw/chrome-stable.json \
        --compare bench/detection/fixtures/chrome-stable.json

Exit code 0 on success (drift or not), 3 when the network lookup fails.
Standard library only.
"""

from __future__ import annotations

import argparse
import json
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

CFT_URL = "https://googlechromelabs.github.io/chrome-for-testing/last-known-good-versions.json"
DASH_URL = "https://chromiumdash.appspot.com/fetch_releases?channel=Stable&platform=Linux&num=1"
UA_TEMPLATE = (
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) "
    "Chrome/{major}.0.0.0 Safari/537.36"
)
FULL_VERSION_LIST = (
    '"Not:A-Brand";v="99.0.0.0", "Google Chrome";v="{version}", "Chromium";v="{version}"'
)


def fetch_json(url: str, timeout: float) -> dict | list:
    request = urllib.request.Request(url, headers={"User-Agent": "fastink-ai-detect-loop"})
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.loads(response.read().decode("utf-8", "replace"))


def latest_stable(timeout: float) -> tuple[str, str]:
    errors = []
    try:
        doc = fetch_json(CFT_URL, timeout)
        version = doc["channels"]["Stable"]["version"]
        return version, CFT_URL
    except Exception as error:  # noqa: BLE001
        errors.append(f"{CFT_URL}: {error}")
    try:
        doc = fetch_json(DASH_URL, timeout)
        if isinstance(doc, list) and doc and "version" in doc[0]:
            return doc[0]["version"], DASH_URL
        errors.append(f"{DASH_URL}: unexpected payload")
    except Exception as error:  # noqa: BLE001
        errors.append(f"{DASH_URL}: {error}")
    raise RuntimeError("; ".join(errors))


def build_observed(version: str, source: str, fixture: dict) -> dict:
    major = int(version.split(".")[0])
    tls = dict(fixture.get("tls", {}))
    measured = [str(item) for item in tls.get("measured_versions", [])]
    return {
        "schema_version": 1,
        "channel": "stable",
        "platform": "linux-x64",
        "source": source,
        "fetched_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "version": version,
        "major": major,
        "ua": UA_TEMPLATE.format(major=major),
        "client_hints": {
            "sec-ch-ua": f'"Not:A-Brand";v="99", "Google Chrome";v="{major}", "Chromium";v="{major}"',
            "sec-ch-ua-mobile": "?0",
            "sec-ch-ua-platform": '"Linux"',
            "sec-ch-ua-full-version-list": FULL_VERSION_LIST.format(version=version),
        },
        "tls": {**tls, "verified": str(major) in measured},
        "http2": fixture.get("http2", {}),
    }


def drift(expected: dict, observed: dict) -> list[dict]:
    changes = []
    if expected.get("version") != observed.get("version"):
        changes.append({"field": "version", "expected": expected.get("version"), "observed": observed.get("version")})
    if expected.get("major") != observed.get("major"):
        changes.append({"field": "major", "expected": expected.get("major"), "observed": observed.get("major")})
    for field in ("ua",):
        if expected.get(field) != observed.get(field):
            changes.append({"field": field, "expected": expected.get(field), "observed": observed.get(field)})
    expected_hints = expected.get("client_hints", {})
    for key, value in observed.get("client_hints", {}).items():
        if expected_hints.get(key) != value:
            changes.append({"field": f"client_hints.{key}", "expected": expected_hints.get(key), "observed": value})
    if not observed.get("tls", {}).get("verified", False):
        changes.append({
            "field": "tls.ja4",
            "expected": expected.get("tls", {}).get("ja4"),
            "observed": None,
            "note": f"Chrome {observed.get('major')} 不在已实测版本 {expected.get('tls', {}).get('measured_versions')} 里，需要重新实测 JA4",
        })
    return changes


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", required=True, help="where to write the observed fixture JSON")
    parser.add_argument("--compare", default="", help="committed fixture to diff against")
    parser.add_argument("--timeout", type=float, default=20.0)
    args = parser.parse_args(argv)

    fixture: dict = {}
    compare_path = Path(args.compare) if args.compare else None
    if compare_path and compare_path.is_file():
        fixture = json.loads(compare_path.read_text(encoding="utf-8"))
    else:
        compare_path = None

    try:
        version, source = latest_stable(args.timeout)
    except Exception as error:  # noqa: BLE001
        print(f"chrome fixture: fetch failed: {error}", file=sys.stderr)
        return 3

    observed = build_observed(version, source, fixture)
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(observed, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"chrome stable: {version} (major {observed['major']})  tls.verified={observed['tls'].get('verified')}")
    print(f"written: {out}")

    if compare_path is None:
        return 0
    changes = drift(fixture, observed)
    if not changes:
        print(f"no drift against {compare_path}")
        return 0
    print(f"drift against {compare_path}:")
    for item in changes:
        line = f"  - {item['field']}: {item['expected']!r} -> {item['observed']!r}"
        if item.get("note"):
            line += f"  ({item['note']})"
        print(line)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
