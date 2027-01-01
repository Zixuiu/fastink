#!/usr/bin/env bash
set -u
cd /root/work/antidetect
N=${N:-5}
MAXC=${MAXC:-2}
mkdir -p results logs
for arm in l3 l4 camoufox; do
  for i in $(seq 1 "$N"); do
    while [ "$(jobs -rp | wc -l)" -ge "$MAXC" ]; do sleep 2; done
    python3 bench.py --arm "$arm" --run "$i" --out "results/run-${arm}-${i}.json"       > "logs/${arm}-${i}.log" 2>&1 &
    sleep 1
  done
done
wait
echo "ALL DONE"
