#!/usr/bin/env python3
"""Run fp_probe.js against an Obscura binary with one or more fingerprint seeds.

The probe renders audio offline and reads WebGL, so it needs a real page:
embed the async probe in a data URL, let it settle, then read the JSON result.
"""
import argparse
import json
import os
import subprocess
import sys
import urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
PROBE = open(os.path.join(HERE, "fp_probe.js"), encoding="utf-8").read()
PAGE = (
    "<html><body><script>window.__fpResult='';(" + PROBE + ")"
    ".then(function(r){window.__fpResult=r;},function(e){window.__fpResult=JSON.stringify({probeErr:String(e)});});"
    "</script></body></html>"
)
URL = "data:text/html," + urllib.parse.quote(PAGE)


def run(binary, seed, stealth=True, extra_env=None, timeout=60):
    env = dict(os.environ)
    env["OBSCURA_FINGERPRINT_SEED"] = str(seed)
    if extra_env:
        env.update(extra_env)
    cmd = [binary]
    if stealth:
        cmd.append("--stealth")
    cmd += ["fetch", "--quiet", "--wait", "1", "--eval", "window.__fpResult", URL]
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, env=env)
    lines = [l for l in p.stdout.splitlines() if l.strip()]
    if p.returncode != 0 or not lines:
        raise SystemExit("probe failed (rc=%s): %s" % (p.returncode, p.stderr[-1000:]))
    return json.loads(lines[-1])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("binary")
    ap.add_argument("--seeds", default="123,456,123", help="comma separated seeds")
    ap.add_argument("--no-stealth", action="store_true")
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()
    results = []
    for s in args.seeds.split(","):
        r = run(args.binary, s.strip(), stealth=not args.no_stealth)
        r["_seed"] = s.strip()
        results.append(r)
    if args.json:
        print(json.dumps(results, indent=2, ensure_ascii=False))
    else:
        rows = []
        for r in results:
            rows.append({
                "seed": r["_seed"],
                "canvasText": r.get("canvasText"),
                "canvasRect": r.get("canvasRect"),
                "audio": round(r["audio"], 6) if isinstance(r.get("audio"), (int, float)) else r.get("audio"),
                "tz": r.get("tz"),
                "lang": r.get("lang"),
                "fonts": len(r.get("fonts") or []),
                "voices": len(r.get("voices") or []),
                "hw/mem": "%s/%s" % (r.get("hw"), r.get("mem")),
                "webgl": (r.get("webgl") or {}).get("unmaskedRenderer") if isinstance(r.get("webgl"), dict) else "null",
            })
        print(json.dumps(rows, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    sys.exit(main())
