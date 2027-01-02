#!/usr/bin/env bash
# Regenerate fixtures/tls/chrome-<major>.bin from real Chrome for Testing builds.
#
#   CHROME_145=/path/to/chrome-linux64/chrome \
#   CHROME_146=/path/to/chrome-linux64/chrome \
#   CHROME_147=/path/to/chrome-linux64/chrome \
#   tools/tls_fixtures/regenerate.sh
#
# Chrome for Testing downloads:
#   https://storage.googleapis.com/chrome-for-testing-public/<version>/linux64/chrome-linux64.zip
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
for major in $(seq 120 148); do
  var="CHROME_${major}"
  chrome="${!var:-}"
  if [ -z "$chrome" ]; then
    echo "skip $major: $var is not set"
    continue
  fi
  extra=""
  if [ "$major" -lt 135 ]; then
    extra="--allow-unstable"
  fi
  python3 "$HERE/capture_chrome_clienthello.py" \
    --chrome "$chrome" --major "$major" $extra \
    --out "$REPO/fixtures/tls/chrome-${major}.bin"
done
