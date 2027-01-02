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
| `amiunique` | https://amiunique.org/ | 唯一性比例、可疑属性项 |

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

## 卡点阶段（blocker_stage）

每份结果的 `blocker_stage` 表示这次跑到哪一步停住了，口径固定：

| 值 | 含义 |
| --- | --- |
| `none` | `pass`，全过 |
| `detect` | `fail`，页面出结论但把我们判红了 |
| `extract` | 页面没给出可解析的结论（如 CreepJS 没出 lies 段落） |
| `challenge` | 被挑战拦住（`challenge_detected=true` 或 `verdict=blocked`） |
| `network` | 抓取阶段超时 / 连接失败 / DNS |
| `render` | 状态码非 200 或快照为空 |
| `unknown` | `error` 但看不出属于上面哪类 |

## 数据资产（SQLite / JSON）

`dataset.sqlite` 与 `dataset.json` 是把 `results/` 里的逐份结果按
**seed × 站点 × verdict × 卡点阶段 × engine 版本** 落成的可查询数据：

- schema：[`schema/dataset.sql`](schema/dataset.sql)（三张表：`runs` / `site_results` / `red_items`）
- 生成脚本：[`../../tools/ai-loop/dataset.py`](../../tools/ai-loop/dataset.py)
- 真实数据：`dataset.sqlite`（可直接 `sqlite3 bench/detection/dataset.sqlite`）+ `dataset.json`（扁平 JSON）
- 第 0 天基线：`baseline-2027-01-02.json`（`dataset.py baseline --date 2027-01-02` 生成）

```sh
python3 tools/ai-loop/dataset.py build \
  --detection-root bench/detection \
  --sqlite bench/detection/dataset.sqlite \
  --json bench/detection/dataset.json
```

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

## 检测站矩阵（10 项）+ 商业站矩阵 + Cloudflare 专项

README 顶部那张「policy × 检测项 × 通过率」表，数据全部来自这个目录下的
`results/**/*.json`，由 `make_table.py` 生成，**不许手写**。

### 四个矩阵

| 矩阵 | 数据源配置 | 跑法 | 结果路径 |
| --- | --- | --- | --- |
| 检测站矩阵（10 项 × 10 seed） | `bench/detection/stations.json` | `run_matrix.py`（每个 seed 重启一次服务 → 新 identity_hash） | `results/<policy>/<seed>/<site>.json` |
| 126 站语料（按域名选最优 profile） | `bench/detection/corpus-126.json` | `run_corpus.py` | `results/corpus/<id>.json` + `results/corpus/summary.json` |
| 商业站 / 反爬站矩阵 | `rust/bench_sites.json`（`antibot` + `commercial` 组） | `run_commercial.py` | `results/commercial/<policy>/<site>.json` |
| Cloudflare 专项 | `run_cloudflare.py` 内置 | `run_cloudflare.py` | `results/cloudflare/<policy>/<target>.json` |

`reproduce.sh` 跑完会把当前所有结果的汇总写到 `results/latest.json`（各站通过数、seed 目录列表、语料分数、商业站 / Cloudflare 分数），`make_table.py --write` 同时刷新 README 顶部的表。

检测站 10 项（每档每个 seed 跑 1 轮；`--seeds` 默认 10，即 10 seed × 2 档 × 站点）：

| station id | 页面 | 通过口径（`extract.py` 里逐条实现） |
| --- | --- | --- |
| `creepjs` | CreepJS | `chromium=false`，headless / like headless / stealth 三项 0%，lies < 5 |
| `creepjs_worker` | CreepJS 的 Worker 段（复用同一次渲染快照） | Worker 段出结果、`confidence=high`、Worker 的 UA 与页面 UA 一致 |
| `browserscan` | BrowserScan | `Browser fingerprint authenticity: 100%` 且没有扣分项 |
| `fingerprintjs` | FingerprintJS demo | 出 32 位 visitor id |
| `sannysoft` | bot.sannysoft | 结果表里没有 `failed` 行 |
| `amiunique` | AmIUnique `/fingerprint` | 出指纹属性表（≥ 10 条） |
| `pixelscan` | Pixelscan `/fingerprint-check` | 扫描跑完给出结论（停在 Collecting Data… 记 `error`） |
| `deviceinfo` | DeviceInfo | 字段出值且没有被标 `Spoofed` |
| `iphey` | iphey | 跑完给出 MX Score（停在 Analyzing 记 `error`） |
| `ipleak` | ipleak.net | IP 详情表出值、WebRTC 本地地址隐藏、DNS 没发现服务器 |

口径两条铁律：

- 页面自己没跑完（Computing… / Collecting Data… / Analyzing）记 `error`，不算 `pass`；
- 页面自己标的 `failed` / `Spoofed` / 扣分项一条条记进 `red_items`，有红项就不是 `pass`。

商业站矩阵的严格口径：`HTTP 200` + 无 `challenge_detected` + 快照要么 **≥ 15,360 字节真内容**、要么命中站点业务关键词（`rust/bench_sites.json` 的 `pass_markers` / `commercial_markers`），否则算不过；`kasada` 与 `datadome` 是**诚实标红**（已知过不了，`honest_red: true`，无论页面返回什么一律记红）。

Cloudflare 专项：Turnstile demo（`demo.turnstile.workers.dev`）与整页 interstitial（`nopecha.com/demo/cloudflare`）各 20 轮 × 两档，逐轮记 `status`、`challenge_detected`、耗时与卡在哪一步（`token` / `challenge_detected` / `http_error` / `error`）。

### 一条命令复现

```sh
# 前置：python3 + 两个二进制（FASTINK_ENGINE / FASTINK_OBSCURA，或 --engine / --obscura）
scripts/reproduce.sh
# 冒烟：只跑 5 轮 Cloudflare，其它跳过
scripts/reproduce.sh --skip-commercial --skip-stations --skip-corpus --runs-cloudflare 5
# 只重跑检测站：2 个 seed
scripts/reproduce.sh --seeds 2 --skip-corpus --skip-commercial --skip-cloudflare
```

`reproduce.sh` 会自己起两档服务（economy 18892 / stealth 18893，`--cache-ttl-seconds 0 --workers 1 --no-prewarm`）：每个 seed 重启一次服务跑检测站矩阵（`--seeds`，默认 10），再依次跑商业站矩阵、Cloudflare 专项、126 站语料，最后用 `make_table.py --write --baseline` 重写 README 表格、写 `results/latest.json` 并生成 `benchmark-baseline-<date>.json`。完整一轮约 45–55 分钟（检测站 10 seed ~20 min、语料 ~15–20 min、商业站 ~5 min、Cloudflare ~7 min）。

126 站语料口径（对标 BrowserOxide 的 126 站语料）：每个域名两档各渲染一次，**严格门线** = HTTP 200 且 `challenge_detected=false` 且快照 ≥ 15,360 字节真内容；两档任意一档过线就算这个域名过，`best_policy` 记过线的那一档（两档都过记内容更大的那档）。`summary.json` 里给每档通过数、按域名取最优的通过数和逐分类拆分。

单独跑某一块：

```sh
python3 bench/detection/run_matrix.py --service economy=http://127.0.0.1:18892,stealth=http://127.0.0.1:18893
python3 bench/detection/run_corpus.py --service economy=http://127.0.0.1:18892,stealth=http://127.0.0.1:18893   # 126 站语料
python3 bench/detection/run_corpus.py --service ... --resume          # 断点续跑，只补没跑完的站点
python3 bench/detection/run_corpus.py --service ... --only nytimes-com,github-com
python3 bench/detection/run_commercial.py --service economy=http://127.0.0.1:18892 --runs 3
python3 bench/detection/run_cloudflare.py --service economy=http://127.0.0.1:18892,stealth=http://127.0.0.1:18893 --runs 20
python3 bench/detection/make_table.py --write      # 重写 README 表 + results/latest.json
python3 bench/detection/make_table.py --check      # 校验 README 表与 results 一致
```
