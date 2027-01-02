#!/usr/bin/env python3
"""Generate the README "policy x 检测项 x 通过率" table from results JSON.

Every number in the table is read from `bench/detection/results/**/*.json`:

  * detection stations  results/<policy>/<seed>/<site>.json   (run_matrix.py)
  * commercial sites    results/commercial/<policy>/<site>.json (run_commercial.py)
  * Cloudflare targets  results/cloudflare/<policy>/<site>.json (run_cloudflare.py)

The table is written into README.md between the two HTML comment markers
`<!-- BENCH_TABLE:BEGIN -->` and `<!-- BENCH_TABLE:END -->`.

Usage:
  python3 bench/detection/make_table.py --write
  python3 bench/detection/make_table.py --check
  python3 bench/detection/make_table.py --baseline bench/detection/benchmark-baseline-2027-01-02.json
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DEFAULT_RESULTS = HERE / "results"
DEFAULT_STATIONS = HERE / "stations.json"
DEFAULT_README = ROOT / "README.md"
BEGIN = "<!-- BENCH_TABLE:BEGIN -->"
END = "<!-- BENCH_TABLE:END -->"
POLICIES = ("economy", "stealth")


def load(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except Exception:
        return None


def latest_seed_docs(results_dir: Path, policy: str, station_ids: set[str]) -> dict[str, dict]:
    """The station-matrix run for a policy: of all seed directories, take the one
    that covers the most stations (ties: the newest `captured_at`). Older
    ai-loop seeds only carry the original five stations and are not this table's
    source."""
    policy_dir = results_dir / policy
    if not policy_dir.is_dir():
        return {}
    best = None  # (coverage, captured_at, docs)
    for seed_dir in sorted(p for p in policy_dir.iterdir() if p.is_dir()):
        docs = {}
        for path in seed_dir.glob("*.json"):
            doc = load(path)
            if isinstance(doc, dict) and doc.get("site") in station_ids:
                docs[doc["site"]] = doc
        if not docs:
            continue
        stamp = max(str(d.get("captured_at") or "") for d in docs.values())
        key = (len(docs), stamp)
        if best is None or key > best[:2]:
            best = (key[0], key[1], docs)
    return best[2] if best else {}


def station_rows(results_dir: Path, stations: list[dict]) -> list[dict]:
    rows = []
    station_ids = {station["id"] for station in stations}
    latest = {policy: latest_seed_docs(results_dir, policy, station_ids) for policy in POLICIES}
    for station in stations:
        cell = {}
        notes = []
        for policy in POLICIES:
            doc = latest[policy].get(station["id"])
            docs = [doc] if doc else []
            passed = sum(1 for d in docs if d.get("verdict") == "pass")
            total = len(docs)
            cell[policy] = (passed, total)
            for item in docs:
                ids = [r.get("id") for r in item.get("red_items") or []]
                if item.get("verdict") != "pass":
                    detail = ", ".join(ids) if ids else (item.get("notes") or item.get("verdict"))
                    notes.append(f"{policy}: {detail}")
        rows.append({"group": "检测站", "item": station["name"], "cells": cell, "note": "；".join(notes)})
    return rows


def commercial_rows(results_dir: Path) -> list[dict]:
    rows = []
    base = results_dir / "commercial"
    if not base.is_dir():
        return rows
    names = sorted({p.stem for d in base.iterdir() if d.is_dir() for p in d.glob("*.json")})
    for name in names:
        cell, notes = {}, []
        label = name
        for policy in POLICIES:
            doc = load(base / policy / f"{name}.json")
            if not isinstance(doc, dict):
                cell[policy] = (0, 0)
                continue
            label = doc.get("label") or label
            cell[policy] = (int(doc.get("passed", 0)), int(doc.get("runs", 0)))
            if doc.get("honest_red"):
                notes.append("诚实标红（已知过不了）")
            elif cell[policy][0] < cell[policy][1]:
                bad = [s.get("status") for s in doc.get("samples", []) if not s.get("passed")]
                notes.append(f"{policy} 未过：HTTP {bad}")
        rows.append({"group": "商业站", "item": label, "cells": cell, "note": "；".join(dict.fromkeys(notes))})
    return rows


def cloudflare_rows(results_dir: Path) -> list[dict]:
    rows = []
    base = results_dir / "cloudflare"
    if not base.is_dir():
        return rows
    names = sorted({p.stem for d in base.iterdir() if d.is_dir() for p in d.glob("*.json")})
    for name in names:
        cell = {}
        label = name
        notes = []
        for policy in POLICIES:
            doc = load(base / policy / f"{name}.json")
            if not isinstance(doc, dict):
                cell[policy] = (0, 0)
                continue
            label = doc.get("label") or label
            cell[policy] = (int(doc.get("passed", 0)), int(doc.get("runs", 0)))
            steps = doc.get("stuck_steps") or {}
            if steps:
                notes.append(f"{policy}: " + ", ".join(f"{k}={v}" for k, v in sorted(steps.items())))
        rows.append({"group": "Cloudflare", "item": label, "cells": cell, "note": "；".join(notes)})
    return rows


def fmt(cell: tuple[int, int]) -> str:
    passed, total = cell
    if not total:
        return "—"
    return f"{passed}/{total} · {round(100.0 * passed / total, 1)}%"


def build_table(results_dir: Path, stations: list[dict]) -> str:
    rows = station_rows(results_dir, stations) + commercial_rows(results_dir) + cloudflare_rows(results_dir)
    lines = [
        "| 组 | 检测项 | economy 通过率 | stealth 通过率 | 未通过项 / 说明 |",
        "| --- | --- | --- | --- | --- |",
    ]
    for row in rows:
        cells = [row["group"], row["item"], fmt(row["cells"]["economy"]), fmt(row["cells"]["stealth"]),
                 row["note"].replace("|", "/") or "—"]
        lines.append("| " + " | ".join(cells) + " |")
    return "\n".join(lines)


def update_readme(readme: Path, table: str, check: bool) -> int:
    text = readme.read_text(encoding="utf-8")
    if BEGIN not in text or END not in text:
        raise SystemExit(f"README.md has no {BEGIN} / {END} markers")
    head, rest = text.split(BEGIN, 1)
    _, tail = rest.split(END, 1)
    new_text = f"{head}{BEGIN}\n{table}\n{END}{tail}"
    if check:
        if new_text != text:
            print("README table is stale: run python3 bench/detection/make_table.py --write")
            return 1
        print("README table is up to date")
        return 0
    readme.write_text(new_text, encoding="utf-8")
    print(f"updated {readme} ({len(table.splitlines())} table lines)")
    return 0


def write_baseline(results_dir: Path, stations: list[dict], out: Path) -> None:
    rows = station_rows(results_dir, stations) + commercial_rows(results_dir) + cloudflare_rows(results_dir)
    doc = {
        "schema_version": "1",
        "kind": "benchmark-baseline",
        "date": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d"),
        "generated_at": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "source": "bench/detection/results/**/*.json",
        "policies": list(POLICIES),
        "groups": {},
    }
    for row in rows:
        doc["groups"].setdefault(row["group"], {})[row["item"]] = {
            policy: {"passed": row["cells"][policy][0], "total": row["cells"][policy][1]}
            for policy in POLICIES
        }
        if row["note"]:
            doc["groups"][row["group"]][row["item"]]["note"] = row["note"]
    out.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"wrote {out}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--results", default=str(DEFAULT_RESULTS))
    parser.add_argument("--stations", default=str(DEFAULT_STATIONS))
    parser.add_argument("--readme", default=str(DEFAULT_README))
    parser.add_argument("--write", action="store_true", help="write the table into README.md")
    parser.add_argument("--check", action="store_true", help="exit 1 if README.md is out of sync")
    parser.add_argument("--baseline", default="", help="write the aggregate baseline JSON to this path")
    args = parser.parse_args()

    results_dir = Path(args.results)
    stations = json.loads(Path(args.stations).read_text())["stations"]
    table = build_table(results_dir, stations)
    if args.baseline:
        write_baseline(results_dir, stations, Path(args.baseline))
    if args.write or args.check:
        return update_readme(Path(args.readme), table, check=args.check)
    print(table)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
