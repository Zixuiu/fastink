#!/usr/bin/env python3
"""Cross-check the User-Agent / Client Hints single source of truth.

The UA and every `Sec-CH-UA-*` / `Sec-CH-Prefers-*` hint must come out of one
generator in each language (Python `profile_gen.wire_claim` and Rust
`device_profile::WireClaim::generate`). This harness checks both generators
against each other's contract:

* Python: `generate_profile(seed)` + `reclaim_chrome_major(profile, major)`
  for every claimed Chrome major (143-148); the identity returned by
  `chrome_wire_identity` has to be the same claim the profile carries, with
  brands / platform / full version parsed from the UA matching the hints.
* Rust: `device-profile --seed <n> --wire-claim` prints the claim the Rust
  device profile generates; UA major, brands, platform and the prefers hints
  must agree with each other.

    python3 tools/wire_claim_crosscheck.py \
        --device-profile-bin rust/target/release/device-profile \
        --seeds 10 --versions 143,144,145,146,147,148
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
sys.path.insert(0, str(REPO))

import profile_gen as P  # noqa: E402

HINT_RE = re.compile(r'"([^"]+)";v="([^"]+)"')
UA_MAJOR_RE = re.compile(r"Chrome/(\d+)\.0\.0\.0 Safari/537\.36$")
UA_PLATFORM = (
    ("Windows NT", "Windows"),
    ("Macintosh", "macOS"),
    ("Linux", "Linux"),
)
REQUIRED_HINTS = {
    "Sec-CH-UA", "Sec-CH-UA-Mobile", "Sec-CH-UA-Platform", "Sec-CH-UA-Platform-Version",
    "Sec-CH-UA-Arch", "Sec-CH-UA-Bitness", "Sec-CH-UA-Model", "Sec-CH-UA-Full-Version",
    "Sec-CH-UA-Full-Version-List", "Sec-CH-UA-Form-Factors",
} | set(P.PREFERS_HINTS)


def ua_platform_of(ua: str) -> str | None:
    for needle, name in UA_PLATFORM:
        if needle in ua:
            return name
    return None


def check_claim(ua: str, hints: dict[str, str], claimed_major: int | None) -> list[str]:
    """Problems with one wire claim (empty list means coherent)."""
    problems: list[str] = []
    missing = REQUIRED_HINTS - set(hints)
    if missing:
        problems.append("missing hints: " + ", ".join(sorted(missing)))
        return problems
    m = UA_MAJOR_RE.search(ua)
    if not m:
        problems.append("UA does not end with Chrome/<major>.0.0.0 Safari/537.36")
        return problems
    major = int(m.group(1))
    if claimed_major is not None and major != claimed_major:
        problems.append(f"UA claims Chrome/{major} but the claim says {claimed_major}")
    brands = HINT_RE.findall(hints["Sec-CH-UA"])
    expected = [(e["brand"], e["version"]) for e in P._brand_entries(major)]
    if brands != expected:
        problems.append(f"Sec-CH-UA brands {brands} != generated {expected}")
    for brand, version in brands:
        if brand in ("Chromium", "Google Chrome") and version != str(major):
            problems.append(f"Sec-CH-UA {brand} version {version} != {major}")
    platform = hints["Sec-CH-UA-Platform"].strip('"')
    if platform != ua_platform_of(ua):
        problems.append(f"Sec-CH-UA-Platform {platform!r} != UA platform {ua_platform_of(ua)!r}")
    if hints["Sec-CH-UA-Mobile"] != "?0":
        problems.append("Sec-CH-UA-Mobile must be ?0 for desktop profiles")
    full = hints["Sec-CH-UA-Full-Version"].strip('"')
    if not re.fullmatch(rf"{major}\.0\.\d+\.\d+", full):
        problems.append(f"Sec-CH-UA-Full-Version {full!r} does not start with {major}.0.x.y")
    full_list = HINT_RE.findall(hints["Sec-CH-UA-Full-Version-List"])
    if [b for b, _ in full_list] != [b for b, _ in brands]:
        problems.append("Sec-CH-UA-Full-Version-List order/brands differ from Sec-CH-UA")
    for brand, version in full_list:
        if brand in ("Chromium", "Google Chrome") and version != full:
            problems.append(f"full version list {brand} {version} != {full}")
    for key, value in P.PREFERS_HINTS.items():
        if hints.get(key) != value:
            problems.append(f"{key} = {hints.get(key)!r} != {value!r}")
    if "Sec-CH-UA-WoW64" in hints and ua_platform_of(ua) != "Windows":
        problems.append("WoW64 hint on a non-Windows UA")
    return problems


def rust_claim(binary: str, seed: int) -> dict:
    out = subprocess.run(
        [binary, "--seed", str(seed), "--wire-claim"],
        capture_output=True, text=True, timeout=60, check=True,
    )
    return json.loads(out.stdout)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--device-profile-bin", required=True)
    ap.add_argument("--seeds", type=int, default=10)
    ap.add_argument("--versions", default="143,144,145,146,147,148")
    ap.add_argument("--out", help="write the full result matrix here")
    args = ap.parse_args()

    versions = [int(v) for v in args.versions.split(",")]
    rows = []
    for seed in range(1, args.seeds + 1):
        base = P.generate_profile(seed=seed, policy="economy")
        for version in versions:
            profile = P.reclaim_chrome_major(base, version)
            identity = P.chrome_wire_identity(profile)
            problems = check_claim(identity["user_agent"], profile["ua_client_hints"], version)
            if identity["client_hints"]["low_entropy"]["Sec-CH-UA"] != profile["ua_client_hints"]["Sec-CH-UA"]:
                problems.append("chrome_wire_identity low-entropy hints differ from profile hints")
            rows.append({"lang": "python", "seed": seed, "chrome_major": version,
                         "problems": problems, "pass": not problems})
            mark = "PASS" if not problems else "FAIL"
            print(f"[{mark}] python seed={seed} chrome={version} " + "; ".join(problems))

        claim = rust_claim(args.device_profile_bin, seed)
        problems = check_claim(claim["user_agent"], claim["hints"], claim["chrome_major"])
        rows.append({"lang": "rust", "seed": seed, "chrome_major": claim["chrome_major"],
                     "problems": problems, "pass": not problems})
        mark = "PASS" if not problems else "FAIL"
        print(f"[{mark}] rust   seed={seed} chrome={claim['chrome_major']} " + "; ".join(problems))

    passed = sum(1 for row in rows if row["pass"])
    print(f"\n{passed}/{len(rows)} wire claims coherent "
          f"({args.seeds} seeds x {len(versions)} Python versions + {args.seeds} Rust claims)")
    if args.out:
        Path(args.out).write_text(json.dumps(rows, indent=1) + "\n")
    return 0 if passed == len(rows) else 1


if __name__ == "__main__":
    raise SystemExit(main())
