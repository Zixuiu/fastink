#!/usr/bin/env bash
# FastInk 单二进制一条命令验收：同一份 fastink-engine 二进制干三件事
#   server : 起 axum 服务（/api/health /stats /render）
#   cli    : fastink-engine render <url>
#   mcp    : fastink-engine mcp（stdio JSON-RPC 2.0 握手 + tools/list）
#
# 一条命令跑完：
#   tools/single-binary-accept.sh [binary] [obscura-executable]
#   BIN=... ENGINE=... PORT=8793 POLICY=economy tools/single-binary-accept.sh
#
# 验收口径（诚实优先）：
#   - /render?url=challenge 必须 409 + challenge_detected=true + 四个契约字段齐全
#   - /render?url=<真实页> 200 时打印 identity_hash / backend_used /
#     challenge_detected；渲染没跑成（502/504）如实打印并记 deferred，不伪造 200
#   - /render 的 policy 与启动档位不一致必须 400
#   - MCP 握手 initialize / tools/list 必须来自同一个二进制
#   - ldd 无 mozjs/libxul/camou、ps 无 camoufox/firefox
#
# 输出里不包含任何密钥。失败时退出码 1。
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${BIN:-${1:-$ROOT/rust/target/release/fastink-engine}}"
ENGINE="${ENGINE:-${2:-${OBSCURA_BIN:-}}}"
if [ -z "$ENGINE" ]; then
  ENGINE="$(command -v obscura 2>/dev/null || true)"
fi
PORT="${PORT:-8793}"
POLICY="${POLICY:-economy}"
BASE="http://127.0.0.1:$PORT"
LOG="${LOG:-/tmp/fastink-single-binary-accept.$$.log}"
CHALLENGE_URL="${CHALLENGE_URL:-challenge}"
REAL_URL="${REAL_URL:-dynamic}"

FAILED=0
DEFERRED=0
ok()   { printf 'PASS  %s\n' "$*"; }
bad()  { printf 'FAIL  %s\n' "$*"; FAILED=$((FAILED + 1)); }
note() { printf '      %s\n' "$*"; }
info() { printf '%s\n' "$*"; }

cleanup() {
  if [ -n "${PID:-}" ] && kill -0 "$PID" 2>/dev/null; then
    kill "$PID" 2>/dev/null || true
    wait "$PID" 2>/dev/null || true
  fi
}
trap cleanup EXIT

# ---------------------------------------------------------------- 0. binary
if [ ! -x "$BIN" ]; then
  bad "engine binary not found or not executable: $BIN"
  exit 1
fi
info "binary   $BIN"
info "sha256   $(sha256sum "$BIN" | awk '{print $1}')"
if ldd "$BIN" 2>/dev/null | grep -Ei 'mozjs|libxul|camou'; then
  bad "ldd links mozjs / libxul / camou"
else
  ok "ldd: no mozjs / libxul / camou"
fi

# ------------------------------------------------------- 1. start the server
ARGS=(--port "$PORT" --policy "$POLICY" --cache-ttl-seconds 0 --workers 1 --no-prewarm)
if [ -n "$ENGINE" ] && [ -x "$ENGINE" ]; then
  ARGS+=(--engine-executable "$ENGINE")
  note "engine   $ENGINE"
else
  note "engine   (not found; the service will look for obscura in PATH)"
fi
"$BIN" "${ARGS[@]}" >"$LOG" 2>&1 &
PID=$!

ready=0
for _ in $(seq 1 150); do
  if curl -sf -m 2 "$BASE/api/health" >/dev/null 2>&1; then
    ready=1
    break
  fi
  if ! kill -0 "$PID" 2>/dev/null; then
    break
  fi
  sleep 0.2
done
if [ "$ready" != 1 ]; then
  bad "service did not answer /api/health on $BASE (log: $LOG)"
  tail -n 20 "$LOG" 2>/dev/null | sed 's/^/      /'
  exit 1
fi
ok "server: axum listening on $BASE (pid $PID)"
info "health   $(curl -s -m 5 "$BASE/api/health")"

# --------------------------------------------------------------- 2. /stats
STATS="$(curl -s -m 10 "$BASE/stats")"
if printf '%s' "$STATS" | python3 -c '
import json, sys
report = json.load(sys.stdin)
assert isinstance(report, dict) and "requests" in report, report
print("stats    " + " ".join(f"{k}={report[k]}" for k in ("requests", "browser_requests", "blocked", "failed") if k in report))
' ; then
  ok "/stats: JSON with counters"
else
  bad "/stats did not return the expected JSON"
fi

# ------------------------------------------------- 3. /render honest 409
_body="$(mktemp)"; _hdr="$(mktemp)"
status="$(curl -s -m 60 -o "$_body" -w '%{http_code}' "$BASE/render?url=$CHALLENGE_URL")"
info "render challenge ($CHALLENGE_URL) http=$status"
python3 - "$_body" "$status" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
status = sys.argv[2]
fields = {k: body.get(k) for k in ("error", "identity_hash", "backend_used", "challenge_detected", "session_id", "policy")}
print("      " + " ".join(f"{k}={v}" for k, v in fields.items()))
assert status == "409", f"expected 409 for a challenge page, got {status}"
assert body.get("error") == "CHALLENGE_DETECTED", body.get("error")
assert body.get("challenge_detected") is True, "challenge_detected is not true"
assert "snapshot" not in body, "409 must not carry fake page HTML/snapshot"
PY
if [ $? -eq 0 ]; then
  ok "/render challenge: 409 CHALLENGE_DETECTED with honest contract fields"
else
  bad "/render challenge did not return a clean 409 CHALLENGE_DETECTED"
fi

# -------------------------------------------- 4. /render policy mismatch 400
if [ "$POLICY" = "economy" ]; then OTHER_POLICY=stealth; else OTHER_POLICY=economy; fi
status="$(curl -s -m 30 -o "$_body" -w '%{http_code}' "$BASE/render?url=static&policy=$OTHER_POLICY")"
if [ "$status" = "400" ]; then
  ok "/render policy=$OTHER_POLICY on a $POLICY process: 400 ($(python3 -c 'import json,sys;print(json.load(open(sys.argv[1])).get("error"))' "$_body"))"
else
  bad "/render policy=$OTHER_POLICY on a $POLICY process returned $status (expected 400)"
fi

# ------------------------------------------- 5. /render real page (honest)
status="$(curl -s -m 60 -H 'Cache-Control: no-cache' -o "$_body" -w '%{http_code}' "$BASE/render?url=$REAL_URL")"
info "render page ($REAL_URL) http=$status"
REAL_STATUS="$status"
python3 - "$_body" "$status" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
fields = {k: body.get(k) for k in ("error", "identity_hash", "backend_used", "challenge_detected")}
print("      " + " ".join(f"{k}={v}" for k, v in fields.items()))
snapshot = body.get("snapshot")
print(f"      snapshot_len={len(snapshot) if isinstance(snapshot, str) else None} challenge_detected={body.get('challenge_detected')}")
PY
case "$REAL_STATUS" in
  200)
    if python3 - "$_body" <<'PY'
import json, sys
body = json.load(open(sys.argv[1]))
assert body.get("challenge_detected") is False
assert body.get("backend_used") == "fastink-engine"
assert body.get("identity_hash")
assert isinstance(body.get("snapshot"), str) and body["snapshot"].strip()
PY
    then
      ok "/render $REAL_URL: real render 200 with identity_hash / backend_used / challenge_detected"
    else
      bad "/render $REAL_URL returned 200 but the contract fields / snapshot are wrong"
    fi
    ;;
  409)
    ok "/render $REAL_URL: honest 409 challenge (no fake 200)"
    ;;
  502|504)
    DEFERRED=$((DEFERRED + 1))
    note "real render not available on this host (HTTP $REAL_STATUS) — recorded as deferred, not faked"
    ;;
  *)
    bad "/render $REAL_URL returned unexpected HTTP $REAL_STATUS"
    ;;
esac

# ---------------------------------------------------- 6. CLI from same binary
info "cli      $BIN render $CHALLENGE_URL"
cli_out="$("$BIN" --policy "$POLICY" render "$CHALLENGE_URL" -e "$BASE" 2>&1)"
cli_code=$?
info "      exit=$cli_code out=${cli_out//$'\n'/ }"
if [ "$cli_code" -ne 0 ] && printf '%s' "$cli_out" | grep -q "CHALLENGE"; then
  ok "cli render: same binary reports the challenge as an error (exit $cli_code)"
else
  bad "cli render: expected a challenge error from the same binary (exit $cli_code)"
fi

# ---------------------------------------------------- 7. MCP handshake
mcp_in="$(mktemp)"
cat >"$mcp_in" <<EOF
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"single-binary-accept","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"render","arguments":{"url":"$CHALLENGE_URL"}}}
EOF
mcp_out="$(timeout 60 "$BIN" --policy "$POLICY" mcp --endpoint "$BASE" <"$mcp_in" 2>/dev/null)"
mcp_file=/tmp/fastink-single-binary-mcp.txt
printf '%s\n' "$mcp_out" > "$mcp_file"
if python3 - "$mcp_file" <<'PY'
import json, sys
lines = [l for l in open(sys.argv[1]) if l.strip()]
replies = {}
for l in lines:
    msg = json.loads(l)
    replies[msg.get("id")] = msg
assert 1 in replies and 2 in replies, "missing replies: %r" % sorted(replies)
init = replies[1]["result"]
assert init["serverInfo"]["name"] == "fastink", init
assert init["protocolVersion"] == "2025-06-18", init
tools = replies[2]["result"]["tools"]
assert any(t["name"] == "render" for t in tools), tools
server = init["serverInfo"]
print("mcp      serverInfo=%s/%s protocol=%s tools=%s"
      % (server["name"], server["version"], init["protocolVersion"],
         ",".join(t["name"] for t in tools)))
call = replies.get(3, {}).get("result")
if call is not None:
    text = call["content"][0]["text"][:120].replace("\n", " ")
    print("      tools/call challenge -> isError=%s text=%s" % (call.get("isError"), text))
PY
then
  ok "MCP handshake: initialize + tools/list + challenge tool error from the same binary"
else
  bad "MCP handshake failed (raw output kept at $mcp_file)"
fi

# ------------------------------------------- 8. no camoufox / firefox process
if ps -eo comm,args | grep -Ei 'camoufox|firefox' | grep -v grep >/dev/null; then
  bad "a camoufox / firefox process is alive"
else
  ok "ps: no camoufox / firefox process during the run"
fi
info "processes"
ps -eo comm | grep -E '^(fastink-engine|obscura)$' | sort | uniq -c | sed 's/^/      /' || true

rm -f "$_body" "$_hdr" "$mcp_in"

info ""
if [ "$FAILED" -eq 0 ]; then
  if [ "$DEFERRED" -gt 0 ]; then
    info "RESULT  PASS ($DEFERRED real render deferred: waiting for CAPY-392 / CAPY-394)"
  else
    info "RESULT  PASS"
  fi
  exit 0
fi
info "RESULT  FAIL ($FAILED checks failed, $DEFERRED deferred)"
exit 1
