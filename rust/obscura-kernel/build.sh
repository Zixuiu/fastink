#!/usr/bin/env bash
# Build Obscura with render + stealth + native-webgl, optionally applying the
# kernel stealth patch (seeded canvas/audio noise, WebGL GPU table, timezone
# and locale, speech voices, document.fonts.check, per-session seed, lean V8
# flags) to the V8 bootstrap, WebGL layer, ops and CLI before compiling.
# Builds with the release-dist profile (opt-level=s + LTO + strip) so code-page
# RSS stays small enough for the 200/80 MiB gates.
#
#   ./build.sh            # plain build
#   ./build.sh --patch    # apply kernel_patch.py (idempotent), then build
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SRC="${SRC:-/root/obscura}"
if [ "${1:-}" = "--patch" ]; then
  python3 "$HERE/kernel_patch.py" \
    "$SRC/crates/obscura-js/js/bootstrap.js" \
    "$SRC/crates/obscura-js/js/webgl.js" \
    "$SRC/crates/obscura-js/src/ops.rs" \
    "$SRC/crates/obscura-cli/src/main.rs"
fi
cd "$SRC"
export PATH="${CARGO_BIN_DIR:-/root/.cargo/bin}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
export CARGO_HOME="${CARGO_HOME:-/root/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-/root/.rustup}"
cargo build --profile release-dist -p obscura-cli --bins --features render,stealth,native-webgl -j "${JOBS:-4}"
