#!/usr/bin/env python3
"""Patch Obscura for the 110 MiB peak memory gate (idempotent).

Three small levers on the engine side:

1. The V8 read-only-heap keepalive thread keeps an 8 MiB stack for its whole
   life; 2 MiB is enough for `ObscuraJsRuntime::new` on that thread.
2. The per-document paint resource cache (decoded images, rasterised paints)
   defaults to 64 MiB; cap it at 16 MiB so one heavy page cannot hold a large
   bitmap cache.
3. `RenderResourceCache::default()` is the only construction site that picks
   those defaults; everything else goes through `with_loader_and_limits`, so
   the constant is the single knob.

Usage:
  python3 memory_patch.py <obscura-source-root>
"""
import sys
from pathlib import Path

EDITS = [
    (
        "crates/obscura-js/src/runtime.rs",
        ".stack_size(8 * 1024 * 1024)",
        ".stack_size(2 * 1024 * 1024)",
    ),
    (
        "crates/obscura-render/src/paint.rs",
        "const DEFAULT_RESOURCE_CACHE_BYTES: usize = 64 * 1024 * 1024;",
        "const DEFAULT_RESOURCE_CACHE_BYTES: usize = 16 * 1024 * 1024;",
    ),
]


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    root = Path(sys.argv[1])
    if not root.is_dir():
        print(f"not a directory: {root}")
        return 2
    changed = 0
    for relative, old, new in EDITS:
        path = root / relative
        if not path.is_file():
            print(f"missing: {path}")
            return 1
        text = path.read_text()
        if new in text:
            print(f"already patched: {relative}")
            continue
        if old not in text:
            print(f"anchor not found: {relative}")
            return 1
        path.write_text(text.replace(old, new, 1))
        print(f"patched: {relative}")
        changed += 1
    print(f"memory_patch: {changed} file(s) changed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
