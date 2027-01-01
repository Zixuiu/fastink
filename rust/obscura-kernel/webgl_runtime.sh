#!/usr/bin/env bash
# Download the official Obscura Linux x86-64 WebGL preview runtime (ANGLE +
# SwiftShader, five files) and its matching helper executable into DEST.
#
#   ./webgl_runtime.sh [DEST] [VERSION]
#   DEST defaults to /opt/obscura-webgl, VERSION to v0.3.0.
#
# The helper from the published preview bundle predates WebGL2 support
# (getContext('webgl2') returns null with it), so when a locally built
# helper exists (build.sh builds obscura-webgl-helper) it is installed in
# place of the downloaded one.
#
# After running, export the three variables this prints to let an Obscura
# binary built with --features native-webgl create WebGL contexts. On hosts
# whose container blocks unprivileged user namespaces (bwrap fails), also set
# OBSCURA_WEBGL_UNSANDBOXED=1 (needs the kernel_patch.py process.rs patch).
set -euo pipefail

DEST="${1:-/opt/obscura-webgl}"
VERSION="${2:-v0.3.0}"
SRC="${SRC:-/root/obscura}"
URL="https://github.com/h4ckf0r0day/obscura/releases/download/${VERSION}/obscura-x86_64-linux-webgl-preview.tar.gz"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

mkdir -p "$DEST"
curl -fsSL --retry 2 -o "$TMP/webgl.tar.gz" "$URL"
tar xzf "$TMP/webgl.tar.gz" -C "$DEST" runtime obscura-webgl-helper

BUILT_HELPER="$SRC/target/release-dist/obscura-webgl-helper"
if [ -x "$BUILT_HELPER" ]; then
  install -m 0755 "$BUILT_HELPER" "$DEST/obscura-webgl-helper"
  echo "# helper: built from $SRC (WebGL2 capable)"
else
  chmod +x "$DEST/obscura-webgl-helper"
  echo "# helper: from $VERSION preview bundle (no WebGL2; run build.sh first)"
fi

echo "export OBSCURA_WEBGL_ENABLE=1"
echo "export OBSCURA_WEBGL_HELPER=$DEST/obscura-webgl-helper"
echo "export OBSCURA_WEBGL_RUNTIME_DIR=$DEST/runtime"
echo "# add OBSCURA_WEBGL_UNSANDBOXED=1 on hosts without usable bwrap namespaces"
