#!/usr/bin/env python3
"""Diff Obscura's ClientHello against a Chrome Stable profile JSON.

``tools/tls_fixture_diff.py`` needs a raw ``.bin`` ClientHello fixture. When a
new Chrome Stable only has the measured profile recorded in
``bench/detection/fixtures/chrome-stable.json`` (JA4, cipher/group/sigalg
lists, extension set, ALPN, supported versions), this tool compares the
structural fields the profile carries and reports every difference. It cannot
compare extension payloads or the canonical byte image; once a raw fixture is
captured for that major, ``tls_fixture_diff.py`` is the byte-level gate.

Usage::

    python3 tools/tls_profile_diff.py \
        --profile bench/detection/fixtures/chrome-stable.json \
        --obscura-dump /path/to/clienthello_dump --ua "<Chrome 159 UA>"
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE / "fingerprint-baseline"))
import tls_fixture_diff as T  # noqa: E402


def normalize_candidate(hello: T.ClientHello) -> dict:
    return {
        "ja4": hello.ja4(),
        "ciphers": [c for c in hello.ciphers if not T.is_grease(c)],
        "groups": [T.mask_grease(g) for g in hello.groups if not T.is_grease(g)],
        "sigalgs": [T.mask_grease(s) for s in hello.sigalgs],
        "alpn": hello.alpn,
        "supported_versions": [
            "%04x" % T.mask_grease(v) for v in hello.supported_versions
        ],
        "extension_set": sorted(
            "%04x" % T.mask_grease(t) for t, _ in hello.extensions if not T.is_grease(t)
        ),
        "extension_count": len([t for t, _ in hello.extensions if not T.is_grease(t)]),
    }


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--profile", default=str(REPO / "bench/detection/fixtures/chrome-stable.json"))
    ap.add_argument("--obscura-hello", help="already captured ClientHello record")
    ap.add_argument("--obscura-dump", help="obscura-net ClientHello dump binary")
    ap.add_argument("--ua", help="User-Agent to hand the obscura-net dump binary")
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args(argv)
    if not args.obscura_hello and not args.obscura_dump:
        ap.error("one of --obscura-hello / --obscura-dump is required")

    prof = json.loads(Path(args.profile).read_text())
    tls = prof["tls"]
    expected = {
        "ja4": tls["ja4"],
        "ciphers": tls["ciphers"],
        "groups": tls["groups"],
        "sigalgs": tls["sigalgs"],
        "alpn": tls["alpn"],
        "supported_versions": [
            "%04x" % T.mask_grease(int(v, 16)) for v in tls["supported_versions"]
        ],
        "extension_set": sorted(tls["extensions"]),
        "extension_count": len(tls["extensions"]),
    }
    if args.obscura_hello:
        record = Path(args.obscura_hello).read_bytes()
    else:
        record = T.capture_from_dump_binary(args.obscura_dump, args.ua)
    cand = normalize_candidate(T.ClientHello(record))
    cand["record_bytes"] = len(record)

    diffs = []
    for key, want in expected.items():
        got = cand[key]
        if got != want:
            diffs.append({
                "field": key,
                "expected": want,
                "candidate": got,
            })
    out = {
        "profile_version": prof.get("version"),
        "profile_major": prof.get("major"),
        "ja4_equal": cand["ja4"] == expected["ja4"],
        "structural_equal": not diffs,
        "candidate_record_bytes": len(record),
        "candidate": cand,
        "expected": expected,
        "diffs": diffs,
    }
    if args.json:
        print(json.dumps(out, indent=1))
    else:
        mark = "PASS" if not diffs else "FAIL"
        print(f"[{mark}] Obscura ClientHello vs Chrome {prof.get('version')} profile")
        print(f"  JA4 expected {expected['ja4']}")
        print(f"  JA4 candidate {cand['ja4']}")
        for d in diffs:
            print(f"  diff {d['field']}:")
            print(f"    expected  {d['expected']}")
            print(f"    candidate {d['candidate']}")
        if not diffs:
            print("  no structural differences (extension payloads not compared; "
                  "need a raw .bin fixture for byte-level diff)")
    return 0 if not diffs else 1


if __name__ == "__main__":
    raise SystemExit(main())
