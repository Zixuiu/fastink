#!/usr/bin/env bash
# Build Obscura with the render + stealth features, optionally applying the
# kernel stealth patch (seeded canvas noise, Windows speech voices, seeded
# document.fonts.check) to the V8 bootstrap before compiling.
#
#   ./build.sh            # plain build
#   ./build.sh --patch    # apply kernel_patch.py (idempotent), then build
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SRC="${SRC:-/root/obscura}"
if [ "${1:-}" = "--patch" ]; then
  python3 "$HERE/kernel_patch.py" "$SRC/crates/obscura-js/js/bootstrap.js"
fi
cd "$SRC"
export PATH="${CARGO_BIN_DIR:-/root/.cargo/bin}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
export CARGO_HOME="${CARGO_HOME:-/root/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-/root/.rustup}"
cargo build --release -p obscura-cli --bins --features render,stealth -j "${JOBS:-8}"
