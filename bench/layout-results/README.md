# bench/layout-results — layout golden 结果

`tools/layout_diff.py` 在真 Chromium 与 Obscura 引擎上跑同一批 URL，逐元素比几何与
computed style（阈值 >2px）后的结果。

| 文件 | 说明 |
| --- | --- |
| `golden-<日期>.json` | 全量结果：`config` / `pages` / `top` / `summary` |
| `golden-<日期>.md` | 同一份结果的人读报告（`tools/layout_diff.py` 直接产出） |
| `golden-2027-01-02.json` / `.md` | round-3 基线：元素通过率 17.7%（2445/13847，Chromium 156，临时机 f6b864） |
| `golden-2027-01-02-r5.json` / `.md` | round-4/5 之后：元素通过率 44.3%（5570/12584，Chromium 161 + DejaVu，临时机 e09483） |
| `golden-2027-01-02-expanded.json` / `.md` | 扩容到 94 站的完整结果：元素通过率 33.2%（14427/43423，50 个计分站；另 29 STRUCT、15 ERROR） |
| `layout-report-2027-01-02.md` | 扩容版基准报告：逐站表、题材通过率、七类布局特征差距统计 |
| `layout-baseline.json` | 门槛基线：总通过率 + 50 个计分站的逐站通过率 |
| `golden-2027-01-02-r6-fonts.json` / `.md` | 字体回退链对齐后（34 站，装 DejaVu+Liberation）：39.4%（5307/13455，28 计分页） |
| `golden-2027-01-02-r6-nodejavu.json` / `.md` | 同二进制、fontconfig 只留 Liberation（34 站，不装 DejaVu）：38.4%（5807/15138，30 计分页） |
| `golden-2027-01-02-fg-base.json` / `.md` | flex/grid 专项修前基线：元素通过率 44.2%（6692/15133，Chromium 156 + DejaVu，临时机 e8b8ef；带 flex/grid 分桶统计） |
| `golden-2027-01-02-fg-r6.json` / `.md` | flex/grid 专项 round-6（百分比 gap 基准）之后：44.9%（6130/13650，同机同口径；共同 28 计分页 44.9% → 44.9%） |

口径：

- 页面三态：`PASS`（全部元素在 2px 内且 DOM 一致）、`FAIL`（DOM 一致但超阈值）、
  `STRUCT`（两边 DOM 结构不同，逐元素不可比，**不计入通过率**）。
- 通过率按元素计：`summary.elements_within / summary.elements_compared`，只统计非 STRUCT、
  非 ERROR 的页面。
- 两边发同一个 UA（`config.user_agent`），Chromium 去掉 Playwright 默认的
  `--hide-scrollbars`，视口 1280x800、DPR 1、`en-US`、UTC。

站点集与分类：

- 站点列表：`tools/layout-diff/real-sites.txt`（新闻 / 文档 / 表格 / 表单 / 电商 / SPA / SVG / 中文站 / 文字排版）。
- 站点题材标签：`tools/layout-diff/site-categories.json`（报告里的 Genre pass rate）。
- 元素布局特征分类由 `tools/layout_diff.py` 逐元素计算：`table`、`flex`、`grid`、`float`、
  `font`、`svg`、`text-flow`；报告的 Category gap summary 给出各类的元素数、2px 内通过率与
  失败占比。

门槛（防回退）：

- 基线：`bench/layout-results/layout-baseline.json`（当前发布基准的元素通过率与逐站通过率）。
- 判定：`rust/src/bin/layout_gate.rs` 编译成 `layout_gate`，当前结果对比基线，
  **元素通过率回退超过 1 个百分点**（`--max-drop-pp 1.0`）或**任一基线站回退超过 5 个百分点**
  （`--max-page-drop-pp 5.0`）或基线站丢失/变 ERROR/STRUCT 时退出码为 1 并打印失败明细。

一键复跑 + 过门槛（编译会走 `/tmp/cargo-build.lock`，页面单并发）：

```sh
scripts/layout-golden.sh --out /tmp/layout-golden
# 只对已有结果过门槛
scripts/layout-golden.sh --gate-only /tmp/layout-golden/layout-diff.json
# 刷新基线（确认变动是有意为之之后）
scripts/layout-golden.sh --gate-only /tmp/layout-golden/layout-diff.json --update-baseline
```

手工拆开跑：

```sh
python3 tools/layout_diff.py --obscura-bin /root/obscura/target/release-dist/obscura \
  --chromium-bin /usr/bin/chromium \
  --urls-file tools/layout-diff/real-sites.txt \
  --site-categories tools/layout-diff/site-categories.json \
  --wait-ms 800 --timeout-ms 40000 --out /tmp/layout-golden
cp /tmp/layout-golden/layout-diff.json bench/layout-results/golden-<日期>.json
cp /tmp/layout-golden/layout-diff.md bench/layout-results/golden-<日期>.md
```
