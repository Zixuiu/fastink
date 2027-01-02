#!/usr/bin/env python3
"""Probe an Obscura binary's WebGL identity (default vs disabled).

Runs the WebGL page with the engine's default settings (software-rendering
identity) and again with OBSCURA_WEBGL_DISABLED=1 (the pre-change behaviour
where getContext('webgl') returned null), then prints the before/after numbers.
"""
import argparse
import http.server
import json
import os
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROBE = (HERE / "webgl_identity_probe.js").read_text()


def run(binary, stealth=True, disabled=False, wait="1"):
    html = ("<!doctype html><html><body><script>window.__r='';"
            "try{window.__r=(" + PROBE + ");}catch(e){window.__r=JSON.stringify({syncErr:String(e)});}"
            "</script></body></html>")
    directory = tempfile.mkdtemp(prefix="webgl-identity-probe-")
    Path(directory, "probe.html").write_text(html)

    class Handler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *a, **kw):
            super().__init__(*a, directory=directory, **kw)

        def log_message(self, *a):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    port = server.server_address[1]
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = f"http://127.0.0.1:{port}/probe.html"
    env = dict(os.environ)
    env["OBSCURA_FINGERPRINT_SEED"] = "123"
    if disabled:
        env["OBSCURA_WEBGL_DISABLED"] = "1"
    cmd = [binary]
    if stealth:
        cmd.append("--stealth")
    cmd += ["--allow-private-network", "fetch", "--quiet", "--wait", wait,
            "--eval", "window.__r", url]
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=120, env=env)
    server.shutdown()
    out = proc.stdout.strip().splitlines()
    if proc.returncode != 0 or not out:
        raise SystemExit(f"probe failed rc={proc.returncode}: {proc.stderr[-800:]}")
    try:
        return json.loads(out[-1])
    except json.JSONDecodeError as error:
        raise SystemExit(f"bad probe output: {error}: {out[-1][:500]}")


def summary(data):
    webgl = data.get("webgl") or {}
    params = webgl.get("params") or {}
    debug = webgl.get("debugRendererInfo") or {}
    return {
        "webglAvailable": data.get("webglAvailable"),
        "webgl2Available": data.get("webgl2Available"),
        "tag": webgl.get("tag"),
        "lost": webgl.get("lost"),
        "VENDOR": params.get("VENDOR"),
        "RENDERER": params.get("RENDERER"),
        "VERSION": params.get("VERSION"),
        "SHADING_LANGUAGE_VERSION": params.get("SHADING_LANGUAGE_VERSION"),
        "UNMASKED_VENDOR_WEBGL": debug.get("UNMASKED_VENDOR_WEBGL"),
        "UNMASKED_RENDERER_WEBGL": debug.get("UNMASKED_RENDERER_WEBGL"),
        "extensions": len(webgl.get("extensions") or []),
        "extensionList": webgl.get("extensions"),
        "MAX_TEXTURE_SIZE": params.get("MAX_TEXTURE_SIZE"),
        "MAX_CUBE_MAP_TEXTURE_SIZE": params.get("MAX_CUBE_MAP_TEXTURE_SIZE"),
        "MAX_RENDERBUFFER_SIZE": params.get("MAX_RENDERBUFFER_SIZE"),
        "MAX_TEXTURE_IMAGE_UNITS": params.get("MAX_TEXTURE_IMAGE_UNITS"),
        "MAX_VERTEX_UNIFORM_VECTORS": params.get("MAX_VERTEX_UNIFORM_VECTORS"),
        "MAX_FRAGMENT_UNIFORM_VECTORS": params.get("MAX_FRAGMENT_UNIFORM_VECTORS"),
        "MAX_VIEWPORT_DIMS": params.get("MAX_VIEWPORT_DIMS"),
        "readPixels": webgl.get("readPixels"),
        "precision": webgl.get("precision"),
        "attributes": webgl.get("attributes"),
        "webgl2": (data.get("webgl2") or {}).get("params", {}),
        "webgl2Extensions": len((data.get("webgl2") or {}).get("extensions") or []),
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("binary", nargs="?", default="/opt/obscura/obscura")
    ap.add_argument("--no-stealth", action="store_true")
    ap.add_argument("--skip-before", action="store_true")
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()
    result = {"binary": args.binary}
    if not args.skip_before:
        before = run(args.binary, stealth=not args.no_stealth, disabled=True)
        result["before"] = {"webglAvailable": before.get("webglAvailable"),
                            "webgl2Available": before.get("webgl2Available")}
    after = run(args.binary, stealth=not args.no_stealth, disabled=False)
    result["after"] = summary(after)
    if args.json:
        print(json.dumps(result, indent=2, ensure_ascii=False))
    else:
        result["before"] = result.get("before", {})
        print(json.dumps(result, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    sys.exit(main())
