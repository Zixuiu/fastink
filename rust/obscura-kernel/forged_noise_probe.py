#!/usr/bin/env python3
"""Forged policy probe: canvas raster noise, audio noise and profile fonts.

Run against an Obscura binary built with kernel_patch.py:

    python3 forged_noise_probe.py --obscura /root/obscura/target/release-dist/obscura

Two runs of the same profile seed must produce identical hashes; a different
seed must produce different hashes.
"""
import argparse
import asyncio
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

import browser_runtime
import fingerprint

JS = r'''(async () => {
  const fnv = (str) => {
    let h = 0x811c9dc5;
    for (let i = 0; i < str.length; i++) { h ^= str.charCodeAt(i); h = Math.imul(h, 0x01000193) >>> 0; }
    return h.toString(16).padStart(8, '0');
  };
  const fnvBytes = (bytes) => {
    let h = 0x811c9dc5;
    for (let i = 0; i < bytes.length; i++) { h ^= bytes[i]; h = Math.imul(h, 0x01000193) >>> 0; }
    return h.toString(16).padStart(8, '0');
  };
  function drawCanvas() {
    const c = document.createElement('canvas');
    c.width = 220; c.height = 90;
    const x = c.getContext('2d');
    x.fillStyle = '#f4f1e8'; x.fillRect(0, 0, 220, 90);
    x.fillStyle = '#1b2a4a'; x.font = '18px Arial';
    x.fillText('fastink forged 0123', 8, 26);
    x.beginPath(); x.arc(60, 58, 22, 0, Math.PI * 2); x.fillStyle = 'rgba(200,40,60,0.8)'; x.fill();
    const img = document.createElement('canvas');
    img.width = 12; img.height = 12;
    const ix = img.getContext('2d');
    ix.fillStyle = '#22aa66'; ix.fillRect(0, 0, 12, 12);
    x.drawImage(img, 150, 40, 24, 24);
    return c;
  }
  const first = drawCanvas();
  const second = drawCanvas();
  const url1 = first.toDataURL();
  const url2 = second.toDataURL();
  const pixels = first.getContext('2d').getImageData(0, 0, 220, 90).data;

  let audioHash = 'unsupported';
  try {
    const Offline = globalThis.OfflineAudioContext || globalThis.webkitOfflineAudioContext;
    const ctx = new Offline(1, 5000, 44100);
    const osc = ctx.createOscillator();
    osc.type = 'triangle'; osc.frequency.value = 10000;
    const comp = ctx.createDynamicsCompressor();
    comp.threshold.value = -50; comp.knee.value = 40; comp.ratio.value = 12;
    comp.attack.value = 0; comp.release.value = 0.25;
    osc.connect(comp); comp.connect(ctx.destination); osc.start(0);
    const rendered = await ctx.startRendering();
    const chan = rendered.getChannelData(0);
    const view = new Float32Array(Math.min(chan.length, 2048));
    for (let i = 0; i < view.length; i++) view[i] = chan[i];
    audioHash = fnvBytes(new Uint8Array(view.buffer));
  } catch (e) {
    audioHash = 'error:' + e.message;
  }

  const fonts = ['Arial', 'Wingdings', 'DejaVu Sans', 'Noto Sans'];
  const checks = {}, widths = {};
  const measure = document.createElement('canvas').getContext('2d');
  for (const name of fonts) {
    checks[name] = document.fonts.check(`16px "${name}"`);
    measure.font = `16px "${name}"`;
    widths[name] = +measure.measureText('The quick brown fox').width.toFixed(3);
  }
  return {
    canvasUrl: fnv(url1),
    canvasUrlAgain: fnv(url2),
    canvasPixels: fnvBytes(pixels),
    audio: audioHash,
    fontCheck: checks,
    fontWidth: widths,
  };
})()'''


async def sample(binary, identity):
    browser = await browser_runtime.launch("economy", executable=binary, identity=identity)
    try:
        context = await browser.new_context(identity=identity)
        page = await context.new_page()
        await page.goto("data:text/html,<body></body>")
        return await page.evaluate(JS)
    finally:
        await browser.close()


async def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--obscura", required=True)
    parser.add_argument("--seed-a", type=int, default=20270101)
    parser.add_argument("--seed-b", type=int, default=20270102)
    args = parser.parse_args()

    identity_a = fingerprint.generate_identity(seed=args.seed_a)
    identity_b = fingerprint.generate_identity(seed=args.seed_b)
    results = {
        "profile_a": {
            "canvas_noise_seed": identity_a["canvas_noise_seed"],
            "audio_noise_seed": identity_a["audio_noise_seed"],
            "os": identity_a["os"],
            "fonts": identity_a["fonts"][:6],
        },
        "profile_b": {
            "canvas_noise_seed": identity_b["canvas_noise_seed"],
            "audio_noise_seed": identity_b["audio_noise_seed"],
            "os": identity_b["os"],
        },
        "a_run1": await sample(args.obscura, identity_a),
        "a_run2": await sample(args.obscura, identity_a),
        "b_run1": await sample(args.obscura, identity_b),
    }
    a1, a2, b1 = results["a_run1"], results["a_run2"], results["b_run1"]
    results["checks"] = {
        "canvas_url_stable": a1["canvasUrl"] == a2["canvasUrl"] and a1["canvasPixels"] == a2["canvasPixels"],
        "canvas_url_per_seed": a1["canvasUrl"] != b1["canvasUrl"],
        "audio_stable": a1["audio"] == a2["audio"],
        "audio_per_seed": a1["audio"] != b1["audio"],
    }
    print(json.dumps(results, indent=2, ensure_ascii=False))
    return 0 if all(results["checks"].values()) else 1


if __name__ == "__main__":
    sys.exit(asyncio.run(main()))
