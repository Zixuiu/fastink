#!/usr/bin/env python3
"""Verify the session invariant: one session => one fingerprint hash.

Part A (offline, always runs): draw the exact same device profile seed
`N` times from the compiled `device-profile` binary and hash the complete
fingerprint JSON. All `N` hashes must be identical (a session's canvas/audio
seed, WebGL table, fonts, plugins, battery, speech voices, coherence score
... are a pure function of the seed).

Part B (optional, `--service URL`): send `N` render requests to a running
Fastink service and group the replies by `session_id`; every request of one
session must report the same `identity_hash`. When a session burns, the whole
group (seed, proxy exit, cookie jar, TLS profile, canvas/audio seed) changes.

Usage::

    python3 tools/session-invariant-check.py --requests 100
    python3 tools/session-invariant-check.py --service http://127.0.0.1:8793 --requests 100
"""

import argparse
import hashlib
import json
import os
import subprocess
import sys
import urllib.error
import urllib.request


def build_binary():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    crate = os.path.join(root, "rust", "device-profile")
    return os.path.join(crate, "target", "release", "device-profile")


def offline_check(binary, seed, requests):
    if not os.path.isfile(binary):
        print(f"device-profile binary not found at {binary}; build it with cargo build --release", file=sys.stderr)
        return 1
    hashes = set()
    scores = []
    sample = None
    for _ in range(requests):
        out = subprocess.check_output([binary, "--seed", str(seed), "--format", "native"], text=True).strip()
        payload = json.loads(out)
        scores.append(payload["coherence_score"])
        canonical = json.dumps(payload, sort_keys=True, separators=(",", ":"))
        hashes.add(hashlib.sha256(canonical.encode()).hexdigest())
        if sample is None:
            sample = payload
    print(json.dumps({
        "mode": "offline",
        "seed": seed,
        "requests": requests,
        "distinct_fingerprint_hashes": len(hashes),
        "fingerprint_hash": next(iter(hashes)),
        "all_identical": len(hashes) == 1,
        "coherence_score_min": min(scores),
        "coherence_score_max": max(scores),
        "fp_sample": {
            "os": sample["os"],
            "device_memory": sample["device_memory"],
            "hardware_concurrency": sample["hw_concurrency"],
            "plugins": len(sample["plugins"]),
            "mime_types": len(sample["mime_types"]),
            "speech_voices": len(sample["speech_voices"]),
            "battery": sample["battery"],
            "connection": sample["connection"],
            "webgl_renderer": sample["webgl"]["renderer"],
            "coherence_score": sample["coherence_score"],
        },
    }, indent=2))
    return 0 if len(hashes) == 1 else 1


def service_check(base, requests, fixture):
    by_session = {}
    statuses = {}
    for _ in range(requests):
        url = f"{base.rstrip('/')}/render?url={fixture}"
        try:
            with urllib.request.urlopen(url, timeout=30) as reply:
                status = reply.status
                body = json.loads(reply.read().decode("utf-8"))
        except urllib.error.HTTPError as error:
            status = error.code
            try:
                body = json.loads(error.read().decode("utf-8"))
            except ValueError:
                body = {}
        statuses[status] = statuses.get(status, 0) + 1
        session = body.get("session_id") or "unknown"
        by_session.setdefault(session, set()).add(body.get("identity_hash", "unknown"))
    report = {
        "mode": "service",
        "service": base,
        "requests": requests,
        "statuses": statuses,
        "sessions": {key: {"requests_hash_count": len(value), "hashes": sorted(value)} for key, value in by_session.items()},
        "all_sessions_constant": all(len(value) == 1 for value in by_session.values()),
    }
    print(json.dumps(report, indent=2))
    return 0 if by_session and report["all_sessions_constant"] else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default=build_binary())
    parser.add_argument("--seed", type=int, default=12345)
    parser.add_argument("--requests", type=int, default=100)
    parser.add_argument("--service", default="")
    parser.add_argument("--fixture", default="example.com")
    args = parser.parse_args()
    if args.service:
        return service_check(args.service, args.requests, args.fixture)
    return offline_check(args.binary, args.seed, args.requests)


if __name__ == "__main__":
    raise SystemExit(main())
