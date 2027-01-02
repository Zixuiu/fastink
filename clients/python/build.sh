#!/usr/bin/env bash
# Build the PyO3 extension and drop it next to the Python package.
#
#   clients/python/build.sh
#   PYTHONPATH=clients/python python3 clients/python/test_fastink.py
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
manifest="$root/clients/rust/Cargo.toml"

cargo build --release --manifest-path "$manifest" -p fastink-py -j4
cp "$root/clients/rust/target/release/lib_fastink.so" "$here/fastink/_fastink.so"
PYTHONPATH="$here" python3 -c 'import fastink; print("fastink", fastink.__version__)'
