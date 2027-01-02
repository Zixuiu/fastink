#!/usr/bin/env python3
"""FastInk memory gate: run the fingerprint baseline for N rounds, report
engine RSS peak / steady state, compare with the historical baseline and fail
when the gate is exceeded.

Gate lines match the PSS gate in rust/docs/memory-gate.md / README.md:
steady <= 110 MiB and peak <= 110 MiB (the official measurement is
rust/memory_pss.py; this script uses the same 110/110 thresholds on the
baseline run's RSS numbers).

Examples:
  python3 memory_gate.py --engine obscura --binary /opt/obscura/obscura --runs 5 --public
  python3 memory_gate.py --engine obscura --stealth --binary /opt/obscura/obscura --runs 5 --public
  python3 memory_gate.py --from-json results/rerun-20261230/obscura-bare.json

Exit code is 0 when both gate lines pass, 1 when either is exceeded.
Only the standard library is used.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_BASELINE = HERE / "results" / "memory-baseline.json"
DEFAULT_PEAK_MIB = 110.0
DEFAULT_STEADY_MIB = 110.0


def engine_label(engine: str, stealth: bool) -> str:
    if engine == "obscura":
        return "obscura-stealth" if stealth else "obscura"
    return engine


def run_baseline(args: argparse.Namespace, label: str, out: Path) -> Path:
    command = [
        sys.executable,
        str(HERE / "run_baseline.py"),
        "--engine",
        "obscura" if label.startswith("obscura") else label,
        "--binary",
        args.binary,
        "--runs",
        str(args.runs),
        "--out",
        str(out),
    ]
    if label == "obscura-stealth":
        command.append("--stealth")
    if args.public:
        command.append("--public")
    if args.extra:
        command += ["--extra", args.extra]
    print("+", " ".join(command), flush=True)
    subprocess.run(command, check=True)
    return out


def load_metrics(doc: dict) -> dict:
    summary = doc.get("summary", {})
    peak = summary.get("rss_peak_mb") or {}
    steady = summary.get("rss_after_probe_mb") or {}
    return {
        "engine": summary.get("engine", doc.get("engine", "unknown")),
        "runs": summary.get("runs", len(doc.get("runs", []))),
        "peak_median": float(peak.get("median", 0.0)),
        "peak_max": float(peak.get("max", 0.0)),
        "steady_median": float(steady.get("median", 0.0)),
        "steady_max": float(steady.get("max", 0.0)),
    }


def evaluate(metrics: dict, peak_limit: float, steady_limit: float, history: dict | None) -> dict:
    exceed_peak = metrics["peak_max"] > peak_limit
    exceed_steady = metrics["steady_max"] > steady_limit
    verdict = "FAIL" if (exceed_peak or exceed_steady) else "PASS"
    delta = None
    if history:
        delta = {
            "peak": round(metrics["peak_median"] - float(history.get("peak_mib", 0)), 1),
            "steady": round(metrics["steady_median"] - float(history.get("steady_mib", 0)), 1),
        }
    return {
        "metrics": metrics,
        "gate": {"peak_mib": peak_limit, "steady_mib": steady_limit},
        "exceeded": {"peak": exceed_peak, "steady": exceed_steady},
        "delta_vs_history": delta,
        "verdict": verdict,
    }


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--engine", choices=["obscura"], default="obscura")
    parser.add_argument("--stealth", action="store_true", help="obscura: pass --stealth")
    parser.add_argument("--binary", default="", help="engine binary (required unless --from-json is used)")
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--public", dest="public", action="store_true", default=True, help="include public pages (default)")
    parser.add_argument("--no-public", dest="public", action="store_false", help="local probe only")
    parser.add_argument("--extra", default="", help="extra engine arguments, space separated")
    parser.add_argument("--out", default="", help="where to write the run_baseline JSON")
    parser.add_argument("--from-json", default="", help="evaluate an existing run_baseline JSON without running")
    parser.add_argument("--peak-mib", type=float, default=DEFAULT_PEAK_MIB)
    parser.add_argument("--steady-mib", type=float, default=DEFAULT_STEADY_MIB)
    parser.add_argument("--baseline-json", default=str(DEFAULT_BASELINE))
    parser.add_argument("--label", default="", help="override the engine label used for the baseline lookup")
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    label = args.label or engine_label(args.engine, args.stealth)
    if args.from_json:
        out = Path(args.from_json)
    else:
        if not args.binary:
            print("--binary is required unless --from-json is used", file=sys.stderr)
            return 2
        out = Path(args.out) if args.out else Path(tempfile.mkdtemp(prefix="fastink-mem-gate-")) / f"{label}.json"
        run_baseline(args, label, out)
    doc = json.loads(out.read_text())
    metrics = load_metrics(doc)

    history = None
    history_source = None
    baseline_path = Path(args.baseline_json)
    if baseline_path.is_file():
        baseline = json.loads(baseline_path.read_text())
        history = (baseline.get("engines") or {}).get(label)
        history_source = baseline.get("source")

    result = evaluate(metrics, args.peak_mib, args.steady_mib, history)
    result["label"] = label
    result["result_json"] = str(out)
    print()
    print(f"memory gate [{label}]  {metrics['runs']} runs  (source: {out})")
    print(f"  peak RSS    median {metrics['peak_median']:.1f} MiB / max {metrics['peak_max']:.1f} MiB  limit {args.peak_mib:.0f} MiB  ({'EXCEEDED' if result['exceeded']['peak'] else 'ok'})")
    print(f"  steady RSS  median {metrics['steady_median']:.1f} MiB / max {metrics['steady_max']:.1f} MiB  limit {args.steady_mib:.0f} MiB  ({'EXCEEDED' if result['exceeded']['steady'] else 'ok'})")
    if history:
        print(
            f"  vs history  peak {result['delta_vs_history']['peak']:+.1f} MiB, steady {result['delta_vs_history']['steady']:+.1f} MiB"
            f"  (history {history.get('peak_mib')} / {history.get('steady_mib')} MiB, {history.get('note', '')}; {history_source})"
        )
    print(f"  verdict: {result['verdict']}")
    if args.out and not args.from_json:
        Path(args.out).with_suffix(".gate.json").write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
    return 0 if result["verdict"] == "PASS" else 1


if __name__ == "__main__":
    raise SystemExit(main())
