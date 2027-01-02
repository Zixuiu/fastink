#!/usr/bin/env python3
"""Acceptance matrix: 10 profiles x Chrome 143-148, wire byte-level.

For every device profile seed the harness:

1. draws the profile with ``profile_gen.generate_profile`` and re-claims each
   Chrome major with ``reclaim_chrome_major`` (UA + Client Hints regenerated
   together, never patched field by field);
2. asks ``profile_gen.chrome_wire_identity`` for the one-shot wire identity
   (User-Agent, Client Hints, TLS JA4 target, HTTP/2 profile);
3. launches ``obscura-net``'s ClientHello dump against a throwaway listener
   with that exact User-Agent, and diffs the captured ClientHello byte for
   byte against ``fixtures/tls/chrome-<major>.bin``;
4. parses the UA string and every ``Sec-CH-UA-*`` value and asserts they are
   self-consistent with each other and with the claimed Chrome major.

    python3 tools/tls_acceptance.py --obscura-dump /path/to/clienthello_dump \
        --profiles 10 --versions 145,146,147 --out /tmp/tls-acceptance.json
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(REPO))
import tls_fixture_diff as T  # noqa: E402
import profile_gen as P  # noqa: E402

HINT_RE = re.compile(r'"([^"]+)";v="([^"]+)"')
UA_MAJOR_RE = re.compile(r"Chrome/(\d+)\.0\.0\.0 Safari/537\.36$")

UA_PLATFORM = (
    ("Windows NT", "Windows"),
    ("Macintosh", "macOS"),
    ("Linux", "Linux"),
)


def parse_brand_list(value: str) -> list[tuple[str, str]]:
    return HINT_RE.findall(value)


def ua_platform_of(ua: str) -> str | None:
    for needle, name in UA_PLATFORM:
        if needle in ua:
            return name
    return None


def check_identity(identity: dict, major: int) -> list[str]:
    """Return the list of self-consistency problems (empty means coherent)."""
    problems: list[str] = []
    ua = identity["user_agent"]
    m = UA_MAJOR_RE.search(ua)
    if not m:
        problems.append("UA does not end with Chrome/<major>.0.0.0 Safari/537.36")
        return problems
    if int(m.group(1)) != major:
        problems.append(f"UA claims Chrome/{m.group(1)} but identity says {major}")

    brands = parse_brand_list(identity["sec_ch_ua"])
    expected = [(e["brand"], e["version"]) for e in P._brand_entries(major)]
    if brands != expected:
        problems.append(f"Sec-CH-UA brands {brands} != generated {expected}")
    for brand, version in brands:
        if brand in ("Chromium", "Google Chrome") and version != str(major):
            problems.append(f"Sec-CH-UA {brand} version {version} != {major}")

    platform = identity["sec_ch_ua_platform"].strip('"')
    if platform != ua_platform_of(ua):
        problems.append(f"Sec-CH-UA-Platform {platform!r} does not match UA platform "
                        f"{ua_platform_of(ua)!r}")

    if identity["sec_ch_ua_mobile"] != "?0":
        problems.append("Sec-CH-UA-Mobile must be ?0 for desktop profiles")
    if "Mobile" in ua:
        problems.append("UA mentions Mobile but hints claim desktop")

    full = identity["sec_ch_ua_full_version"].strip('"')
    full_re = re.compile(rf"^{major}\.0\.\d+\.\d+$")
    if not full_re.match(full):
        problems.append(f"Sec-CH-UA-Full-Version {full!r} does not start with {major}.0.x.y")

    full_list = parse_brand_list(identity["sec_ch_ua_full_version_list"])
    if [b for b, _ in full_list] != [b for b, _ in brands]:
        problems.append("Sec-CH-UA-Full-Version-List order/brands differ from Sec-CH-UA")
    for brand, version in full_list:
        if brand in ("Chromium", "Google Chrome"):
            if version != full:
                problems.append(f"full version list {brand} {version} != {full}")
        elif version != dict(expected).get(brand, "") + ".0.0.0":
            problems.append(f"full version list grease brand version {version} is inconsistent")

    pv = identity["sec_ch_ua_platform_version"].strip('"')
    if not re.fullmatch(r"\d+(\.\d+)*", pv):
        problems.append(f"Sec-CH-UA-Platform-Version {pv!r} is not a dotted version")

    for key, value in P.PREFERS_HINTS.items():
        low = identity["client_hints"]["high_entropy"]
        if low.get(key) != value:
            problems.append(f"{key} = {low.get(key)!r} != {value!r}")

    tls = identity["tls"]
    if tls["emulation_profile"] != f"Chrome{major}":
        problems.append(f"TLS emulation profile {tls['emulation_profile']} != Chrome{major}")
    if tls["ja4"] != P.CHROME_WIRE_JA4:
        problems.append(f"JA4 target {tls['ja4']} != {P.CHROME_WIRE_JA4}")
    return problems


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--obscura-dump", required=True)
    ap.add_argument("--profiles", type=int, default=10, help="profile seed count (seeds 1..N)")
    ap.add_argument("--versions", default="143,144,145,146,147,148")
    ap.add_argument("--policy", default="economy", choices=list(P.POLICIES))
    ap.add_argument("--out", help="write the full matrix JSON here")
    args = ap.parse_args()

    versions = [int(v) for v in args.versions.split(",")]
    fixtures = {v: (REPO / "fixtures" / "tls" / f"chrome-{v}.bin").read_bytes() for v in versions}

    rows = []
    for seed in range(1, args.profiles + 1):
        base = P.generate_profile(seed=seed, policy=args.policy)
        for version in versions:
            profile = P.reclaim_chrome_major(base, version)
            identity = P.chrome_wire_identity(profile)
            problems = check_identity(identity, version)
            record = T.capture_from_dump_binary(args.obscura_dump, identity["user_agent"])
            result = T.compare(fixtures[version], record)
            row = {
                "seed": seed,
                "policy": args.policy,
                "chrome_major": version,
                "os": profile["os"],
                "user_agent": identity["user_agent"],
                "sec_ch_ua": identity["sec_ch_ua"],
                "sec_ch_ua_platform": identity["sec_ch_ua_platform"],
                "ja4_fixture": result["ja4_fixture"],
                "ja4_candidate": result["ja4_candidate"],
                "ja4_equal": result["ja4_equal"],
                "canonical_equal": result["canonical_equal"],
                "canonical_sha_fixture": result["canonical_sha_fixture"],
                "canonical_sha_candidate": result["canonical_sha_candidate"],
                "extension_count": result["extension_count"],
                "field_diffs": result["field_diffs"],
                "hint_problems": problems,
                "pass": bool(result["pass"] and not problems),
            }
            rows.append(row)
            mark = "PASS" if row["pass"] else "FAIL"
            print(f"[{mark}] seed={seed} chrome={version} os={profile['os']} "
                  f"ja4={row['ja4_candidate']} byte_equal={row['canonical_equal']} "
                  f"hints={'ok' if not problems else 'BAD: ' + '; '.join(problems)}")
            if not result["pass"]:
                for d in result["field_diffs"]:
                    print(f"        diff: {d}")

    passed = sum(1 for row in rows if row["pass"])
    print(f"\n{passed}/{len(rows)} passed "
          f"({args.profiles} profiles x {len(versions)} Chrome versions)")
    if args.out:
        Path(args.out).write_text(json.dumps(rows, indent=1) + "\n")
    return 0 if passed == len(rows) else 1


if __name__ == "__main__":
    raise SystemExit(main())
