# bench/layout-results — layout golden 结果

`tools/layout_diff.py` 在真 Chromium 与 Obscura 引擎上跑同一批 URL，逐元素比几何与
computed style（阈值 >2px）后的结果。

| 文件 | 说明 |
| --- | --- |
| `golden-<日期>.json` | 全量结果：`config` / `pages` / `top` / `summary` |
| `golden-<日期>.md` | 同一份结果的人读报告（`tools/layout_diff.py` 直接产出） |
| `golden-2027-01-02.json` / `.md` | round-3 基线：元素通过率 17.7%（2445/13847，Chromium 156，临时机 f6b864） |
| `golden-2027-01-02-r5.json` / `.md` | round-4/5 之后：元素通过率 44.3%（5570/12584，Chromium 161 + DejaVu，临时机 e09483） |
| `golden-2027-01-02-r6-fonts.json` / `.md` | 字体回退链对齐后（装 DejaVu+Liberation）：39.4%（5307/13455，28 计分页） |
| `golden-2027-01-02-r6-nodejavu.json` / `.md` | 同二进制、fontconfig 只留 Liberation（不装 DejaVu）：38.4%（5807/15138，30 计分页） |

口径：

- 页面三态：`PASS`（全部元素在 2px 内且 DOM 一致）、`FAIL`（DOM 一致但超阈值）、
  `STRUCT`（两边 DOM 结构不同，逐元素不可比，**不计入通过率**）。
- 通过率按元素计：`summary.elements_within / summary.elements_compared`，只统计非 STRUCT、
  非 ERROR 的页面。
- 两边发同一个 UA（`config.user_agent`），Chromium 去掉 Playwright 默认的
  `--hide-scrollbars`，视口 1280x800、DPR 1、`en-US`、UTC。

复跑：

```sh
python3 tools/layout_diff.py --obscura-bin /root/obscura/target/release-dist/obscura \
  --chromium-bin /usr/bin/chromium \
  --urls-file tools/layout-diff/real-sites.txt \
  --wait-ms 800 --timeout-ms 40000 --out /tmp/layout-golden
cp /tmp/layout-golden/layout-diff.json bench/layout-results/golden-<日期>.json
cp /tmp/layout-golden/layout-diff.md bench/layout-results/golden-<日期>.md
```
