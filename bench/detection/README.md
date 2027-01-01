# bench/detection — 五个检测页的结构化红项

这里存的是 fastink 在五个公开指纹检测页上的**结构化红项 JSON**：每个 seed × 每个站点一份结果，外加一个 verdict。
不是截图堆，也不是自由文本——固定 schema，方便跨轮比对、跑验收线、看出哪一项回退了。

站点（顺序同 `rust/docs/benchmark.md` 的检测站组）：

| site id | 页面 | 主要看什么 |
| --- | --- | --- |
| `creepjs` | https://abrahamjuliot.github.io/creepjs/ | lies 列表、blocked 项、trust score |
| `browserscan` | https://www.browserscan.net/ | 指纹一致性、自动化 / 代理 / 时区异常标记 |
| `fingerprintjs` | https://fingerprintjs.github.io/fingerprintjs/ | 访客哈希（用于「10 个 seed 全不同、同 seed 稳定」） |
| `sannysoft` | https://bot.sannysoft.com/ | 结果表里非 ok 的行（WebDriver / WebGL / 编解码等） |
| `amunique` | https://amiunique.org/ | 唯一性比例、可疑属性项 |

## 目录结构

```
bench/detection/
  README.md                         # 本文件
  sites.json                        # 五个站点的 id / URL / 红项口径 / 验收线
  schema/detection-result.schema.json   # 单份结果 JSON 的 JSON Schema（draft 2020-12）
  schema/example-result.json        # 填法示例（示例数字，不是实测结果）
  results/                          # seed × site × verdict 的结果 JSON
    <policy>/<seed>/<site>.json     # 例：results/economy/seed-0001/creepjs.json
```

- `<policy>`：`economy` 或 `stealth`（同一引擎的两档 profile 难度）。
- `<seed>`：profile 的 seed 字符串，与 `device-profile` 用的 seed 一致（只允许 `A-Za-z0-9._-`）。
- `<site>`：上表五个 site id 之一。

## 一份结果长什么样

字段说明见 `schema/detection-result.schema.json`，完整示例见 `schema/example-result.json`。骨架：

```json
{
  "schema_version": "1",
  "seed": "seed-0001",
  "policy": "economy",
  "site": "creepjs",
  "url": "https://abrahamjuliot.github.io/creepjs/",
  "captured_at": "2027-01-02T03:00:00Z",
  "engine": {
    "binary": "fastink-engine",
    "version": "0.1.0"
  },
  "verdict": "fail",
  "red_items": [
    {
      "id": "creepjs.lie.webgl",
      "label": "webgl vendor mismatch",
      "severity": "high",
      "detail": "页面判定为 lie：渲染器与 UA 平台不一致"
    }
  ],
  "metrics": {
    "lies": 7,
    "blocked": 0,
    "trust_score": 0.42,
    "fingerprint_hash": null,
    "unique": null
  },
  "artifact": "bench/detection/results/economy/seed-0001/creepjs.png",
  "notes": ""
}
```

## 口径约定

- `verdict` 只有四个值：`pass`（无红项且页面出结论）、`fail`（有红项）、`blocked`（被页面拦住 / 挑战没过，拿不到结论）、`error`（脚本、网络、超时问题）。
- `red_items` 是唯一的事实来源：**没有红项就只能是 `pass`，有红项就不能是 `pass`**。`blocked` / `error` 允许 `red_items` 为空，原因写 `notes` 或 `error`。
- `red_items[].id` 用 `<site>.<类别>.<项>` 的小写点分命名（例：`sannysoft.table.webgl_vendor`、`browserscan.detection.webdriver`），同一项跨轮保持不变，方便按 id 算差值。
- `severity`：`high`（直接被判为假 / 机器人）、`medium`（可疑或不一致）、`low`（提示性 / WARN）。
- 示例数据统一叫「脱敏数据」；`schema/example-result.json` 里的数字只是填法示例，不是实测。

## 验收线（对齐 `rust/docs/benchmark.md`）

- economy：CreepJS 的 `lies < 5`（即该 seed 的 creepjs 结果 `metrics.lies < 5`）。
- FingerprintJS：10 个 seed 的 `metrics.fingerprint_hash` 两两不同，且同一 seed 重复跑哈希不变。
- 反爬五站（见 `rust/bench_sites.json`）不在这里，在 `rust/benchmark.py` 的反爬站组。

## 用法

写入结果时按 `results/<policy>/<seed>/<site>.json` 落盘，一 seed 一文件一个站点；跑完一轮用 `python3 -m json.tool` 或 `jsonschema` 校验一遍再提交：

```sh
python3 - <<'PY'
import json, glob
from jsonschema import validate
schema = json.load(open("bench/detection/schema/detection-result.schema.json"))
for path in glob.glob("bench/detection/results/**/*.json", recursive=True):
    validate(json.load(open(path)), schema)
    print("ok", path)
PY
```
