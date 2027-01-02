#!/usr/bin/env python3
"""Render the 126-site corpus and pick the best policy per domain.

Each site in `corpus-126.json` is rendered once per policy through
`GET /render?url=...&policy=...`. A render only counts as a pass when the
engine returned a real page (strict gate, same as BrowserOxide's 126-site
benchmark):

  * HTTP 200 and `challenge_detected=false`;
  * at least `threshold_bytes` (15,360) bytes of rendered snapshot text.

For every domain the passing policy with the larger render becomes that
domain's best profile (`best_policy`); a domain counts toward the corpus
score when at least one of `economy` / `stealth` passes it.

Results: `bench/detection/results/corpus/<id>.json` (one file per site with
both policies) and `bench/detection/results/corpus/summary.json`.

Usage:
  python3 bench/detection/run_corpus.py --service economy=http://127.0.0.1:18892,stealth=http://127.0.0.1:18893
  python3 bench/detection/run_corpus.py --service ... --resume
  python3 bench/detection/run_corpus.py --service ... --only nytimes-com,github-com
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
DEFAULT_CORPUS = HERE / "corpus-126.json"
DEFAULT_OUT = HERE / "results" / "corpus"
POLICIES = ("economy", "stealth")
THRESHOLD_BYTES = 15360


def parse_service_map(text: str) -> dict[str, str]:
    out = {}
    for piece in text.split(","):
        piece = piece.strip()
        if not piece:
            continue
        policy, url = piece.split("=", 1)
        out[policy.strip()] = url.strip().rstrip("/")
    return out


def render(base_url: str, url: str, policy: str, settle_ms: int, timeout: float):
    query = urllib.parse.urlencode(
        {"url": url, "policy": policy, **({"settle_ms": settle_ms} if settle_ms else {})})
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


def sample(policy: str, status, elapsed_ms: float, payload: dict, error, threshold: int) -> dict:
    snapshot = payload.get("snapshot") if isinstance(payload.get("snapshot"), str) else ""
    content_bytes = len(snapshot.encode("utf-8"))
    challenge = bool(payload.get("challenge_detected"))
    passed = (status == 200 and not challenge and not error and content_bytes >= threshold)
    reason = None
    if error:
        reason = error
    elif challenge:
        reason = "challenge_detected=true"
    elif status != 200:
        reason = f"HTTP {status}: {str(payload.get('error', ''))[:120]}"
    elif content_bytes < threshold:
        reason = f"内容只有 {content_bytes} 字节（门线 {threshold}）"
    return {
        "policy": policy,
        "status": status,
        "challenge_detected": challenge,
        "content_bytes": content_bytes,
        "passed": passed,
        "elapsed_ms": elapsed_ms,
        "identity_hash": payload.get("identity_hash"),
        "reason": reason,
    }


def summarize(out_dir: Path, corpus: list[dict], threshold: int, corpus_name: str) -> dict:
    sites = []
    for site in corpus:
        path = out_dir / f"{site['id']}.json"
        if not path.is_file():
            continue
        doc = json.loads(path.read_text(encoding="utf-8"))
        sites.append(doc)
    by_policy = {}
    for policy in POLICIES:
        by_policy[policy] = sum(1 for d in sites if d["policies"].get(policy, {}).get("passed"))
    best = sum(1 for d in sites if d.get("passed"))
    categories: dict[str, dict] = {}
    for doc in sites:
        row = categories.setdefault(doc.get("category") or "other",
                                    {"total": 0, "best": 0, **{p: 0 for p in POLICIES}})
        row["total"] += 1
        row["best"] += int(bool(doc.get("passed")))
        for policy in POLICIES:
            row[policy] += int(bool(doc["policies"].get(policy, {}).get("passed")))
    return {
        "schema_version": "1",
        "kind": "corpus",
        "corpus": corpus_name,
        "generated_at": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "total": len(sites),
        "expected_total": len(corpus),
        "threshold_bytes": threshold,
        "criterion": "HTTP 200 且无 challenge 且快照 ≥15KB 真内容",
        "policies": {
            policy: {
                "passed": by_policy[policy],
                "total": len(sites),
                "pass_rate_pct": round(100.0 * by_policy[policy] / len(sites), 1) if sites else 0.0,
            }
            for policy in POLICIES
        },
        "best_of": {
            "passed": best,
            "total": len(sites),
            "pass_rate_pct": round(100.0 * best / len(sites), 1) if sites else 0.0,
            "by_policy": {policy: by_policy[policy] for policy in POLICIES},
        },
        "categories": categories,
        "failed_sites": [d.get("site") for d in sites if not d.get("passed")],
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--service", required=True, help="policy=base_url[,policy=base_url]")
    parser.add_argument("--corpus", default=str(DEFAULT_CORPUS))
    parser.add_argument("--out", default=str(DEFAULT_OUT))
    parser.add_argument("--policies", default="economy,stealth")
    parser.add_argument("--only", default="", help="comma separated site ids")
    parser.add_argument("--settle-ms", type=int, default=0, help="default: corpus file's settle_ms")
    parser.add_argument("--timeout", type=float, default=30.0, help="per render HTTP timeout (s)")
    parser.add_argument("--threshold-bytes", type=int, default=0)
    parser.add_argument("--resume", action="store_true", help="skip sites that already have all policies")
    args = parser.parse_args()

    services = parse_service_map(args.service)
    policies = [p.strip() for p in args.policies.split(",") if p.strip()]
    corpus_doc = json.loads(Path(args.corpus).read_text(encoding="utf-8"))
    corpus_name = Path(args.corpus).name
    corpus = corpus_doc["sites"]
    settle_ms = args.settle_ms or int(corpus_doc.get("settle_ms", 0))
    threshold = args.threshold_bytes or int(corpus_doc.get("threshold_bytes", THRESHOLD_BYTES))
    only = {s.strip() for s in args.only.split(",") if s.strip()}
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)

    for index, site in enumerate(corpus, 1):
        if only and site["id"] not in only:
            continue
        path = out_dir / f"{site['id']}.json"
        doc = None
        if args.resume and path.is_file():
            doc = json.loads(path.read_text(encoding="utf-8"))
            if not all(p in doc.get("policies", {}) for p in policies):
                doc = None
        if doc is None:
            doc = {
                "schema_version": "1",
                "kind": "corpus",
                "site": site["id"],
                "domain": site.get("domain") or site["url"],
                "url": site.get("final_url") or site["url"],
                "category": site.get("category") or "other",
                "captured_at": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                "threshold_bytes": threshold,
                "policies": {},
                "best_policy": None,
                "passed": False,
            }
        for policy in policies:
            if policy in doc["policies"]:
                continue
            status, elapsed_ms, payload, error = render(
                services[policy], site.get("final_url") or site["url"], policy, settle_ms, args.timeout)
            doc["policies"][policy] = sample(policy, status, elapsed_ms, payload, error, threshold)
            print(f"[{policy}] {index:>3}/{len(corpus)} {site['id']:<28} "
                  f"{'OK ' if doc['policies'][policy]['passed'] else 'RED'} "
                  f"status={status} bytes={doc['policies'][policy]['content_bytes']} "
                  f"{doc['policies'][policy]['reason'] or ''}", flush=True)
        passed_policies = [(doc["policies"][p]["content_bytes"], p) for p in doc["policies"]
                           if doc["policies"][p]["passed"]]
        doc["passed"] = bool(passed_policies)
        doc["best_policy"] = max(passed_policies)[1] if passed_policies else None
        path.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    summary = summarize(out_dir, corpus, threshold, corpus_name)
    (out_dir / "summary.json").write_text(json.dumps(summary, indent=2, ensure_ascii=False) + "\n",
                                          encoding="utf-8")
    print(f"corpus: best-of {summary['best_of']['passed']}/{summary['best_of']['total']} "
          f"(economy {summary['policies']['economy']['passed']}, "
          f"stealth {summary['policies']['stealth']['passed']})", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
