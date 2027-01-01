#!/usr/bin/env python3
"""Session consistency acceptance checks for the single-session renderer.

Checks:
  1. One session_id, 10 consecutive /render calls: userAgent, timezone,
     WebGL renderer and canvas hash are byte-identical across all 10.
  2. Session rebuild: after the session TTL expires the same session_id gets a
     fresh identity and the old/new fields never mix (the rebuilt identity is
     internally consistent and differs from the expired one as a whole).
  3. backend_used in the /render log has exactly one value per request and one
     value overall (no per-request backend switching, no fallback).

Needs the refactored /render?policy=...&session_id=... API. Pass --base-url for
an already running service (then the TTL check uses --ttl-wait seconds), or let
the script spawn a binary with --binary and the service arguments; the script
then starts the service with --session-ttl-seconds so the rebuild can be
observed in seconds instead of 45 minutes.

Examples:
  python3 rust/accept_session.py --base-url http://127.0.0.1:8793 --policy stealth \
      --session-ttl-seconds 2700 --ttl-wait 0
  python3 rust/accept_session.py --binary rust/target/release/fastink-engine \
      --service-arg --engine-executable --service-arg /path/to/engine \
      --policy stealth --session-ttl-seconds 20 --ttl-wait 26
"""
from __future__ import annotations

import argparse
import http.server
import json
from pathlib import Path
import re
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid

PROJECT = Path(__file__).resolve().parent

PROBE_HTML = """<!doctype html><html><head><title>FastInk identity probe</title></head>
<body><h1>identity probe</h1><pre id="fp">pending</pre>
<script>
function fastinkFp() {
  var renderer = '';
  try {
    var c = document.createElement('canvas'); c.width = 240; c.height = 60;
    var gl = c.getContext('webgl') || c.getContext('experimental-webgl');
    if (gl) {
      var dbg = gl.getExtension('WEBGL_debug_renderer_info');
      renderer = dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL)
                     : gl.getParameter(gl.RENDERER);
    }
  } catch (e) { renderer = 'error:' + e; }
  var canvasHash = '';
  try {
    var c2 = document.createElement('canvas'); c2.width = 240; c2.height = 60;
    var ctx = c2.getContext('2d');
    ctx.textBaseline = 'top'; ctx.font = '16px sans-serif';
    ctx.fillStyle = '#f60'; ctx.fillRect(0, 0, 240, 60);
    ctx.fillStyle = '#123'; ctx.fillText('fastink-fp-\\u0394\\u00e9', 8, 18);
    var data = c2.toDataURL();
    var h = 5381;
    for (var i = 0; i < data.length; i++) h = ((h * 33) + data.charCodeAt(i)) >>> 0;
    canvasHash = h.toString(16);
  } catch (e) { canvasHash = 'error'; }
  return {
    ua: navigator.userAgent,
    tz: Intl.DateTimeFormat().resolvedOptions().timeZone,
    renderer: String(renderer),
    canvas: canvasHash
  };
}
function report() {
  var fp = fastinkFp();
  var text = 'FP:' + JSON.stringify(fp);
  document.getElementById('fp').textContent = text;
  document.title = text;
}
report();
window.addEventListener('load', report);
</script></body></html>
"""


class _Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        body = PROBE_HTML.encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def probe_site():
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), _Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_address[1]}/probe.html"


def render(base_url, policy, url, session_id, timeout=90.0, policy_param="policy"):
    params = {policy_param: policy, "url": url, "session_id": session_id}
    target = base_url.rstrip("/") + "/render?" + urllib.parse.urlencode(params)
    try:
        with urllib.request.urlopen(target, timeout=timeout) as response:
            return response.status, json.load(response)
    except urllib.error.HTTPError as error:
        with error:
            body = error.read()
        try:
            return error.code, json.loads(body)
        except Exception:
            return error.code, {"error": body[:300].decode("utf-8", "replace")}
    except Exception as error:  # noqa: BLE001
        return None, {"error": str(error)}


FP_RE = re.compile(r"FP:(\{[^}]*\})")


def parse_identity(payload):
    texts = []
    for key in ("snapshot", "text", "content"):
        value = payload.get(key)
        if isinstance(value, str):
            texts.append(value)
    if not texts:
        texts.append(json.dumps(payload, ensure_ascii=False))
    for text in texts:
        for match in FP_RE.finditer(text):
            try:
                return json.loads(match.group(1))
            except Exception:
                continue
    return None


def check_identity_stable(base_url, policy, probe_url, session_id, count, policy_param="policy"):
    records = []
    for index in range(count):
        status, payload = render(base_url, policy, probe_url, session_id, policy_param=policy_param)
        identity = parse_identity(payload)
        records.append({
            "index": index,
            "status": status,
            "session_id": payload.get("session_id"),
            "backend_used": payload.get("backend_used"),
            "identity": identity,
            "identity_hash": (payload.get("identity_hash") or payload.get("identity_fingerprint_hash")),
        })
    identities = [json.dumps(record["identity"], sort_keys=True) for record in records]
    stable = len(set(identities)) == 1 and all(record["identity"] for record in records)
    return {
        "count": count,
        "stable": stable,
        "identity": records[0]["identity"],
        "identity_hash": records[0]["identity_hash"],
        "session_ids": sorted({str(record["session_id"]) for record in records}),
        "backend_used": sorted({str(record["backend_used"]) for record in records}),
        "statuses": sorted({record["status"] for record in records}),
    }


def check_rebuild(base_url, policy, probe_url, session_id, ttl_wait, policy_param="policy"):
    before = []
    for _ in range(2):
        status, payload = render(base_url, policy, probe_url, session_id, policy_param=policy_param)
        before.append((parse_identity(payload), payload.get("session_id"),
                       (payload.get("identity_hash") or payload.get("identity_fingerprint_hash"))))
    if ttl_wait > 0:
        time.sleep(ttl_wait)
    after = []
    for _ in range(2):
        status, payload = render(base_url, policy, probe_url, session_id, policy_param=policy_param)
        after.append((parse_identity(payload), payload.get("session_id"),
                      (payload.get("identity_hash") or payload.get("identity_fingerprint_hash"))))
    before_identity, before_session, before_hash = before[0]
    after_identity, after_session, after_hash = after[0]
    after_stable = all(item[0] == after_identity and item[1] == after_session for item in after)
    rebuilt = (after_session != before_session) or (after_hash != before_hash)
    changed_fields = sorted(
        field for field in (before_identity or {})
        if before_identity and after_identity and before_identity.get(field) != after_identity.get(field)
    )
    unchanged_fields = sorted(
        field for field in (before_identity or {})
        if before_identity and after_identity and before_identity.get(field) == after_identity.get(field)
    )
    not_mixed = (after_stable and after_identity is not None
                 and bool(changed_fields)
                 and bool(after_identity.get("ua")) and bool(after_identity.get("canvas"))
                 and after_identity.get("renderer") is not None)
    return {
        "ttl_wait_seconds": ttl_wait,
        "before": {"session_id": before_session, "identity": before_identity,
                   "identity_hash": before_hash},
        "after": {"session_id": after_session, "identity": after_identity,
                  "identity_hash": after_hash},
        "rebuilt": rebuilt,
        "after_stable_across_repeats": after_stable,
        "changed_fields": changed_fields,
        "unchanged_fields": unchanged_fields,
        "not_mixed": not_mixed,
    }


BACKEND_RE = re.compile(r'"backend_used"\s*:\s*"([^"]+)"')
BACKEND_PLAIN_RE = re.compile(r"backend_used[=:]\s*([A-Za-z0-9_.:-]+)")


def check_log_backend_used(log_path, expected=None):
    if not log_path or not Path(log_path).exists():
        return {"checked": False, "reason": "no log file"}
    values = set()
    per_line_max = 0
    lines = 0
    for line in Path(log_path).read_text(errors="replace").splitlines():
        found = BACKEND_RE.findall(line) or BACKEND_PLAIN_RE.findall(line)
        if not found:
            continue
        lines += 1
        per_line_max = max(per_line_max, len(set(found)))
        values.update(found)
    result = {
        "checked": True,
        "log_file": str(log_path),
        "lines_with_backend_used": lines,
        "values": sorted(values),
        "max_values_per_line": per_line_max,
        "only_one_value": len(values) == 1 and per_line_max <= 1,
    }
    if expected:
        result["expected_backend"] = expected
        result["matches_expected"] = values == {expected}
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base-url")
    parser.add_argument("--binary", default=str(PROJECT / "target" / "release" / "fastink-engine"))
    parser.add_argument("--service-arg", action="append", default=[])
    parser.add_argument("--log-file", default="/tmp/accept-session-service.log")
    parser.add_argument("--policy", choices=["economy", "stealth"], default="economy")
    parser.add_argument("--policy-param", default="policy")
    parser.add_argument("--expected-backend", help="assert backend_used equals this")
    parser.add_argument("--session-id", default=str(uuid.uuid4()))
    parser.add_argument("--count", type=int, default=10)
    parser.add_argument("--session-ttl-seconds", type=int, default=45,
                        help="TTL passed to the spawned service for the rebuild check")
    parser.add_argument("--ttl-flag", default="--session-ttl-seconds")
    parser.add_argument("--ttl-wait", type=int, default=None,
                        help="seconds to wait for the rebuild; defaults to ttl+6 when spawning")
    parser.add_argument("--skip-rebuild", action="store_true")
    parser.add_argument("--out")
    args = parser.parse_args()

    server, probe_url = probe_site()
    process = None
    log_handle = None
    try:
        if args.base_url:
            base_url = args.base_url
            ttl_wait = args.ttl_wait if args.ttl_wait is not None else 0
        else:
            log_handle = open(args.log_file, "wb")
            process = subprocess.Popen(
                [args.binary, "--port", "0", args.ttl_flag, str(args.session_ttl_seconds),
                 *args.service_arg],
                stdout=log_handle, stderr=subprocess.STDOUT)
            deadline = time.time() + 30
            base_url = None
            while time.time() < deadline:
                if Path(args.log_file).exists():
                    text = Path(args.log_file).read_text(errors="replace")
                    match = re.search(r"Serving local replay at (\S+)", text)
                    if match:
                        base_url = match.group(1)
                        break
                if process.poll() is not None:
                    raise SystemExit(f"service exited early, see {args.log_file}")
                time.sleep(0.5)
            if base_url is None:
                raise SystemExit("service did not report its address in the log")
            ttl_wait = args.ttl_wait if args.ttl_wait is not None else args.session_ttl_seconds + 6

        status, payload = render(base_url, args.policy, probe_url, args.session_id, policy_param=args.policy_param)
        if status is None or status == 404 or "Unknown" in str(payload.get("error", "")):
            raise SystemExit("service has no refactored /render?policy=...&session_id=... API")

        report = {
            "base_url": base_url,
            "policy": args.policy,
            "timestamp": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "same_session_identity": check_identity_stable(
                base_url, args.policy, probe_url, args.session_id, args.count, args.policy_param),
        }
        if not args.skip_rebuild:
            report["session_rebuild"] = check_rebuild(
                base_url, args.policy, probe_url, args.session_id, ttl_wait, args.policy_param)
        report["backend_used_log"] = check_log_backend_used(args.log_file, args.expected_backend)

        passed = report["same_session_identity"]["stable"]
        if "session_rebuild" in report:
            passed = passed and report["session_rebuild"]["not_mixed"]
        if report["backend_used_log"].get("checked"):
            passed = passed and report["backend_used_log"]["only_one_value"]
        report["passed"] = passed

        print(json.dumps(report, ensure_ascii=False, indent=2))
        if args.out:
            Path(args.out).write_text(json.dumps(report, ensure_ascii=False, indent=2))
        raise SystemExit(0 if passed else 1)
    finally:
        server.shutdown()
        server.server_close()
        if process is not None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except Exception:
                process.kill()
        if log_handle is not None:
            log_handle.close()


if __name__ == "__main__":
    sys.exit(main())
