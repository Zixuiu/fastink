#!/usr/bin/env python3
"""Aggregate bench.py per-run JSON files into a pass-rate table."""
import json
import sys
from collections import defaultdict
from pathlib import Path

ARMS = ["economy", "stealth", "camoufox"]
PAGES = [
    "creepjs", "browserleaks_canvas", "browserleaks_webgl", "sannysoft",
    "turnstile_workers_dev", "turnstile_captcha_test", "turnstile_nopecha",
    "turnstile_solvegate", "cf_nopecha", "cf_scrapingcourse",
]


def main(pattern_dir):
    d = Path(pattern_dir)
    data = defaultdict(lambda: defaultdict(list))
    for f in sorted(d.glob("run-*.json")):
        blob = json.loads(f.read_text())
        arm = blob["arm"]
        for page, rec in blob["pages"].items():
            data[arm][page].append(rec)

    summary = {}
    for arm in ARMS:
        if arm not in data:
            continue
        summary[arm] = {}
        for page in PAGES:
            recs = data[arm].get(page, [])
            if not recs:
                continue
            n = len(recs)
            ok = sum(1 for r in recs if r.get("ok"))
            entry = {"n": n, "pass": ok, "rate": round(100.0 * ok / n, 1),
                     "errors": sum(1 for r in recs if r.get("error"))}
            ms = defaultdict(list)
            for r in recs:
                for k, v in (r.get("metrics") or {}).items():
                    if isinstance(v, (int, float)) and not isinstance(v, bool):
                        ms[k].append(v)
            entry["means"] = {k: round(sum(v) / len(v), 2) for k, v in ms.items() if v}
            entry["median_ms"] = sorted(r.get("elapsed_ms", 0) for r in recs)[n // 2]
            fails = [r for r in recs if not r.get("ok")]
            if fails:
                entry["fail_sample"] = (fails[0].get("error") or str(fails[0].get("metrics"))[:160])
            summary[arm][page] = entry

    print(json.dumps(summary, indent=1, ensure_ascii=False))
    print("\n| 页面 | " + " | ".join(ARMS) + " |")
    print("| --- | " + " | ".join(["---"] * len(ARMS)) + " |")
    for page in PAGES:
        cells = []
        for arm in ARMS:
            e = summary.get(arm, {}).get(page)
            cells.append("—" if not e else f"{e['pass']}/{e['n']} ({e['rate']}%)")
        print(f"| {page} | " + " | ".join(cells) + " |")
    return summary


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "/root/work/antidetect/results")
