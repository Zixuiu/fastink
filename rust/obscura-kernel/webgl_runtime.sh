#!/usr/bin/env bash
# Download the official Obscura Linux x86-64 WebGL preview runtime (ANGLE +
# SwiftShader, five files) and its matching helper executable into DEST.
#
#   ./webgl_runtime.sh [DEST] [VERSION]
#   DEST defaults to /opt/obscura-webgl, VERSION to v0.3.0.
#
# After running, export the three variables this prints to let an Obscura
# binary built with --features native-webgl create WebGL contexts. On hosts
# whose container blocks unprivileged user namespaces (bwrap fails), also set
# OBSCURA_WEBGL_UNSANDBOXED=1 (needs the kernel_patch.py process.rs patch).
set -euo pipefail

DEST="${1:-/opt/obscura-webgl}"
VERSION="${2:-v0.3.0}"
URL="https://github.com/h4ckf0r0day/obscura/releases/download/${VERSION}/obscura-x86_64-linux-webgl-preview.tar.gz"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

mkdir -p "$DEST"
curl -fsSL --retry 2 -o "$TMP/webgl.tar.gz" "$URL"
tar xzf "$TMP/webgl.tar.gz" -C "$DEST" runtime obscura-webgl-helper
chmod +x "$DEST/obscura-webgl-helper"

echo "export OBSCURA_WEBGL_ENABLE=1"
echo "export OBSCURA_WEBGL_HELPER=$DEST/obscura-webgl-helper"
echo "export OBSCURA_WEBGL_RUNTIME_DIR=$DEST/runtime"
echo "# add OBSCURA_WEBGL_UNSANDBOXED=1 on hosts without usable bwrap namespaces"
