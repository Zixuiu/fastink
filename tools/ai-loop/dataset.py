#!/usr/bin/env python3
"""ai-detect-loop 数据资产：把 seed x site x verdict x 卡点阶段 x engine 版本落成 SQLite / JSON。

输入是 `bench/detection/results/<policy>/<seed>/<site>.json`（逐份结果）和
`bench/detection/loop/<date>/<policy>.json`（每轮闭环记录），输出：

  bench/detection/dataset.sqlite   规范化三表：runs / site_results / red_items
  bench/detection/dataset.json     同一份数据的扁平 JSON（便于不装 sqlite 的地方读）
  bench/detection/baseline-<date>.json  第 0 天基线摘要（`baseline` 子命令）

用法：
    python3 tools/ai-loop/dataset.py build \\
        --detection-root bench/detection \\
        --sqlite bench/detection/dataset.sqlite \\
        --json bench/detection/dataset.json
    python3 tools/ai-loop/dataset.py baseline --date 2027-01-02

只用标准库（sqlite3 / json / pathlib）。
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sqlite3
import time
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
DEFAULT_ROOT = REPO / "bench" / "detection"
SCHEMA_SQL = DEFAULT_ROOT / "schema" / "dataset.sql"

POLICIES = ("economy", "stealth")
SITES = ("creepjs", "browserscan", "fingerprintjs", "sannysoft", "amiunique")
STAGES = ("none", "challenge", "network", "render", "extract", "detect", "unknown")


def load_json(path: Path):
    if not path.is_file():
        return None
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except ValueError:
        return None


def engine_version_from_cargo() -> str:
    path = REPO / "rust" / "Cargo.toml"
    if not path.is_file():
        return ""
    for line in path.read_text(encoding="utf-8").splitlines():
        stripped = line.strip()
        if stripped.startswith("version") and "=" in stripped:
            return stripped.split("=", 1)[1].strip().strip('"')
    return ""


def derive_blocker_stage(result: dict) -> str:
    """结果里已经写了 blocker_stage 就直接用；旧数据按同一口径补出来。"""
    stage = result.get("blocker_stage")
    if stage in STAGES:
        return stage
    verdict = result.get("verdict")
    if verdict == "pass":
        return "none"
    if verdict == "blocked":
        return "challenge"
    text = " ".join(str(result.get(key) or "") for key in ("error", "notes")).lower()
    red_ids = [item.get("id", "") for item in (result.get("red_items") or [])]
    if verdict == "error":
        if any(key in text for key in ("timeout", "timed out", "connect", "network", "dns", "refused", "unreachable")):
            return "network"
        if any(key in text for key in ("extract", "parse", "解析", "no result")):
            return "extract"
        if any(key in text for key in ("http ", "status", "snapshot", "render", "页面")):
            return "render"
        return "unknown"
    if any(red_id.endswith(".missing") for red_id in red_ids):
        return "extract"
    return "detect"


def loop_record_for(root: Path, date: str, policy: str) -> tuple[dict | None, str | None]:
    exact = root / "loop" / date / f"{policy}.json"
    doc = load_json(exact)
    if doc:
        return doc, f"bench/detection/loop/{date}/{policy}.json"
    candidates = sorted((root / "loop").glob(f"*/{policy}.json"))
    if candidates:
        latest = candidates[-1]
        return load_json(latest), f"bench/detection/loop/{latest.parent.name}/{policy}.json"
    return None, None


def collect(root: Path) -> tuple[list[dict], list[dict]]:
    """返回 (runs, rows)。rows 一行对应一份 seed x site 结果。"""
    default_version = engine_version_from_cargo()
    runs: dict[str, dict] = {}
    rows: list[dict] = []

    results_dir = root / "results"
    for policy_dir in sorted(results_dir.glob("*")):
        if not policy_dir.is_dir() or policy_dir.name not in POLICIES:
            continue
        policy = policy_dir.name
        for seed_dir in sorted(p for p in policy_dir.iterdir() if p.is_dir()):
            seed = seed_dir.name
            for path in sorted(seed_dir.glob("*.json")):
                result = load_json(path)
                if not isinstance(result, dict) or result.get("site") not in SITES:
                    continue
                site = result["site"]
                captured_at = result.get("captured_at") or ""
                date = captured_at[:10] if len(captured_at) >= 10 else "unknown"
                loop_doc, loop_source = loop_record_for(root, date, policy)
                loop_engine = (loop_doc or {}).get("engine") or {}
                result_engine = result.get("engine") or {}
                engine_version = result_engine.get("version") or loop_engine.get("version") or default_version
                engine_commit = result_engine.get("commit") or loop_engine.get("commit")
                run_id = f"{date}-{policy}"
                if run_id not in runs:
                    runs[run_id] = {
                        "run_id": run_id,
                        "date": date,
                        "policy": policy,
                        "engine_name": result_engine.get("binary") or loop_engine.get("name") or "fastink-engine",
                        "engine_version": engine_version,
                        "engine_commit": engine_commit,
                        "chrome_fixture_version": loop_engine.get("chrome_fixture_version"),
                        "generated_at": (loop_doc or {}).get("generated_at"),
                        "source_loop": loop_source,
                    }
                metrics = result.get("metrics") or {}
                rows.append({
                    "run_id": run_id,
                    "date": date,
                    "policy": policy,
                    "seed": result.get("seed") or seed,
                    "site": site,
                    "url": result.get("url") or "",
                    "verdict": result.get("verdict") or "error",
                    "blocker_stage": derive_blocker_stage(result),
                    "engine_version": engine_version,
                    "engine_commit": engine_commit,
                    "chrome_fixture_version": runs[run_id]["chrome_fixture_version"],
                    "captured_at": captured_at,
                    "lies": metrics.get("lies"),
                    "anomalies": metrics.get("anomalies"),
                    "failed_rows": metrics.get("failed_rows"),
                    "warn_rows": metrics.get("warn_rows"),
                    "unique_flag": None if metrics.get("unique") is None else int(bool(metrics.get("unique"))),
                    "fingerprint_hash": metrics.get("fingerprint_hash"),
                    "error": result.get("error"),
                    "notes": result.get("notes"),
                    "red_items": result.get("red_items") or [],
                    "source": str(path.relative_to(REPO)) if str(path).startswith(str(REPO)) else str(path),
                })
    rows.sort(key=lambda row: (row["date"], row["policy"], row["seed"], row["site"]))
    return [runs[key] for key in sorted(runs)], rows


def build_sqlite(sqlite_path: Path, runs: list[dict], rows: list[dict]) -> None:
    sqlite_path.parent.mkdir(parents=True, exist_ok=True)
    if sqlite_path.exists():
        sqlite_path.unlink()
    conn = sqlite3.connect(sqlite_path)
    try:
        conn.executescript(SCHEMA_SQL.read_text(encoding="utf-8"))
        conn.executemany(
            "INSERT INTO runs (run_id, date, policy, engine_name, engine_version, engine_commit,"
            " chrome_fixture_version, generated_at, source_loop)"
            " VALUES (:run_id, :date, :policy, :engine_name, :engine_version, :engine_commit,"
            " :chrome_fixture_version, :generated_at, :source_loop)",
            runs,
        )
        for row in rows:
            cursor = conn.execute(
                "INSERT INTO site_results (run_id, seed, site, url, verdict, blocker_stage,"
                " engine_version, engine_commit, captured_at, lies, anomalies, failed_rows,"
                " warn_rows, unique_flag, fingerprint_hash, error, notes)"
                " VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                (
                    row["run_id"], row["seed"], row["site"], row["url"], row["verdict"],
                    row["blocker_stage"], row["engine_version"], row["engine_commit"],
                    row["captured_at"], row["lies"], row["anomalies"], row["failed_rows"],
                    row["warn_rows"], row["unique_flag"], row["fingerprint_hash"],
                    row["error"], row["notes"],
                ),
            )
            for item in row["red_items"]:
                conn.execute(
                    "INSERT INTO red_items (result_id, red_id, label, severity, detail)"
                    " VALUES (?, ?, ?, ?, ?)",
                    (
                        cursor.lastrowid,
                        item.get("id", ""),
                        item.get("label", ""),
                        item.get("severity", "low"),
                        item.get("detail"),
                    ),
                )
        conn.commit()
    finally:
        conn.close()


def summarize(rows: list[dict]) -> dict:
    by_verdict = Counter(row["verdict"] for row in rows)
    by_stage = Counter(row["blocker_stage"] for row in rows)
    by_site: dict[str, dict] = {}
    for row in rows:
        bucket = by_site.setdefault(row["site"], {"samples": 0, "by_verdict": Counter(), "by_stage": Counter()})
        bucket["samples"] += 1
        bucket["by_verdict"][row["verdict"]] += 1
        bucket["by_stage"][row["blocker_stage"]] += 1
    for bucket in by_site.values():
        bucket["by_verdict"] = dict(bucket["by_verdict"])
        bucket["by_stage"] = dict(bucket["by_stage"])
    return {
        "samples": len(rows),
        "seeds": len({(row["policy"], row["seed"]) for row in rows}),
        "by_verdict": dict(by_verdict),
        "by_blocker_stage": dict(by_stage),
        "by_site": by_site,
    }


def build_json(json_path: Path, runs: list[dict], rows: list[dict]) -> None:
    payload = {
        "schema_version": 1,
        "kind": "detection-dataset",
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "description": "seed x site x verdict x blocker_stage x engine version（数据来自真实检测，非示例）",
        "runs": runs,
        "summary": summarize(rows),
        "rows": [
            {
                key: row[key]
                for key in (
                    "run_id", "date", "policy", "seed", "site", "url", "verdict", "blocker_stage",
                    "engine_version", "engine_commit", "chrome_fixture_version", "captured_at",
                    "lies", "anomalies", "failed_rows", "warn_rows", "unique_flag",
                    "fingerprint_hash", "error", "notes", "red_items", "source",
                )
            }
            for row in rows
        ],
    }
    json_path.parent.mkdir(parents=True, exist_ok=True)
    json_path.write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def file_sha256(path: Path) -> str:
    if not path.is_file():
        return ""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_baseline(root: Path, date: str, sqlite_path: Path, json_path: Path, out: Path) -> dict:
    """第 0 天（或指定日期）基线：汇总当天所有 policy 的闭环记录与 seed x site 结果。"""
    runs, rows = collect(root)
    day_rows = [row for row in rows if row["date"] == date]
    day_runs = [run for run in runs if run["date"] == date]
    policies: dict[str, dict] = {}
    for policy in POLICIES:
        loop_doc, _ = loop_record_for(root, date, policy)
        policy_rows = [row for row in day_rows if row["policy"] == policy]
        if not loop_doc and not policy_rows:
            continue
        entry = {"seed_site_samples": len(policy_rows), "summary": summarize(policy_rows)}
        if loop_doc:
            entry.update({
                key: loop_doc.get(key)
                for key in (
                    "engine", "chrome_fixture", "detection_sites", "antibot_sites",
                    "checks", "skipped",
                )
                if key in loop_doc
            })
        policies[policy] = entry
    baseline = {
        "schema_version": 1,
        "kind": "detection-baseline",
        "date": date,
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "engine": (day_runs[0] if day_runs else {}),
        "summary": summarize(day_rows),
        "policies": policies,
        "dataset": {
            "sqlite": str(sqlite_path.relative_to(REPO)) if str(sqlite_path).startswith(str(REPO)) else str(sqlite_path),
            "sqlite_sha256": file_sha256(sqlite_path),
            "json": str(json_path.relative_to(REPO)) if str(json_path).startswith(str(REPO)) else str(json_path),
            "json_sha256": file_sha256(json_path),
        },
    }
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(baseline, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return baseline


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="ai-detect-loop 数据资产（SQLite / JSON / baseline）")
    sub = parser.add_subparsers(dest="command", required=True)

    build = sub.add_parser("build", help="从 bench/detection/results 生成 SQLite + JSON")
    build.add_argument("--detection-root", default=str(DEFAULT_ROOT))
    build.add_argument("--sqlite", default=str(DEFAULT_ROOT / "dataset.sqlite"))
    build.add_argument("--json", dest="json_out", default=str(DEFAULT_ROOT / "dataset.json"))

    base = sub.add_parser("baseline", help="生成 baseline-<date>.json")
    base.add_argument("--date", required=True)
    base.add_argument("--detection-root", default=str(DEFAULT_ROOT))
    base.add_argument("--out", default="")
    base.add_argument("--sqlite", default=str(DEFAULT_ROOT / "dataset.sqlite"))
    base.add_argument("--json", dest="json_out", default=str(DEFAULT_ROOT / "dataset.json"))

    args = parser.parse_args(argv)
    root = Path(args.detection_root)
    if args.command == "build":
        runs, rows = collect(root)
        build_sqlite(Path(args.sqlite), runs, rows)
        build_json(Path(args.json_out), runs, rows)
        summary = summarize(rows)
        print(f"dataset: {len(rows)} rows, {len(runs)} runs -> {args.sqlite} / {args.json_out}")
        print(f"verdicts: {summary['by_verdict']}  stages: {summary['by_blocker_stage']}")
        return 0

    date = args.date
    out = Path(args.out) if args.out else root / f"baseline-{date}.json"
    runs, rows = collect(root)
    build_sqlite(Path(args.sqlite), runs, rows)
    build_json(Path(args.json_out), runs, rows)
    baseline = write_baseline(root, date, Path(args.sqlite), Path(args.json_out), out)
    print(f"baseline: {out}  samples={baseline['summary']['samples']}  verdicts={baseline['summary']['by_verdict']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
