#!/usr/bin/env bash
# Reproduce the README benchmark table (policy x 检测项 x 通过率) from a fresh clone.
#
#   scripts/reproduce.sh                     # full run (10 seed x stations + corpus + commercial + Cloudflare)
#   scripts/reproduce.sh --seeds 1 --skip-corpus --runs-cloudflare 5   # smoke run (about 5 min)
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
#   1. runs the detection station matrix once per seed (--seeds, default 10):
#      the two services are restarted before every seed, so each seed is a
#      fresh session with its own identity_hash -> results/<policy>/<seed>/*.json
#      (10 seeds x 2 policies x stations = one JSON per seed x site x policy)
#   2. renders the 126-site corpus (bench/detection/corpus-126.json) with both
#      policies and picks the best profile per domain -> results/corpus/*.json
#   3. runs the commercial / anti-bot matrix (bench/detection/run_commercial.py)
#   4. runs the Cloudflare special: Turnstile demo + full-page interstitial
#      (bench/detection/run_cloudflare.py)
#   5. regenerates the README table, results/latest.json and
#      bench/detection/benchmark-baseline-<date>.json from
#      bench/detection/results/**/*.json (bench/detection/make_table.py)
#
# Timings (2027-01-02, temporary machine, 32 vCPU, EU exit IP 23.109.214.189)
#   detection matrix   10 stations x 2 policies x 10 seeds : ~20 min
#   corpus             126 sites x 2 policies              : ~15-20 min
#   commercial matrix  17 sites x 3 runs x 2               : ~5 min
#   Cloudflare         2 targets x 20 runs x 2             : ~7 min
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

ENGINE="${FASTINK_ENGINE:-$ROOT/rust/target/release/fastink-engine}"
OBSCURA="${FASTINK_OBSCURA:-/opt/obscura/obscura}"
ECONOMY_PORT="${FASTINK_ECONOMY_PORT:-18892}"
STEALTH_PORT="${FASTINK_STEALTH_PORT:-18893}"
SEEDS="${FASTINK_SEEDS:-10}"
RUNS_COMMERCIAL=3
RUNS_CLOUDFLARE=20
STATION_ONLY=""
SKIP_STATIONS=""
SKIP_CORPUS=""
SKIP_COMMERCIAL=""
SKIP_CLOUDFLARE=""
RESUME_CORPUS=""

while [ $# -gt 0 ]; do
  case "$1" in
    --engine) ENGINE="$2"; shift 2 ;;
    --obscura) OBSCURA="$2"; shift 2 ;;
    --seeds) SEEDS="$2"; shift 2 ;;
    --only-stations) STATION_ONLY="$2"; shift 2 ;;
    --runs-commercial) RUNS_COMMERCIAL="$2"; shift 2 ;;
    --runs-cloudflare) RUNS_CLOUDFLARE="$2"; shift 2 ;;
    --skip-stations) SKIP_STATIONS=1; shift ;;
    --skip-corpus) SKIP_CORPUS=1; shift ;;
    --skip-commercial) SKIP_COMMERCIAL=1; shift ;;
    --skip-cloudflare) SKIP_CLOUDFLARE=1; shift ;;
    --resume-corpus) RESUME_CORPUS="--resume"; shift ;;
    -h|--help) sed -n '1,45p' "$0"; exit 0 ;;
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

ENGINE_COMMIT="$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || true)"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/fastink-reproduce-XXXXXX")"
echo '{}' > "$WORK/targets.json"
cleanup() {
  stop_services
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

port_ready() {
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
  return 1
}

start_services() {
  echo "== starting services (economy:$ECONOMY_PORT stealth:$STEALTH_PORT)"
  ECONOMY_PID="$(start_service economy "$ECONOMY_PORT")"
  STEALTH_PID="$(start_service stealth "$STEALTH_PORT")"
  port_ready "$ECONOMY_PORT" || { echo "economy service did not become ready" >&2; exit 1; }
  port_ready "$STEALTH_PORT" || { echo "stealth service did not become ready" >&2; exit 1; }
}

stop_pid() {
  local pid="${1:-}"
  [ -n "$pid" ] || return 0
  kill "$pid" 2>/dev/null || true
  local tries=50
  while [ "$tries" -gt 0 ] && kill -0 "$pid" 2>/dev/null; do
    sleep 0.2
    tries=$((tries - 1))
  done
  kill -9 "$pid" 2>/dev/null || true
}

stop_services() {
  stop_pid "${ECONOMY_PID:-}"
  stop_pid "${STEALTH_PID:-}"
  ECONOMY_PID=""
  STEALTH_PID=""
}

SERVICE_MAP="economy=http://127.0.0.1:$ECONOMY_PORT,stealth=http://127.0.0.1:$STEALTH_PORT"

run_seed() {
  local seed_idx="$1" attempt=1
  while [ "$attempt" -le 3 ]; do
    echo "== detection stations: seed $seed_idx/$SEEDS (attempt $attempt)"
    start_services
    if [ -n "$STATION_ONLY" ]; then
      python3 bench/detection/run_matrix.py --service "$SERVICE_MAP" --only "$STATION_ONLY" \
        --engine-commit "$ENGINE_COMMIT"
    else
      python3 bench/detection/run_matrix.py --service "$SERVICE_MAP" --engine-commit "$ENGINE_COMMIT"
    fi
    stop_services
    # A service that dies mid-seed produces results/<policy>/unknown/*.json
    # (connection refused, no identity). Drop those and run the seed again.
    if [ -d bench/detection/results/economy/unknown ] || [ -d bench/detection/results/stealth/unknown ]; then
      echo "-- service dropped mid-seed: discarding results/*/unknown and retrying seed $seed_idx"
      rm -rf bench/detection/results/economy/unknown bench/detection/results/stealth/unknown
      attempt=$((attempt + 1))
      continue
    fi
    return 0
  done
}

T0=$(date +%s)
if [ -z "$SKIP_STATIONS" ]; then
  for seed_idx in $(seq 1 "$SEEDS"); do
    run_seed "$seed_idx"
  done
  echo "-- stations done in $(( $(date +%s) - T0 ))s"
fi

T1=$(date +%s)
if [ -z "$SKIP_COMMERCIAL" ] || [ -z "$SKIP_CLOUDFLARE" ] || [ -z "$SKIP_CORPUS" ]; then
  start_services
fi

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

T3=$(date +%s)
if [ -z "$SKIP_CORPUS" ]; then
  echo "== 126-site corpus, best profile per domain (~15-20 min)"
  python3 bench/detection/run_corpus.py --service "$SERVICE_MAP" $RESUME_CORPUS
  echo "-- corpus done in $(( $(date +%s) - T3 ))s"
fi

stop_services

echo "== regenerating README table + results/latest.json + baseline JSON from results"
python3 bench/detection/make_table.py --write --baseline "bench/detection/benchmark-baseline-$(date -u +%F).json"

echo "== done in $(( $(date +%s) - T0 ))s"
