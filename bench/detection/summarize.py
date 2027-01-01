#!/usr/bin/env python3
"""Weekly markdown report for bench/detection/.

Three trends:

  1. CreepJS lie 数 —— 读 `results/<policy>/<seed>/creepjs.json` 的 `metrics.lies`
     与 `captured_at`，按周取最大 / 中位，对照验收线 < 5。
  2. 反爬通过率 —— 读 `loop/<date>/<policy>.json` 的 `antibot_sites`，按周 × 站点 × policy
     汇总通过次数 / 总数，对照 `gates.json` 门线。
  3. 内存（PSS，缺 PSS 时退回 RSS 并标口径）—— 读 `loop/<date>/<policy>.json` 的 `checks.memory`。

再附一张红项计数表（`loop/<date>/red-items.json`）和要点。数据来源分两处，是因为
seed × site 的逐份结果按 `bench/detection/README.md` 落在 `results/`，而闭环级的
反爬 / 内存 / v8 / 跳步信息落在 `loop/`。

Usage:
    python3 bench/detection/summarize.py --weeks 8 --out /tmp/weekly.md
    python3 bench/detection/summarize.py --until 2027-01-03 --json-out /tmp/weekly.json
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_RESULTS = HERE / "results"
DEFAULT_LOOP = HERE / "loop"
DEFAULT_GATES = HERE / "gates.json"
POLICIES = ("economy", "stealth")
CREEPJS_GATE = 5


def parse_date(text: str) -> dt.date:
    return dt.date.fromisoformat(text)


def week_start(day: dt.date) -> dt.date:
    return day - dt.timedelta(days=day.weekday())


def load_json(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except Exception:  # noqa: BLE001
        return None


def load_seed_results(results_dir: Path) -> list[dict]:
    docs = []
    if not results_dir.is_dir():
        return docs
    for policy in POLICIES:
        policy_dir = results_dir / policy
        if not policy_dir.is_dir():
            continue
        for seed_dir in sorted(p for p in policy_dir.iterdir() if p.is_dir()):
            for path in sorted(seed_dir.glob("*.json")):
                doc = load_json(path)
                if not isinstance(doc, dict) or doc.get("site") is None:
                    continue
                captured = str(doc.get("captured_at") or "")[:10]
                try:
                    doc["_date"] = parse_date(captured)
                except ValueError:
                    continue
                docs.append(doc)
    return docs


def load_loop_records(loop_dir: Path) -> list[dict]:
    records = []
    if not loop_dir.is_dir():
        return records
    for day_dir in sorted(p for p in loop_dir.iterdir() if p.is_dir()):
        try:
            day = parse_date(day_dir.name)
        except ValueError:
            continue
        for policy in POLICIES:
            doc = load_json(day_dir / f"{policy}.json")
            if not isinstance(doc, dict) or doc.get("kind") != "loop-record":
                continue
            doc["_date"] = day
            doc.setdefault("policy", policy)
            records.append(doc)
    return records


def median(values: list[float]) -> float | None:
    if not values:
        return None
    ordered = sorted(values)
    mid = len(ordered) // 2
    if len(ordered) % 2:
        return float(ordered[mid])
    return (ordered[mid - 1] + ordered[mid]) / 2.0


def fmt(value, suffix: str = "", digits: int = 1) -> str:
    if value is None:
        return "–"
    if isinstance(value, float):
        return f"{value:.{digits}f}{suffix}"
    return f"{value}{suffix}"


def creepjs_by_week(seed_docs: list[dict]) -> dict[tuple[dt.date, str], dict]:
    bucket: dict[tuple[dt.date, str], dict] = {}
    for doc in seed_docs:
        if doc.get("site") != "creepjs":
            continue
        lies = (doc.get("metrics") or {}).get("lies")
        if not isinstance(lies, int):
            continue
        key = (week_start(doc["_date"]), doc["policy"])
        entry = bucket.setdefault(key, {"values": [], "seeds": set()})
        entry["values"].append(lies)
        entry["seeds"].add(doc.get("seed"))
    return bucket


def antibot_by_week(records: list[dict], gates: dict) -> dict[tuple[dt.date, str, str], dict]:
    bucket: dict[tuple[dt.date, str, str], dict] = {}
    for record in records:
        for name, entry in (record.get("antibot_sites") or {}).items():
            if "samples" not in entry:
                continue
            key = (week_start(record["_date"]), record["policy"], name)
            item = bucket.setdefault(key, {"ok": 0, "samples": 0, "challenge": 0,
                                           "gate": (gates.get(name) or {}).get("min_pass_rate")})
            item["ok"] += int(entry.get("ok") or 0)
            item["samples"] += int(entry.get("samples") or 0)
            item["challenge"] += int(entry.get("challenge_detected") or 0)
    return bucket


def memory_by_week(records: list[dict]) -> dict[tuple[dt.date, str], dict]:
    bucket: dict[tuple[dt.date, str], dict] = {}
    for record in records:
        memory = (record.get("checks") or {}).get("memory") or {}
        values = memory.get("pss_mb") or {}
        source = "PSS"
        if not isinstance(values, dict) or not values:
            values = memory.get("rss_mb") or {}
            source = "RSS"
        if not isinstance(values, dict) or not values:
            continue
        key = (week_start(record["_date"]), record["policy"])
        entry = bucket.setdefault(key, {"steady": [], "peak": [], "source": source})
        steady = values.get("steady_median")
        peak = values.get("peak_max") or values.get("peak_median")
        if steady is not None:
            entry["steady"].append(float(steady))
        if peak is not None:
            entry["peak"].append(float(peak))
    return bucket


def red_by_date(loop_dir: Path, weeks: set[dt.date]) -> dict[tuple[dt.date, str], dict]:
    bucket: dict[tuple[dt.date, str], dict] = {}
    if not loop_dir.is_dir():
        return bucket
    for day_dir in sorted(p for p in loop_dir.iterdir() if p.is_dir()):
        try:
            day = parse_date(day_dir.name)
        except ValueError:
            continue
        week = week_start(day)
        if week not in weeks:
            continue
        doc = load_json(day_dir / "red-items.json")
        if not isinstance(doc, dict):
            continue
        entry = bucket.setdefault((week, day.isoformat()), {"total": 0, "fail": 0, "warn": 0})
        entry["total"] += int(doc.get("total") or 0)
        by = doc.get("by_severity") or {}
        entry["fail"] += int(by.get("fail") or 0)
        entry["warn"] += int(by.get("warn") or 0)
    return bucket


def build_report(seed_docs, loop_records, loop_dir, results_dir, gates, weeks, until) -> str:
    first_week = week_start(until) - dt.timedelta(weeks=weeks - 1)
    seed_docs = [d for d in seed_docs if first_week <= d["_date"] <= until]
    loop_records = [r for r in loop_records if first_week <= r["_date"] <= until]
    week_set = {week_start(d["_date"]) for d in seed_docs} | {week_start(r["_date"]) for r in loop_records}
    lie_gate = int(gates.get("creepjs", {}).get("lies_max", CREEPJS_GATE))

    lines: list[str] = []
    lines.append(f"# 检测周报（{first_week.isoformat()} → {until.isoformat()}）")
    lines.append("")
    lines.append(
        f"数据源 `{results_dir}`（seed × site 逐份结果，{len(seed_docs)} 份）与 `{loop_dir}`"
        f"（闭环记录，{len(loop_records)} 条），覆盖 {len(week_set)} 周。"
        "口径见 `bench/detection/README.md`；周以周一为起点（UTC）。"
    )
    lines.append("")

    lines.append("## 1. CreepJS lie 数趋势")
    lines.append("")
    lines.append("| 周（周一） | economy 最大 | economy 中位 | stealth 最大 | stealth 中位 | seed 数 | 验收线 | 判定 |")
    lines.append("| --- | --- | --- | --- | --- | --- | --- | --- |")
    lies = creepjs_by_week(seed_docs)
    lie_weeks = sorted({key[0] for key in lies})
    for week in lie_weeks:
        row = []
        worst = None
        seeds = 0
        for policy in POLICIES:
            entry = lies.get((week, policy))
            if not entry:
                row += ["–", "–"]
                continue
            high = max(entry["values"])
            seeds += len(entry["seeds"])
            worst = high if worst is None else max(worst, high)
            row += [str(high), fmt(median(entry["values"]), "", 1)]
        verdict = "–" if worst is None else ("通过" if worst < lie_gate else "超线")
        lines.append(
            f"| {week.isoformat()} | {row[0]} | {row[1]} | {row[2]} | {row[3]} | {seeds} | < {lie_gate} | {verdict} |"
        )
    if not lie_weeks:
        lines.append("| – | – | – | – | – | – | < 5 | 无数据 |")
    lines.append("")

    lines.append("## 2. 反爬通过率趋势")
    lines.append("")
    lines.append("| 周（周一） | 站点 | policy | 通过/总数 | 通过率 | 被质询 | 门线 | 判定 |")
    lines.append("| --- | --- | --- | --- | --- | --- | --- | --- |")
    antibot = antibot_by_week(loop_records, gates.get("antibot") or {})
    for key in sorted(antibot):
        week, policy, name = key
        item = antibot[key]
        rate = item["ok"] / item["samples"] if item["samples"] else 0.0
        gate = item["gate"]
        verdict = "–" if gate is None else ("通过" if rate >= gate else "低于门线")
        lines.append(
            f"| {week.isoformat()} | {name} | {policy} | {item['ok']}/{item['samples']} | "
            f"{rate:.0%} | {item['challenge']} | {fmt(gate * 100 if gate is not None else None, '%', 0)} | {verdict} |"
        )
    if not antibot:
        lines.append("| – | – | – | – | – | – | – | 无数据 |")
    lines.append("")

    lines.append("## 3. 内存趋势（PSS，缺 PSS 时退回 RSS）")
    lines.append("")
    lines.append("| 周（周一） | policy | 稳态中位 | 峰值 | 计量 | 样本数 |")
    lines.append("| --- | --- | --- | --- | --- | --- |")
    memory = memory_by_week(loop_records)
    for key in sorted(memory):
        week, policy = key
        entry = memory[key]
        lines.append(
            f"| {week.isoformat()} | {policy} | {fmt(median(entry['steady']), ' MB', 1)} | "
            f"{fmt(max(entry['peak']) if entry['peak'] else None, ' MB', 1)} | {entry['source']} | "
            f"{max(len(entry['steady']), len(entry['peak']))} |"
        )
    if not memory:
        lines.append("| – | – | – | – | – | 无数据 |")
    lines.append("")

    lines.append("## 4. 红项计数")
    lines.append("")
    lines.append("| 周（周一） | 日期 | 红项总数 | fail | warn |")
    lines.append("| --- | --- | --- | --- | --- |")
    red = red_by_date(loop_dir, week_set)
    for key in sorted(red):
        week, day = key
        entry = red[key]
        lines.append(f"| {week.isoformat()} | {day} | {entry['total']} | {entry['fail']} | {entry['warn']} |")
    if not red:
        lines.append("| – | – | – | – | – |")
    lines.append("")

    lines.append("## 5. 本周要点")
    lines.append("")
    if loop_records or seed_docs:
        dates = [r["_date"] for r in loop_records] + [d["_date"] for d in seed_docs]
        lines.append(f"- 最近一次检测：{max(dates).isoformat()}。")
    if red:
        last = red[max(red)]
        lines.append(f"- 最近一天红项 {last['total']} 条（fail {last['fail']} / warn {last['warn']}）。")
    if lie_weeks:
        latest = lie_weeks[-1]
        values = []
        for policy in POLICIES:
            entry = lies.get((latest, policy))
            if entry:
                values.append(max(entry["values"]))
        if values:
            lines.append(f"- CreepJS lie 数最近一周最高 {max(values)}（验收线 < {lie_gate}）。")
    skipped = sum(len(r.get("skipped") or []) for r in loop_records)
    if skipped:
        lines.append(f"- 有 {skipped} 条闭环记录带跳过项，原因见各自的 `skipped[]`。")
    if not lines[-1].startswith("- "):
        lines.append("- 本窗口内没有记录。")
    lines.append("")
    return "\n".join(lines) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--results", default=str(DEFAULT_RESULTS), help="seed x site results dir")
    parser.add_argument("--loop", default=str(DEFAULT_LOOP), help="loop records dir")
    parser.add_argument("--gates", default=str(DEFAULT_GATES))
    parser.add_argument("--weeks", type=int, default=8)
    parser.add_argument("--until", default="", help="last day to include (YYYY-MM-DD, default today UTC)")
    parser.add_argument("--out", default="", help="write the markdown report here ('-' for stdout only)")
    parser.add_argument("--json-out", default="")
    args = parser.parse_args(argv)

    results_dir = Path(args.results)
    loop_dir = Path(args.loop)
    gates = load_json(Path(args.gates)) or {}
    until = parse_date(args.until) if args.until else dt.datetime.utcnow().date()
    seed_docs = load_seed_results(results_dir)
    loop_records = load_loop_records(loop_dir)

    report = build_report(seed_docs, loop_records, loop_dir, results_dir, gates, args.weeks, until)
    if args.out and args.out != "-":
        out = Path(args.out)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(report, encoding="utf-8")
        print(f"weekly report: {out}")
    else:
        print(report)

    if args.json_out:
        payload = {
            "until": until.isoformat(),
            "weeks": args.weeks,
            "seed_records": len(seed_docs),
            "loop_records": len(loop_records),
            "creepjs_lies": [
                {"week": key[0].isoformat(), "policy": key[1], "max": max(value["values"]),
                 "median": median(value["values"])}
                for key, value in sorted(creepjs_by_week(seed_docs).items())
            ],
            "antibot": [
                {"week": key[0].isoformat(), "policy": key[1], "site": key[2], "ok": value["ok"],
                 "samples": value["samples"], "pass_rate": round(value["ok"] / value["samples"], 4) if value["samples"] else 0.0}
                for key, value in sorted(antibot_by_week(loop_records, gates.get("antibot") or {}).items())
            ],
            "memory": [
                {"week": key[0].isoformat(), "policy": key[1], "steady_median": median(value["steady"]),
                 "peak_max": max(value["peak"]) if value["peak"] else None, "source": value["source"]}
                for key, value in sorted(memory_by_week(loop_records).items())
            ],
        }
        Path(args.json_out).write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"json: {args.json_out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
