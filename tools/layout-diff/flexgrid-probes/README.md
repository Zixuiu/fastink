# flex / grid 隔离探针页

`tools/layout_diff.py` 的 34 站 golden 只给出「页面里哪些元素超 2px」，
这几页是 2027-01-02 round-6（CAPY-441）用来隔离 flex/grid 算法的：

| 文件 | 覆盖 |
| --- | --- |
| `01-gap-percent.html` | flex 行/列、grid 的 px / % gap，容器带 padding+border |
| `02-flex-grid-edges.html` | align-items:baseline、margin:auto、minmax、aspect-ratio、overflow 收缩等 |
| `03-inline-flex-wrap.html` | inline-flex 原子在块流里折行、居中 |
| `04-mixed-cases.html` | wrap-reverse、align-content、order、百分比 flex-basis、grid-auto-flow/auto-rows |
| `05-grid-rowgap-percent.html` | grid 自动高度下的百分比 row-gap（auto rows / 显式 rows / min-content / 定高 / flex column / 嵌套） |
| `06-flex-baseline.html` | flex `align-items: baseline`（不同字号、padding/border、折行、嵌套块、空盒、居中） |

用法（Chromium 156 当参照，Obscura 当被测）：

```sh
python3 tools/layout_diff.py --obscura-bin /root/obscura/target/release-dist/obscura \
  --chromium-bin /usr/bin/chromium \
  tools/layout-diff/flexgrid-probes/01-gap-percent.html tools/layout-diff/flexgrid-probes/02-flex-grid-edges.html \
  tools/layout-diff/flexgrid-probes/03-inline-flex-wrap.html tools/layout-diff/flexgrid-probes/04-mixed-cases.html \
  tools/layout-diff/flexgrid-probes/05-grid-rowgap-percent.html tools/layout-diff/flexgrid-probes/06-flex-baseline.html \
  --out /tmp/layout-fg-probes
```

本轮实测（逐页 2px 内元素 / 总元素）：01 从 59/60 → 60/60；02 36/38 → 37/38；
03 20/21 → 20/21；04 45/45 → 45/45。见 `rust/docs/layout-parity-harness.md` 的「flex/grid 专项轮」。

2027-01-02 第 7 轮（CAPY-461，同一台临时机 e8b8efc63863，Chromium 156 + DejaVu）：

| 探针页 | round-6（写前） | round-7（写后） |
| --- | ---: | ---: |
| `01-gap-percent.html` | 60 / 60 | 61 / 61 |
| `02-flex-grid-edges.html` | 37 / 38 | **39 / 39** |
| `03-inline-flex-wrap.html` | 20 / 21 | 21 / 22 |
| `04-mixed-cases.html` | 45 / 45 | 46 / 46 |
| `05-grid-rowgap-percent.html` | 23 / 39 | **39 / 39** |
| `06-flex-baseline.html` | 5 / 25 | **23 / 25** |

06 页剩下 2 项是 `scrollHeight`（大字号文本行盒比 Chromium 多 5–8px），与 baseline 对齐位置无关。
