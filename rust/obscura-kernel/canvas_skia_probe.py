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
  const draw = () => {
    const c = document.createElement('canvas');
    c.width = 240; c.height = 100;
    const x = c.getContext('2d');
    x.fillStyle = '#f4f1e8'; x.fillRect(0, 0, 240, 100);
    x.fillStyle = '#1b2a4a'; x.font = '18px Arial';
    x.fillText('fastink skia 0123', 8, 26);
    x.strokeStyle = '#802020'; x.lineWidth = 2;
    x.strokeText('fastink skia 0123', 8, 48);
    x.beginPath(); x.arc(70, 74, 18, 0, Math.PI * 2);
    x.fillStyle = 'rgba(200,40,60,0.8)'; x.fill();
    x.beginPath(); x.moveTo(120, 60); x.lineTo(170, 60); x.lineTo(145, 95);
    x.closePath(); x.fillStyle = '#22aa66'; x.fill();
    const img = document.createElement('canvas');
    img.width = 12; img.height = 12;
    const ix = img.getContext('2d');
    ix.fillStyle = '#3377cc'; ix.fillRect(0, 0, 12, 12);
    x.drawImage(img, 190, 60, 24, 24);
    return c;
  };
  const first = draw();
  const second = draw();
  const ctx = first.getContext('2d');
  const pixels = ctx.getImageData(0, 0, 240, 100).data;
  let opaque = 0;
  const distinct = new Set();
  for (let i = 0; i < pixels.length; i += 4) {
    if (pixels[i + 3]) { opaque++; distinct.add((pixels[i] << 16) | (pixels[i + 1] << 8) | pixels[i + 2]); }
  }
  const sample = (x, y) => Array.from(ctx.getImageData(x, y, 1, 1).data);
  return JSON.stringify({
    url: fnvStr(first.toDataURL()),
    urlAgain: fnvStr(second.toDataURL()),
    pixels: fnvBytes(pixels),
    opaque,
    colors: distinct.size,
    textPixel: sample(12, 22),
    arcPixel: sample(70, 74),
    pathPixel: sample(145, 74),
    imagePixel: sample(200, 70),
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
        [binary, "serve", "--stealth", "--port", str(port), "--allow-private-network",
         "--font-dir", "/usr/share/fonts"],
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
        first["colors"] > 20,
        first["textPixel"][3] > 0,
        first["arcPixel"][3] > 0,
        first["pathPixel"][3] > 0,
        first["imagePixel"][3] > 0,
    ])
    unique = len(set(hashes))
    print("same seed process 1:", json.dumps(first))
    print("same seed process 2:", json.dumps(second))
    print(f"cross-process stable: {stable}")
    print(f"hashes across {args.seeds} seeds ({unique} unique): {hashes}")
    print(f"primitives produced real pixels: {rendered}")
    if not stable or unique != args.seeds or not rendered:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
