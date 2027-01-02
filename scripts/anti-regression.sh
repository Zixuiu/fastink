#!/usr/bin/env bash
# FastInk anti-regression guards ("焊门"). See rust/docs/anti-regression.md.
#
# Usage:
#   scripts/anti-regression.sh source                  # no spawned camoufox/chromium/google-chrome/chrome/firefox, execve or playwright in Rust sources
#   scripts/anti-regression.sh package-name            # no Cargo package/target name contains camoufox
#   scripts/anti-regression.sh ps                      # no camoufox / firefox process is alive
#   scripts/anti-regression.sh ldd <binary>            # binary links no mozjs / libxul / camou
#   scripts/anti-regression.sh find-binary             # print the built engine binary path
#   scripts/anti-regression.sh all [<binary>]          # all four guards; binary auto-detected if omitted
#
# Exit code 0 = every requested guard passed, 1 = at least one guard is red.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fail() {
  echo "FAIL  $*" >&2
  return 1
}

guard_source() {
  local hits
  hits="$(grep -rnE 'Command::new\([^)]*(camoufox|firefox|obscura|chromium|google-chrome|chrome|playwright)|execve|playwright' rust/src rust/device-profile rust/fastink-native 2>/dev/null || true)"
  if [ -n "$hits" ]; then
    echo "$hits"
    fail "rust/src, rust/device-profile or rust/fastink-native spawns an external browser (camoufox/firefox/obscura/chromium/google-chrome/chrome/playwright), calls execve or uses playwright"
    return 1
  fi
  echo "OK    source: rust/src, rust/device-profile and rust/fastink-native clean (no camoufox/firefox/obscura/chromium spawn / execve / playwright)"
}

guard_package_name() {
  local hits
  hits="$(grep -rnE '^[[:space:]]*name[[:space:]]*=[[:space:]]*"[^"]*camoufox' --include=Cargo.toml \
    rust/Cargo.toml browser-shell/Cargo.toml rust/device-profile/Cargo.toml 2>/dev/null || true)"
  if [ -n "$hits" ]; then
    echo "$hits"
    fail "Cargo package/target name contains camoufox (must be fastink-engine)"
    return 1
  fi
  echo "OK    package-name: no Cargo package or target named *camoufox*"
}

guard_ps() {
  local hits
  hits="$(ps -eo comm,args | grep -Ei 'camoufox|firefox' | grep -v grep || true)"
  if [ -n "$hits" ]; then
    echo "$hits"
    fail "a camoufox / firefox process is alive"
    return 1
  fi
  echo "OK    ps: no camoufox / firefox process"
}

guard_ldd() {
  local bin="${1:-}"
  if [ -z "$bin" ] || [ ! -x "$bin" ]; then
    fail "ldd: engine binary not found: ${bin:-<none>}"
    return 1
  fi
  local hits
  hits="$(ldd "$bin" 2>/dev/null | grep -Ei 'mozjs|libxul|camou' || true)"
  if [ -n "$hits" ]; then
    echo "$hits"
    fail "ldd: $bin links mozjs / libxul / camoufox"
    return 1
  fi
  echo "OK    ldd: $bin links no mozjs / libxul / camou"
}

find_binary() {
  local name
  for name in fastink-engine camoufox-replay fastink; do
    if [ -x "rust/target/release/$name" ]; then
      echo "rust/target/release/$name"
      return 0
    fi
  done
  return 1
}

status=0

case "${1:-all}" in
  source)
    guard_source || status=1
    ;;
  package-name)
    guard_package_name || status=1
    ;;
  ps)
    guard_ps || status=1
    ;;
  ldd)
    guard_ldd "${2:-}" || status=1
    ;;
  find-binary)
    find_binary || { fail "no built engine binary under rust/target/release"; exit 1; }
    exit 0
    ;;
  all)
    bin="${2:-}"
    if [ -z "$bin" ]; then
      bin="$(find_binary || true)"
    fi
    guard_source || status=1
    guard_package_name || status=1
    guard_ps || status=1
    if [ -n "$bin" ]; then
      guard_ldd "$bin" || status=1
    else
      echo "SKIP  ldd: no built binary (build first, or pass its path)"
    fi
    ;;
  *)
    echo "usage: $0 {source|package-name|ps|ldd <binary>|find-binary|all [<binary>]}" >&2
    exit 2
    ;;
esac

if [ "$status" -ne 0 ]; then
  echo "anti-regression: FAILED" >&2
else
  echo "anti-regression: OK"
fi
exit "$status"
