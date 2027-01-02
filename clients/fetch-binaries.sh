#!/usr/bin/env bash
# Download the engine binaries of the current release into ./dist so the
# Dockerfile can ship them. The repository is private, so the token is passed
# to curl through a 0600 config file and never appears on a command line.
#
#   clients/fetch-binaries.sh [tag]
#
# Without a tag the latest release with an `obscura-*` tag is used.
set -euo pipefail

REPO="${REPO:-Zixuiu/fastink}"
TOKEN_FILE="${GITHUB_TOKEN_FILE:-/root/.config/ck-git/github.com.token}"
DIST="${DIST:-$(cd "$(dirname "$0")/.." && pwd)/dist}"
API="https://api.github.com/repos/${REPO}"

umask 077
[ -r "$TOKEN_FILE" ] || { echo "token file not readable: $TOKEN_FILE" >&2; exit 1; }
CFG="$(mktemp)"
trap 'rm -f "$CFG"' EXIT
printf 'header = "Authorization: Bearer %s"\n' "$(cat "$TOKEN_FILE")" > "$CFG"

TAG="${1:-}"
if [ -z "$TAG" ]; then
  TAG="$(curl -fsSL -K "$CFG" "${API}/releases?per_page=20" \
    | python3 -c 'import json,sys; print(next(r["tag_name"] for r in json.load(sys.stdin) if r["tag_name"].startswith("obscura-")))')"
fi
echo "release: $TAG"

mkdir -p "$DIST"
python3 - "$CFG" "${API}/releases/tags/${TAG}" "$DIST" <<'PY'
import json, subprocess, sys
cfg, url, dist = sys.argv[1], sys.argv[2], sys.argv[3]
release = json.loads(subprocess.check_output(["curl", "-fsSL", "-K", cfg, url]))
for asset in release["assets"]:
    name = asset["name"]
    if name.startswith("obscura-linux-x64"):
        target = f"{dist}/obscura"
    elif name.startswith("fastink-engine-linux-x64"):
        target = f"{dist}/fastink-engine"
    else:
        continue
    subprocess.check_call(["curl", "-fsSL", "-K", cfg, "-o", target, asset["browser_download_url"]])
    print(f"{name} -> {target}")
PY

chmod 0755 "$DIST/obscura" "$DIST/fastink-engine"
ls -l "$DIST"
