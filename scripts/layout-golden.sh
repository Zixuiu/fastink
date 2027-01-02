#!/usr/bin/env bash
# One-shot layout golden run + anti-regression gate.
#
#   scripts/layout-golden.sh                       # run all sites, then gate vs checked-in baseline
#   scripts/layout-golden.sh --gate-only out/layout-diff.json
#   scripts/layout-golden.sh --no-gate --out /tmp/golden
#   scripts/layout-golden.sh --update-baseline     # promote the fresh result to the baseline
#
# The gate is the Rust binary rust/src/bin/layout_gate.rs. Compilation goes
# through /tmp/cargo-build.lock so only one cargo job runs on this machine.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

OUT="${OUT:-/tmp/layout-golden}"
URLS_FILE="tools/layout-diff/real-sites.txt"
SITE_CATEGORIES="tools/layout-diff/site-categories.json"
BASELINE="bench/layout-results/layout-baseline.json"
OBSCURA_BIN="${OBSCURA_BIN:-/root/obscura/target/release-dist/obscura}"
CHROMIUM_BIN="${CHROMIUM_BIN:-}"
MAX_DROP_PP="1.0"
MAX_PAGE_DROP_PP="5.0"
GATE_ONLY=""
NO_GATE=0
UPDATE_BASELINE=0
WAIT_MS="${WAIT_MS:-800}"
TIMEOUT_MS="${TIMEOUT_MS:-40000}"
JOBS="${JOBS:-2}"
GATE_BIN="${GATE_BIN:-rust/target/release/layout_gate}"

while [ $# -gt 0 ]; do
  case "$1" in
    --out) OUT="$2"; shift 2 ;;
    --urls-file) URLS_FILE="$2"; shift 2 ;;
    --baseline) BASELINE="$2"; shift 2 ;;
    --obscura-bin) OBSCURA_BIN="$2"; shift 2 ;;
    --chromium-bin) CHROMIUM_BIN="$2"; shift 2 ;;
    --max-drop-pp) MAX_DROP_PP="$2"; shift 2 ;;
    --max-page-drop-pp) MAX_PAGE_DROP_PP="$2"; shift 2 ;;
    --gate-only) GATE_ONLY="$2"; shift 2 ;;
    --no-gate) NO_GATE=1; shift ;;
    --update-baseline) UPDATE_BASELINE=1; shift ;;
    --wait-ms) WAIT_MS="$2"; shift 2 ;;
    --timeout-ms) TIMEOUT_MS="$2"; shift 2 ;;
    --jobs) JOBS="$2"; shift 2 ;;
    --help|-h)
      sed -n '2,12p' "$0"
      exit 0
      ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

build_gate() {
  if [ ! -x "$GATE_BIN" ] || [ "rust/src/bin/layout_gate.rs" -nt "$GATE_BIN" ]; then
    echo "[layout-golden] building layout-gate under /tmp/cargo-build.lock (-j${JOBS})"
    flock /tmp/cargo-build.lock -c "cd '$ROOT/rust' && cargo build --release --bin layout_gate -j${JOBS}"
  fi
}

if [ -n "$GATE_ONLY" ]; then
  build_gate
  if [ "$UPDATE_BASELINE" = "1" ]; then
    "$GATE_BIN" --current "$GATE_ONLY" --update-baseline "$BASELINE"
  else
    "$GATE_BIN" --current "$GATE_ONLY" --baseline "$BASELINE" \
      --max-drop-pp "$MAX_DROP_PP" --max-page-drop-pp "$MAX_PAGE_DROP_PP"
  fi
  exit $?
fi

if [ ! -x "$OBSCURA_BIN" ]; then
  echo "[layout-golden] obscura binary not found: $OBSCURA_BIN" >&2
  exit 2
fi

ARGS=(
  --obscura-bin "$OBSCURA_BIN"
  --urls-file "$URLS_FILE"
  --wait-ms "$WAIT_MS"
  --timeout-ms "$TIMEOUT_MS"
  --out "$OUT"
  --timing
)
if [ -n "$CHROMIUM_BIN" ]; then
  ARGS+=(--chromium-bin "$CHROMIUM_BIN")
fi
if [ -f "$SITE_CATEGORIES" ]; then
  ARGS+=(--site-categories "$SITE_CATEGORIES")
fi

echo "[layout-golden] running $(grep -cvE '^[[:space:]]*(#|$)' "$URLS_FILE") sites, one at a time -> $OUT"
set +e
python3 tools/layout_diff.py "${ARGS[@]}"
RUN_RC=$?
set -e

if [ "$NO_GATE" = "1" ]; then
  exit "$RUN_RC"
fi

RESULT="$OUT/layout-diff.json"
if [ ! -f "$RESULT" ]; then
  echo "[layout-golden] no result file at $RESULT" >&2
  exit 2
fi

build_gate
if [ "$UPDATE_BASELINE" = "1" ]; then
  "$GATE_BIN" --current "$RESULT" --update-baseline "$BASELINE"
  exit 0
fi

if [ ! -f "$BASELINE" ]; then
  echo "[layout-golden] baseline not found: $BASELINE (use --update-baseline to create it)" >&2
  exit 2
fi
"$GATE_BIN" --current "$RESULT" --baseline "$BASELINE" \
  --max-drop-pp "$MAX_DROP_PP" --max-page-drop-pp "$MAX_PAGE_DROP_PP"
