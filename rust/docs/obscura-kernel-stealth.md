# Obscura kernel stealth patch (canvas / speech / fonts)

Moves the three fingerprint surfaces that FastInk's `--spoof camoufox` init script used to
inject at page level down into Obscura's own V8 bootstrap, so a `--stealth` build answers
those probes without any per-context JS injection.

Repo under test: `h4ckf0r0day/obscura` @ `d7f03a4` (built on a Debian 13 container,
8 GB RAM, `--features render,stealth`, rustup stable).

## What the patch changes

Single file: `crates/obscura-js/js/bootstrap.js` (+82 lines), applied by
`rust/obscura-kernel/kernel_patch.py` (idempotent, anchors checked). Seven insertions:

| Surface | Behaviour when `globalThis.__obscura_stealth` is set |
| --- | --- |
| `getImageData` | after copying rows, perturbs up to 16 seeded pixels (`_fpRand`, `_fpSeed`) by ±1 — deterministic per identity, canvas hash changes per seed |
| `toDataURL` / `toBlob` | applies the same seeded noise to the 2D context's pixel buffer once per canvas (WeakSet guarded) before PNG encode |
| `speechSynthesis.getVoices()` | returns a 5-voice OS table: Windows (David/Zira/Mark/Hazel/Susan), macOS (Samantha/Alex/Daniel/Karen/Moira), Linux (1 en-US voice) matching `__obscura_ua_platform` |
| `FontFaceSet.check()` and the legacy `Document.fonts.check` | answers from a seeded subset (~half) of a per-platform font pool (Windows / macOS / Linux) instead of "all fonts exist" |

Non-stealth builds are untouched: every branch is gated on `__obscura_stealth`.

Apply + build:

```bash
SRC=/root/obscura rust/obscura-kernel/build.sh --patch
# == python3 kernel_patch.py $SRC/crates/obscura-js/js/bootstrap.js
#    cargo build --release -p obscura-cli --bins --features render,stealth -j 8
```

Full build from a fresh clone: ~22 min (BoringSSL is the long pole). Incremental rebuild
after the bootstrap patch: 2m52s (obscura-js + dependents + link).

## Fingerprint probe (`rust/obscura-kernel/fp_probe.js`)

`obscura --stealth fetch --quiet --eval "$(cat fp_probe.js)" <data-url>`, run 3×:

| Probe | unpatched `--stealth` | patched `--stealth` |
| --- | --- | --- |
| canvas `getImageData` FNV hash | `d0d02480` every run | `39cd6445` / `e57c1f5e` / `cf0e252a` (per seed) |
| canvas `toDataURL` FNV hash | `f6a6a910` every run | `5e098a77` / `afd36cda` / `c77c465e` (per seed) |
| `document.fonts.check` (16 probes) | all 16 `true` | seeded subset: 8 / 5 / 8 fonts |
| `speechSynthesis.getVoices()` | 1 (`Google US English`) | 5 Windows voices |

## Cost of the kernel path

Measured on the temp machine (go-shzmyq, Debian 13 container, 8 GB limit, 160-vCPU host at
load ~400, so wall time is noisy; CPU time and RSS are the stable numbers).
`rust/obscura-kernel/ibench.py`, n=15 interleaved runs of
`obscura [--stealth] fetch --quiet --eval "$(cat fp_probe.js)" <data-url>`:

| Variant | CPU p50 | RSS p50 | RSS max |
| --- | --- | --- | --- |
| plain (base binary) | 165.9 ms | 50.8 MB | 52.1 MB |
| plain (patched binary) | 164.1 ms | 49.6 MB | 52.1 MB |
| `--stealth` (base binary) | 204.2 ms | 54.1 MB | 55.4 MB |
| `--stealth` (patched binary) | 198.9 ms | 52.9 MB | 54.2 MB |

- The kernel patch itself adds **no measurable CPU or memory**: patched vs base is inside
  run-to-run noise on both the plain and stealth rows (patched stealth 198.9 ms / 52.9 MB
  vs base stealth 204.2 ms / 54.1 MB).
- Stealth mode itself costs ~+20 % CPU and +2-3 MB RSS over plain (that is Obscura's own
  stealth surface, independent of this patch).
- For comparison, the page-level `--spoof camoufox` init-script approach on FastInk
  (Windows perf-standard run, CAPY-132) cost p50 149.8 → 158.1 ms (+5.5 %) and avg RSS
  187.3 → 191.8 MB (+4.5 MB). The kernel path removes that per-context injection cost.

Caveats: measurements are from a heavily shared host; the single-run wall-clock p50
bounced between 400-650 ms across runs. `toDataURL`/`toBlob` noise mutates the canvas
pixel buffer in place (by ±1 on up to 16 pixels), so a canvas is noised once; repeated
calls return the same bytes.
