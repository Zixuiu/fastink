#!/usr/bin/env python3
"""Font selection / metrics parity probe: Chromium vs Obscura.

Measures the same CSS font stacks through canvas `measureText` and DOM spans on
both engines and prints a per-family diff (width at 16px, line box height at
`line-height: normal`, and a wrapping block height). Also captures the
browserleaks Font Metrics / Unicode Glyphs outputs when `--browserleaks` is
passed.

    python3 tools/font-metrics-diff.py --obscura-bin /root/obscura/target/release-dist/obscura
    python3 tools/font-metrics-diff.py --obscura-cdp http://127.0.0.1:9222
"""
import argparse
import asyncio
import json
import os
import subprocess
import tempfile
from pathlib import Path

from playwright.async_api import async_playwright

STACKS = {
    "sans-serif": "sans-serif",
    "serif": "serif",
    "monospace": "monospace",
    "system-ui": "system-ui",
    "Arial": "Arial",
    "Helvetica": "Helvetica, Arial, sans-serif",
    "DejaVu Sans": '"DejaVu Sans"',
    "DejaVu Sans Mono": '"DejaVu Sans Mono"',
    "DejaVu Serif": '"DejaVu Serif"',
    "Liberation Sans": '"Liberation Sans"',
    "Liberation Serif": '"Liberation Serif"',
    "Liberation Mono": '"Liberation Mono"',
    "Noto Sans": '"Noto Sans", sans-serif',
    "Verdana": "Verdana, Geneva, sans-serif",
    "Tahoma": "Tahoma, Verdana, sans-serif",
    "Georgia": "Georgia, serif",
    "Times New Roman": '"Times New Roman", Times, serif',
    "Courier New": '"Courier New", Courier, monospace',
    "Consolas": "Consolas, Monaco, monospace",
    "Segoe UI": '"Segoe UI", sans-serif',
    "Roboto": "Roboto, sans-serif",
    "Inter": "Inter, sans-serif",
    "web stack": '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif',
    "missing then sans": '"Arial Nonexistent", sans-serif',
}

PROBE = r"""(() => {
  const stacks = __STACKS__;
  const sample = 'The quick brown fox jumps over the lazy dog. 0123456789';
  const wrapText = 'The quick brown fox jumps over the lazy dog and keeps running through the forest';
  const ctx = document.createElement('canvas').getContext('2d');
  const out = {};
  for (const [label, stack] of Object.entries(stacks)) {
    ctx.font = `16px ${stack}`;
    const canvasWidth = +ctx.measureText(sample).width.toFixed(2);
    ctx.font = `bold 16px ${stack}`;
    const boldWidth = +ctx.measureText(sample).width.toFixed(2);
    ctx.font = `italic 16px ${stack}`;
    const italicWidth = +ctx.measureText(sample).width.toFixed(2);
    const span = document.createElement('span');
    span.style.cssText = `position:absolute;white-space:nowrap;font-size:16px;font-family:${stack}`;
    span.textContent = sample;
    document.body.appendChild(span);
    const rect = span.getBoundingClientRect();
    const anchor = span.offsetTop;
    span.remove();
    const block = document.createElement('div');
    block.style.cssText = `position:absolute;left:0;top:200px;width:220px;font-size:16px;font-family:${stack}`;
    block.textContent = wrapText;
    document.body.appendChild(block);
    const wrap = +block.getBoundingClientRect().height.toFixed(2);
    block.remove();
    out[label] = {
      canvas: canvasWidth,
      bold: boldWidth,
      italic: italicWidth,
      domWidth: +rect.width.toFixed(2),
      lineHeight: +rect.height.toFixed(2),
      wrapHeight: wrap,
      baseline: anchor,
    };
  }
  return out;
})()"""

BROWSERLEAKS = r"""(() => {
  const text = id => {
    const el = document.getElementById(id);
    if (!el) return null;
    const raw = 'value' in el && typeof el.value === 'string' && el.value ? el.value : el.textContent;
    return (raw || '').trim().replace(/\s+/g, ' ').slice(0, 4000);
  };
  return {
    metricsHash: text('fonts-metrics-hash'),
    metrics: text('fonts-metrics-output'),
    glyphsHash: text('fonts-glyphs-hash'),
    glyphs: text('fonts-glyphs-output'),
  };
})()"""


async def launch_obscura(binary):
    tmp = tempfile.TemporaryDirectory(prefix="font-diff-obscura-")
    ready = Path(tmp.name) / "ready.json"
    proc = subprocess.Popen(
        [binary, "serve", "--host", "127.0.0.1", "--port", "0", "--ready-file", str(ready),
         "--storage-dir", str(Path(tmp.name) / "storage"), "--quiet", "--allow-file-access",
         "--stealth"],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    for _ in range(600):
        if ready.is_file():
            try:
                return proc, f"http://127.0.0.1:{json.loads(ready.read_text())['port']}", tmp
            except Exception:
                pass
        await asyncio.sleep(0.1)
    proc.kill()
    raise RuntimeError("obscura did not start")


async def collect(context, stacks):
    page = await context.new_page()
    await page.goto("data:text/html,<body style='margin:0'></body>")
    script = PROBE.replace("__STACKS__", json.dumps(stacks))
    result = await page.evaluate(script)
    await page.close()
    return result


async def collect_browserleaks(context):
    page = await context.new_page()
    await page.goto("https://browserleaks.com/fonts", wait_until="domcontentloaded")
    await page.wait_for_timeout(6000)
    result = await page.evaluate(BROWSERLEAKS)
    await page.close()
    return result


async def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--obscura-bin")
    parser.add_argument("--obscura-cdp")
    parser.add_argument("--browserleaks", action="store_true")
    parser.add_argument("--out", default="")
    args = parser.parse_args()
    if not args.obscura_bin and not args.obscura_cdp:
        parser.error("--obscura-bin or --obscura-cdp is required")

    proc = tmp = None
    endpoint = args.obscura_cdp
    if args.obscura_bin:
        proc, endpoint, tmp = await launch_obscura(args.obscura_bin)
    try:
        async with async_playwright() as playwright:
            chromium = await playwright.chromium.launch(headless=True)
            obscura = await playwright.chromium.connect_over_cdp(endpoint)
            cctx = await chromium.new_context(viewport={"width": 1280, "height": 800})
            octx = await obscura.new_context(viewport={"width": 1280, "height": 800})
            report = {
                "chromium": await collect(cctx, STACKS),
                "obscura": await collect(octx, STACKS),
            }
            if args.browserleaks:
                report["browserleaks"] = {
                    "chromium": await collect_browserleaks(cctx),
                    "obscura": await collect_browserleaks(octx),
                }
            await chromium.close()
            await obscura.close()
    finally:
        if proc is not None:
            proc.terminate()
        if tmp is not None:
            try:
                tmp.cleanup()
            except OSError:
                pass

    if args.out:
        Path(args.out).write_text(json.dumps(report, indent=1))
    print(f"{'family':22} {'chr_canvas':>10} {'obs_canvas':>10} {'chr_bold':>8} {'obs_bold':>8}"
          f" {'chr_ital':>8} {'obs_ital':>8} {'chr_dom':>8} {'obs_dom':>8}"
          f" {'chr_lh':>7} {'obs_lh':>7} {'chr_wrap':>8} {'obs_wrap':>8}")
    for label in STACKS:
        c = report["chromium"][label]
        o = report["obscura"][label]
        print(f"{label:22} {c['canvas']:10.2f} {o['canvas']:10.2f} {c['bold']:8.2f} {o['bold']:8.2f}"
              f" {c['italic']:8.2f} {o['italic']:8.2f} {c['domWidth']:8.2f} {o['domWidth']:8.2f}"
              f" {c['lineHeight']:7.2f} {o['lineHeight']:7.2f}"
              f" {c['wrapHeight']:8.2f} {o['wrapHeight']:8.2f}")
    if args.browserleaks:
        for backend in ("chromium", "obscura"):
            bl = report["browserleaks"][backend]
            print(f"\n[{backend}] browserleaks metrics hash={bl['metricsHash']} glyphs hash={bl['glyphsHash']}")
            print(f"  metrics: {bl['metrics']}")
            print(f"  glyphs:  {bl['glyphs']}")


if __name__ == "__main__":
    asyncio.run(main())
