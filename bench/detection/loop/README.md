# bench/detection/loop —— 检测闭环记录

`bench/detection/results/` 存的是 **seed × site 的逐份结果**（约定见 [`../README.md`](../README.md)），
`bench/detection/loop/` 存的是 **闭环每一轮的整体记录**：反爬通过率、v8 / layout / 内存检查、
Chrome Stable 身份漂移、跳过的步骤，以及这一轮的 红项列表（建 issue 用）。

```
bench/detection/loop/
  <YYYY-MM-DD>/                 每轮一个 UTC 日期目录
    economy.json                闭环记录，policy=economy（schema: ../schema/loop-record.schema.json）
    stealth.json                闭环记录，policy=stealth
    red-items.json              本轮红项（一个指纹一条）
    issues-created.json         本轮建了 / 跳过了哪些 issue
    skipped.jsonl               跳过的步骤和原因（一行一个 JSON）
    raw/                        各工具原始输出（见下表）
```

`raw/` 里只认这些固定文件名（`tools/ai-loop/aggregate.py` 按名字读，名字对不上就当这步没跑）：

| 文件 | 产出者 |
| --- | --- |
| `raw/chrome-stable.json` | `tools/ai-loop/chrome_fixture.py`（或真机重抓的 `chrome_identity_probe.py`） |
| `raw/chrome-diff.json` / `raw/chrome-diff.md` | `tools/ai-loop/chrome_diff.py`（Chrome N→N+1 跟版清单） |
| `raw/v8-<policy>.json` | `tools/v8_behavior_probe.py --json` |
| `raw/layout-diff.json` | `tools/layout_diff.py --out` 里的 `layout-diff.json` |
| `raw/benchmark-<policy>.json` | `rust/benchmark.py --group detection,antibot --out` |
| `raw/antibot-<policy>-<n>.json` | `tools/anti-detect-validation/bench.py --out` |
| `raw/baseline-<policy>.json` | `tools/fingerprint-baseline/run_baseline.py --out` |
| `raw/memory-gate-<policy>.json` | `tools/fingerprint-baseline/memory_gate.py` 的 `.gate.json` |

闭环记录骨架（完整字段见 `../schema/loop-record.schema.json`）：

```json
{
  "schema_version": 1,
  "kind": "loop-record",
  "date": "2027-01-02",
  "policy": "economy",
  "engine": {"name": "fastink-engine", "commit": "3e692fe", "chrome_fixture_version": "145.0.7632.117"},
  "chrome_fixture": {"verdict": "pass", "version": "145.0.7632.117", "expected_version": "145.0.7632.117", "tls_verified": true, "drift_fields": []},
  "detection_sites": {"creepjs": {"samples": 2, "ok": 2, "pass_rate": 1.0, "verdict": "pass", "lies_max": 4}},
  "antibot_sites": {"cloudflare_turnstile": {"samples": 3, "ok": 2, "pass_rate": 0.667, "challenge_detected": 1, "gate": 0.6, "verdict": "pass"}},
  "checks": {
    "v8": {"total": 50, "pass": 50, "fail": 0, "verdict": "pass", "red_items": []},
    "layout": {"pages": 20, "failed_pages": 0, "verdict": "pass", "red_items": []},
    "memory": {"source": "raw/memory-gate-economy.json", "pss_mb": {"steady_median": 73.5, "peak_max": 98.2}, "rss_mb": null, "verdict": "pass"}
  },
  "skipped": [{"tool": "layout-diff", "reason": "GitHub runner 上没有 Chromium / Obscura CDP"}]
}
```

## 红项与指纹

`red-items.json` 一个指纹一条，跨 policy 合并（`policies[]` 列出影响哪些档），
issue 标题固定 `[ai-detect] <指纹> — <短标题>`：

| 指纹 | 含义 | 严重度 |
| --- | --- | --- |
| `v8:<check-id>` | V8 50 项里某一项和真 Chrome 不一致 | fail |
| `layout:<page-slug>` | 某页布局差超 2px | fail |
| `site:<site>` | 检测站 / 反爬站有 seed 没过，或通过率低于 `gates.json` 门线 | fail |
| `memory:<policy>` | 内存门线超线 | fail |
| `chrome-stable:version-drift` | 最新 Stable 的 UA / Client Hints 与 `fixtures/chrome-stable.json` 不一致 | warn |
| `chrome-stable:tls-unverified` | 新 Chrome 大版本不在 `tls.measured_versions` 里，JA4 还没实测 | warn |

门线在 [`../gates.json`](../gates.json)（CreepJS `lies < 5`；Turnstile / Cloudflare / reCAPTCHA v3 ≥ 60%；
Kasada / DataDome ≥ 50%；普通站对照 ≥ 95%）。

## 手动补数据

```sh
date=$(date -u +%F); out="bench/detection/loop/${date}"; mkdir -p "$out/raw"
# …把工具输出按上表的名字放进 $out/raw/…
python3 tools/ai-loop/aggregate.py --dir "$out" --date "$date" --detection-root bench/detection \
    --gates bench/detection/gates.json --commit "$(git rev-parse --short HEAD)"
python3 bench/detection/summarize.py --weeks 8 --out /tmp/weekly.md
```
