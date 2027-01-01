#!/usr/bin/env python3
"""Canvas2D tiny-skia rasterizer probe (FastInk §1.4).

    python3 rust/obscura-kernel/canvas_skia_probe.py \
        --obscura /root/obscura/target/release-dist/obscura

Launches the stealth engine, injects one profile canvas noise seed through
`__obscura_canvas_noise_seed`, and checks that every 2D primitive produces real
pixels, that the same seed is byte-identical across separate processes, and
that 10 different seeds give 10 different canvas hashes.
"""
import argparse
import json
import os
import socket
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import v8_behavior_probe as harness  # noqa: E402

JS = r'''(() => {
  const fnvBytes = (bytes) => {
    let h = 0x811c9dc5;
    for (let i = 0; i < bytes.length; i++) { h ^= bytes[i]; h = Math.imul(h, 0x01000193) >>> 0; }
    return h.toString(16).padStart(8, '0');
  };
  const fnvStr = (str) => {
    let h = 0x811c9dc5;
    for (let i = 0; i < str.length; i++) { h ^= str.charCodeAt(i); h = Math.imul(h, 0x01000193) >>> 0; }
    return h.toString(16).padStart(8, '0');
  };
  const drawShapes = () => {
    const c = document.createElement('canvas');
    c.width = 240; c.height = 100;
    const x = c.getContext('2d');
    x.fillStyle = '#f4f1e8'; x.fillRect(0, 0, 240, 100);
    x.beginPath(); x.arc(70, 50, 28, 0, Math.PI * 2);
    x.fillStyle = 'rgba(200,40,60,0.8)'; x.fill();
    x.beginPath(); x.moveTo(120, 20); x.lineTo(200, 20); x.lineTo(160, 90);
    x.closePath(); x.fillStyle = '#22aa66'; x.fill();
    x.strokeStyle = '#802020'; x.lineWidth = 3;
    x.beginPath(); x.rect(205, 15, 25, 25); x.stroke();
    const img = document.createElement('canvas');
    img.width = 12; img.height = 12;
    const ix = img.getContext('2d');
    ix.fillStyle = '#3377cc'; ix.fillRect(0, 0, 12, 12);
    x.drawImage(img, 30, 70, 24, 24);
    return c;
  };
  const drawText = () => {
    const c = document.createElement('canvas');
    c.width = 240; c.height = 60;
    const x = c.getContext('2d');
    x.fillStyle = '#f4f1e8'; x.fillRect(0, 0, 240, 60);
    x.fillStyle = '#1b2a4a'; x.font = '18px Arial';
    x.fillText('fastink skia 0123', 8, 26);
    x.strokeStyle = '#802020'; x.lineWidth = 2;
    x.strokeText('fastink skia 0123', 8, 48);
    return c;
  };
  const first = drawShapes();
  const second = drawShapes();
  const ctx = first.getContext('2d');
  const pixels = ctx.getImageData(0, 0, 240, 100).data;
  let opaque = 0, alphaVaried = 0;
  for (let i = 0; i < pixels.length; i += 4) {
    if (pixels[i + 3]) opaque++;
    if (pixels[i + 3] && pixels[i + 3] < 255) alphaVaried++;
  }
  const sample = (x, y) => Array.from(ctx.getImageData(x, y, 1, 1).data);
  const textCanvas = drawText();
  const textCtx = textCanvas.getContext('2d');
  const textPixels = textCtx.getImageData(0, 0, 240, 60).data;
  let textInk = 0;
  for (let i = 0; i < textPixels.length; i += 4) if (textPixels[i] < 128) textInk++;
  return JSON.stringify({
    url: fnvStr(first.toDataURL()),
    urlAgain: fnvStr(second.toDataURL()),
    pixels: fnvBytes(pixels),
    opaque,
    alphaVaried,
    arcPixel: sample(70, 50),
    pathPixel: sample(160, 40),
    rectPixel: sample(215, 25),
    imagePixel: sample(40, 80),
    textUrl: fnvStr(textCanvas.toDataURL()),
    textInk,
  });
})()'''


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def wait_version(port, timeout=20.0):
    end = time.time() + timeout
    url = f"http://127.0.0.1:{port}/json/version"
    while time.time() < end:
        try:
            with urllib.request.urlopen(url, timeout=2) as resp:
                return json.loads(resp.read().decode("utf-8"))
        except Exception:
            time.sleep(0.1)
    raise RuntimeError("engine CDP endpoint never came up")


def sample(binary, seed, page_url, timeout=20.0):
    port = free_port()
    env = os.environ.copy()
    env["TZ"] = "UTC"
    proc = subprocess.Popen(
        [binary, "serve", "--stealth", "--port", str(port), "--allow-private-network"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        env=env,
    )
    try:
        version = wait_version(port)
        browser = harness._Session(version["webSocketDebuggerUrl"], None, timeout)
        created = browser.call("Target.createTarget", {"url": "about:blank"}, timeout)
        target_id = created["targetId"]
        attached = browser.call(
            "Target.attachToTarget", {"targetId": target_id, "flatten": True}, timeout
        )
        page = browser.for_page(attached["sessionId"])
        try:
            page.call("Page.enable", {}, timeout)
            page.call("Runtime.enable", {}, timeout)
            page.call(
                "Page.addScriptToEvaluateOnNewDocument",
                {"source": f"globalThis.__obscura_canvas_noise_seed = {int(seed)};"},
                timeout,
            )
            page.call("Page.navigate", {"url": page_url}, timeout)
            harness._wait_ready(page, timeout)
            raw = page.evaluate(JS, timeout)
            return json.loads(raw)
        finally:
            try:
                browser.call("Target.closeTarget", {"targetId": target_id}, 5)
            except Exception:
                pass
            browser.close()
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except Exception:
            proc.kill()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--obscura", required=True)
    parser.add_argument("--seeds", type=int, default=10)
    parser.add_argument("--base-seed", type=int, default=20270101)
    args = parser.parse_args()

    page_html = "<!doctype html><body><p>canvas probe</p></body>"
    with harness._ProbeServer(page_html) as server:
        first = sample(args.obscura, args.base_seed, server.url)
        second = sample(args.obscura, args.base_seed, server.url)
        hashes = [first["url"]]
        for offset in range(1, args.seeds):
            hashes.append(sample(args.obscura, args.base_seed + offset, server.url)["url"])

    stable = (
        first["url"] == second["url"]
        and first["pixels"] == second["pixels"]
        and first["url"] == first["urlAgain"]
    )
    rendered = all([
        first["opaque"] > 5000,
        first["arcPixel"][3] > 0,
        first["pathPixel"][3] > 0,
        first["rectPixel"][3] > 0,
        first["imagePixel"][3] > 0,
        first["textInk"] > 40,
    ])
    unique = len(set(hashes))
    print("same seed process 1:", json.dumps(first))
    print("same seed process 2:", json.dumps(second))
    print(f"cross-process stable (shapes): {stable}")
    print(f"text determinism across processes: {first['textUrl'] == second['textUrl']}")
    print(f"hashes across {args.seeds} seeds ({unique} unique): {hashes}")
    print(f"primitives produced real pixels: {rendered}")
    if not stable or unique != args.seeds or not rendered:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
