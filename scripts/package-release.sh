#!/usr/bin/env bash
# Assemble (or verify) the FastInk Linux release archive.
#
# The v0.1.0 archive was hand-rolled and shipped without the Python worker
# runtime in bin/, so the service exited at startup with NotFound. This script
# builds the archive from explicit inputs and verifies its contents against
# SHA256SUMS, so a missing runtime file fails the package step instead of the
# installer's first run.
#
# Package:
#   scripts/package-release.sh --out dist \
#     --engine rust/target/release/fastink-engine \
#     --obscura /root/obscura/target/release-dist/obscura \
#     --webgl-helper /root/obscura/target/release-dist/obscura-webgl-helper \
#     --webgl-runtime /root/obscura/target/release-dist/obscura-webgl/runtime \
#     --readme path/to/release-README.md
#
# Add the Python worker runtime on branches that still ship it (v0.1.0):
#   scripts/package-release.sh ... --python-worker
#
# Verify an existing archive:
#   scripts/package-release.sh --verify dist/fastink-linux-x64.tar.gz --python-worker
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
NAME="fastink-linux-x64"
OUT="dist"
ENGINE=""
OBSCURA=""
WEBGL_HELPER=""
WEBGL_RUNTIME=""
README=""
PYTHON_WORKER=0
VERIFY=""

PYTHON_RUNTIME_FILES=(
  "rust/browser_worker.py:bin/browser_worker.py"
  "browser_runtime.py:bin/browser_runtime.py"
  "mvp.py:bin/mvp.py"
  "camoufox_spoof.py:bin/camoufox_spoof.py"
)

die() { echo "FAIL  $*" >&2; exit 1; }
log() { echo "PKG   $*"; }

usage() {
  sed -n '2,22p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
  case "$1" in
    --out) OUT="$2"; shift 2 ;;
    --name) NAME="$2"; shift 2 ;;
    --engine) ENGINE="$2"; shift 2 ;;
    --obscura) OBSCURA="$2"; shift 2 ;;
    --webgl-helper) WEBGL_HELPER="$2"; shift 2 ;;
    --webgl-runtime) WEBGL_RUNTIME="$2"; shift 2 ;;
    --readme) README="$2"; shift 2 ;;
    --python-worker) PYTHON_WORKER=1; shift ;;
    --verify) VERIFY="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) die "unknown argument: $1" ;;
  esac
done

check_archive() {
  local root="$1"
  [ -f "$root/SHA256SUMS" ] || die "missing SHA256SUMS"
  [ -d "$root/bin" ] || die "missing bin/"
  (cd "$root" && sha256sum -c --quiet SHA256SUMS) || die "SHA256SUMS does not match archive contents"
  local listed
  listed="$(cd "$root" && sed 's/^[0-9a-f]\+  //' SHA256SUMS | sort)"
  local actual
  actual="$(cd "$root" && find . -type f ! -name SHA256SUMS | sed 's|^\./||' | sort)"
  [ "$listed" = "$actual" ] || die "SHA256SUMS does not cover every file in the archive"
  if [ "$PYTHON_WORKER" -eq 1 ]; then
    for entry in "${PYTHON_RUNTIME_FILES[@]}"; do
      local target="${entry#*:}"
      [ -f "$root/$target" ] || die "missing $target (the service stats it at startup)"
    done
  fi
  echo "OK    $root: $(wc -l < "$root/SHA256SUMS") files verified"
}

if [ -n "$VERIFY" ]; then
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  tar -xzf "$VERIFY" -C "$tmp"
  [ -d "$tmp/$NAME" ] || die "archive must contain $NAME/"
  check_archive "$tmp/$NAME"
  exit 0
fi

[ -n "$ENGINE" ] || die "--engine is required (or pass --verify)"
[ -x "$ENGINE" ] || die "--engine is not an executable: $ENGINE"
[ -n "$OBSCURA" ] && [ -x "$OBSCURA" ] || die "--obscura is not an executable: ${OBSCURA:-<unset>}"
[ -n "$WEBGL_HELPER" ] && [ -x "$WEBGL_HELPER" ] || die "--webgl-helper is not an executable: ${WEBGL_HELPER:-<unset>}"
[ -d "$WEBGL_RUNTIME" ] || die "--webgl-runtime is not a directory: ${WEBGL_RUNTIME:-<unset>}"
if [ "$PYTHON_WORKER" -eq 1 ]; then
  for entry in "${PYTHON_RUNTIME_FILES[@]}"; do
    [ -f "$ROOT/${entry%%:*}" ] || die "missing python runtime source ${entry%%:*}"
  done
fi

mkdir -p "$OUT"
stage="$OUT/$NAME"
rm -rf "$stage"
mkdir -p "$stage/bin" "$stage/obscura-webgl/runtime"

install -m 0755 "$ENGINE" "$stage/bin/$(basename "$ENGINE")"
install -m 0755 "$OBSCURA" "$stage/bin/obscura"
install -m 0755 "$WEBGL_HELPER" "$stage/bin/obscura-webgl-helper"
cp -a "$WEBGL_RUNTIME/." "$stage/obscura-webgl/runtime/"
if [ -n "$README" ]; then
  [ -f "$README" ] || die "--readme is not a file: $README"
  cp "$README" "$stage/README.md"
fi
if [ "$PYTHON_WORKER" -eq 1 ]; then
  for entry in "${PYTHON_RUNTIME_FILES[@]}"; do
    install -m 0644 "$ROOT/${entry%%:*}" "$stage/${entry#*:}"
  done
fi

(cd "$stage" && find . -type f ! -name SHA256SUMS -printf '%P\n' | sort | xargs sha256sum > SHA256SUMS)
check_archive "$stage"
archive="$OUT/$NAME.tar.gz"
tar -czf "$archive" -C "$OUT" "$NAME"
log "wrote $archive ($(du -h "$archive" | cut -f1))"
