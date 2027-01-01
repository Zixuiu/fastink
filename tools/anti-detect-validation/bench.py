#!/usr/bin/env python3
"""Anti-detection benchmark glue: calls the single fastink-engine /render API.

Both arms run the exact same fastink-engine binary; `economy` requests the
consumer device profile and `stealth` the enterprise no-GPU profile (plus the
stronger proxy pool configured on the service). There is no Camoufox process
and no Playwright/CDP client here: the benchmark only talks HTTP to /render.
"""

import argparse
import json
import time
import urllib.parse
import urllib.request
from pathlib import Path

PAGES = [
    ("creepjs", "https://abrahamjuliot.github.io/creepjs/"),
    ("browserscan", "https://www.browserscan.net/"),
    ("browserleaks_canvas", "https://browserleaks.com/canvas"),
    ("browserleaks_webgl", "https://browserleaks.com/webgl"),
    ("sannysoft", "https://bot.sannysoft.com"),
    ("fingerprintjs", "https://fingerprintjs.github.io/fingerprintjs/"),
    ("turnstile_workers_dev", "https://demo.turnstile.workers.dev/"),
    ("turnstile_captcha_test", "https://captcha-test.pages.dev/?type=turnstile"),
    ("turnstile_nopecha", "https://nopecha.com/demo/turnstile"),
    ("turnstile_solvegate", "https://solvegate.io/demo"),
    ("cf_nopecha", "https://nopecha.com/demo/cloudflare"),
    ("cf_scrapingcourse", "https://www.scrapingcourse.com/cloudflare-challenge"),
]

ARM_POLICY = {"economy": "economy", "stealth": "stealth"}


def render(base_url, url, policy, timeout):
    query = urllib.parse.urlencode({"url": url, "policy": policy})
    request = urllib.request.Request(f"{base_url.rstrip('/')}/render?{query}")
    started = time.time()
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            payload = json.loads(response.read().decode("utf-8", "replace"))
            return response.status, payload, started
    except urllib.error.HTTPError as error:
        raw = error.read().decode("utf-8", "replace")
        try:
            payload = json.loads(raw)
        except ValueError:
            payload = {"error": raw[:400]}
        return error.code, payload, started


def run_arm(arm, base_url, timeout, runs):
    policy = ARM_POLICY[arm]
    out = {
        "arm": arm,
        "policy": policy,
        "started": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "pages": {},
    }
    for name, url in PAGES:
        records = []
        for _ in range(runs):
            status, payload, started = render(base_url, url, policy, timeout)
            records.append({
                "status": status,
                "elapsed_ms": int((time.time() - started) * 1000),
                "backend_used": payload.get("backend_used"),
                "session_id": payload.get("session_id"),
                "identity_hash": payload.get("identity_hash"),
                "challenge_detected": payload.get("challenge_detected"),
                "error": payload.get("error"),
            })
            print(f"[{arm}] {name} status={status} {records[-1]['elapsed_ms']}ms", flush=True)
        out["pages"][name] = records
    return out


def summarize(result):
    rows = []
    for name, records in result["pages"].items():
        total = len(records)
        ok = sum(1 for r in records if r.get("status") == 200 and not r.get("error"))
        challenged = sum(1 for r in records if r.get("challenge_detected"))
        times = sorted(r.get("elapsed_ms", 0) for r in records)
        rows.append({
            "page": name,
            "runs": total,
            "ok": ok,
            "challenged": challenged,
            "median_ms": times[total // 2] if times else 0,
        })
    return {"arm": result["arm"], "policy": result["policy"], "pages": rows}


def print_report(summary):
    print(f"\n[{summary['arm']}] policy={summary['policy']}")
    print("| page | ok/runs | challenged | median_ms |")
    print("| --- | --- | --- | --- |")
    for row in summary["pages"]:
        print(f"| {row['page']} | {row['ok']}/{row['runs']} | {row['challenged']} | {row['median_ms']} |")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--arm", required=True, choices=sorted(ARM_POLICY))
    ap.add_argument("--base-url", default="http://127.0.0.1:8792")
    ap.add_argument("--timeout", type=float, default=90.0)
    ap.add_argument("--runs", type=int, default=1)
    ap.add_argument("--run", type=int, default=0)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    result = run_arm(a.arm, a.base_url, a.timeout, a.runs)
    result["run"] = a.run
    result["summary"] = summarize(result)
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(json.dumps(result, indent=1, ensure_ascii=False))
    print_report(result["summary"])
    print("wrote", a.out)


if __name__ == "__main__":
    main()
