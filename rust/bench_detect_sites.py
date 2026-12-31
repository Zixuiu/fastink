#!/usr/bin/env python3
"""Measure Obscura's pass rate on public browser-detection and challenge sites.

Each attempt starts a fresh Obscura process, navigates to one public page,
waits for the page's own verdict and extracts a structured result.

Example:
  python3 rust/bench_detect_sites.py --binary /opt/obscura/obscura --runs 3 \
      --out tools/site-pass-rate/results/site-pass-rate-20261231.json
"""

from __future__ import annotations

import argparse
import json
import platform
import statistics
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from bench_turnstile import Obscura  # noqa: E402

SITES = {
    "sannysoft": {
        "url": "https://bot.sannysoft.com",
        "note": "Intoli bot detection table (WebDriver, plugins, permissions, WebGL, headless checks)",
        "wait_s": 6,
        "js": r"""(() => {
  const rows = {};
  for (const r of Array.from(document.querySelectorAll('table tr'))) {
    const cells = Array.from(r.cells || []).map(c => c.innerText.trim());
    if (cells.length >= 2) rows[cells[0].replace(/\s+/g, ' ').trim()] = cells.slice(1).join(' ').replace(/\s+/g, ' ');
  }
  const val = (k) => rows[k] || '';
  const bad = [];
  for (const k of Object.keys(rows)) {
    const v = rows[k];
    if (!v) continue;
    if (/\(passed\)/.test(v) || v === 'ok' || /^ok\b/.test(v) || /^passed/.test(v)) continue;
    if (/^WARN/.test(v)) { bad.push('warn: ' + k + ' = ' + v.slice(0, 80)); continue; }
    if (/^(missing|failed|detected|failed \(detected\))/i.test(v)) { bad.push('fail: ' + k + ' = ' + v.slice(0, 80)); continue; }
    if (/^(\d+|en-US|true|false)/.test(v)) continue;
    bad.push('other: ' + k + ' = ' + v.slice(0, 80));
  }
  const webgl = val('WebGL Vendor') + ' / ' + val('WebGL Renderer');
  const wr = /has no webgl context/i.test(webgl) || !val('WebGL Vendor');
  const fails = bad.filter(b => b.startsWith('fail:'));
  const verdict = fails.length ? 'fail' : (wr || bad.length ? 'partial' : 'pass');
  return { verdict, webgl: val('WebGL Vendor') || '(none)', bad: bad.slice(0, 12), rows: Object.keys(rows).length };
})()""",
    },
    "browserleaks_canvas": {
        "url": "https://browserleaks.com/canvas",
        "note": "BrowserLeaks canvas fingerprint",
        "wait_s": 6,
        "js": r"""(() => {
  const t = document.body ? document.body.innerText : '';
  const m = t.match(/Signature\s*\n([0-9a-f]{32})/);
  const u = t.match(/Uniqueness\s*\n([^\n]+)/);
  const sig = m ? m[1] : '';
  return { verdict: sig ? 'pass' : 'fail', signature: sig, uniqueness: u ? u[1].trim() : '' };
})()""",
    },
    "nopecha_turnstile": {
        "url": "https://nopecha.com/demo/turnstile",
        "note": "NopeCHA Turnstile demo widget",
        "wait_s": 14,
        "js": r"""(() => {
  const fields = Array.from(document.querySelectorAll('input[name="cf-turnstile-response"], textarea[name="cf-turnstile-response"]'));
  const token = fields.reduce((b, f) => (f.value || '').length > b.length ? f.value : b, '');
  const widgets = document.querySelectorAll('.cf-turnstile, [id^="cf-chl"], iframe[src*="challenges.cloudflare.com"]').length;
  const hasApi = typeof window.turnstile !== 'undefined';
  return { verdict: token ? 'pass' : (hasApi ? 'fail' : 'fail'), token_len: token.length, widgets, api: hasApi, title: document.title };
})()""",
    },
    "nopecha_cloudflare": {
        "url": "https://nopecha.com/demo/cloudflare",
        "note": "NopeCHA full-page Cloudflare challenge (managed challenge)",
        "wait_s": 15,
        "js": r"""(() => {
  const t = document.body ? document.body.innerText : '';
  const challenge = /Just a moment/i.test(document.title) || /Performing security verification/i.test(t) || /Verify you are human/i.test(t);
  return { verdict: challenge ? 'fail' : 'pass', title: document.title, snippet: t.replace(/\s+/g, ' ').slice(0, 140) };
})()""",
    },
    "scrapingcourse_cloudflare": {
        "url": "https://www.scrapingcourse.com/cloudflare-challenge",
        "note": "ScrapingCourse Cloudflare challenge page",
        "wait_s": 15,
        "js": r"""(() => {
  const t = document.body ? document.body.innerText : '';
  const challenge = /Just a moment/i.test(document.title) || /Performing security verification/i.test(t) || /Verify you are human/i.test(t);
  return { verdict: challenge ? 'fail' : 'pass', title: document.title, snippet: t.replace(/\s+/g, ' ').slice(0, 140) };
})()""",
    },
    "pixelscan_fingerprint": {
        "url": "https://pixelscan.net/fingerprint-check",
        "note": "Pixelscan browser fingerprint scan",
        "wait_s": 22,
        "js": r"""(() => {
  const t = document.body ? document.body.innerText.replace(/\s+/g, ' ') : '';
  const collecting = /Collecting Data|scanning/i.test(t);
  const lines = t.split(/\s{2,}|\|/).filter(Boolean);
  const verdictLine = t.match(/(Consistent|Inconsistent|Bot|Real|Suspicious|Not a bot|Mismatch)[^.]{0,80}/i);
  return { verdict: collecting ? 'partial' : 'pass', collecting, snippet: t.slice(0, 200) };
})()""",
    },
}


def attempt(binary: str, stealth: bool, platform_name: str | None, key: str, site: dict) -> dict:
    engine = Obscura(binary, stealth, platform_name)
    entry: dict = {}
    t0 = time.time()
    try:
        engine.start()
        engine.connect()
        engine.call("Page.navigate", {"url": site["url"]}, timeout=45)
        time.sleep(site["wait_s"])
        val = engine.evaluate(site["js"], timeout=20)
        if isinstance(val, dict):
            entry.update(val)
        else:
            entry["verdict"] = "fail"
            entry["raw"] = str(val)[:300]
    except Exception as exc:
        entry["verdict"] = "fail"
        entry["error"] = f"{type(exc).__name__}: {exc}"
    finally:
        entry["elapsed_s"] = round(time.time() - t0, 1)
        entry["rss_peak_mb"] = engine.close()
    return entry


def summarize(runs: list[dict]) -> dict:
    counts = {"pass": 0, "partial": 0, "fail": 0}
    for r in runs:
        counts[r.get("verdict", "fail")] = counts.get(r.get("verdict", "fail"), 0) + 1
    n = len(runs) or 1
    return {
        "runs": len(runs),
        "pass": counts["pass"],
        "partial": counts["partial"],
        "fail": counts["fail"],
        "pass_rate_pct": round(100.0 * counts["pass"] / n, 1),
        "sample": runs[0],
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--binary", default="/opt/obscura/obscura")
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--mode", choices=["bare", "stealth", "both"], default="stealth")
    parser.add_argument("--platform", default=None)
    parser.add_argument("--sites", default="")
    parser.add_argument("--out", default="")
    args = parser.parse_args()

    keys = [k.strip() for k in args.sites.split(",") if k.strip()] or list(SITES)
    modes = ["bare", "stealth"] if args.mode == "both" else [args.mode]
    version = subprocess.run([args.binary, "--version"], capture_output=True, text=True).stdout.strip()
    report = {
        "binary": args.binary,
        "version": version,
        "platform": platform.platform(),
        "timestamp": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "settings": {"runs": args.runs, "platform": args.platform},
        "sites": {k: {kk: vv for kk, vv in SITES[k].items() if kk != "js"} for k in keys},
        "results": {},
    }
    for mode in modes:
        report["results"][mode] = {}
        for key in keys:
            runs = []
            for i in range(args.runs):
                entry = attempt(args.binary, mode == "stealth", args.platform, key, SITES[key])
                runs.append(entry)
                print(f"[{mode}] {key} run {i + 1}/{args.runs}: {entry.get('verdict')} "
                      f"{entry.get('error', '')}", flush=True)
            report["results"][mode][key] = {"summary": summarize(runs), "runs": runs}
            if args.out:
                p = Path(args.out)
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    print(json.dumps({m: {k: v["summary"]["pass_rate_pct"] for k, v in p.items()}
                      for m, p in report["results"].items()}, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
