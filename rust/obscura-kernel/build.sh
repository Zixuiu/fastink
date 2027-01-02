#!/usr/bin/env bash
# Build Obscura with render + stealth + native-webgl, optionally applying the
# kernel stealth patch (seeded canvas/audio noise, WebGL GPU table, timezone
# and locale, speech voices, document.fonts.check, per-context seed, lean V8
# flags) to the V8 bootstrap, WebGL layer, ops, browser context and CLI before
# compiling. Builds with the release-dist profile (opt-level=s + LTO + strip)
# so code-page RSS stays small enough for the 200/80 MiB gates.
#
#   ./build.sh            # plain build
#   ./build.sh --patch    # apply kernel_patch.py (idempotent), then build
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SRC="${SRC:-/root/obscura}"
if [ "${1:-}" = "--patch" ]; then
  python3 "$HERE/kernel_patch.py" "$SRC"
  python3 "$HERE/font_patch.py" "$SRC"
  python3 "$HERE/layout_patch.py" "$SRC"
  python3 "$HERE/memory_patch.py" "$SRC"
  python3 "$HERE/perf_patch.py" "$SRC"
fi
cd "$SRC"
export PATH="${CARGO_BIN_DIR:-/root/.cargo/bin}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
export CARGO_HOME="${CARGO_HOME:-/root/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-/root/.rustup}"
cargo build --profile release-dist -p obscura-cli --bins --features render,stealth,native-webgl -j "${JOBS:-4}"
cargo build --profile release-dist -p obscura-webgl --bin obscura-webgl-helper -j "${JOBS:-4}"
