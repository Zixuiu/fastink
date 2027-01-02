#!/usr/bin/env bash
# Reproduce the README benchmark table (policy x 检测项 x 通过率) from a fresh clone.
#
#   scripts/reproduce.sh                     # full run (about 20-30 min)
#   scripts/reproduce.sh --runs-cloudflare 5 # smoke run (about 5 min)
#   FASTINK_ENGINE=/path/to/fastink-engine FASTINK_OBSCURA=/path/to/obscura scripts/reproduce.sh
#
# Prerequisites
#   * python3 (standard library only, no third-party packages)
#   * two binaries: the service `fastink-engine` and the engine `obscura`
#       - FASTINK_ENGINE   default: rust/target/release/fastink-engine
#       - FASTINK_OBSCURA  default: /opt/obscura/obscura
#     build them with rust/build.sh (see rust/README.md) or fetch the release
#     assets listed in README.md -> GitHub Release.
#   * outbound HTTPS (the matrix renders public detection / commercial sites).
#   * free local ports (default 18892 economy / 18893 stealth; override with
#     FASTINK_ECONOMY_PORT / FASTINK_STEALTH_PORT).
#
# What it does
#   1. starts one fastink-engine per policy (economy / stealth) with a fresh
#      cache (--cache-ttl-seconds 0, --workers 1, --no-prewarm)
#   2. runs the detection station matrix (bench/detection/run_matrix.py)
#   3. runs the commercial / anti-bot matrix (bench/detection/run_commercial.py)
#   4. runs the Cloudflare special: Turnstile demo + full-page interstitial
#      (bench/detection/run_cloudflare.py)
#   5. regenerates the README table and bench/detection/benchmark-baseline-<date>.json
#      from bench/detection/results/**/*.json (bench/detection/make_table.py)
#
# Timings (2027-01-02, temporary machine, 32 vCPU, EU exit IP 23.109.214.189)
#   detection matrix   10 stations x 2 policies : ~6 min
#   commercial matrix  17 sites x 3 runs x 2    : ~5 min
#   Cloudflare         2 targets x 20 runs x 2  : ~7 min
#   total                                      : ~20-30 min
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

ENGINE="${FASTINK_ENGINE:-$ROOT/rust/target/release/fastink-engine}"
OBSCURA="${FASTINK_OBSCURA:-/opt/obscura/obscura}"
ECONOMY_PORT="${FASTINK_ECONOMY_PORT:-18892}"
STEALTH_PORT="${FASTINK_STEALTH_PORT:-18893}"
RUNS_COMMERCIAL=3
RUNS_CLOUDFLARE=20
SKIP_STATIONS=""
SKIP_COMMERCIAL=""
SKIP_CLOUDFLARE=""

while [ $# -gt 0 ]; do
  case "$1" in
    --engine) ENGINE="$2"; shift 2 ;;
    --obscura) OBSCURA="$2"; shift 2 ;;
    --runs-commercial) RUNS_COMMERCIAL="$2"; shift 2 ;;
    --runs-cloudflare) RUNS_CLOUDFLARE="$2"; shift 2 ;;
    --skip-stations) SKIP_STATIONS=1; shift ;;
    --skip-commercial) SKIP_COMMERCIAL=1; shift ;;
    --skip-cloudflare) SKIP_CLOUDFLARE=1; shift ;;
    -h|--help) sed -n '1,40p' "$0"; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done

for bin in "$ENGINE" "$OBSCURA"; do
  if [ ! -x "$bin" ]; then
    echo "missing executable: $bin" >&2
    echo "build it (rust/build.sh) or pass --engine / --obscura (or FASTINK_ENGINE / FASTINK_OBSCURA)" >&2
    exit 1
  fi
done
command -v python3 >/dev/null || { echo "python3 is required" >&2; exit 1; }

WORK="$(mktemp -d "${TMPDIR:-/tmp}/fastink-reproduce-XXXXXX")"
echo '{}' > "$WORK/targets.json"
cleanup() {
  for pid in "${ECONOMY_PID:-}" "${STEALTH_PID:-}"; do
    [ -n "$pid" ] && kill "$pid" 2>/dev/null || true
  done
  wait 2>/dev/null || true
  rm -rf "$WORK"
}
trap cleanup EXIT

start_service() {
  local policy="$1" port="$2"
  "$ENGINE" --port "$port" --policy "$policy" \
    --engine-executable "$OBSCURA" --engine-stealth --spoof identity \
    --workers 1 --idle-seconds 1800 --cache-ttl-seconds 0 \
    --targets "$WORK/targets.json" --no-prewarm \
    > "$WORK/$policy.log" 2>&1 &
  echo $!
}

wait_ready() {
  local port="$1" tries=60
  while [ "$tries" -gt 0 ]; do
    if python3 - "$port" <<'PY' 2>/dev/null
import sys, urllib.request
urllib.request.urlopen(f"http://127.0.0.1:{sys.argv[1]}/stats", timeout=2).read()
PY
    then
      return 0
    fi
    sleep 1
    tries=$((tries - 1))
  done
  echo "service on port $port did not become ready" >&2
  return 1
}

echo "== starting services (economy:$ECONOMY_PORT stealth:$STEALTH_PORT)"
ECONOMY_PID="$(start_service economy "$ECONOMY_PORT")"
STEALTH_PID="$(start_service stealth "$STEALTH_PORT")"
wait_ready "$ECONOMY_PORT"
wait_ready "$STEALTH_PORT"
SERVICE_MAP="economy=http://127.0.0.1:$ECONOMY_PORT,stealth=http://127.0.0.1:$STEALTH_PORT"

T0=$(date +%s)
if [ -z "$SKIP_STATIONS" ]; then
  echo "== detection stations (~6 min)"
  python3 bench/detection/run_matrix.py --service "$SERVICE_MAP"
  echo "-- stations done in $(( $(date +%s) - T0 ))s"
fi

T1=$(date +%s)
if [ -z "$SKIP_COMMERCIAL" ]; then
  echo "== commercial / anti-bot matrix (~5 min)"
  python3 bench/detection/run_commercial.py --service "$SERVICE_MAP" --runs "$RUNS_COMMERCIAL"
  echo "-- commercial done in $(( $(date +%s) - T1 ))s"
fi

T2=$(date +%s)
if [ -z "$SKIP_CLOUDFLARE" ]; then
  echo "== Cloudflare special: Turnstile demo + interstitial (~7 min)"
  python3 bench/detection/run_cloudflare.py --service "$SERVICE_MAP" --runs "$RUNS_CLOUDFLARE"
  echo "-- Cloudflare done in $(( $(date +%s) - T2 ))s"
fi

echo "== regenerating README table + baseline JSON from results"
python3 bench/detection/make_table.py --write --baseline "bench/detection/benchmark-baseline-$(date -u +%F).json"

echo "== done in $(( $(date +%s) - T0 ))s"
