#!/usr/bin/env bash
# Deploy a new Obscura engine binary from a GitHub release to /opt/obscura/obscura.
#
# Flow: download -> verify sha256 -> back up the live binary -> atomic replace
#       -> restart FastInk 8793 -> poll /stats, roll back automatically on timeout.
# See rust/docs/deploy-runbook.md for the upgrade and rollback procedure.
set -euo pipefail

REPO="${REPO:-Zixuiu/fastink}"
TOKEN_FILE="${GITHUB_TOKEN_FILE:-/root/.config/ck-git/github.com.token}"
RELEASE_TAG=""
ASSET=""
URL=""
EXPECT_SHA=""
DRY_RUN=0
ENGINE="${ENGINE:-/opt/obscura/obscura}"
BACKUP_DIR="${BACKUP_DIR:-/opt/obscura}"
RESTART_SCRIPT="${RESTART_SCRIPT:-/root/oc/restart-fastink.sh}"
STATS_URL="${STATS_URL:-http://127.0.0.1:8793/stats}"
TIMEOUT="${TIMEOUT:-90}"
LOCK_FILE="${LOCK_FILE:-/tmp/deploy-engine.lock}"

PORT="$(printf '%s' "$STATS_URL" | sed -E 's#^[a-z]+://[^/:]+:?([0-9]*).*#\1#')"
[ -n "$PORT" ] || PORT=8793

log() { printf '[deploy] %s\n' "$*"; }
die() { printf '[deploy] ERROR: %s\n' "$*" >&2; exit 1; }

usage() {
  cat <<'EOF'
Usage: scripts/deploy-engine.sh --release-tag <tag> (--asset <name> | --url <url>) [options]

Required (one source):
  --release-tag <tag>     GitHub release tag, e.g. v0.1.0 (also locates SHA256SUMS)
  --asset <name>          Release asset name, e.g. obscura-linux-x64-1e2f5659
  --url <url>             Download URL of the engine binary (use with --release-tag)

Optional:
  --sha256 <hex>          Pin the expected sha256 of the downloaded file
  --dry-run               Download + verify only; never touch /opt/obscura nor restart
  --engine <path>         Live engine binary path (default /opt/obscura/obscura)
  --backup-dir <dir>      Where obscura.bak-<date> is written (default /opt/obscura)
  --restart-script <path> Restart helper (default /root/oc/restart-fastink.sh)
  --stats-url <url>       Health endpoint (default http://127.0.0.1:8793/stats)
  --timeout <seconds>     Wait for /stats 200 after restart (default 90)
  --repo <owner/repo>     GitHub repository (default Zixuiu/fastink)
  -h, --help              Show this help

Examples:
  scripts/deploy-engine.sh --release-tag v0.1.0 --asset obscura-linux-x64-c2d4454c --dry-run
  scripts/deploy-engine.sh --release-tag v0.1.0 --asset obscura-linux-x64-c2d4454c
  scripts/deploy-engine.sh --release-tag v0.1.0 --url https://github.com/Zixuiu/fastink/releases/download/v0.1.0/obscura-linux-x64-c2d4454c
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --release-tag) RELEASE_TAG="${2:-}"; shift 2 ;;
    --asset) ASSET="${2:-}"; shift 2 ;;
    --url) URL="${2:-}"; shift 2 ;;
    --sha256) EXPECT_SHA="${2:-}"; shift 2 ;;
    --dry-run) DRY_RUN=1; shift ;;
    --engine) ENGINE="${2:-}"; shift 2 ;;
    --backup-dir) BACKUP_DIR="${2:-}"; shift 2 ;;
    --restart-script) RESTART_SCRIPT="${2:-}"; shift 2 ;;
    --stats-url) STATS_URL="${2:-}"; shift 2 ;;
    --timeout) TIMEOUT="${2:-}"; shift 2 ;;
    --repo) REPO="${2:-}"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) usage >&2; die "unknown argument: $1" ;;
  esac
done

PORT="$(printf '%s' "$STATS_URL" | sed -E 's#^[a-z]+://[^/:]+:?([0-9]*).*#\1#')"
[ -n "$PORT" ] || PORT=8793

[ -n "$ASSET$URL" ] || die "need --asset or --url (see --help)"
if [ -n "$URL" ] && [ -z "$ASSET" ]; then
  ASSET="$(basename "${URL%%\?*}")"
fi
if [ -z "$URL" ]; then
  [ -n "$RELEASE_TAG" ] || die "--asset requires --release-tag (or pass --url)"
  URL="https://github.com/$REPO/releases/download/$RELEASE_TAG/$ASSET"
fi
[ "$TIMEOUT" -gt 0 ] 2>/dev/null || die "--timeout must be a positive integer"
[ -n "$EXPECT_SHA" ] && EXPECT_SHA="$(printf '%s' "$EXPECT_SHA" | tr 'A-F' 'a-f')"
if [ "$EXPECT_SHA" != "" ]; then
  printf '%s' "$EXPECT_SHA" | grep -Eq '^[0-9a-f]{64}$' || die "--sha256 must be 64 hex characters"
fi

TMP_DIR="$(mktemp -d /tmp/deploy-engine.XXXXXX)"
TOKEN_CFG=""
cleanup() {
  rm -rf "$TMP_DIR"
  [ -n "$TOKEN_CFG" ] && rm -f "$TOKEN_CFG"
}
trap cleanup EXIT

# Use the GitHub token through a 0600 curl config so it never shows up in ps or logs.
setup_auth() {
  if [ -s "$TOKEN_FILE" ]; then
    TOKEN_CFG="$TMP_DIR/curl-auth.cfg"
    ( umask 077; printf 'header = "Authorization: Bearer %s"\n' "$(tr -d '\r\n' < "$TOKEN_FILE")" > "$TOKEN_CFG" )
  fi
}

gh_curl() {
  if [ -n "$TOKEN_CFG" ]; then
    curl -fsSL --retry 3 --config "$TOKEN_CFG" "$@"
  else
    curl -fsSL --retry 3 "$@"
  fi
}

file_sha256() { sha256sum "$1" | awk '{print $1}'; }

sha256sums_lookup() {
  local sums="$1" name="$2" prefix="$3" hit=""
  [ -s "$sums" ] || return 1
  hit="$(awk -v n="$name" '{h=$1; f=$2; sub(/^\*/, "", f); sub(/^\.\//, "", f);
      if (f == n || f ~ ("(^|/)" n "$")) { print h; exit } }' "$sums")"
  if [ -z "$hit" ] && [ -n "$prefix" ]; then
    hit="$(awk -v p="$prefix" 'length($1) == 64 && $1 ~ ("^" p) { print $1; exit }' "$sums")"
  fi
  [ -n "$hit" ] && printf '%s\n' "$hit"
}

api_asset_digest() {
  local name="$1" json digest=""
  json="$TMP_DIR/release.json"
  gh_curl "https://api.github.com/repos/$REPO/releases/tags/$RELEASE_TAG" -o "$json" 2>/dev/null || return 1
  digest="$(python3 - "$json" "$name" <<'PY'
import json, sys
try:
    d = json.load(open(sys.argv[1]))
except Exception:
    sys.exit(0)
for a in d.get("assets", []):
    if a.get("name") == sys.argv[2]:
        dig = (a.get("digest") or "").strip()
        if dig.startswith("sha256:"):
            print(dig.split(":", 1)[1])
        break
PY
)"
  [ -n "$digest" ] && printf '%s\n' "$digest"
}

NAME_PREFIX="$(printf '%s' "$ASSET" | sed -En 's/.*-([0-9a-f]{8,64})$/\1/p')"

setup_auth

log "engine target: $ENGINE"
log "asset: $ASSET"
log "url: $URL"
if [ -f "$ENGINE" ]; then
  log "current engine sha256: $(file_sha256 "$ENGINE")"
else
  log "current engine missing at $ENGINE"
fi

# 1. download
TARGET="$TMP_DIR/$ASSET"
log "downloading to $TARGET"
gh_curl -o "$TARGET" "$URL" || die "download failed: $URL"
[ -s "$TARGET" ] || die "downloaded file is empty"

# 2. verify sha256
ACTUAL_SHA="$(file_sha256 "$TARGET")"
log "downloaded sha256: $ACTUAL_SHA"

EXPECTED_FROM_SUMS=""
EXPECTED_FROM_API=""
if [ -n "$RELEASE_TAG" ]; then
  log "fetching SHA256SUMS for $RELEASE_TAG"
  if gh_curl -o "$TMP_DIR/SHA256SUMS" "https://github.com/$REPO/releases/download/$RELEASE_TAG/SHA256SUMS"; then
    EXPECTED_FROM_SUMS="$(sha256sums_lookup "$TMP_DIR/SHA256SUMS" "$ASSET" "$NAME_PREFIX" || true)"
    if [ -n "$EXPECTED_FROM_SUMS" ]; then
      log "SHA256SUMS lists this asset: $EXPECTED_FROM_SUMS"
    else
      log "SHA256SUMS has no line for $ASSET (v0.1.0 lists tarball paths like bin/obscura)"
    fi
  else
    log "WARN: could not download SHA256SUMS for $RELEASE_TAG"
  fi
  EXPECTED_FROM_API="$(api_asset_digest "$ASSET" || true)"
  [ -n "$EXPECTED_FROM_API" ] && log "release asset digest: $EXPECTED_FROM_API"
else
  log "no --release-tag given: skipping SHA256SUMS and release digest lookup"
fi

VERIFIED_BY=""
if [ -n "$EXPECT_SHA" ]; then
  [ "$ACTUAL_SHA" = "$EXPECT_SHA" ] || die "sha256 mismatch: got $ACTUAL_SHA, pinned $EXPECT_SHA"
  VERIFIED_BY="--sha256"
fi
if [ -n "$EXPECTED_FROM_SUMS" ]; then
  [ "$ACTUAL_SHA" = "$EXPECTED_FROM_SUMS" ] || die "sha256 mismatch vs SHA256SUMS: got $ACTUAL_SHA, expected $EXPECTED_FROM_SUMS"
  VERIFIED_BY="${VERIFIED_BY:+$VERIFIED_BY,}SHA256SUMS"
fi
if [ -n "$EXPECTED_FROM_API" ]; then
  [ "$ACTUAL_SHA" = "$EXPECTED_FROM_API" ] || die "sha256 mismatch vs release asset digest: got $ACTUAL_SHA, expected $EXPECTED_FROM_API"
  VERIFIED_BY="${VERIFIED_BY:+$VERIFIED_BY,}release-digest"
fi
if [ -n "$NAME_PREFIX" ]; then
  case "$ACTUAL_SHA" in
    "$NAME_PREFIX"*) VERIFIED_BY="${VERIFIED_BY:+$VERIFIED_BY,}filename-prefix" ;;
    *) die "asset name prefix $NAME_PREFIX does not match sha256 $ACTUAL_SHA" ;;
  esac
fi
[ -n "$VERIFIED_BY" ] || die "no checksum anchor: pass --release-tag (for SHA256SUMS/digest) or --sha256 <hex>"
log "sha256 OK (verified by: $VERIFIED_BY)"

if [ "$(head -c 4 "$TARGET" | od -An -c | tr -d ' \n')" != '177ELF' ]; then
  die "downloaded file is not an ELF binary"
fi
log "ELF header OK"

if [ "$DRY_RUN" = 1 ]; then
  STAMP="$(date +%m%d-%H%M)"
  log "DRY RUN: no changes made to $ENGINE, no restart performed"
  log "DRY RUN plan:"
  log "  1. backup:  cp -p $ENGINE $BACKUP_DIR/obscura.bak-$STAMP"
  log "  2. replace: install -m 0755 <downloaded> $ENGINE.new && mv -f $ENGINE.new $ENGINE"
  log "  3. restart: stop 8793 process group, then GITHUB_USER= GITHUB_PASS= GITHUB_CODE= bash $RESTART_SCRIPT"
  log "  4. verify:  poll $STATS_URL every 2s for ${TIMEOUT}s; roll back to backup on timeout"
  exit 0
fi

# 3. lock out concurrent deploys
exec 9>"$LOCK_FILE"
flock -n 9 || die "another deploy is already running ($LOCK_FILE)"

[ -f "$ENGINE" ] || die "live engine not found: $ENGINE"
[ -f "$RESTART_SCRIPT" ] || die "restart script not found: $RESTART_SCRIPT"

# 4. backup
STAMP="$(date +%m%d-%H%M)"
BACKUP="$BACKUP_DIR/obscura.bak-$STAMP"
[ -e "$BACKUP" ] && BACKUP="$BACKUP_DIR/obscura.bak-$STAMP-$(date +%S)"
OLD_SHA="$(file_sha256 "$ENGINE")"
cp -p "$ENGINE" "$BACKUP" || die "backup failed: $BACKUP"
[ "$(file_sha256 "$BACKUP")" = "$OLD_SHA" ] || die "backup checksum mismatch: $BACKUP"
log "backed up current engine ($OLD_SHA) to $BACKUP"

# 5. atomic replace
NEW="$ENGINE.new"
install -m 0755 "$TARGET" "$NEW" || die "cannot stage new binary at $NEW"
[ "$(file_sha256 "$NEW")" = "$ACTUAL_SHA" ] || { rm -f "$NEW"; die "staged binary checksum mismatch"; }
sync
mv -f "$NEW" "$ENGINE" || die "cannot move new binary into place"
log "replaced $ENGINE -> $ACTUAL_SHA"

stop_8793() {
  local pids pgid
  pids="$(ss -ltnp 2>/dev/null | awk -v p=":$PORT" '$4 ~ p"$" {print $0}' | grep -o 'pid=[0-9]*' | cut -d= -f2 | sort -u || true)"
  [ -n "$pids" ] || return 0
  for pid in $pids; do
    pgid="$(ps -o pgid= -p "$pid" 2>/dev/null | tr -d ' ' || true)"
    if [ -n "$pgid" ] && [ "$pgid" != "1" ]; then
      kill -TERM -- "-$pgid" 2>/dev/null || true
    fi
    kill -TERM "$pid" 2>/dev/null || true
  done
  for _ in $(seq 1 15); do
    if ! curl -s -m 2 -o /dev/null "$STATS_URL" 2>/dev/null; then
      return 0
    fi
    sleep 1
  done
  for pid in $pids; do
    pgid="$(ps -o pgid= -p "$pid" 2>/dev/null | tr -d ' ' || true)"
    [ -n "$pgid" ] && [ "$pgid" != "1" ] && kill -KILL -- "-$pgid" 2>/dev/null || true
    kill -KILL "$pid" 2>/dev/null || true
  done
  sleep 1
}

restart_service() {
  stop_8793
  log "restarting FastInk via $RESTART_SCRIPT"
  GITHUB_USER= GITHUB_PASS= GITHUB_CODE= bash "$RESTART_SCRIPT" || log "WARN: restart script exited non-zero"
}

poll_stats() {
  local limit="$1" deadline code
  deadline=$(( $(date +%s) + limit ))
  while [ "$(date +%s)" -lt "$deadline" ]; do
    code="$(curl -s -m 5 -o "$TMP_DIR/stats.json" -w '%{http_code}' "$STATS_URL" 2>/dev/null || true)"
    if [ "$code" = "200" ]; then
      return 0
    fi
    sleep 2
  done
  return 1
}

# 6. restart and verify
restart_service
if poll_stats "$TIMEOUT"; then
  LIVE_SHA="$(file_sha256 "$ENGINE")"
  ENGINE_FIELD="$(python3 - "$TMP_DIR/stats.json" <<'PY'
import json, sys
try:
    d = json.load(open(sys.argv[1]))
except Exception:
    print("unparsed")
else:
    print("%s requests=%s launches=%s" % (
        d.get("browser", {}).get("engine", "?"),
        d.get("requests", "?"),
        d.get("browser", {}).get("launches", "?")))
PY
)"
  log "stats 200 at $STATS_URL (browser.engine $ENGINE_FIELD)"
  if [ "$LIVE_SHA" = "$ACTUAL_SHA" ]; then
    log "deployed engine sha256: $LIVE_SHA (matches downloaded asset)"
  else
    log "WARN: live engine sha256 $LIVE_SHA differs from $ACTUAL_SHA"
  fi
  log "DONE: engine upgraded; rollback copy at $BACKUP"
  exit 0
fi

# 7. automatic rollback
log "ERROR: $STATS_URL did not return 200 within ${TIMEOUT}s -> rolling back to $BACKUP"
install -m 0755 "$BACKUP" "$ENGINE.rollback" || die "rollback staging failed"
mv -f "$ENGINE.rollback" "$ENGINE" || die "rollback replace failed"
log "restored $ENGINE from $BACKUP ($(file_sha256 "$ENGINE"))"
restart_service
if poll_stats "$TIMEOUT"; then
  log "ROLLBACK OK: service responding 200 again, engine sha256 $(file_sha256 "$ENGINE")"
  exit 2
fi
log "ROLLBACK FAILED: $STATS_URL still not 200 after rollback; manual intervention needed"
exit 3
