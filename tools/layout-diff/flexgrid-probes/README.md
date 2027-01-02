# flex / grid 隔离探针页

`tools/layout_diff.py` 的 34 站 golden 只给出「页面里哪些元素超 2px」，
这几页是 2027-01-02 round-6（CAPY-441）用来隔离 flex/grid 算法的：

| 文件 | 覆盖 |
| --- | --- |
| `01-gap-percent.html` | flex 行/列、grid 的 px / % gap，容器带 padding+border |
| `02-flex-grid-edges.html` | align-items:baseline、margin:auto、minmax、aspect-ratio、overflow 收缩等 |
| `03-inline-flex-wrap.html` | inline-flex 原子在块流里折行、居中 |
| `04-mixed-cases.html` | wrap-reverse、align-content、order、百分比 flex-basis、grid-auto-flow/auto-rows |

用法（Chromium 156 当参照，Obscura 当被测）：

```sh
python3 tools/layout_diff.py --obscura-bin /root/obscura/target/release-dist/obscura \
  --chromium-bin /usr/bin/chromium \
  tools/layout-diff/flexgrid-probes/01-gap-percent.html tools/layout-diff/flexgrid-probes/02-flex-grid-edges.html \
  tools/layout-diff/flexgrid-probes/03-inline-flex-wrap.html tools/layout-diff/flexgrid-probes/04-mixed-cases.html \
  --out /tmp/layout-fg-probes
```

本轮实测（逐页 2px 内元素 / 总元素）：01 从 59/60 → 60/60；02 36/38 → 37/38；
03 20/21 → 20/21；04 45/45 → 45/45。见 `rust/docs/layout-parity-harness.md` 的「flex/grid 专项轮」。
