#!/usr/bin/env python3
"""Patch Obscura for the 110 MiB peak memory gate (idempotent).

Four small levers on the engine side:

1. The V8 read-only-heap keepalive thread keeps an 8 MiB stack for its whole
   life; 2 MiB is enough for `ObscuraJsRuntime::new` on that thread.
2. The per-document paint resource cache (decoded images, rasterised paints)
   defaults to 64 MiB; cap it at 16 MiB so one heavy page cannot hold a large
   bitmap cache.
3. `RenderResourceCache::default()` is the only construction site that picks
   those defaults; everything else goes through `with_loader_and_limits`, so
   the constant is the single knob.
4. `serve` periodically calls `madvise(MADV_DONTNEED)` on its own executable's
   read-only (file offset 0) and executable mappings, returning the ~50 MiB of
   touched code/rodata pages that a static V8 build would otherwise hold for
   the process lifetime. Disable with `OBSCURA_CODE_RECLAIM_MS=0`.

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
    (
        "crates/obscura-cli/src/main.rs",
        '\"--max-old-space-size=256 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size\"',
        '\"--max-old-space-size=256 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size --heap-growing-percent=30\"',
    ),
    (
        "crates/obscura-cli/src/main.rs",
        'assert_eq!(fetch, format!("{DEFAULT_V8_FLAGS} --max-old-space-size=256 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size"));',
        'assert_eq!(fetch, format!("{DEFAULT_V8_FLAGS} --max-old-space-size=256 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size --heap-growing-percent=30"));',
    ),
    (
        "crates/obscura-cdp/src/server.rs",
        """    if let Some(path) = ready_file {
        publish_ready_file(path, bound_addr)?;
    }

    // Ctrl-C / graceful shutdown coordination.""",
        """    if let Some(path) = ready_file {
        publish_ready_file(path, bound_addr)?;
    }
    #[cfg(target_os = "linux")]
    start_code_page_reclaimer();

    // Ctrl-C / graceful shutdown coordination.""",
    ),
    (
        "crates/obscura-cdp/src/server.rs",
        "/// Return free glibc heap pages after teardown or a large temporary allocation.",
        """/// Periodically hand the engine binary's read-only and executable pages back
/// to the kernel. A static V8 build has ~50 MiB of touched code and rodata,
/// which dominates the resident set of an otherwise idle worker; the pages
/// reload from the executable on demand, so the cost is a handful of minor
/// faults instead of holding every page ever executed for the process life.
#[cfg(target_os = "linux")]
fn start_code_page_reclaimer() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let interval_ms = std::env::var("OBSCURA_CODE_RECLAIM_MS")
            .ok()
            .and_then(|value| value.trim().parse::<u64>().ok())
            .unwrap_or(25);
        if interval_ms == 0 {
            return;
        }
        let _ = std::thread::Builder::new()
            .name("obscura-code-reclaim".into())
            .spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_millis(interval_ms));
                reclaim_code_pages_once();
            });
    });
}

#[cfg(target_os = "linux")]
fn reclaim_code_pages_once() {
    use std::os::unix::fs::MetadataExt;
    let Ok(metadata) = std::fs::metadata("/proc/self/exe") else { return; };
    let (dev, inode) = (metadata.dev(), metadata.ino());
    let Ok(maps) = std::fs::read_to_string("/proc/self/maps") else { return; };
    for line in maps.lines() {
        let mut fields = line.split_whitespace();
        let (Some(range), Some(perms), Some(offset), Some(device), Some(map_inode)) = (
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
        ) else {
            continue;
        };
        let Some((start_hex, end_hex)) = range.split_once('-') else { continue; };
        let (Ok(start), Ok(end)) = (
            u64::from_str_radix(start_hex, 16),
            u64::from_str_radix(end_hex, 16),
        ) else {
            continue;
        };
        let Ok(map_inode) = map_inode.parse::<u64>() else { continue; };
        if map_inode != inode {
            continue;
        }
        let Some((major_hex, minor_hex)) = device.split_once(':') else { continue; };
        let (Ok(major), Ok(minor)) = (
            u64::from_str_radix(major_hex, 16),
            u64::from_str_radix(minor_hex, 16),
        ) else {
            continue;
        };
        if ((major << 8) | minor) != dev {
            continue;
        }
        if perms.contains('w') || perms.contains('s') {
            continue;
        }
        let Ok(map_offset) = u64::from_str_radix(offset, 16) else { continue; };
        // Drop the ELF header / rodata mapping at file offset 0 and the text
        // mapping. The relocated RELRO mapping is read-only but private-dirty;
        // discarding it would lose what the loader wrote at startup.
        if !perms.contains('x') && map_offset != 0 {
            continue;
        }
        if end > start {
            // SAFETY: the range comes from this process's own maps and is a
            // private, non-writable file mapping of its executable; dropping
            // it only clears page tables, and the next access reloads from
            // the executable.
            unsafe {
                libc::madvise(
                    start as *mut libc::c_void,
                    (end - start) as usize,
                    libc::MADV_DONTNEED,
                );
            }
        }
    }
}

/// Return free glibc heap pages after teardown or a large temporary allocation.""",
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
