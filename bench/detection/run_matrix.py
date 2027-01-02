#!/usr/bin/env python3
"""Run the detection station matrix against a fastink-engine service.

Each station in `stations.json` is rendered once per policy through
`GET /render?url=<url>&policy=<policy>&settle_ms=<settle_ms>`; the returned
snapshot text is parsed by `extract.py` into the structured result defined by
`schema/detection-result.schema.json`.

Usage:
  python3 bench/detection/run_matrix.py --service economy=http://127.0.0.1:18892,stealth=http://127.0.0.1:18893
  python3 bench/detection/run_matrix.py --service economy=http://127.0.0.1:18892 --only creepjs,sannysoft
  python3 bench/detection/run_matrix.py --service ... --save-text /tmp/snapshots

Results land in `bench/detection/results/<policy>/<seed>/<station>.json`, where
`seed` is the `identity_hash` the service reports for the session.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from extract import extract  # noqa: E402

DEFAULT_STATIONS = HERE / "stations.json"
DEFAULT_RESULTS = HERE / "results"
SCHEMA_VERSION = "1"


def parse_service_map(text: str) -> dict[str, str]:
    out = {}
    for piece in text.split(","):
        piece = piece.strip()
        if not piece:
            continue
        if "=" not in piece:
            raise SystemExit(f"--service expects policy=url, got {piece!r}")
        policy, url = piece.split("=", 1)
        out[policy.strip()] = url.strip().rstrip("/")
    return out


def render(base_url: str, url: str, policy: str, settle_ms: int, timeout: float = 120.0):
    query = urllib.parse.urlencode({"url": url, "policy": policy, "settle_ms": settle_ms})
    request = urllib.request.Request(f"{base_url}/render?{query}",
                                     headers={"Cache-Control": "no-cache", "Pragma": "no-cache"})
    started = time.perf_counter()
    status = None
    body = b""
    error = None
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            status = response.status
            body = response.read()
    except urllib.error.HTTPError as exc:
        with exc:
            status = exc.code
            body = exc.read()
    except Exception as exc:  # noqa: BLE001
        error = f"{type(exc).__name__}: {exc}"
    elapsed_ms = round((time.perf_counter() - started) * 1000, 1)
    try:
        payload = json.loads(body)
    except Exception:
        payload = {"raw": body[:400].decode("utf-8", "replace")}
    return status, elapsed_ms, payload, error


def result_document(station: dict, policy: str, status, payload: dict, error, text: str,
                    elapsed_ms: float, engine_commit: str | None) -> dict:
    extracted = extract(station["id"], text)
    blocked = bool(payload.get("challenge_detected"))
    verdict = extracted["verdict"]
    reason = extracted.get("notes") or ""
    if error:
        verdict, blocked = "error", False
        reason = error
    elif blocked:
        verdict = "blocked"
        reason = "challenge_detected=true: " + str(payload.get("error", "CHALLENGE_DETECTED"))
    elif status != 200 and verdict != "error":
        verdict = "error"
        reason = f"HTTP {status}: {str(payload.get('error', ''))[:120]}"
    seed = str(payload.get("identity_hash") or "unknown")
    return {
        "schema_version": SCHEMA_VERSION,
        "seed": seed,
        "policy": policy,
        "site": station["id"],
        "url": station["url"],
        "captured_at": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "engine": {
            "binary": str(payload.get("backend_used") or "fastink-engine"),
            "commit": engine_commit or "",
        },
        "verdict": verdict,
        "red_items": extracted["red_items"],
        "metrics": extracted["metrics"],
        "artifact": None,
        "error": reason if verdict in ("blocked", "error") else None,
        "notes": reason,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--service", required=True, help="policy=base_url[,policy=base_url]")
    parser.add_argument("--stations", default=str(DEFAULT_STATIONS))
    parser.add_argument("--results", default=str(DEFAULT_RESULTS))
    parser.add_argument("--only", default="", help="comma separated station ids")
    parser.add_argument("--policies", default="", help="comma separated policies (default: all in --service)")
    parser.add_argument("--save-text", default="", help="directory to dump raw snapshot texts")
    parser.add_argument("--engine-commit", default="")
    args = parser.parse_args()

    services = parse_service_map(args.service)
    policies = [p.strip() for p in args.policies.split(",") if p.strip()] or list(services)
    stations = json.loads(Path(args.stations).read_text())["stations"]
    only = {s.strip() for s in args.only.split(",") if s.strip()}
    by_id = {s["id"]: s for s in stations}
    results_dir = Path(args.results)
    save_dir = Path(args.save_text) if args.save_text else None
    if save_dir:
        save_dir.mkdir(parents=True, exist_ok=True)

    failures = 0
    for policy in policies:
        base_url = services[policy]
        texts: dict[str, str] = {}
        identity = "unknown"
        for station in stations:
            if only and station["id"] not in only:
                continue
            parent = station.get("derived_from")
            if parent:
                text = texts.get(parent, "")
                if not text:
                    # parent not rendered in this filtered run: render it now.
                    parent_station = by_id[parent]
                    status, elapsed_ms, payload, error = render(
                        base_url, parent_station["url"], policy, parent_station.get("settle_ms", 0))
                    text = payload.get("snapshot", "") if isinstance(payload.get("snapshot"), str) else ""
                    texts[parent] = text
                    identity = str(payload.get("identity_hash") or identity)
                doc = result_document(station, policy, 200, {"snapshot": text}, None, text, 0.0,
                                      args.engine_commit)
                doc["seed"] = identity
            else:
                status, elapsed_ms, payload, error = render(
                    base_url, station["url"], policy, station.get("settle_ms", 0))
                text = payload.get("snapshot", "") if isinstance(payload.get("snapshot"), str) else ""
                texts[station["id"]] = text
                doc = result_document(station, policy, status, payload, error, text, elapsed_ms,
                                      args.engine_commit)
                if doc["seed"] != "unknown":
                    identity = doc["seed"]
            out_dir = results_dir / policy / doc["seed"]
            out_dir.mkdir(parents=True, exist_ok=True)
            path = out_dir / f"{station['id']}.json"
            path.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
            if save_dir:
                (save_dir / f"{policy}-{station['id']}.txt").write_text(text, encoding="utf-8")
            mark = "OK " if doc["verdict"] == "pass" else "RED"
            print(f"[{policy}] {station['id']:<16} {mark} {doc['verdict']:<7} "
                  f"red={len(doc['red_items'])} {doc['notes'][:90]}", flush=True)
            if doc["verdict"] != "pass":
                failures += 1
    print(f"done: {failures} station(s) not passing")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
