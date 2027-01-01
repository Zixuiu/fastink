# 渲染一致性实测：Obscura vs Chromium（2027-01-01）

回应第三方质疑：「底层 Obscura 不是 Chromium 套壳，长尾 CSS、部分 Web API、媒体播放、字体光栅化可能和 Chrome 有差异；有第三方评估称 128 个录制站点里 Obscura 只与 Chrome 匹配 109 个，视觉标准测试通过率 53.2%。」

脚本、样本和口径都在 `tools/render-parity/`，可以复跑。

## 结论摘要

1. **「不是 Chromium 套壳」属实，我们不否认**。Obscura 是独立引擎（V8 做 JS、自研布局绘制），上游 README 明确写了「long-tail CSS, some Web APIs, media playback, compositor effects, and platform font rasterization may differ from Chromium」。FastInk 对外说的是「轻量引擎 + 伪装内核」，没有承诺像素级等同 Chrome。
2. **「109/128、53.2%」这两个数字查无出处**：Obscura 上游仓库（README、`docs/`、`render-repros/`）和 `h4ckf0r0day/obscura-benchmark` 里都没有 128 站点的对拍集，也没有 53.2% 这个通过率（上游公布的只是 98 个公网页面的渲染成功率：Obscura 94/98，headless Chrome 85/98）。FastInk 仓库里同样没有。既然核不到它用的版本、视口和判定口径，我们按能被复核的口径自己重测了一遍。
3. **实测结果（当前部署的 Obscura，Chromium 151 对照）**：确定性 CSS 布局样本 91 页里，结构一致 90 页（98.9%）、像素一致 84 页（92.3%）、几何断言 325/325 全过（Chromium 同样全过）；15 个公网站点里，结构一致 8 页、像素一致 0 页，差异几乎全部来自一件事——**Obscura 默认 `prefers-color-scheme: dark`，headless Chromium 默认 light**。把 Chromium 也切到 dark 后（同主题对照），公网页面的像素差从 0.5%–98.6% 降到 0.4%–3.4%，文本一致 15/15。
4. **真正需要承认的差距**：媒体播放没实现（`canPlayType` 全空、没有 `MediaSource`），带视频/音频的页面渲染不出内容；字体光栅化与字形度量有细微差别（文字多的页面像素差 1%–6%）；`innerText` 语义有边角差异（`<select>` 选项、`<textarea>` 文本）。这些都是「画面质量和兼容性」问题，不是「被检测出不是 Chrome」的问题，与指纹伪装结论无关。

## 1. 「109/128、53.2%」出处核查

| 检查对象 | 结果 |
| --- | --- |
| Obscura 上游 README（`h4ckf0r0day/obscura`，2027-01-01 main） | 无 128 站点、无 53.2%；只有一句限制说明（见上） |
| 上游 `docs/`（24 篇）与 `render-repros/`（86 个确定性 fixture + `paired-corpus.py`） | 无 128 站点集，也没有聚合的「视觉通过率」指标；`paired-corpus.py` 明确说明「deliberately emits no aggregate parity verdict」 |
| `h4ckf0r0day/obscura-benchmark` README | WPT 合格率（Core 83.3% / Relevant 86.8% / Full 67.6%）、障碍赛 33/33、98 个真实页面渲染成功率（Obscura 94/98，Chrome 85/98）；无 128 站点对拍，无 53.2% |
| FastInk 仓库全文检索（含 `docs/`、`tools/`） | 无 109、128、53.2% 相关记录 |

所以这两个数字既不是我们当前版本的数据，也无法确认是哪个版本、什么视口、什么判定阈值下的结果（像素差 1%？文本一致？人工判定？）。下面的实测按公开口径给出可复跑的结果。

## 2. 测量口径

| 项 | 取值 |
| --- | --- |
| 机器 | 临时机 `ae685b55b550`（Linux x86_64，160 核） |
| Obscura | 当前部署二进制 `0febdb22…`（`obscura 0.1.0-dev+d7f03a4`，含 `render,stealth,native-webgl` 与内核补丁） |
| Chromium | Playwright 1.62 的 Chromium 151.0.7922.34（`channel=chromium`，headless） |
| 视口 | 1280×800，DPR 1，`en-US`，`UTC`，两边 UA 一致（`Chrome/143.0.0.0`） |
| 等待 | load 之后固定 1000 ms；Chromium 侧禁用动画 |
| 截图 | Obscura `fetch --screenshot`（`OBSCURA_SHOT_W/H` 固定视口）；Chromium `page.screenshot` |
| DOM 文本 | 两边 `document.body.innerText`，折叠空白后算 difflib 相似度 |

判定口径（`tools/render-parity/summarize.py`）：

- **像素一致**：两图同尺寸时，单通道差 > 16/255 的像素占比 ≤ 1%。
- **结构一致**：文本相似度 ≥ 0.98，内容外接框最大差 ≤ 2 px，双向结构边缘距离 ≤ 1.5 px（容忍字形抗锯齿，仍能抓出位移/缺失的盒子）。
- **几何断言**：上游 `checks.json` 的 325 条纯色块坐标/尺寸断言（`check.py`），与字体抗锯齿无关，是「视觉标准测试」的硬指标。

## 3. 样本

- **确定性样本 91 页**：86 个上游 `render-repros/*.html`（block/inline/flex/grid/table/float/position/overflow/transform/text/image/SVG/canvas/background/border/animation 各路径），加 5 个自建页面：`extra-fonts-text`（字体与文本）、`extra-forms-controls`（表单控件）、`extra-svg-graphics`（SVG 图形与渐变）、`extra-media-elements`（video/audio/canvas）、`extra-js-layout`（脚本生成布局）。
- **公网样本 15 页**：`tools/render-parity/sites.txt`（example.com、Hacker News、Lobsters、sqlite.org、Rust blog、rust-lang.org、docs.python.org、python.org、MDN、web.dev、jvns.ca、Wikipedia、w3.org、quotes.toscrape、httpbin），以静态正文页为主，避开 bot 墙。

## 4. 结果

<!-- RESULTS -->

## 5. 差异归因

### 5.1 `prefers-color-scheme` 默认值（影响最大）

Obscura 的 CSS 媒体查询和 `matchMedia` 都把 `prefers-color-scheme: dark` 判为真：

```sh
$ OBSCURA_SHOT_W=1280 OBSCURA_SHOT_H=800 obscura fetch 'data:text/html,
  <style>body{background:white}@media (prefers-color-scheme: dark){body{background:black}}</style><body>x' \
  --eval "JSON.stringify({dark:matchMedia('(prefers-color-scheme: dark)').matches,light:matchMedia('(prefers-color-scheme: light)').matches,bg:getComputedStyle(document.body).backgroundColor})"
{"dark":true,"light":false,"bg":"rgb(0, 0, 0)"}
```

Chromium（headless）默认 `dark:false, light:true`。带深色主题的站点（blog.rust-lang.org、docs.python.org、python.org）因此在 Obscura 里整页变深色，像素差直接到 38%–99%；这不是布局错，是主题选反了。

把 Chromium 也设成 dark（`--chromium-color-scheme dark`）后同一批公网页面的差异回落到几个百分点，就是「同主题」的数字（见上表第四列组）。修法是把 Obscura 的默认改成 light（或让 CLI 能指定），CDP 侧已有 `Emulation.setEmulatedMedia` 可以覆盖——这条我们已经记成待修项。

### 5.2 字体光栅化与字形度量

文字多的页面（example.com 4.6%、HN 6.4%、sqlite.org 6.2%、fonts 自建页 2.8%）差异集中在字形抗锯齿与字宽：对两图各做 1 px 高斯虚化后再算差异，绝大部分差异消失（见上表「虚化后差>16」列），内容框与结构边缘距离多在 1–2 px 内。这属于平台字体栈差异：同一份 HTML 在 Linux Chrome 与 Windows Chrome 之间同样有这种差别，不属于布局错误。

### 5.3 媒体播放确实没有实现

```
# Obscura（当前二进制）
{"mp4":"","webm":"","ms":"undefined","audio":""}
# Chromium 151
{"mp4":"probably","webm":"probably","ms":"function","audio":"probably"}
```

`<video>`/`<audio>` 的 `canPlayType` 全空、`MediaSource` 不存在，上游 README 也写明 native media 不在实现范围。含视频的页面在 Obscura 里只能渲染出控件和占位区域（`extra-media-elements` 像素差 15.9%）。FastInk 的定位是抓取/渲染正文快照，视频播放不在能力范围内，这一点要在对外说法里写清楚。

### 5.4 DOM 文本语义的边角差异

`extra-forms-controls` 的 `innerText` 相似度 0.73：Chromium 的 `innerText` 会带上 `<select>` 的全部选项文本、不含 `<textarea>` 内容；Obscura 相反（含 textarea、不含 option）。对正文快照影响很小，但快照文本对比时会算成差异。

### 5.5 其余

- 结构一致率高的直接证据是 86 个上游 fixture 的 325 条几何断言：Obscura 与 Chromium 都 325/325 通过，说明 block/inline/flex/grid/table/float/position/transform/动画等主流布局路径的几何是等价的。
- `emulated-color-scheme` fixture 的差异同 5.1（它专门测媒体查询）。

## 6. 回应对质疑的结论

- 「不是 Chromium 套壳」成立，但 FastInk 没有声称过它是；我们用的是它的布局能力和我们的伪装内核。
- 「128 站只匹配 109 个」（85.2%）与「视觉标准测试 53.2%」：出处查不到，口径不可考；我们的对拍里，确定性 CSS 样本结构一致 90/91、几何断言 325/325，公网样本在同主题下文本 15/15 一致、像素差 0.4%–3.4%，与 53.2% 完全不是一个量级。若第三方把「像素完全相同」当匹配标准，那么任何非 Chromium 引擎（包括 Chrome 跨平台）都达不到。
- 真实存在的短板按影响排：`prefers-color-scheme` 默认值（一处配置，影响所有深色主题站点）> 字体光栅化/字形度量（不影响结构与文本）> 媒体播放（能力缺失）> `innerText` 边角语义。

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

表里每一页的截图、`results.json`、`analysis.json` 都留在输出目录里，可逐页打开对比。
