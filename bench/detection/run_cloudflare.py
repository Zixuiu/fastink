#!/usr/bin/env python3
"""Cloudflare special: Turnstile demo and full-page interstitial, per policy.

Both targets are rendered `--runs` times through `GET /render?url=...&policy=...`
with `Cache-Control: no-cache` (every run is a real render). Per run we record
status, `challenge_detected`, latency, snapshot size and the step the run got
stuck at:

  token              200 and the page snapshot shows the widget produced a token
  challenge_detected 409 CHALLENGE_DETECTED (clean challenge reply)
  http_error         any other HTTP status
  error              transport / timeout error

Results: `bench/detection/results/cloudflare/<policy>/<target>.json`.

  python3 bench/detection/run_cloudflare.py \
      --service economy=http://127.0.0.1:18892,stealth=http://127.0.0.1:18893 --runs 20
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import statistics
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_OUT = HERE / "results" / "cloudflare"

TARGETS = {
    "turnstile": {
        "label": "Cloudflare Turnstile demo (demo.turnstile.workers.dev)",
        "url": "https://demo.turnstile.workers.dev/",
        "ok_step": "token",
        "success_markers": [],
        "challenge_markers": ["verify you are human", "just a moment", "attention required"],
    },
    "interstitial": {
        "label": "Cloudflare full-page interstitial (nopecha.com/demo/cloudflare)",
        "url": "https://nopecha.com/demo/cloudflare",
        "ok_step": "passed",
        "success_markers": [],
        "challenge_markers": ["just a moment", "performing security verification", "verify you are human"],
    },
}


def parse_service_map(text: str) -> dict[str, str]:
    out = {}
    for piece in text.split(","):
        piece = piece.strip()
        if not piece:
            continue
        policy, url = piece.split("=", 1)
        out[policy.strip()] = url.strip().rstrip("/")
    return out


def render(base_url: str, url: str, policy: str, timeout: float = 120.0):
    query = urllib.parse.urlencode({"url": url, "policy": policy})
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


def classify(status, payload: dict, error, snapshot: str, target: dict) -> tuple[bool, str]:
    challenge = bool(payload.get("challenge_detected"))
    low = snapshot.lower()
    if error:
        return False, "error"
    if status == 200 and not challenge:
        markers = target.get("success_markers") or []
        if not markers or any(m in low for m in markers):
            return True, target.get("ok_step", "token")
        if any(m in low for m in target.get("challenge_markers", [])):
            return False, "challenge_page_200"
        return False, "no_token_marker"
    if status == 409 or challenge:
        return False, "challenge_detected"
    return False, "http_error"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--service", required=True, help="policy=base_url[,policy=base_url]")
    parser.add_argument("--runs", type=int, default=20)
    parser.add_argument("--out", default=str(DEFAULT_OUT))
    parser.add_argument("--targets", default="turnstile,interstitial")
    parser.add_argument("--policies", default="")
    args = parser.parse_args()

    services = parse_service_map(args.service)
    policies = [p.strip() for p in args.policies.split(",") if p.strip()] or list(services)
    targets = [t.strip() for t in args.targets.split(",") if t.strip()]
    out_root = Path(args.out)

    for policy in policies:
        base_url = services[policy]
        for name in targets:
            target = TARGETS[name]
            runs = []
            for index in range(args.runs):
                status, elapsed_ms, payload, error = render(base_url, target["url"], policy)
                snapshot = payload.get("snapshot") if isinstance(payload.get("snapshot"), str) else ""
                ok, step = classify(status, payload, error, snapshot, target)
                runs.append({
                    "run": index + 1,
                    "status": status,
                    "challenge_detected": bool(payload.get("challenge_detected")),
                    "ok": ok,
                    "stuck_step": step,
                    "elapsed_ms": elapsed_ms,
                    "snapshot_bytes": len(snapshot.encode("utf-8")),
                    "error": error or (payload.get("error") if status != 200 else None),
                })
                print(f"[{policy}] {name} {index + 1}/{args.runs}: ok={ok} step={step} "
                      f"status={status} {elapsed_ms}ms", flush=True)
            times = [r["elapsed_ms"] for r in runs]
            passed = sum(1 for r in runs if r["ok"])
            steps: dict[str, int] = {}
            for run in runs:
                steps[run["stuck_step"]] = steps.get(run["stuck_step"], 0) + 1
            doc = {
                "schema_version": "1",
                "kind": "cloudflare",
                "policy": policy,
                "target": name,
                "label": target["label"],
                "url": target["url"],
                "captured_at": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                "runs": args.runs,
                "passed": passed,
                "pass_rate_pct": round(100.0 * passed / args.runs, 1) if args.runs else 0.0,
                "token_rate_pct": round(100.0 * passed / args.runs, 1) if args.runs else 0.0,
                "mean_ms": round(statistics.mean(times), 1) if times else 0.0,
                "median_ms": round(statistics.median(times), 1) if times else 0.0,
                "stuck_steps": steps,
                "samples": runs,
            }
            out_dir = out_root / policy
            out_dir.mkdir(parents=True, exist_ok=True)
            (out_dir / f"{name}.json").write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n",
                                                  encoding="utf-8")
            print(f"[{policy}] {name}: {passed}/{args.runs} ({doc['pass_rate_pct']}%) "
                  f"mean={doc['mean_ms']}ms steps={steps}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
