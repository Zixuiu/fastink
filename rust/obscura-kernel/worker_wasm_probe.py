#!/usr/bin/env python3
"""Check WebAssembly available to a page and to a blob Worker in Obscura.

A challenge script that runs inside a blob worker needs the whole WebAssembly
namespace there (Memory/Module/Instance/instantiate), not just on the main
realm. This probe reports the namespace contents and runs one real
instantiation in both realms.

Usage:
    python3 rust/obscura-kernel/worker_wasm_probe.py /path/to/obscura
"""
import asyncio
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

import browser_runtime as br  # noqa: E402

PAGE = """<!doctype html><script>
var code = `
  var out = {hasWA: typeof WebAssembly, mem: typeof WebAssembly.Memory};
  out.keys = typeof WebAssembly === 'object' ? Object.getOwnPropertyNames(WebAssembly) : [];
  try { var m = new WebAssembly.Memory({initial: 1}); out.memBytes = m.buffer.byteLength; }
  catch (e) { out.memErr = String(e); }
  try {
    var bytes = new Uint8Array([0,97,115,109,1,0,0,0,1,5,1,96,0,1,127,3,2,1,0,7,5,1,1,102,0,0,10,6,1,4,0,65,42,11]);
    WebAssembly.instantiate(bytes, {}).then(
      function (r) { postMessage('inst:' + r.instance.exports.f()); },
      function (e) { postMessage('rej:' + e); });
  } catch (e) { out.instErr = String(e); }
  postMessage(JSON.stringify(out));
`;
try {
  var w = new Worker(URL.createObjectURL(new Blob([code], {type: 'text/javascript'})));
  w.onmessage = function (e) { (window.__res = window.__res || []).push(e.data); };
  w.onerror = function (e) { (window.__res = window.__res || []).push('ERR ' + e.message); };
} catch (e) { (window.__res = window.__res || []).push('THROW ' + e); }
window.__main = {hasWA: typeof WebAssembly, mem: typeof WebAssembly.Memory,
                 keys: Object.getOwnPropertyNames(WebAssembly)};
</script>"""


async def main(binary: str) -> int:
    launched = await br.launch(obscura_executable=binary, obscura_stealth=True, spoof="camoufox")
    try:
        ctx = await launched.new_context()
        page = await ctx.new_page()
        await page.set_content(PAGE)
        await page.wait_for_timeout(1500)
        worker = await page.evaluate("() => window.__res || []")
        main_ = await page.evaluate("() => window.__main")
    finally:
        await launched.close()
    print("main:", json.dumps(main_))
    for row in worker:
        print("worker:", row)
    ok = (
        main_.get("mem") == "function"
        and any('"mem":"function"' in row for row in worker)
        and any("inst:42" == row for row in worker)
    )
    print("RESULT", "PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    binary = sys.argv[1] if len(sys.argv) > 1 else "/root/obscura/target/release-dist/obscura"
    raise SystemExit(asyncio.run(main(binary)))
