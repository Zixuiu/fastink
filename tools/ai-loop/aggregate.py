#!/usr/bin/env python3
"""Fold one detect-loop run into the bench/detection data set.

Two outputs:

  1. `bench/detection/results/<policy>/<seed>/<site>.json` — one seed x site
     result per detection page, following
     `bench/detection/schema/detection-result.schema.json` (the layout owned by
     `bench/detection/README.md`). Written from `rust/benchmark.py`'s detection
     group output, so the loop feeds the same data set the benchmark uses.
  2. `bench/detection/loop/<date>/<policy>.json` + `red-items.json` — loop level
     record (antibot pass rate, v8 / layout / memory checks, Chrome fixture
     drift, skipped steps) and the merged red items `file_issues.py` turns into
     issues.

Raw inputs it understands (all optional, missing ones are simply skipped):

  raw/chrome-stable.json          tools/ai-loop/chrome_fixture.py output
  raw/v8-<policy>.json            tools/v8_behavior_probe.py --json
  raw/layout-diff.json            tools/layout_diff.py out dir payload
  raw/benchmark-<policy>.json     rust/benchmark.py --group detection,antibot --out
  raw/antibot-<policy>-<n>.json   tools/anti-detect-validation/bench.py --out
  raw/memory-gate-<policy>.json   tools/fingerprint-baseline/memory_gate.py gate json
  raw/baseline-<policy>.json      tools/fingerprint-baseline/run_baseline.py --out
  skipped.jsonl                   {"tool": ..., "reason": ...} per line

Standard library only.
"""

from __future__ import annotations

import argparse
import json
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
DETECTION_DIR = REPO / "bench" / "detection"
DEFAULT_GATES = DETECTION_DIR / "gates.json"
DEFAULT_FIXTURE = DETECTION_DIR / "fixtures" / "chrome-stable.json"
DEFAULT_BENCH_SITES = REPO / "rust" / "bench_sites.json"
DEFAULT_SITES = DETECTION_DIR / "sites.json"
POLICIES = ("economy", "stealth")
DETECTION_SITES = ("creepjs", "browserscan", "fingerprintjs", "sannysoft", "amiunique")

METRIC_KEYS = (
    "lies",
    "blocked",
    "trust_score",
    "fingerprint_hash",
    "unique",
    "anomalies",
    "failed_rows",
    "warn_rows",
)


def load_json(path: Path):
    if not path.is_file():
        return None
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except ValueError:
        return None


def load_text(path: Path) -> str:
    if not path.is_file():
        return ""
    return path.read_text(encoding="utf-8")


def load_skipped(directory: Path) -> list[dict]:
    path = directory / "skipped.jsonl"
    if not path.is_file():
        return []
    items = []
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line:
            continue
        try:
            items.append(json.loads(line))
        except ValueError:
            items.append({"tool": "unknown", "reason": line})
    return items


def slug(value: str) -> str:
    return "".join(ch if ch.isalnum() or ch in "-_" else "-" for ch in value).strip("-")


def seed_name(value: str | None, index: int) -> str:
    if value and all(ch.isalnum() or ch in "._-" for ch in value):
        return value
    if value:
        return slug(value)[:48] or f"seed-{index:04d}"
    return f"seed-{index:04d}"


class RedItems:
    """One entry per fingerprint; policies and details are merged."""

    def __init__(self) -> None:
        self.items: dict[str, dict] = {}

    def add(self, fingerprint, tool, severity, title, what="", policy=None, detail=None) -> None:
        entry = self.items.get(fingerprint)
        if entry is None:
            entry = {
                "fingerprint": fingerprint,
                "tool": tool,
                "severity": severity,
                "title": title,
                "what": what,
                "policies": [],
                "details": [],
                "issue_title": f"[ai-detect] {fingerprint} — {title}",
            }
            self.items[fingerprint] = entry
        if policy and policy not in entry["policies"]:
            entry["policies"].append(policy)
        if detail is not None:
            entry["details"].append({"policy": policy, **detail})

    def sorted(self) -> list[dict]:
        order = {"fail": 0, "warn": 1}
        return sorted(self.items.values(), key=lambda it: (order.get(it["severity"], 9), it["fingerprint"]))


# ---------------------------------------------------------------------------
# Chrome Stable fixture
# ---------------------------------------------------------------------------


def check_chrome_fixture(raw_dir: Path, fixture_path: Path, red: RedItems) -> dict:
    observed = load_json(raw_dir / "chrome-stable.json")
    expected = load_json(fixture_path) or {}
    if observed is None:
        return {"verdict": "skip", "reason": "chrome-stable.json not fetched"}
    drift_fields = [f for f in ("version", "major", "ua") if expected.get(f) != observed.get(f)]
    for key, value in (observed.get("client_hints") or {}).items():
        if (expected.get("client_hints") or {}).get(key) != value:
            drift_fields.append(f"client_hints.{key}")
    tls_verified = bool((observed.get("tls") or {}).get("verified"))
    if drift_fields:
        red.add(
            "chrome-stable:version-drift",
            "tools/ai-loop/chrome_fixture.py",
            "warn",
            "Chrome Stable 身份已变化，需要对齐 UA / Client Hints",
            what=f"仓库 fixture 是 {expected.get('version')}，最新 Stable 是 {observed.get('version')}",
            detail={"expected": expected.get("version"), "observed": observed.get("version"), "fields": drift_fields},
        )
    if not tls_verified:
        red.add(
            "chrome-stable:tls-unverified",
            "tools/ai-loop/chrome_fixture.py",
            "warn",
            "新 Chrome 大版本的 TLS 指纹未实测",
            what=(
                f"Chrome {observed.get('major')} 不在已实测版本 "
                f"{(expected.get('tls') or {}).get('measured_versions')} 里，JA4 需要重新实测"
            ),
            detail={"major": observed.get("major"), "tls": observed.get("tls")},
        )
    return {
        "verdict": "pass" if not drift_fields and tls_verified else "warn",
        "version": observed.get("version"),
        "major": observed.get("major"),
        "expected_version": expected.get("version"),
        "expected_major": expected.get("major"),
        "tls_verified": tls_verified,
        "drift_fields": drift_fields,
    }


# ---------------------------------------------------------------------------
# v8 behaviour probe / layout diff
# ---------------------------------------------------------------------------


def check_v8(raw_dir: Path, policy: str, red: RedItems) -> dict | None:
    doc = load_json(raw_dir / f"v8-{policy}.json")
    if doc is None:
        return None
    failures = [r for r in doc.get("results", []) if not r.get("pass")]
    for item in failures:
        actual = item.get("actual")
        if "error" in item:
            actual = f"error: {item['error']}"
        red.add(
            f"v8:{item['id']}",
            "tools/v8_behavior_probe.py",
            "fail",
            f"V8 行为差异 {item['group']} / {item['id']}",
            what=item.get("what", ""),
            policy=policy,
            detail={
                "expect": item.get("expect"),
                "actual": actual,
                "repro": f"python3 tools/v8_behavior_probe.py --base-url <FASTINK_BASE_URL> --policy {policy} --only {item['id'].split('.')[0]}",
            },
        )
    return {
        "total": doc.get("total"),
        "pass": doc.get("pass"),
        "fail": doc.get("fail"),
        "verdict": "pass" if not failures else "fail",
        "red_items": [f"v8:{r['id']}" for r in failures],
    }


def check_layout(raw_dir: Path, red: RedItems) -> dict | None:
    doc = load_json(raw_dir / "layout-diff.json")
    if doc is None:
        return None
    pages = doc.get("pages", [])
    failed = [p for p in pages if p.get("failed") or p.get("error")]
    for page in failed:
        name = page.get("page") or page.get("url") or "unknown"
        red.add(
            f"layout:{slug(str(name))}",
            "tools/layout_diff.py",
            "fail",
            f"layout 差异超 2px：{name}",
            what=page.get("error") or f"max_px={page.get('max_px')}",
            detail={"url": page.get("url"), "max_px": page.get("max_px"), "error": page.get("error")},
        )
    return {
        "pages": len(pages),
        "failed_pages": len(failed),
        "verdict": "pass" if not failed else "fail",
        "red_items": [f"layout:{slug(str(p.get('page') or p.get('url') or 'unknown'))}" for p in failed],
    }


# ---------------------------------------------------------------------------
# seed x site results (bench/detection/results/<policy>/<seed>/<site>.json)
# ---------------------------------------------------------------------------


def detection_urls() -> dict[str, str]:
    doc = load_json(DEFAULT_BENCH_SITES) or {}
    urls = {}
    for name, site in (doc.get("detection") or {}).items():
        if site.get("url"):
            urls[name] = site["url"]
    listed = load_json(DEFAULT_SITES) or {}
    for site in listed.get("sites", []):
        urls.setdefault(site["id"], site["url"])
    return urls


def blank_metrics() -> dict:
    return {key: None for key in METRIC_KEYS}


def judge_detection_site(site: str, last: dict, gates: dict) -> tuple[str, list[dict], dict, str]:
    """Return (verdict, red_items, metrics, notes) for one seed x site run."""
    extracted = last.get("extracted") or {}
    metrics = blank_metrics()
    notes = ""
    if last.get("status") != 200:
        return "error", [], metrics, f"HTTP {last.get('status')}"
    if last.get("challenge_detected"):
        return "blocked", [], metrics, "challenge_detected=true，页面没出结论"

    if site == "creepjs":
        lies = extracted.get("lies")
        if isinstance(lies, int):
            metrics["lies"] = lies
            limit = int((gates.get("creepjs") or {}).get("lies_max", 5))
            if lies >= limit:
                return "fail", [{
                    "id": "creepjs.lies.threshold",
                    "label": "lies >= 验收线",
                    "severity": "high",
                    "detail": f"lies={lies}，验收线 < {limit}",
                }], metrics, ""
            return "pass", [], metrics, ""
        notes = "页面没解析出 lies（见 raw/benchmark-*.json 的原始文本）"
        return "fail", [{
            "id": "creepjs.lies.missing",
            "label": "CreepJS 没出 lies 结论",
            "severity": "high",
            "detail": notes,
        }], metrics, notes

    if site == "fingerprintjs":
        visitor = extracted.get("visitor_id")
        metrics["fingerprint_hash"] = visitor
        if visitor:
            return "pass", [], metrics, ""
        return "fail", [{
            "id": "fingerprintjs.hash.missing",
            "label": "没拿到 FingerprintJS 访客哈希",
            "severity": "high",
            "detail": "页面没有出 visitor identifier",
        }], metrics, ""

    notes = "文本抽取，未逐项解析红项；逐项结果看 raw/benchmark-*.json"
    return "pass", [], metrics, notes


def blocker_stage(verdict: str, red_items: list[dict], notes: str) -> str:
    """Coarse stage where a seed x site run stopped: none/challenge/network/render/extract/detect/unknown."""
    if verdict == "pass":
        return "none"
    if verdict == "blocked":
        return "challenge"
    lowered = (notes or "").lower()
    if verdict == "error":
        if any(key in lowered for key in ("timeout", "timed out", "connect", "network", "dns", "refused", "unreachable")):
            return "network"
        if any(key in lowered for key in ("extract", "parse", "解析", "no result")):
            return "extract"
        if any(key in lowered for key in ("http ", "status", "snapshot", "render", "页面")):
            return "render"
        return "unknown"
    if any(item.get("id", "").endswith(".missing") for item in red_items):
        return "extract"
    return "detect"


def engine_version_from_cargo() -> str:
    toml = load_text(REPO / "rust" / "Cargo.toml")
    for line in toml.splitlines():
        stripped = line.strip()
        if stripped.startswith("version") and "=" in stripped:
            return stripped.split("=", 1)[1].strip().strip('"')
    return ""


def write_seed_results(layout_root: Path, doc: dict, policy: str, gates: dict, commit: str,
                       engine_version: str = "") -> dict:
    """Write results/<policy>/<seed>/<site>.json and return the per-site aggregate."""
    urls = detection_urls()
    captured_at = doc.get("timestamp") or time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    aggregate: dict[str, dict] = {}

    for site_name, site in ((doc.get("detection") or {}).get("sites") or {}).items():
        if site_name not in DETECTION_SITES:
            continue
        bucket = aggregate.setdefault(site_name, {"samples": 0, "ok": 0, "failed": 0, "blocked": 0,
                                                  "error": 0, "verdict": "pass", "lies_values": []})
        for index, record in enumerate(site.get("records") or []):
            runs = record.get("runs") or []
            if not runs:
                continue
            last = runs[-1]
            seed = seed_name(last.get("identity_hash"), index)
            verdict, red_items, metrics, notes = judge_detection_site(site_name, last, gates)
            payload = {
                "schema_version": "1",
                "seed": seed,
                "policy": policy,
                "site": site_name,
                "url": urls.get(site_name, site.get("url") or ""),
                "captured_at": captured_at,
                "engine": {"binary": "fastink-engine", "version": engine_version or None, "commit": commit or None},
                "verdict": verdict,
                "blocker_stage": blocker_stage(verdict, red_items, notes),
                "red_items": red_items,
                "metrics": metrics,
                "artifact": None,
                "error": notes if verdict in ("blocked", "error") else None,
                "notes": notes,
            }
            out = layout_root / "results" / policy / seed / f"{site_name}.json"
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

            bucket["samples"] += 1
            if verdict == "pass":
                bucket["ok"] += 1
            elif verdict == "blocked":
                bucket["blocked"] += 1
                bucket["failed"] += 1
            elif verdict == "error":
                bucket["error"] += 1
                bucket["failed"] += 1
            else:
                bucket["failed"] += 1
            if isinstance(metrics.get("lies"), int):
                bucket["lies_values"].append(metrics["lies"])
            if verdict != "pass":
                bucket["verdict"] = "fail"

    # fingerprintjs distinct / stable summary from rust/benchmark.py
    fingerprint = doc.get("fingerprintjs") or {}
    if fingerprint and "fingerprintjs" in aggregate:
        aggregate["fingerprintjs"].update({
            "distinct": fingerprint.get("distinct"),
            "profiles": fingerprint.get("profiles"),
            "stable_per_profile": fingerprint.get("stable_per_profile"),
            "all_distinct": fingerprint.get("all_distinct"),
        })
    for name, entry in aggregate.items():
        entry["pass_rate"] = round(entry["ok"] / entry["samples"], 4) if entry["samples"] else 0.0
        if entry["lies_values"]:
            entry["lies_max"] = max(entry["lies_values"])
        entry.pop("lies_values", None)
    return aggregate


def sites_from_benchmark_antibot(doc: dict) -> dict:
    out: dict[str, dict] = {}
    for name, site in ((doc.get("antibot") or {}).get("sites") or {}).items():
        runs = int(site.get("runs") or 0)
        passed = int(site.get("passed") or 0)
        if not runs:
            continue
        out[name] = {
            "samples": runs,
            "ok": passed,
            "pass_rate": round(passed / runs, 4),
            "challenge_detected": int(site.get("challenge_detected") or 0),
        }
    return out


def sites_from_antibot_bench(raw_dir: Path, policy: str) -> dict:
    out: dict[str, dict] = {}
    for path in sorted(raw_dir.glob(f"antibot-{policy}-*.json")):
        doc = load_json(path) or {}
        for name, records in (doc.get("pages") or {}).items():
            bucket = out.setdefault(name, {"samples": 0, "ok": 0, "challenge_detected": 0})
            for record in records:
                bucket["samples"] += 1
                if record.get("status") == 200 and not record.get("error"):
                    bucket["ok"] += 1
                if record.get("challenge_detected"):
                    bucket["challenge_detected"] += 1
    for bucket in out.values():
        bucket["pass_rate"] = round(bucket["ok"] / bucket["samples"], 4) if bucket["samples"] else 0.0
    return out


def apply_gates(sites: dict, policy: str, gates: dict, red: RedItems) -> None:
    """Antibot pass-rate gates and detection-site red items."""
    antibot_gates = gates.get("antibot") or {}
    for name, entry in sites.items():
        if "pass_rate" not in entry:
            continue
        gate = (antibot_gates.get(name) or {}).get("min_pass_rate")
        if gate is None:
            if entry.get("verdict") != "pass":
                red.add(
                    f"site:{name}",
                    "rust/benchmark.py",
                    "fail",
                    f"{name} 有 seed 没通过",
                    what=f"{policy}: {entry['ok']}/{entry['samples']} 通过",
                    policy=policy,
                    detail={"ok": entry["ok"], "samples": entry["samples"]},
                )
            continue
        entry["gate"] = gate
        passed = entry["pass_rate"] >= gate
        entry["verdict"] = "pass" if passed else "fail"
        if not passed:
            red.add(
                f"site:{name}",
                "rust/benchmark.py",
                "fail",
                f"{name} 通过率低于门线",
                what=f"{policy} 通过率 {entry['pass_rate']:.0%}，门线 {gate:.0%}（{entry['ok']}/{entry['samples']}）",
                policy=policy,
                detail={"pass_rate": entry["pass_rate"], "gate": gate, "ok": entry["ok"], "samples": entry["samples"]},
            )


# ---------------------------------------------------------------------------
# memory
# ---------------------------------------------------------------------------


def memory_from(raw_dir: Path, policy: str) -> dict | None:
    gate = load_json(raw_dir / f"memory-gate-{policy}.json")
    if gate:
        metrics = gate.get("metrics") or {}
        return {
            "source": f"raw/memory-gate-{policy}.json",
            "pss_mb": None,
            "rss_mb": {
                "steady_median": metrics.get("steady_median"),
                "steady_max": metrics.get("steady_max"),
                "peak_median": metrics.get("peak_median"),
                "peak_max": metrics.get("peak_max"),
            },
            "gate": gate.get("gate"),
            "verdict": "pass" if gate.get("verdict") == "PASS" else "fail",
        }
    baseline = load_json(raw_dir / f"baseline-{policy}.json")
    if baseline:
        summary = baseline.get("summary") or {}
        return {
            "source": f"raw/baseline-{policy}.json",
            "pss_mb": None,
            "rss_mb": {
                "steady_median": (summary.get("rss_after_probe_mb") or {}).get("median"),
                "steady_max": (summary.get("rss_after_probe_mb") or {}).get("max"),
                "peak_median": (summary.get("rss_peak_mb") or {}).get("median"),
                "peak_max": (summary.get("rss_peak_mb") or {}).get("max"),
            },
            "verdict": "pass",
        }
    return None


def memory_red_items(memory: dict | None, policy: str, red: RedItems) -> None:
    if not memory or memory.get("verdict") == "pass":
        return
    metrics = memory.get("rss_mb") or {}
    red.add(
        f"memory:{policy}",
        "tools/fingerprint-baseline/memory_gate.py",
        "fail",
        f"{policy} 内存门线超线",
        what=f"steady_max={metrics.get('steady_max')} MiB peak_max={metrics.get('peak_max')} MiB",
        policy=policy,
        detail={"rss_mb": metrics, "gate": memory.get("gate")},
    )


# ---------------------------------------------------------------------------
# main
# ---------------------------------------------------------------------------


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--dir", required=True, help="bench/detection/loop/<date> directory")
    parser.add_argument("--date", default="", help="date label (default: directory name)")
    parser.add_argument("--commit", default="", help="engine commit sha for the records")
    parser.add_argument("--detection-root", default=str(DETECTION_DIR),
                        help="bench/detection root where results/ and loop/ live")
    parser.add_argument("--gates", default=str(DEFAULT_GATES))
    parser.add_argument("--fixture", default=str(DEFAULT_FIXTURE))
    args = parser.parse_args(argv)

    directory = Path(args.dir)
    raw_dir = directory / "raw"
    raw_dir.mkdir(parents=True, exist_ok=True)
    layout_root = Path(args.detection_root)
    date = args.date or directory.name
    gates = load_json(Path(args.gates)) or {}
    red = RedItems()
    skipped = load_skipped(directory)
    engine_version = engine_version_from_cargo()

    chrome = check_chrome_fixture(raw_dir, Path(args.fixture), red)
    layout = check_layout(raw_dir, red)

    written_policies = []
    seed_files = 0
    for policy in POLICIES:
        v8 = check_v8(raw_dir, policy, red)
        benchmark = load_json(raw_dir / f"benchmark-{policy}.json")
        seed_sites: dict = {}
        antibot_sites: dict = {}
        if benchmark:
            seed_sites = write_seed_results(layout_root, benchmark, policy, gates, args.commit, engine_version)
            seed_files += sum(entry["samples"] for entry in seed_sites.values())
            antibot_sites = sites_from_benchmark_antibot(benchmark)
        for name, entry in sites_from_antibot_bench(raw_dir, policy).items():
            bucket = antibot_sites.setdefault(name, {"samples": 0, "ok": 0, "challenge_detected": 0})
            bucket["samples"] += entry["samples"]
            bucket["ok"] += entry["ok"]
            bucket["challenge_detected"] += entry["challenge_detected"]
            bucket["pass_rate"] = round(bucket["ok"] / bucket["samples"], 4) if bucket["samples"] else 0.0

        apply_gates(seed_sites, policy, gates, red)
        apply_gates(antibot_sites, policy, gates, red)

        memory = memory_from(raw_dir, policy)
        memory_red_items(memory, policy, red)
        if not any([v8, benchmark, seed_sites, antibot_sites, memory]):
            continue

        record = {
            "schema_version": 1,
            "kind": "loop-record",
            "date": date,
            "generated_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "policy": policy,
            "engine": {
                "name": "fastink-engine",
                "version": engine_version or None,
                "commit": args.commit or None,
                "chrome_fixture_version": (load_json(raw_dir / "chrome-stable.json") or {}).get("version"),
            },
            "chrome_fixture": chrome,
            "detection_sites": seed_sites,
            "antibot_sites": antibot_sites,
            "checks": {"v8": v8, "layout": layout, "memory": memory},
            "skipped": skipped,
        }
        out = directory / f"{policy}.json"
        out.write_text(json.dumps(record, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        written_policies.append(policy)
        print(f"loop record: {out}  detection_sites={len(seed_sites)} antibot_sites={len(antibot_sites)}")

    if not written_policies:
        record = {
            "schema_version": 1,
            "kind": "loop-record",
            "date": date,
            "generated_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "policy": "economy",
            "engine": {"name": "fastink-engine", "commit": args.commit or None},
            "chrome_fixture": chrome,
            "detection_sites": {},
            "antibot_sites": {},
            "checks": {"v8": None, "layout": layout, "memory": None},
            "skipped": skipped,
        }
        out = directory / "economy.json"
        out.write_text(json.dumps(record, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"loop record: {out} (no probe output, only fixture / skip notes)")

    items = red.sorted()
    red_doc = {
        "schema_version": 1,
        "kind": "red-items",
        "date": date,
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "commit": args.commit or None,
        "total": len(items),
        "by_severity": {
            "fail": sum(1 for it in items if it["severity"] == "fail"),
            "warn": sum(1 for it in items if it["severity"] == "warn"),
        },
        "items": items,
    }
    red_path = directory / "red-items.json"
    red_path.write_text(json.dumps(red_doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    print(f"seed x site files: {seed_files}")
    print(f"red items: {red_doc['total']} (fail {red_doc['by_severity']['fail']}, warn {red_doc['by_severity']['warn']})")
    for item in items:
        print(f"  - [{item['severity']}] {item['fingerprint']}  {item['what']}")
    if skipped:
        print("skipped steps:")
        for entry in skipped:
            print(f"  - {entry.get('tool')}: {entry.get('reason')}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
