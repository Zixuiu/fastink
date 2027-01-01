#!/usr/bin/env python3
"""Reproduce the Turnstile challenge-script TypeError in Obscura.

Loads https://free.pirten.com/login (real sitekey 0x4AAAAAAG-DJZY6T59n0qI4) and
reports whether the Cloudflare challenge script throws its own `TypeError`
inside the VM interpreter, plus the cf-turnstile-response token state.

Usage:
    python3 rust/obscura-kernel/turnstile_typeerror_probe.py /path/to/obscura [wait_s]

Exit code 0 = no TypeError seen, 1 = TypeError seen, 2 = page failed to load.
"""
import asyncio
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

import browser_runtime as br  # noqa: E402


async def main(binary: str, wait_s: float) -> int:
    launched = await br.launch(obscura_executable=binary, obscura_stealth=True, spoof="camoufox")
    errors = []
    try:
        ctx = await launched.new_context(service_workers="block")
        page = await ctx.new_page()
        page.on("console", lambda m: errors.append(m.text[:400]) if m.type == "error" else None)
        page.on("pageerror", lambda e: errors.append(str(e)[:400]))
        await page.goto("https://free.pirten.com/login", wait_until="domcontentloaded", timeout=90000)
        await page.wait_for_timeout(int(wait_s * 1000))
        token = await page.evaluate(
            "() => (document.querySelector('input[name=cf-turnstile-response]')||{}).value || ''")
    finally:
        await launched.close()
    type_errors = [e for e in errors if e.startswith("TypeError")]
    print("console_errors:", len(errors))
    for e in errors[:3]:
        print("  ", e.splitlines()[0], "|", (e.splitlines()[1] if len(e.splitlines()) > 1 else ""))
    print("token:", repr(token))
    print("RESULT", "TYPERROR" if type_errors else "CLEAN")
    return 1 if type_errors else 0


if __name__ == "__main__":
    binary = sys.argv[1] if len(sys.argv) > 1 else "/root/obscura/target/release-dist/obscura"
    wait_s = float(sys.argv[2]) if len(sys.argv) > 2 else 10.0
    raise SystemExit(asyncio.run(main(binary, wait_s)))
