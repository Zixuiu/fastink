#!/usr/bin/env bash
# Run the full baseline: Obscura (bare + --stealth) and Camoufox.
#
# Usage:
#   OBSCURA=/path/to/obscura-base CAMOUFOX=/path/to/camoufox-bin RUNS=5 ./run-all.sh
#
# Results land in results/<engine>.json next to this script.
set -euo pipefail
cd "$(dirname "$0")"

OBSCURA=${OBSCURA:?set OBSCURA to the obscura binary}
CAMOUFOX=${CAMOUFOX:?set CAMOUFOX to the camoufox-bin binary}
RUNS=${RUNS:-5}
OUT=${OUT:-results}
mkdir -p "$OUT"
PUBLIC=${PUBLIC:-1}
PUBLIC_FLAG=()
if [ "$PUBLIC" = "1" ]; then PUBLIC_FLAG=(--public); fi
SEED_FLAG=()
if [ -n "${SEED:-}" ]; then SEED_FLAG=(--fingerprint-seed "$SEED"); fi

python3 run_baseline.py --engine obscura --binary "$OBSCURA" --runs "$RUNS" "${PUBLIC_FLAG[@]}" "${SEED_FLAG[@]}" --out "$OUT/obscura-bare.json"
python3 run_baseline.py --engine obscura --binary "$OBSCURA" --stealth --runs "$RUNS" "${PUBLIC_FLAG[@]}" "${SEED_FLAG[@]}" --out "$OUT/obscura-stealth.json"
python3 run_baseline.py --engine camoufox --binary "$CAMOUFOX" --runs "$RUNS" "${PUBLIC_FLAG[@]}" --out "$OUT/camoufox.json"
