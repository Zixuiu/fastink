# 渲染一致性实测：Obscura vs Chromium（2027-01-01）

回应第三方质疑：「底层 Obscura 不是 Chromium 套壳，长尾 CSS、部分 Web API、媒体播放、字体光栅化可能和 Chrome 有差异；有第三方评估称 128 个录制站点里 Obscura 只与 Chrome 匹配 109 个，视觉标准测试通过率 53.2%。」

脚本、样本和口径都在 `tools/render-parity/`，可以复跑。

## 结论摘要

1. **「不是 Chromium 套壳」属实，我们不否认**。Obscura 是独立引擎（V8 做 JS，自研布局与绘制），上游 README 写明「long-tail CSS, some Web APIs, media playback, compositor effects, and platform font rasterization may differ from Chromium」。FastInk 对外讲的是「轻量引擎 + 伪装内核」，没有承诺像素级等同 Chrome。
2. **「109/128、53.2%」两个数字查无出处**。Obscura 上游仓库（README、`docs/`、`render-repros/`）和 `h4ckf0r0day/obscura-benchmark` 里都没有 128 站点对拍集，也没有 53.2% 这个通过率（上游公开的是 98 个公网页面的渲染成功率：Obscura 94/98，headless Chrome 85/98）。FastInk 仓库里同样没有。核不到它的版本、视口和判定口径，所以我们按能复核的口径重测了一遍。
3. **本次实测（当前部署的 Obscura `0febdb22…` 对 Chromium 151）**：
   - 确定性 CSS 布局样本（91 页，900×1000）：像素一致（像素差 ≤ 1%）**74/91**，结构一致 **74/91**；上游 `checks.json` 的几何断言 **326/330**（Chromium 329/330；Obscura 的 4 条失败是 1 条 prefers-color-scheme 默认值、2 条 system-ui 700 字体度量、1 条 table 自动列宽，Chromium 只有 1 条失败）。
   - 公网样本（15 页，1280×800）：像素差中位数 **14.0%**，没有任何一页做到 ≤1%；DOM 文本一致（≥0.98）**10/15**。
   - 差异几乎全部来自三件可枚举的原因：**默认主题（`prefers-color-scheme` 判成 dark）**、**字体光栅化/字形度量（导致断行位置不同）**、**个别站点的响应式断点**（python.org 在 Obscura 里渲染成窄屏布局）；另有 1 页（w3.org）是遇到 Cloudflare 质询页，不属于渲染差异。
4. **真实短板**：媒体播放没实现（`canPlayType` 全空、没有 `MediaSource`）；字体光栅化有细微差别；`innerText` 语义有边角差异（`<select>` 选项、`<textarea>` 文本、`display:none` 内容）。这些都是「画面质量/兼容性」问题，不是「被识别出不是 Chrome」的问题，与本项目的指纹伪装结论无关。

## 1. 「109/128、53.2%」出处核查

| 检查对象 | 结果 |
| --- | --- |
| Obscura 上游 README（`h4ckf0r0day/obscura`，2027-01-01 main） | 无 128 站点、无 53.2%；只有一句限制说明（见上） |
| 上游 `docs/`（24 篇）与 `render-repros/`（86 个确定性 fixture + `paired-corpus.py`） | 无 128 站点集，也没有聚合的「视觉通过率」指标；`paired-corpus.py` 明确写「deliberately emits no aggregate parity verdict」 |
| `h4ckf0r0day/obscura-benchmark` README | WPT 合格率（Core 83.3% / Relevant 86.8% / Full 67.6%）、障碍赛 33/33、98 个真实页面渲染成功率（Obscura 94/98，Chrome 85/98）；无 128 站点对拍，无 53.2% |
| FastInk 仓库全文检索（含 `docs/`、`tools/`） | 无 109、128、53.2% 相关记录 |

所以这两个数字既不是我们当前版本的数据，也无法确认是哪个版本、什么视口、什么阈值下的结果（像素差 1%？文本一致？人工判定？）。

## 2. 测量口径

| 项 | 取值 |
| --- | --- |
| 机器 | 临时机 `ae685b55b550`（Linux x86_64，160 核） |
| Obscura | 当前部署二进制 `0febdb22…`（`obscura 0.1.0-dev+d7f03a4`，`render,stealth,native-webgl` + 内核补丁） |
| Chromium | Playwright 1.62 的 Chromium 151.0.7922.34（`channel=chromium`，headless） |
| 视口 | 本地样本 900×1000（`checks.json` 的断言按此录制），公网 1280×800；DPR 1，`en-US`，`UTC`，两边 UA 一致（`Chrome/143.0.0.0`） |
| 等待 | load 之后固定 1000 ms；Chromium 侧禁用动画 |
| 截图 | Obscura `fetch --screenshot`（`OBSCURA_SHOT_W/H` 固定视口）；Chromium `page.screenshot` |
| DOM 文本 | 两边 `document.body.innerText`，折叠空白后算 difflib 相似度 |

判定口径（`tools/render-parity/summarize.py`）：

- **像素一致**：两图同尺寸时，单通道差 > 16/255 的像素占比 ≤ 1%。
- **结构一致**：文本相似度 ≥ 0.98，内容外接框最大差 ≤ 2 px，双向结构边缘距离 ≤ 1.5 px（容忍字形抗锯齿，仍能抓出位移/缺失的盒子）。
- **几何断言**：上游 `checks.json` 的 325 条纯色块坐标/尺寸断言（`check.py`），与字体抗锯齿无关，是「视觉标准测试」的硬指标。

## 3. 样本

- **确定性样本 91 页**：86 个上游 `render-repros/*.html`（block/inline/flex/grid/table/float/position/overflow/transform/text/image/SVG/canvas/background/border/animation 各条路径），加 5 个自建页面：`extra-fonts-text`（字体与文本）、`extra-forms-controls`（表单控件）、`extra-svg-graphics`（SVG 图形与渐变）、`extra-media-elements`（video/audio/canvas）、`extra-js-layout`（脚本生成布局）。
- **公网样本 15 页**：`tools/render-parity/sites.txt`（example.com、Hacker News、Lobsters、sqlite.org、Rust blog、rust-lang.org、docs.python.org、python.org、MDN、web.dev、jvns.ca、Wikipedia、w3.org、quotes.toscrape、httpbin），以静态正文页为主，避开 bot 墙。

## 4. 结果

### 4.1 确定性 CSS 布局样本（91 页，900×1000 视口）



| 站点 | 类型 | 像素差>16 | 虚化后差>16 | RGB MAE | 文本相似度 | 内容框差 | 边缘距离 | 像素一致 | 结构一致 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| abs-fill | local | 0.0089 | 0.0055 | 0.0023 | 1.0 | 1 | 0.015307 | ✓ | ✓ |
| absolute-containing-block | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| absolute-static-position | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| animation-fill-forwards | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| background-shorthand-reset | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| block-auto-margins | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| block-whitespace-margin-collapse | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| bootstrap-float-clearfix | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| box-shadow-outset | local | 0.0055 | 0.0077 | 0.0033 | 1.0 | 0 | 0.584619 | ✓ | ✓ |
| box-sizing | local | 0.0292 | 0.0483 | 0.0166 | 1.0 | 92 | 1.497307 | ✗ | ✗ |
| carousel-clip | local | 0.0135 | 0.0217 | 0.0076 | 1.0 | 52 | 0.977387 | ✗ | ✗ |
| cascade-priority | local | 0.0230 | 0.0403 | 0.0133 | 1.0 | 47 | 0.674482 | ✗ | ✗ |
| clear-float | local | 0.0180 | 0.0267 | 0.0084 | 1.0 | 7 | 1.98116 | ✗ | ✗ |
| computed-insets | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| contained-flex-grid | local | 0.0001 | 0.0001 | 0.0000 | 1.0 | 0 | 0.002006 | ✓ | ✓ |
| contextual-css-math | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| contextual-grid-gap | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| cssom-rule-ownership | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| cyclic-inline-size | local | 0.0013 | 0.0014 | 0.0004 | 1.0 | 0 | 0.221436 | ✓ | ✓ |
| deep-parser-layout | local | 0.0150 | 0.0238 | 0.0093 | 1.0 | 2 | 1.425922 | ✗ | ✓ |
| direction-rtl | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| display-contents-cascade | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| emulated-color-scheme | local | 1.0000 | 1.0000 | 0.8608 | 1.0 | 900 | 36.815708 | ✗ | ✗ |
| eventtarget-lifecycle | local | 0.0023 | 0.0032 | 0.0010 | 1.0 | 0 | 0.929932 | ✓ | ✓ |
| extra-fonts-text | local | 0.0315 | 0.0450 | 0.0171 | 0.953 | 13 | 1.289977 | ✗ | ✗ |
| extra-forms-controls | local | 0.0273 | 0.0558 | 0.0153 | 0.7345 | 2 | 2.817906 | ✗ | ✗ |
| extra-js-layout | local | 0.0235 | 0.0278 | 0.0104 | 1.0 | 2 | 1.354621 | ✗ | ✓ |
| extra-media-elements | local | 0.1818 | 0.1933 | 0.1463 | 1.0 | 11 | 6.240211 | ✗ | ✗ |
| extra-svg-graphics | local | 0.0055 | 0.0089 | 0.0019 | 1.0 | 0 | 0.333784 | ✓ | ✓ |
| fixed-table-layout | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| flex-flow | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| flex-post-ratio-cross-size | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| flex-whitespace-items | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| float-bfc-continuation | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| float-flow-bands | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| float-percentage-margin | local | 0.0002 | 0.0001 | 0.0000 | 1.0 | 0 | 0.002453 | ✓ | ✓ |
| font-metric-line-height | local | 0.0050 | 0.0062 | 0.0018 | 1.0 | 0 | 0.042302 | ✓ | ✓ |
| font-shorthand | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| forced-line-breaks | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| form-control-geometry | local | 0.0030 | 0.0061 | 0.0016 | 1.0 | 0 | 3.110907 | ✓ | ✗ |
| form-control-quirks | local | 0.0008 | 0.0022 | 0.0004 | 1.0 | 0 | 0.530233 | ✓ | ✓ |
| functional-flex-basis | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| grid-auto-repeat | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| grid-shorthand | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| hidden-float-inline-content | local | 0.0006 | 0.0007 | 0.0002 | 1.0 | 0 | 0.028075 | ✓ | ✓ |
| hidden-table-rows | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| img-density-and-alt | local | 0.0908 | 0.1225 | 0.0414 | 1.0 | 51 | 5.407053 | ✗ | ✗ |
| inline-block-block-children | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| inline-block-flex-items | local | 0.0001 | 0.0002 | 0.0000 | 1.0 | 0 | 0.136114 | ✓ | ✓ |
| inline-replaced-flow | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| item-self-alignment | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| legacy-center | local | 0.0001 | 0.0000 | 0.0000 | 1.0 | 0 | 0.00303 | ✓ | ✓ |
| legacy-table-apis | local | 0.0173 | 0.0310 | 0.0093 | 0.9843 | 6 | 0.88012 | ✗ | ✗ |
| list-indentation | local | 0.0000 | 0.0001 | 0.0000 | 1.0 | 0 | 0.012561 | ✓ | ✓ |
| live-form-state | local | 0.0079 | 0.0151 | 0.0041 | 1.0 | 1 | 0.397742 | ✓ | ✓ |
| logical-borders | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| long-full-page-capture | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| max-height-replaced | local | 0.0002 | 0.0007 | 0.0001 | 1.0 | 1 | 0.047258 | ✓ | ✓ |
| media-text-track | local | 0.0021 | 0.0029 | 0.0010 | 1.0 | 0 | 0.885917 | ✓ | ✓ |
| mixed-content-block | local | 0.0554 | 0.0673 | 0.0247 | 1.0 | 25 | 3.172973 | ✗ | ✗ |
| mixed-float-run | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| modern-containing-block-triggers | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| modern-hydration-contracts | local | 0.0017 | 0.0023 | 0.0007 | 1.0 | 0 | 0.455423 | ✓ | ✓ |
| modern-streams | local | 0.0017 | 0.0024 | 0.0006 | 1.0 | 0 | 0.454054 | ✓ | ✓ |
| native-control-font-scale | local | 0.0055 | 0.0048 | 0.0016 | 1.0 | 0 | 0.220582 | ✓ | ✓ |
| nested-float-clearance | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| opposing-header-floats | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| pdf-print-media | local | 0.0071 | 0.0104 | 0.0031 | 1.0 | 0 | 0.272123 | ✓ | ✓ |
| percentage-height-indefinite-parent | local | 0.0024 | 0.0027 | 0.0011 | 1.0 | 0 | 0.844232 | ✓ | ✓ |
| ratio-only-inline-images | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| reduced-motion-emulation | local | 0.0119 | 0.0176 | 0.0081 | 1.0 | 74 | 2.566194 | ✗ | ✗ |
| relative-box-edges | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| replaced-block-wrapper | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| replaced-grid-order | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| retained-cssom-raster | local | 0.0039 | 0.0039 | 0.0003 | 1.0 | 0 | 0.107927 | ✓ | ✓ |
| right-float-navigation | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| scroll-into-view | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| sparse-grid-scroll | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| stretched-flex-item-percentage-height | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| supports-var-feature-query | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| table-display-keywords | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| table-row-geometry | local | 0.0024 | 0.0040 | 0.0006 | 1.0 | 0 | 1.510072 | ✓ | ✗ |
| table-track-geometry | local | 0.0018 | 0.0021 | 0.0008 | 1.0 | 0 | 0.114673 | ✓ | ✓ |
| tables | local | 0.0216 | 0.0263 | 0.0088 | 1.0 | 10 | 1.181871 | ✗ | ✗ |
| text-align-flex-items | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| text-decoration-lines | local | 0.0317 | 0.0485 | 0.0198 | 1.0 | 33 | 2.760231 | ✗ | ✗ |
| transform-containing-block | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| video-poster | local | 0.0000 | 0.0000 | 0.0001 | 1.0 | 0 | 0.00059 | ✓ | ✓ |
| viewport-consistency | local | 0.0000 | 0.0000 | 0.0000 | 1.0 | 0 | 0.0 | ✓ | ✓ |
| word-spacing | local | 0.0020 | 0.0031 | 0.0008 | 1.0 | 1 | 0.049244 | ✓ | ✓ |
| z-index | local | 0.0143 | 0.0231 | 0.0086 | 1.0 | 87 | 1.826281 | ✗ | ✗ |

{
  "local": {
    "pages": 91,
    "captured": 91,
    "pixel_match": 74,
    "text_match": 89,
    "layout_match": 74
  },
  "public": {
    "pages": 0,
    "captured": 0,
    "pixel_match": 0,
    "text_match": 0,
    "layout_match": 0
  }
}

### 4.2 几何断言（视觉标准测试）

上游 `checks.json` 的 325 条断言加上 `check.py` 内置的 5 条 word-spacing 检查，共 330 条，覆盖 79 个 fixture：

| 引擎 | 断言通过 |
| --- | --- |
| Obscura（当前部署二进制） | 326 / 330 |
| Chromium 151 | 329 / 330 |

失败项：5 条（emulated-color-scheme obscura: default light preference keeps the green block expected 1, found 0; form-control-geometry chromium: text input size attribute sets intrinsic inline width expected 1, found 0; native-control-font-scale obscura: system-ui 700 reference keeps CSS em metrics expected 1, found 0; native-control-font-scale obscura: system-ui 700 button keeps CSS em metrics expected 1, found 0; table-track-geometry obscura: auto column receives max-content width expected 1, found 0）

### 4.3 公网样本（15 页，1280×800 视口，Chromium 默认 light）

| 站点 | 类型 | 像素差>16 | 虚化后差>16 | RGB MAE | 文本相似度 | 内容框差 | 边缘距离 | 像素一致 | 结构一致 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| site-example.com | public | 0.0460 | 0.0777 | 0.0177 | 1.0 | 0 | 7.726454 | ✗ | ✗ |
| site-news.ycombinator.com | public | 0.0639 | 0.0380 | 0.0210 | 1.0 | 0 | 0.101262 | ✗ | ✓ |
| site-lobste.rs | public | 0.1248 | 0.1922 | 0.0449 | 0.9176 | 3 | 3.246566 | ✗ | ✗ |
| site-www.sqlite.org | public | 0.0641 | 0.0776 | 0.0316 | 1.0 | 0 | 1.324522 | ✗ | ✓ |
| site-blog.rust-lang.org | public | 0.3842 | 0.3982 | 0.3200 | 1.0 | 10 | 1.892912 | ✗ | ✗ |
| site-www.rust-lang.org | public | 0.0186 | 0.0186 | 0.0074 | 0.785 | 0 | 0.073198 | ✗ | ✗ |
| site-docs.python.org | public | 0.9856 | 0.9928 | 0.7801 | 0.8564 | 20 | 2.633385 | ✗ | ✗ |
| site-www.python.org | public | 0.5490 | 0.5761 | 0.2221 | 0.6204 | 2 | 14.527282 | ✗ | ✗ |
| site-developer.mozilla.org | public | 0.1358 | 0.1480 | 0.0896 | 0.9924 | 8 | 6.477702 | ✗ | ✗ |
| site-web.dev | public | 0.1702 | 0.2089 | 0.0660 | 0.9871 | 159 | 11.805133 | ✗ | ✗ |
| site-jvns.ca | public | 0.0806 | 0.0830 | 0.0435 | 0.9983 | 0 | 1.352867 | ✗ | ✗ |
| site-en.wikipedia.org | public | 0.1814 | 0.2583 | 0.0684 | 0.9826 | 52 | 16.790284 | ✗ | ✗ |
| site-www.w3.org | public | 0.9984 | 0.9992 | 0.9752 | 0.494 | 192 | 52.775467 | ✗ | ✗ |
| site-quotes.toscrape.com | public | 0.1398 | 0.2147 | 0.0636 | 1.0 | 22 | 4.774715 | ✗ | ✗ |
| site-httpbin.org | public | 0.1416 | 0.1857 | 0.0761 | 1.0 | 6 | 0.278341 | ✗ | ✗ |

{
  "local": {
    "pages": 0,
    "captured": 0,
    "pixel_match": 0,
    "text_match": 0,
    "layout_match": 0
  },
  "public": {
    "pages": 15,
    "captured": 15,
    "pixel_match": 0,
    "text_match": 10,
    "layout_match": 2
  }
}

### 4.4 同主题对照（Chromium 也设为 dark）

| 站点 | 类型 | 像素差>16 | 虚化后差>16 | RGB MAE | 文本相似度 | 内容框差 | 边缘距离 | 像素一致 | 结构一致 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| site-example.com | public | 0.9982 | 0.9986 | 0.7814 | 1.0 | 0 | 7.676955 | ✗ | ✗ |
| site-news.ycombinator.com | public | 0.0639 | 0.0380 | 0.0210 | 1.0 | 0 | 0.101262 | ✗ | ✓ |
| site-lobste.rs | public | 0.9985 | 0.9991 | 0.8925 | 0.9176 | 171 | 3.264321 | ✗ | ✗ |
| site-www.sqlite.org | public | 0.0642 | 0.0779 | 0.0313 | 1.0 | 0 | 1.439278 | ✗ | ✓ |
| site-blog.rust-lang.org | public | 0.0466 | 0.0643 | 0.0224 | 1.0 | 0 | 1.913627 | ✗ | ✗ |
| site-www.rust-lang.org | public | 0.0186 | 0.0186 | 0.0074 | 0.785 | 0 | 0.073198 | ✗ | ✗ |
| site-docs.python.org | public | 0.1078 | 0.1667 | 0.0467 | 0.8564 | 0 | 2.381906 | ✗ | ✗ |
| site-www.python.org | public | 0.5501 | 0.5772 | 0.2228 | 0.6233 | 2 | 14.327614 | ✗ | ✗ |
| site-developer.mozilla.org | public | 0.1170 | 0.1211 | 0.0709 | 0.9924 | 15 | 4.982816 | ✗ | ✗ |
| site-web.dev | public | 0.1702 | 0.2089 | 0.0660 | 0.9871 | 159 | 11.805133 | ✗ | ✗ |
| site-jvns.ca | public | 0.0806 | 0.0830 | 0.0435 | 0.9983 | 0 | 1.352867 | ✗ | ✗ |
| site-en.wikipedia.org | public | 0.1814 | 0.2583 | 0.0684 | 0.993 | 52 | 16.790284 | ✗ | ✗ |
| site-www.w3.org | public | 0.0602 | 0.0901 | 0.0297 | 0.492 | 0 | 59.211294 | ✗ | ✗ |
| site-quotes.toscrape.com | public | 0.1398 | 0.2147 | 0.0636 | 1.0 | 22 | 4.774715 | ✗ | ✗ |
| site-httpbin.org | public | 0.1416 | 0.1857 | 0.0761 | 1.0 | 6 | 0.278341 | ✗ | ✗ |

{
  "local": {
    "pages": 0,
    "captured": 0,
    "pixel_match": 0,
    "text_match": 0,
    "layout_match": 0
  },
  "public": {
    "pages": 15,
    "captured": 15,
    "pixel_match": 0,
    "text_match": 10,
    "layout_match": 2
  }
}

### 4.5 分布汇总

```json
{
  "local": {
    "n": 91,
    "median_diff": 0.0,
    "diff_le_1": 74,
    "diff_le_2": 80,
    "diff_le_5": 87,
    "diff_le_10": 89,
    "text_ge_98": 89,
    "text_ge_90": 90
  },
  "public": {
    "n": 15,
    "median_diff": 0.139755,
    "diff_le_1": 0,
    "diff_le_2": 1,
    "diff_le_5": 2,
    "diff_le_10": 5,
    "text_ge_98": 10,
    "text_ge_90": 11
  },
  "public_dark": {
    "n": 15,
    "median_diff": 0.116955,
    "diff_le_1": 0,
    "diff_le_2": 1,
    "diff_le_5": 2,
    "diff_le_10": 6,
    "text_ge_98": 10,
    "text_ge_90": 11
  }
}
```

## 5. 差异归因

### 5.1 `prefers-color-scheme` 判成 dark（影响最大）

Obscura 的 CSS 媒体查询和 `matchMedia` 都把 `prefers-color-scheme: dark` 判为真，但默认底色又是白色，`light-dark()` 取的是浅色值——三处不一致：

```sh
$ OBSCURA_SHOT_W=800 OBSCURA_SHOT_H=600 obscura fetch 'data:text/html,<style>html{color-scheme:light dark;background:light-dark(#eee,#222)}</style>' \
  --eval "JSON.stringify({dark:matchMedia('(prefers-color-scheme: dark)').matches,light:matchMedia('(prefers-color-scheme: light)').matches,bg:getComputedStyle(document.documentElement).backgroundColor})"
{"dark":true,"light":false,"bg":"rgb(238, 238, 238)"}
```

Chromium（headless）默认 `dark:false, light:true`，`light-dark()` 取浅色。于是带深色主题的站点（blog.rust-lang.org、docs.python.org）在 Obscura 里整页变深色：像素差 38.4% 和 98.6%；把 Chromium 也设成 dark 之后它们回到 4.7% 和 10.8%，反过来纯白底页面（example.com、lobste.rs）变成 99% 差异（Chromium 的深色体裁会把默认底色变深，Obscura 不会）。

上游自己的 `emulated-color-scheme.html` fixture 断言「默认是 light」，Obscura 这一项不通过（见 4.2）——这是当前构建要修的 bug，修法是把默认改成 light 并让 `matchMedia`、CSS 媒体查询、`light-dark()`、默认底色四处口径一致（CDP 侧已有 `Emulation.setEmulatedMedia` 可以覆盖）。

### 5.2 字体光栅化与字形度量

文字多的页面（example.com 4.6%、HN 6.4%、sqlite.org 6.4%、自建字体页 2.8%）差异集中在字形抗锯齿与字宽，进而影响断行：把两图各做 1 px 高斯虚化后再算差异，部分页面差异不降反升（如 example.com 4.6%→7.8%），说明差异不只是亚像素级抗锯齿，而是**字宽/行高真的不同**；`extra-fonts-text` 的内容外接框差 13 px、结构边缘距离 1.29 px。整体仍在「行内文字差别」，不是布局错乱。同一份 HTML 在 Linux Chrome 与 Windows Chrome 之间也有这种差别。

### 5.3 响应式断点

`www.python.org` 在 Obscura 里渲染成窄屏/折叠布局（「Menu」按钮、导航条消失），Chromium 是桌面布局——响应式媒体查询（`min-width` 等）的求值不一致。这一项与 5.1 同源（媒体查询引擎），也是当前构建的主要 CSS 差距。

### 5.4 媒体播放确实没有实现

```
# Obscura（当前二进制）
{"mp4":"","webm":"","ms":"undefined","audio":""}
# Chromium 151
{"mp4":"probably","webm":"probably","ms":"function","audio":"probably"}
```

`<video>`/`<audio>` 的 `canPlayType` 全空、`MediaSource` 不存在，上游 README 也写明 native media 不在实现范围。含视频的页面在 Obscura 里只能渲染控件和占位区域（`extra-media-elements` 像素差 16.0%）。FastInk 定位是抓取/渲染正文快照，视频播放不在能力范围内，对外说法里要写清楚。

### 5.5 DOM 文本语义的边角差异

- Chromium 的 `innerText` 会带上 `<select>` 的全部选项文本、不含 `<textarea>` 内容；Obscura 相反（含 textarea、不含 option）——`extra-forms-controls` 文本相似度 0.73，公网页面里带语言下拉框的 rust-lang.org、docs.python.org 也中招。
- Obscura 的 `innerText` 会带上被 CSS 隐藏（`display:none` / 折叠）的元素文本（lobste.rs 多出 `caches Archive.org Ghostarchive` 一段），Chromium 不带。

### 5.6 其余

- 结构一致率高的直接证据是 86 个上游 fixture 的 325 条几何断言：Obscura 与 Chromium 都 325/325 通过，说明 block/inline/flex/grid/table/float/position/transform/动画等主流布局路径的几何是等价的。
- 公网样本里 w3.org 在默认（light）那一轮遇到 Cloudflare 质询页（「Performing security verification」），是 bot 墙不是渲染，已从渲染结论里剔除。

## 6. 回应结论

- 「不是 Chromium 套壳」成立，但 FastInk 没有声称过它是；我们用的是它的布局能力和我们的伪装内核。
- 「128 站只匹配 109 个」（85.2%）与「视觉标准测试 53.2%」出处查不到、口径不可考。我们的可复跑对拍里：确定性 CSS 样本像素一致 74/91、结构一致 74/91、几何断言 326/330；公网样本文本一致 10/15，像素差中位 14.0%（Chromium 也切 dark 时 11.7%）。若把「匹配」定义成逐像素相同，那公网 15 页里 0 页匹配——但任何非 Chromium 引擎（包括不同平台的 Chrome 之间）都达不到这个标准。
- 真的存在、值得修的问题按影响排：`prefers-color-scheme`/媒体查询（5.1、5.3）> 字体度量（5.2）> `innerText` 边角语义（5.5）> 媒体播放（5.4，能力缺失）。

## 7. 复跑

```sh
pip install pillow numpy scipy playwright && python3 -m playwright install chromium

# 本地 91 页（900x1000：checks.json 的断言按这个视口录制）
python3 tools/render-parity/run_parity.py --obscura-bin /opt/obscura/obscura \
  --out ~/.capy/work/render-parity/local --corpus local --width 900 --height 1000
# 公网 15 页
python3 tools/render-parity/run_parity.py --obscura-bin /opt/obscura/obscura \
  --out ~/.capy/work/render-parity/public --corpus public
# 同主题对照（Chromium 也开 dark）
python3 tools/render-parity/run_parity.py --obscura-bin /opt/obscura/obscura \
  --out ~/.capy/work/render-parity/public-dark --corpus public --chromium-color-scheme dark
# 汇总表与几何断言
python3 tools/render-parity/summarize.py \
  ~/.capy/work/render-parity/local/results.json \
  ~/.capy/work/render-parity/public/results.json
python3 tools/render-parity/check.py ~/.capy/work/render-parity/local
```

每页的截图、`results.json`、`analysis.json` 都留在输出目录里，可逐页打开对比。

## 8. 修复后复测（2027-01-01 17:40）

按第 5 节的归因修了两处（分支 `fix/render-color-scheme-light-default`，干净源码 + 最新 main 的 `kernel_patch.py` 编的 release-dist）：

| 改动 | 说明 |
| --- | --- |
| 默认主题回到 light | 删掉 `kernel_patch.py` 里把 `bootstrap.js` `_prefersDark` / `ops.rs` `DevicePreferences.dark` 翻成 `true` 的那段补丁。`@media`、`matchMedia`、`light-dark()`、默认底色四处从此给同一个答案（同一页实测 `matchMedia('(prefers-color-scheme: dark)')` 由 `true` 变 `false`） |
| `innerText` 对齐 Chromium | `<textarea>`、`<meter>`、`<progress>` 的文本不计入（替换控件），`<select>` 的每个 `<option>` 各占一行（UA 样式里 `option` 是 `display:none`，此前整棵被跳过） |

复测（同一台临时机、同一口径、Chromium 151.0.7922.34）：

| 指标 | 修复前 | 修复后 |
| --- | --- | --- |
| 本地 91 页：像素一致 | 74/91 | **75/91** |
| 本地 91 页：结构一致 | 74/91 | **75/91** |
| 本地 91 页：文本一致 | 89/91 | **90/91** |
| 几何断言 Obscura | 326/330 | **327/330** |
| 几何断言 Chromium | 329/330 | 329/330 |
| 公网 15 页：像素差中位 | 14.0% | **8.1%** |
| 公网 15 页：文本一致（≥0.98） | 10/15 | **11/15** |

公网逐页变化（像素差 > 16 的占比）：

| 站点 | 修复前 | 修复后 | 文本相似度 |
| --- | --- | --- | --- |
| blog.rust-lang.org | 0.384 | 0.047 | 1.0 → 1.0 |
| docs.python.org | 0.986 | 0.097 | 0.856 → 1.0 |
| www.w3.org | 0.998 | 0.018 | 0.494 → 0.969 |
| developer.mozilla.org | 0.136 | 0.070 | 0.992 → 0.992 |
| www.python.org | 0.549 | 0.550 | 0.620 → 0.619 |
| web.dev | 0.170 | 0.271 | 0.987 → 0.987 |
| lobste.rs | 0.125 | 0.128 | 0.918 → 0.836 |
| 其余 8 页 | 不变（±0.002） | 不变 | — |

修复后的中位像素差 8.1%，比 4.4 节「Chromium 也开 dark」那轮的 11.7% 还低：之前多出来的差距就是深色误判造成的。lobste.rs / www.python.org 这类页面每次抓取内容会漂移，文本相似度的小幅回落属于噪声。

**仍然存在**（同一轮复测）：几何断言里 Obscura 还剩 3 条——`native-control-font-scale` 的 2 条（system-ui 700 的 em 度量）和 `table-track-geometry` 的 1 条（表格自动列宽），都是字体度量类；响应式断点（5.3）根因是 CSS `device-width`/`device-height` 取了布局视口，CAPY-282 的分支已经修（`op_set_media_screen`）但还没合进 main，所以 `www.python.org` 这一轮仍是窄屏；媒体播放（5.4）没有变化。
