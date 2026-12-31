#!/usr/bin/env python3
"""Compare Obscura and Camoufox text metrics/wrapping on the same probe page.

Launch: python3 font_metrics_probe.py --obscura <obscura-binary> --camoufox <camoufox-binary>
Or run either engine alone and diff the JSON with a previous run.
"""
import argparse, asyncio, json, os, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
import browser_runtime

JS = r'''(() => {
  const fonts = ['Noto Sans','Noto Serif','DejaVu Sans','DejaVu Serif','DejaVu Sans Mono',
    'Liberation Sans','Liberation Serif','Liberation Mono','Arial','Helvetica',
    'Times New Roman','Courier New','sans-serif','serif','monospace','system-ui'];
  const sample = 'The quick brown fox jumps over the lazy dog';
  const canvas = document.createElement('canvas'), ctx = canvas.getContext('2d');
  const out = { canvas: {}, dom: {}, wrap: {} };
  for (const font of fonts) {
    ctx.font = `16px "${font}"`;
    const m = ctx.measureText(sample);
    const span = document.createElement('span');
    span.style.cssText = `position:absolute;white-space:nowrap;font-size:16px;font-family:"${font}"`;
    span.textContent = sample;
    document.body.appendChild(span);
    const r = span.getBoundingClientRect();
    out.canvas[font] = +m.width.toFixed(3);
    out.dom[font] = [+r.width.toFixed(3), +r.height.toFixed(3)];
    span.remove();
  }
  const texts = [
    'The quick brown fox jumps over the lazy dog and keeps running through the forest',
    'Hello World this is a wrapping test with several words to count lines',
    '中文测试字体宽度中文测试字体宽度中文测试字体宽度中文测试字体宽度',
  ];
  for (const family of ['sans-serif','serif','monospace','Arial']) {
    const div = document.createElement('div');
    div.style.cssText = `width:220px;font-size:16px;line-height:20px;font-family:${family};position:absolute;left:0;top:200px`;
    document.body.appendChild(div);
    out.wrap[family] = texts.map(text => {
      div.textContent = text;
      const range = document.createRange(); range.selectNodeContents(div);
      const rects = [...range.getClientRects()].map(r => [Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)]);
      return { height: +div.getBoundingClientRect().height.toFixed(3), lines: rects.length, rects };
    });
    div.remove();
  }
  return out;
})()'''

async def measure(kind, binary):
    kwargs = {'obscura_executable': binary} if kind == 'obscura' else {'camoufox_executable': binary}
    browser = await browser_runtime.launch(**kwargs)
    try:
        context = await browser.new_context()
        page = await context.new_page()
        await page.goto('data:text/html,<body></body>')
        return await page.evaluate(JS)
    finally:
        await browser.close()

def compare(obscura, camoufox):
    diffs = []
    for font in obscura['canvas']:
        a, b = obscura['canvas'][font], camoufox['canvas'].get(font)
        if b is not None:
            diffs.append((abs(a - b), font, a, b))
    for family in obscura['wrap']:
        a, b = obscura['wrap'][family], camoufox['wrap'].get(family)
        if b:
            for i, (x, y) in enumerate(zip(a, b)):
                diffs.append((abs(len(x['rects']) - len(y['rects'])), f'wrap:{family}:{i}:lines', x['lines'], y['lines']))
    return sorted(diffs, reverse=True)

async def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--obscura'); ap.add_argument('--camoufox')
    ap.add_argument('--out')
    args = ap.parse_args()
    result = {}
    if args.obscura:
        result['obscura'] = await measure('obscura', args.obscura)
    if args.camoufox:
        result['camoufox'] = await measure('camoufox', args.camoufox)
    if 'obscura' in result and 'camoufox' in result:
        result['max_diffs'] = compare(result['obscura'], result['camoufox'])[:15]
    text = json.dumps(result, ensure_ascii=False, indent=1)
    print(text)
    if args.out:
        Path(args.out).write_text(text)

if __name__ == '__main__':
    asyncio.run(main())
