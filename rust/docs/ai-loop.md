# AI 检测闭环（ai-detect-loop）

每 6 小时自动跑一次检测，把红项汇总成 JSON、建 issue；修完变绿后开 PR 给人审。
**这个闭环只做到「开 PR」，不做自动合并，也不自动改代码**——合并和判断红项值不值得改都是人的活。

- 工作流：[`.github/workflows/ai-detect-loop.yml`](../../.github/workflows/ai-detect-loop.yml)
- seed × site 结果约定：[`bench/detection/README.md`](../../bench/detection/README.md)
- 闭环记录约定：[`bench/detection/loop/README.md`](../../bench/detection/loop/README.md)
- 门线：[`bench/detection/gates.json`](../../bench/detection/gates.json)
- Chrome Stable 身份 fixture：[`bench/detection/fixtures/chrome-stable.json`](../../bench/detection/fixtures/chrome-stable.json)

## 一圈怎么跑

```mermaid
flowchart LR
  A[每 6 小时 cron<br/>或 workflow_dispatch] --> B[拉最新 Chrome Stable<br/>UA / Client Hints / TLS fixture]
  B --> C{有 FASTINK_BASE_URL ?}
  C -- 没有 --> S[把跳过的步骤<br/>写进 skipped.jsonl]
  C -- 有 --> D[v8_behavior_probe<br/>benchmark detection+antibot]
  D --> E[aggregate.py<br/>results/&lt;policy&gt;/&lt;seed&gt;/&lt;site&gt;.json<br/>+ loop/&lt;date&gt;/red-items.json]
  S --> E
  E --> F{红项数}
  F -- > 0 --> G[file_issues.py<br/>按指纹去重后 gh issue create]
  F -- = 0 --> H[结果推 ai-detect/results 分支<br/>开 PR 给人审]
  G --> I[人工 / AI 修 -> 下次跑变绿]
  H --> J[人工合并，不做自动合并]
```

1. **拉 Chrome 身份**：`tools/ai-loop/chrome_fixture.py` 取最新 Stable 版本，拼出 UA（`Chrome/<major>.0.0.0`）与
   `sec-ch-ua*`，对照仓库里的 fixture 找漂移；TLS JA4 不猜，只有 `tls.measured_versions` 里的版本才算「实测过」。
2. **跑检测脚本**（能跑哪些跑哪些）：

   | 工具 | 需要 | GitHub runner 上 |
   | --- | --- | --- |
   | `tools/v8_behavior_probe.py --base-url …` | 只走 HTTP `/render` | 设了 `FASTINK_BASE_URL` 就能跑 |
   | `rust/benchmark.py --group detection,antibot --base-url …` | 只走 HTTP `/render` | 同上 |
   | `tools/anti-detect-validation/bench.py --base-url …` | 只走 HTTP `/render` | dispatch 打开 `antibot_bench` 才跑 |
   | `tools/layout_diff.py` | Chromium + Obscura CDP | 跳过（在带引擎的临时机上手动跑，输出丢进 `raw/`） |
   | `tools/fingerprint-baseline/run_baseline.py`、`memory_gate.py` | 本机引擎二进制 | 跳过 |

   没有二进制的步骤**不编数据**，只往 `skipped.jsonl` / 记录里的 `skipped[]` 写一句原因。
3. **汇总**：`tools/ai-loop/aggregate.py` 把 `raw/` 里的原始输出折成两份：
   - `bench/detection/results/<policy>/<seed>/<site>.json` —— 五个检测页的 seed × site 逐份结果，
     字段与 `bench/detection/schema/detection-result.schema.json` 一致（直接喂给验收线和跨轮比对）；
   - `bench/detection/loop/<date>/<policy>.json` 与 `red-items.json` —— 反爬通过率、v8 / layout / 内存检查、
     Chrome fixture 漂移、跳过的步骤，以及合并后的红项（一个指纹一条）。
4. **建 issue**：`tools/ai-loop/file_issues.py` 先查同指纹的 open issue，有就跳过，没有才 `gh issue create`。
5. **收尾**：结果推到 `ai-detect/results` 分支（每次一个 commit），全绿时 `tools/ai-loop/open_green_pr.sh` 开一个
   PR 到 `main`，**只开不合**。

## 红项和 issue 标签规则

- 标签只有一个：`auto-detect-regression`（脚本缺则自动建）。
- 标题固定：`[ai-detect] <指纹> — <短标题>`，去重按 `[ai-detect] <指纹>` 前缀匹配 open issue。
- 指纹稳定、可搜、不带日期：

  | 指纹 | 含义 | 严重度 |
  | --- | --- | --- |
  | `v8:<check-id>` | V8 50 项里某一项和真 Chrome 不一致 | fail |
  | `layout:<page-slug>` | 某页布局差超 2px | fail |
  | `site:<site>` | 检测站 / 反爬站有 seed 没过，或通过率低于门线 | fail |
  | `memory:<policy>` | 内存门线超线 | fail |
  | `chrome-stable:version-drift` | 最新 Stable 的 UA / Client Hints 与 fixture 不一致 | warn |
  | `chrome-stable:tls-unverified` | 新 Chrome 大版本的 JA4 还没实测 | warn |

- 同一个指纹同时只留一个 open issue；关掉之后下一轮又红会自动新开一条，并在正文里引用上一条（说明是回归）。
- issue 正文带复跑命令和验收线，关 issue 的条件就是「`red-items.json` 里不再出现该指纹」。

## 要人工介入的地方

1. **合并 PR**：全绿的 PR、以及任何代码修改后的 PR 都由人合，workflow 里没有自动合并。
2. **`chrome-stable:tls-unverified`**：新 Chrome 大版本出现后，用
   `tools/fingerprint-baseline/probe_tls_local.py`（或 tls.peet.ws/api/all 对真 Chrome）实测 JA4，
   再更新 `fixtures/chrome-stable.json` 的 `version` / `measured_versions` / `tls`。
   改之前这个红项会一直挂着——这是故意的，别为了消红把它删掉。
3. **`site:<site>` 掉线**：反爬通过率可能受网络 / 代理 / IP 影响，先手动复跑一遍确认不是环境抖动。
4. **`memory:<policy>`**：内存数据要靠带引擎的机器跑 `memory_gate.py` 才有，GitHub runner 上这条永远跳过；
   把 `.gate.json` 放进当天 `loop/<date>/raw/memory-gate-<policy>.json`（或直接写 `pss_mb`）再跑一次
   `aggregate.py`，就能补进记录。
5. **红项优先级**：issue 只负责记录，先修哪个由人按影响面决定（`fail` 优先）。

## 本地 / 临时机怎么手动补跑

GitHub runner 上没有 fastink-engine，完整一轮检测在带引擎的机器上跑更实在：

```sh
date=$(date -u +%F); out="bench/detection/loop/${date}"; mkdir -p "$out/raw"

# 1) Chrome 身份
python3 tools/ai-loop/chrome_fixture.py --out "$out/raw/chrome-stable.json" \
    --compare bench/detection/fixtures/chrome-stable.json

# 2) 检测站 + 反爬站（服务已经在跑，比如 http://127.0.0.1:8793）
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --policy economy \
    --group detection,antibot --profiles 2 --antibot-runs 3 --out "$out/raw/benchmark-economy.json"

# 3) v8 行为探针
python3 tools/v8_behavior_probe.py --base-url http://127.0.0.1:8793 --policy economy \
    --json "$out/raw/v8-economy.json" || true

# 4) 布局 diff（需要 Chromium + 引擎 CDP；它写的是 layout-diff.json，正好是 aggregate 认的名字）
python3 tools/layout_diff.py --obscura-bin /opt/obscura/obscura --out "$out/raw" || true

# 5) 指纹基线 / 内存门线（把 .gate.json 改名成 memory-gate-<policy>.json）
python3 tools/fingerprint-baseline/memory_gate.py --engine obscura --binary /opt/obscura/obscura \
    --runs 5 --public --out "$out/raw/baseline-economy.json" || true

# 6) 汇总 + 周报
python3 tools/ai-loop/aggregate.py --dir "$out" --date "$date" --detection-root bench/detection \
    --gates bench/detection/gates.json --commit "$(git rev-parse --short HEAD)"
python3 bench/detection/summarize.py --weeks 8 --out /tmp/weekly.md
```

`aggregate.py` 只认 `raw/` 里的固定文件名（`v8-<policy>.json`、`benchmark-<policy>.json`、
`layout-diff.json`、`memory-gate-<policy>.json`、`baseline-<policy>.json`、`antibot-<policy>-<n>.json`），
命名对不上就会被当成这一步没跑。

## Workflow 配置

- 触发：`cron: "23 */6 * * *"`（UTC，每 6 小时第 23 分）＋ `workflow_dispatch` 手动触发。
- 仓库变量（Settings → Variables）：`FASTINK_BASE_URL`（要测的 FastInk `/render` 地址）；
  不设就只跑 Chrome fixture + 汇总，其余步骤记为跳过。
- `workflow_dispatch` 输入：`base_url`、`profiles`、`antibot_runs`、`antibot_bench`。
- 权限：`contents: write`（推结果分支）、`issues: write`（建 issue）、`pull-requests: write`（开 PR）。
  开 PR 还要求仓库本身允许 Actions 建 PR（`settings.actions` 里的 `can_approve_pull_request_reviews=true`），
  workflow 里已给 detect job 声明了 `permissions`；无权限时 `open_green_pr.sh` 会在结果里记一行 skip 并正常退出，
  本轮显示成功（不是失败）。
- 并发：`concurrency: ai-detect-loop`，同一时间只跑一轮。
- 产物：上传 `bench/detection/loop/<date>/` 与 `bench/detection/results/` 为 artifact（保留 30 天），
  并推到 `ai-detect/results` 分支。
- 注意：GitHub 对 60 天没提交过的仓库会自动停掉定时工作流，届时在 Actions 页面点一次 enable。

## 周报

```sh
python3 bench/detection/summarize.py --weeks 8 --out weekly.md
```

三张趋势表：CreepJS lie 数（周内最大 / 中位，验收线 < 5，读 `results/`）、反爬通过率
（周 × 站点 × policy，对照 `gates.json`，读 `loop/`）、内存（PSS 稳态中位 / 峰值，缺 PSS 退回 RSS 并标口径）。
外加红项计数表和本周要点。看 `ai-detect/results` 分支的数据时先切过去（或 `git worktree add`）。
