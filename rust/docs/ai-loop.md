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

1. **拉 Chrome 身份**：先由 `tools/ai-loop/chrome_identity_probe.py --download` 用真实 Chrome for Testing 无头访问
   `tls.peet.ws/api/all`，重抓 UA / `sec-ch-ua*` / JA4 / HTTP2 指纹（下载被拒时回退到 `chrome_fixture.py` 只按版本号推算
   UA / CH）；再对照仓库 fixture 找漂移。TLS 不猜，只有 `tls.measured_versions` 里的版本或本次实测一致才算「实测过」。
   同时跑 `tools/ai-loop/chrome_diff.py` 对比 Chromium 源码（UA 模板 / Client Hints / Blink runtime features / V8），
   产出「Chrome N→N+1 要改什么」清单。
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

# 1) Chrome 身份（真机重抓 → 失败回退版本推算）＋ N→N+1 跟版 diff
python3 tools/ai-loop/chrome_identity_probe.py --download \
    --out "$out/raw/chrome-stable.json" --compare bench/detection/fixtures/chrome-stable.json \
  || python3 tools/ai-loop/chrome_fixture.py --out "$out/raw/chrome-stable.json" \
    --compare bench/detection/fixtures/chrome-stable.json
python3 tools/ai-loop/chrome_diff.py --out "$out/raw/chrome-diff.json" --markdown "$out/raw/chrome-diff.md"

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

# 7) 数据资产（SQLite + JSON）＋ 第 0 天基线
python3 tools/ai-loop/dataset.py build --detection-root bench/detection \
    --sqlite bench/detection/dataset.sqlite --json bench/detection/dataset.json
python3 tools/ai-loop/dataset.py baseline --date "$date"
```

`aggregate.py` 只认 `raw/` 里的固定文件名（`chrome-stable.json`、`v8-<policy>.json`、`benchmark-<policy>.json`、
`layout-diff.json`、`memory-gate-<policy>.json`、`baseline-<policy>.json`、`antibot-<policy>-<n>.json`），
命名对不上就会被当成这一步没跑；`chrome-diff.json` / `chrome-diff.md` 是跟版产物，不进汇总红项。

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
- 步骤：重抓 Chrome 身份（`chrome_identity_probe.py`，失败回退 `chrome_fixture.py`）→ Chrome 跟版 diff
  （`chrome_diff.py`）→ V8 探针 → 检测站 / 反爬站 → 汇总红项 → 生成 SQLite/JSON 数据资产 → 按指纹建 issue →
  推结果分支 → 全绿开 PR（不自动合并）。
- 产物：上传 `bench/detection/loop/<date>/`、`bench/detection/results/`、`dataset.sqlite`、`dataset.json`
  为 artifact（保留 30 天），并推到 `ai-detect/results` 分支。
- 注意：GitHub 对 60 天没提交过的仓库会自动停掉定时工作流，届时在 Actions 页面点一次 enable。

## Chrome 跟版（N→N+1）

两个脚本各管一半，都不猜：

- `tools/ai-loop/chrome_identity_probe.py`：真机重抓。下载 Chrome for Testing linux64
  （或用 `--chrome` 指定二进制），无头访问 `https://tls.peet.ws/api/all`，把实测的 UA、`sec-ch-ua*`、
  JA4、JA3、HTTP2 指纹写回 observed fixture；对照仓库 fixture 报 `tls.ja4` / CH 漂移。
  Chrome for Testing 下载在部分网络区域会被 Google 403 拒绝，这时返回 3，workflow 自动回退到
  `chrome_fixture.py` 的纯版本号检查并在 `skipped.jsonl` 留一行原因。
- `tools/ai-loop/chrome_diff.py`：源码跟版。直接拉 chromium.googlesource.com 上两个 release tag
  （GCSE base64）的 9 个关键文件，比较：

  | 类别 | 文件 | 产出 |
  | --- | --- | --- |
  | 版本 | `chrome/VERSION` | major / 版本漂移 |
  | UA / Client Hints | `components/embedder_support/user_agent_utils.{cc,h}`、`content/browser/client_hints/client_hints.cc` | 相关改动行 |
  | Blink DOM | `third_party/blink/renderer/core/frame/{navigator,navigator_concurrent_hardware,navigator_language,screen}.idl` | 接口改动行 |
  | Blink 开关 | `third_party/blink/renderer/platform/runtime_enabled_features.json5` | 新增 / 移除 / 状态变化（新增 104 个 stable 之类） |
  | V8 | `DEPS` 的 `v8_revision` → `v8/include/v8-version.h` | V8 版本变化 |

  输出一份 JSON（`--out`）和 Markdown 清单（`--markdown`），每条给 `id / severity / what / action / files`。
  workflow 每轮都会跑，产物放 `bench/detection/loop/<date>/raw/chrome-diff.{json,md}`。

```sh
python3 tools/ai-loop/chrome_diff.py \
  --from 159.0.8154.112 --to next \
  --out bench/detection/loop/2027-01-02/raw/chrome-diff.json \
  --markdown bench/detection/loop/2027-01-02/raw/chrome-diff.md
```

实测（2027-01-02）：`159.0.8154.112 → 161.0.8219.4`，V8 `15.9 → 16.1`，9 个文件里 3 个改动，
Blink features 新增 142（stable 104）、状态变化 20（升 stable 12），清单 5 条：
`chrome.version` / `chrome.ua-client-hints` / `chrome.blink-dom` / `chrome.blink-features` / `chrome.v8` / `chrome.tls`。

## 数据资产（SQLite / JSON）

`bench/detection/results/` 的逐份 JSON 会汇总成一张可查询的数据集，字段覆盖
**seed × 站点 × verdict × 卡点阶段 × engine 版本**：

- Schema：[`bench/detection/schema/dataset.sql`](../../bench/detection/schema/dataset.sql)
  （`runs` 三轮记录元数据、`site_results` 每行一份 seed×site 结果、`red_items` 红项明细）
- 写入脚本：[`tools/ai-loop/dataset.py`](../../tools/ai-loop/dataset.py)
- 真实数据：`bench/detection/dataset.sqlite`、`bench/detection/dataset.json`
- 第 0 天基线：`bench/detection/baseline-2027-01-02.json`

`blocker_stage` 取值：`none`（全过）/ `detect`（页面判红）/ `extract`（页面没给结论）/
`challenge`（被挑战拦住）/ `network` / `render` / `unknown`（error 细分）。`aggregate.py` 写入结果时
已经带上 `blocker_stage` 与 `engine.version`，老结果由 `dataset.py` 按同一口径补齐。

```sh
python3 tools/ai-loop/dataset.py build --detection-root bench/detection \
    --sqlite bench/detection/dataset.sqlite --json bench/detection/dataset.json
python3 tools/ai-loop/dataset.py baseline --date 2027-01-02   # 写 baseline-2027-01-02.json
```

## 周报

```sh
python3 bench/detection/summarize.py --weeks 8 --out weekly.md
```

三张趋势表：CreepJS lie 数（周内最大 / 中位，验收线 < 5，读 `results/`）、反爬通过率
（周 × 站点 × policy，对照 `gates.json`，读 `loop/`）、内存（PSS 稳态中位 / 峰值，缺 PSS 退回 RSS 并标口径）。
外加红项计数表和本周要点。看 `ai-detect/results` 分支的数据时先切过去（或 `git worktree add`）。

## 本地闭环实录：红 → 建 issue → 修 → 全绿（2027-01-02，临时机 e043b9d7c006）

这是仓库里第一轮**真正跑了引擎侧检测**的闭环实录。此前 `ai-detect/results` 分支上 2027-01-01 那轮
因为没设 `FASTINK_BASE_URL`，结果目录里检测站 / V8 全是 skipped，`red-items.json` 为空。
本轮在带引擎的临时机上按 workflow 同样的步骤手工跑了一遍，两台机器（本地 economy 实例 + 仓库脚本）。

**环境**

- 仓库基线：`main` `b6a5434`
- 引擎：Release `obscura-20270102-818c048` 的 `obscura`（`sha256 0f19517e…`）与 `fastink-engine`（`sha256 c8661aa1…`）
- 本地 economy 实例（端口避开 8793 / 9222 / 9333）：

```sh
./fastink-engine --port 18891 --policy economy --engine-executable ./obscura \
  --engine-stealth --spoof identity --workers 1 --idle-seconds 900 \
  --cache-ttl-seconds 0 --targets targets.json --no-prewarm
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:18891/api/health   # 200
```

`FASTINK_BASE_URL=http://127.0.0.1:18891`（本轮用 `--base-url` 直接传，等价于 workflow 的仓库变量）。

### 第 1 轮：红

```sh
date=$(date -u +%F); out="bench/detection/loop/${date}"; mkdir -p "$out/raw"
python3 tools/ai-loop/chrome_fixture.py --out "$out/raw/chrome-stable.json" \
    --compare bench/detection/fixtures/chrome-stable.json
python3 tools/v8_behavior_probe.py --base-url "$FASTINK_BASE_URL" --policy economy \
    --timeout 90 --json "$out/raw/v8-economy.json"
python3 rust/benchmark.py --base-url "$FASTINK_BASE_URL" --policy economy \
    --group detection --profiles 1 --settle-ms 6000 --stability-runs 1 \
    --benchmark-dir /tmp/benchmark-economy --out "$out/raw/benchmark-economy.json"
python3 tools/ai-loop/aggregate.py --dir "$out" --date "$date" --detection-root bench/detection \
    --commit "$(git rev-parse --short HEAD)" --gates bench/detection/gates.json \
    --fixture bench/detection/fixtures/chrome-stable.json
```

输出摘要：

- Chrome fixture：`159.0.8154.112`，`pass`，无漂移
- V8 探针（economy）：**49/50**，`intl.dtf-locale` 期望 `en-US`、实际 `en-CA`（这一轮会话身份语种是 `en-CA`）
- 检测站（economy，1 profile）：`creepjs` **0/1**——snapshot 停在 `FP ID: Computing...`，`lies` 取不到；
  `browserscan` / `sannysoft` / `fingerprintjs` / `amiunique` 各 1/1（fingerprintjs visitor id `8757b6a3…`）
- `aggregate.py`：`red items: 2 (fail 2, warn 0)` → `site:creepjs`、`v8:intl.dtf-locale`
- 本轮原始记录（红）存档在 `bench/detection/loop/2027-01-02/red-run/`

**自动建 issue**：

```sh
GH_TOKEN=… python3 tools/ai-loop/file_issues.py \
  --red bench/detection/loop/2027-01-02/red-run/red-items.json \
  --label auto-detect-regression --repo Zixuiu/fastink
# created #69 [ai-detect] site:creepjs — creepjs 有 seed 没通过
# created #70 [ai-detect] v8:intl.dtf-locale — V8 行为差异 intl / intl.dtf-locale
# issues: created 2, skipped 0
```

### 修

1. **`v8:intl.dtf-locale`**（`tools/v8_behavior_probe.py`）
   - 根因：探针把期望值硬编码成 `en-US`，但会话身份池里有 `en-CA` 等其它英语语种；引擎把
     `navigator.language` 和 `Intl.DateTimeFormat().resolvedOptions().locale` 一起按身份下发，
     探针却只认 `en-US`。
   - 修复：改成「`Intl.DateTimeFormat().resolvedOptions().locale` 必须等于 `navigator.language`」——
     合法身份不再误报，引擎谎报 locale 仍会红。
   - 复跑：`V8 behaviour parity: 50/50 pass, 0 fail`。
2. **`site:creepjs`**（`rust/src/service.rs` + `rust/benchmark.py`）
   - 根因 1：`rust/benchmark.py` 一直把 `settle_ms=6000` 传给 `/render`，但 `render_request` 没读这个参数；
     `Page.goto` 一到 load 就取 aria snapshot，CreepJS 还在 `Computing...`，`lies` 永远是 null。
     现在 `render_request` 把 `settle_ms` 转成 worker 已有的 `wait_ms` action（上限 30s），等页面算完再快照。
   - 根因 2：等页面算完后（`FP ID` 出结果、`0% like headless` / `0% headless` / `0% stealth`），
     `extract_creepjs` 只认 `N lies` 文案或 `lies` 段落，没段落时返回 null。CreepJS 没有 lie 时不渲染该段，
     所以「页面出完指纹但无 lies 段」应记 0 条。
   - 复跑：`creepjs` 1/1（`lies` max 0），`cargo build --release --bin fastink-engine -j4` 重编后重启实例。

### 第 2 轮：全绿

同一组命令再跑一遍（`raw/` 覆盖为本轮输出，`red-run/` 保留第 1 轮）：

- Chrome fixture：`159.0.8154.112`，`pass`
- V8 探针（economy）：**50/50**
- 检测站：`creepjs` 1/1（lies 0）、其余 4 站各 1/1
- `aggregate.py`：`red items: 0 (fail 0, warn 0)`；`bench/detection/loop/2027-01-02/economy.json` 落盘，
  `bench/detection/results/economy/<identity_hash>/` 5 份 seed × site 结果落盘
- `file_issues.py`：`no red items; nothing to file`（红项清零，不新建 issue）

**收尾**：issue #69、#70 已在修复提交后复跑转绿，评论并关闭；`ai-detect/results` 分支上已有 open 的
PR `Zixuiu/fastink#68`（上一轮空检测建的），`tools/ai-loop/open_green_pr.sh` 检测到已有 open PR 会跳过，
本轮不新开、不合并，#68 保持 open。本轮只跑了 V8 探针 + 检测站；反爬站（antibot）、`layout-diff`、
`fingerprint-baseline`、`memory-gate` 仍按文档留给带引擎的机器单独补跑。

## 第 0 天基线（2027-01-02，临时机 e043b9d7c006）

同一天晚些时候在同一个 economy 实例（`http://127.0.0.1:18891`，引擎 commit `b6a5434`，version `0.1.0`）上完整跑了一轮，
作为数据资产的第 0 天基线，原始产物在 `bench/detection/loop/2027-01-02/raw/`，基线与数据集：

- `bench/detection/baseline-2027-01-02.json`
- `bench/detection/dataset.sqlite`（`runs=1`、`site_results=10`、`red_items=0`）
- `bench/detection/dataset.json`（同一份数据的扁平 JSON）

**本轮命令**（全部走真实 `/render`，没有注入任何伪造数据）：

```sh
BASE=http://127.0.0.1:18891; out=bench/detection/loop/2027-01-02
python3 tools/ai-loop/chrome_identity_probe.py --download --out "$out/raw/chrome-stable.json" \
    --compare bench/detection/fixtures/chrome-stable.json || \
  python3 tools/ai-loop/chrome_fixture.py --out "$out/raw/chrome-stable.json" \
    --compare bench/detection/fixtures/chrome-stable.json
python3 tools/ai-loop/chrome_diff.py --out "$out/raw/chrome-diff.json" --markdown "$out/raw/chrome-diff.md"
python3 tools/v8_behavior_probe.py --base-url "$BASE" --policy economy --json "$out/raw/v8-economy.json"
python3 rust/benchmark.py --base-url "$BASE" --policy economy --group detection,antibot \
    --profiles 2 --antibot-runs 3 --settle-ms 6000 --stability-runs 1 \
    --benchmark-dir /tmp/benchmark-economy-capy386 --out "$out/raw/benchmark-economy.json"
python3 tools/ai-loop/aggregate.py --dir "$out" --date 2027-01-02 --detection-root bench/detection \
    --commit b6a5434 --gates bench/detection/gates.json --fixture bench/detection/fixtures/chrome-stable.json
python3 tools/ai-loop/dataset.py baseline --date 2027-01-02
```

**结果摘要**

| 项目 | 结果 |
| --- | --- |
| Chrome Stable fixture | `159.0.8154.112`，无漂移（本地 CFT 下载被 403 拒绝，走版本推算回退；`chromium.googlesource.com` 可访问） |
| Chrome 跟版 diff | `159.0.8154.112 → 161.0.8219.4`（Beta），V8 `15.9 → 16.1`，9 个关键文件 3 个改，5 条改动清单 |
| V8 探针（economy） | **50/50** |
| 检测站（2 seed × 5 站） | 10/10 `pass`，`blocker_stage=none`；CreepJS lies `[0, 0]`，`chromium: false`、`0% like headless / headless / stealth` |
| FingerprintJS | 同 seed 稳定，但 2 个 seed 拿到同一个 visitor id（`distinct=1/2`）——「10 seed 全不同」这条还没达标，已记入 Needs |
| 反爬站（每站 3 次） | Turnstile demo 0/3（全部 `challenge_detected`，低于 60% 门线 → 红项 `site:cloudflare_turnstile`）；DataDome 0/3（全部 `challenge_detected`，低于 50% 门线 → 红项 `site:datadome`）；Kasada 3/3、reCAPTCHA v3 3/3、普通站对照 3/3 |
| `aggregate.py` | 红项 2 条（都是 antibot 通过率门线），写进 `loop/2027-01-02/red-items.json` |
| `dataset.py` | 10 行 `site_results`（2 seed × 5 站），全部 `verdict=pass` / `blocker_stage=none` / `engine_version=0.1.0` |

这轮同时清掉了 `bench/detection/results/economy/1e93…` 的旧红轮残留（05:23 那一轮，red-run 已存档在 `loop/2027-01-02/red-run/`），
保留当天两次通过的 seed（`21a9…`、`6187…`）。反爬两个红项不是本轮要修的代码问题，保留在 `red-items.json` 给 issue 流程消费。
