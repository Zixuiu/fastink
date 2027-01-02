# Human behavior layer bench

The engine ships a native human-input behavior layer in
`rust/src/humanize.rs`:

* **Mouse** — minimum-jerk cubic Bezier paths, duration from Fitts' law
  (`T = 180 ms + 220 ms · log2(D / W + 1)` plus log-normal noise), sampled on
  a ~60 Hz report cadence with frame skips, correlated hand tremor, target
  landing offset and log-normal button dwell.
* **Keyboard** — log-normal inter-key intervals (median ≈ 160 ms, log σ = 0.62,
  word-boundary pauses) and log-normal key hold times (median ≈ 90 ms, log
  σ = 0.31), dispatched as CDP key down/up pairs.
* **Wheel** — inertial bursts: an impulse of ticks whose `deltaY` decays
  geometrically while the gaps between ticks lengthen.

It is triggered from session actions (no external Playwright/Puppeteer):
`{"click": "#submit", "humanize": true}` moves and clicks through the
behavior layer, `{"fill": "input", "value": "…", "humanize": true}` types
character by character, `{"type_text": "…"}` types into the focused field and
`{"scroll": 600}` emits an inertial wheel gesture. `humanize_seed` makes a
session replayable; without it the action index seeds the RNG.

`fastink-engine humanize --kind mouse|keys|scroll --count 50 --seed 1 --out
<file>` dumps the same plans as the synthetic corpus below.

## Corpora

Fifty real human traces per modality (150 total) were extracted from public
human-input datasets — we could not collect local recordings on this
headless temporary machine:

| Modality | Public source | Sample | Notes |
|---|---|---|---|
| Mouse | **AdSERP** — *A Versatile Dataset of Mouse and Eye Movements on Search Engine Results Pages* (Latifzadeh, Gwizdka & Leiva, 2025; Zenodo 15236546, CC-BY-4.0), normalised stroke form `data/strokes.json` from `heydryft/human-input` | 50 strokes covering all 47 participants (3953 strokes available) | real in-browser pointer strokes with per-sample gaps (47 participants, 179k gaps) |
| Keyboard | **KeyRecs: Keystroke Dynamics Dataset** (Dias et al., 2023; Zenodo 7886743, CC-BY-4.0), stream form `data/keystrokes.json` from `heydryft/human-input` | 50 participants × first 120 keystrokes = 6,000 keystrokes | real free-text typing: down–down latency and key hold (99 participants, 109k keystrokes available) |
| Wheel | **Balabit Mouse Dynamics Challenge** (Balabit, 2016; `balabit/Mouse-Dynamics-Challenge`, 65 training sessions, 10 users) | 50 scroll bursts of ≥ 3 wheel events, deterministic sample from 6,699 bursts in 60 sessions | RDP-captured wheel events; timestamps quantised to ~15.6 ms |

Extracted files live in [`data/`](data/):

* `human_mouse_50.json` — 50 real strokes (`distance`, `points`, `gaps`).
* `human_keys_50.json` — 50 real typing streams (`latencies`, `holds`).
* `human_scroll_50.json` — 50 real wheel bursts (`gaps`, `directions`).
* `synthetic_mouse_50.json`, `synthetic_keys_50.json`,
  `synthetic_scroll_50.json` — 50 plans per modality produced at seed 1 by
  `bench/humanize/gen.rs`, which compiles the exact `rust/src/humanize.rs`
  module that `fastink-engine humanize --seed 1 --count 50` uses (same
  seeding and JSON schema; `gen.rs` exists so the bench can run without a
  full cargo build).

`tool.rs extract` reproduces the real corpus from the raw public files (the
large raw downloads are not committed). Raw inputs used:

| Input | SHA-256 |
|---|---|
| `strokes.json` (`heydryft/human-input/data/strokes.json`, from Zenodo 15236546) | `432738475c8132f61a7cb850c5f2a4f05dddb427ac46bca2043930969c284273` |
| `keystrokes.json` (`heydryft/human-input/data/keystrokes.json`, from Zenodo 7886743) | `10a214376476c0200e3d3e495678f6c3460f67cd78dab78673a9aa4dc1df5435` |
| `balabit/*` (65 `training_files` sessions from `balabit/Mouse-Dynamics-Challenge@master`) | tree digest `7aa7044f73aac4ea57d1edd91e26f98d21ea1c5b481035f7457862fca5b23acc` |

## Test

* Two-sample Kolmogorov–Smirnov test per feature (50 real vs 50 synthetic).
* Discriminator: L2 logistic regression on the standardised feature vector,
  5-fold cross-validated ROC-AUC (Mann–Whitney) and a 70/30 holdout check.
  Acceptance requires AUC < 0.6.

Features:

* mouse — point count, straightness (path/chord), mean turning angle, max
  chord deviation / chord, duration, median gap, p90 gap, ms per pixel;
* keys — sample count, latency median / log σ / p90, hold median / log σ;
* scroll — event count, gap median / p90, burst duration, direction-change
  ratio.

## Results (v1)

See [`v1.json`](v1.json) for every KS statistic and p-value and the exact
classifier numbers. Summary:

| Modality | KS max D | KS min p | 5-fold CV AUC (5 repeats) |
|---|---|---|---|
| mouse | 0.22 (p ≥ 0.155) | 0.155 | 0.4882 |
| keys | 0.18 (p ≥ 0.358) | 0.358 | 0.4948 |
| scroll | 0.30 (p = 0.017) | 0.017 | 0.5080 |

Mean CV AUC **0.4970**, pooled CV AUC **0.4918** — both below the 0.6
acceptance threshold. 20 of 21 individual KS comparisons have p > 0.05; the
scroll gap-median comparison is the only one below (p = 0.017), driven by the
RDP capture's 15.6 ms timestamp quantisation.

## Reproduce

```bash
# 1. Build the engine and the standalone bench tool
cd rust && flock /tmp/cargo-build.lock -c 'cargo build -j4'
cd .. && rustc -O bench/humanize/tool.rs -o /tmp/humanize-tool

# 2. Generate the synthetic corpus with the engine's built-in behavior layer
cd rust
for kind in mouse keys scroll; do
  ./target/debug/fastink-engine humanize --kind "$kind" --count 50 --seed 1 \
    --out ../bench/humanize/data/synthetic_${kind}_50.json
done
cd ..
#    (alternatively, without a cargo build: rustc -O bench/humanize/gen.rs
#     -o /tmp/humanize-gen && /tmp/humanize-gen --kind ... — same module)

# 3. KS tests + discriminator
/tmp/humanize-tool analyze --real bench/humanize/data \
  --synthetic bench/humanize/data --out bench/humanize/v1.json

# 4. (optional) re-extract the real corpus from the raw public datasets
/tmp/humanize-tool extract --strokes strokes.json --keystrokes keystrokes.json \
  --balabit balabit/ --out bench/humanize/data
```

## Known gaps

* The real corpora come from three different public datasets rather than one
  locally recorded session containing all three modalities; the mouse and key
  samples are in-browser (natural timestamps) while the wheel bursts are RDP
  captures whose timestamps are quantised to ~15.6 ms. The wheel KS test
  therefore checks burst-level timing features rather than sub-frame gaps.
* Scroll datasets record wheel events, not pixel deltas, so synthetic
  `deltaY` magnitudes cannot be compared with the real traces; only timing and
  direction structure are tested for the wheel modality.
* The discriminator is a linear model on hand-picked interpretable features;
  a stronger nonlinear model on raw event streams could separate more.
