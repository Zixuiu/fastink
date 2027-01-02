#!/usr/bin/env python3
"""Commercial / anti-bot site matrix (strict pass criterion).

Sites come from `rust/bench_sites.json`: the existing `antibot` group (Cloudflare
Turnstile demo, Kasada, DataDome, reCAPTCHA v3, plain control) plus the
`commercial` group of publicly reachable sites. Each site is rendered
`--runs` times per policy through `GET /render?url=...&policy=...`.

Strict pass criterion (both must hold):

  * HTTP 200, `challenge_detected=false`, and the snapshot is real page
    content — **at least 15,360 bytes** of rendered text, **or** the site's
    business markers (`pass_markers` / `commercial_markers` in bench_sites.json)
    are all present in the snapshot (`content_bytes` and `marker_hit` are
    recorded per sample);
  * the site is not on the honest-red list (`honest_red: true` — Kasada and
    DataDome: known unsolved gaps, always recorded red whatever the page says).

Results: `bench/detection/results/commercial/<policy>/<site>.json`.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DEFAULT_SITES = ROOT / "rust" / "bench_sites.json"
DEFAULT_OUT = HERE / "results" / "commercial"
THRESHOLD_BYTES = 15360
HONEST_RED = {"kasada", "datadome"}


def parse_service_map(text: str) -> dict[str, str]:
    out = {}
    for piece in text.split(","):
        piece = piece.strip()
        if not piece:
            continue
        policy, url = piece.split("=", 1)
        out[policy.strip()] = url.strip().rstrip("/")
    return out


def render(base_url: str, url: str, policy: str, settle_ms: int, timeout: float = 90.0):
    query = urllib.parse.urlencode({"url": url, "policy": policy, **({"settle_ms": settle_ms} if settle_ms else {})})
    request = urllib.request.Request(f"{base_url}/render?{query}",
                                     headers={"Cache-Control": "no-cache", "Pragma": "no-cache"})
    started = time.perf_counter()
    status, body, error = None, b"", None
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            status, body = response.status, response.read()
    except urllib.error.HTTPError as exc:
        with exc:
            status, body = exc.code, exc.read()
    except Exception as exc:  # noqa: BLE001
        error = f"{type(exc).__name__}: {exc}"
    elapsed_ms = round((time.perf_counter() - started) * 1000, 1)
    try:
        payload = json.loads(body)
    except Exception:
        payload = {"raw": body[:300].decode("utf-8", "replace")}
    return status, elapsed_ms, payload, error


def site_list(bench_sites: dict):
    for group in ("antibot", "commercial"):
        for name, site in bench_sites.get(group, {}).items():
            markers = site.get("pass_markers") or site.get("commercial_markers") or []
            yield group, name, site, markers


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--service", required=True, help="policy=base_url[,policy=base_url]")
    parser.add_argument("--sites", default=str(DEFAULT_SITES))
    parser.add_argument("--out", default=str(DEFAULT_OUT))
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--only", default="", help="comma separated site ids")
    parser.add_argument("--policies", default="")
    args = parser.parse_args()

    services = parse_service_map(args.service)
    policies = [p.strip() for p in args.policies.split(",") if p.strip()] or list(services)
    bench_sites = json.loads(Path(args.sites).read_text())
    only = {s.strip() for s in args.only.split(",") if s.strip()}
    out_root = Path(args.out)

    for policy in policies:
        base_url = services[policy]
        for group, name, site, markers in site_list(bench_sites):
            if only and name not in only:
                continue
            samples = []
            passed = 0
            for _ in range(args.runs):
                status, elapsed_ms, payload, error = render(
                    base_url, site["url"], policy, int(site.get("settle_ms", 0)))
                snapshot = payload.get("snapshot") if isinstance(payload.get("snapshot"), str) else ""
                content_bytes = len(snapshot.encode("utf-8"))
                marker_hit = bool(markers) and all(m.lower() in snapshot.lower() for m in markers)
                challenge = bool(payload.get("challenge_detected"))
                strict_ok = (status == 200 and not challenge and not error
                             and (content_bytes >= THRESHOLD_BYTES or marker_hit))
                honest_red = name in HONEST_RED
                ok = strict_ok and not honest_red
                passed += int(ok)
                samples.append({
                    "status": status,
                    "challenge_detected": challenge,
                    "content_bytes": content_bytes,
                    "marker_hit": marker_hit,
                    "passed": ok,
                    "honest_red": honest_red,
                    "elapsed_ms": elapsed_ms,
                    "error": error or (payload.get("error") if status != 200 else None),
                })
            doc = {
                "schema_version": "1",
                "kind": "commercial",
                "group": group,
                "policy": policy,
                "site": name,
                "label": site.get("label", name),
                "url": site["url"],
                "captured_at": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                "runs": args.runs,
                "passed": passed,
                "pass_rate_pct": round(100.0 * passed / args.runs, 1) if args.runs else 0.0,
                "threshold_bytes": THRESHOLD_BYTES,
                "criterion": "200 且无 challenge 且（快照 ≥15KB 真内容 或 命中业务关键词）",
                "honest_red": name in HONEST_RED,
                "samples": samples,
            }
            out_dir = out_root / policy
            out_dir.mkdir(parents=True, exist_ok=True)
            (out_dir / f"{name}.json").write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n",
                                                  encoding="utf-8")
            print(f"[{policy}] {name:<22} {passed}/{args.runs} "
                  f"bytes={ [s['content_bytes'] for s in samples] } "
                  f"status={ [s['status'] for s in samples] }", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
