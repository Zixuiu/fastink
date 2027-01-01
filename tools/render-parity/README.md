# 渲染对拍：Obscura vs Chromium

> **口径说明**：本文是历史记录，写于单二进制单引擎合入之前。文中的「Camoufox」/「Obscura」是当时并排跑的对照臂（用来量差距和抄算法与分布数据），不是现在的交付物。现在的 fastink 只有一个可执行文件 `fastink-engine`、一个引擎；`policy=economy|stealth` 是同一引擎的两档 profile 难度（`economy` 普通消费者设备 / `stealth` 企业无 GPU、软件渲染的高匿名设备），不是两个后端。

同一批页面分别在 Obscura 和 Chromium 里渲染，截图、取 DOM 文本，算像素差、结构差和文本相似度。用来回答「Obscura 渲染和 Chrome 差多少」，也是 `rust/docs/render-parity.md` 那张结果表的复跑脚本。

## 依赖

```sh
pip install pillow numpy scipy playwright
python3 -m playwright install chromium
```

## 跑法

```sh
# 本地确定性样本（fixtures/*.html，91 页）+ 公网站点（sites.txt，15 页）
python3 tools/render-parity/run_parity.py \
  --obscura-bin /opt/obscura/obscura \
  --out ~/.capy/work/render-parity/all --corpus all

# 只跑本地样本（checks.json 的断言按 900x1000 视口录制，本地跑就传这个尺寸）
python3 tools/render-parity/run_parity.py --obscura-bin /opt/obscura/obscura \
  --out ~/.capy/work/render-parity/local --corpus local --width 900 --height 1000
python3 tools/render-parity/run_parity.py --obscura-bin /opt/obscura/obscura \
  --out ~/.capy/work/render-parity/public --corpus public

# 汇总成 markdown 表（像素一致 / 结构一致两个口径）
python3 tools/render-parity/summarize.py \
  ~/.capy/work/render-parity/local/results.json \
  ~/.capy/work/render-parity/public/results.json \
  --out ~/.capy/work/render-parity/summary.json

# 上游的确定性几何断言（checks.json），吃 <name>.obscura.png / <name>.chrome.png
python3 tools/render-parity/check.py ~/.capy/work/render-parity/local
```

## 测量口径

| 项 | 取值 |
| --- | --- |
| 视口 | 1280×800，DPR 1，浅色主题，`en-US` / `UTC` |
| UA | 两边一致，`Chrome/143.0.0.0` |
| 等待 | 页面 load 之后固定等 `--settle-ms`（默认 1000 ms），动画在 Chromium 侧禁用 |
| Obscura | `obscura fetch --screenshot --wait 1 --eval <DOM 文本>`，`OBSCURA_SHOT_W/H` 固定视口 |
| Chromium | Playwright 151（`channel="chromium"`，headless） |

每个页面输出：

- `visible_diff_ratio`：两图同尺寸时，单个通道差值 > 16/255 的像素占比。
- `rgb_mae`：全图平均绝对差（0–1）。
- `content_bbox_max_delta`：两图「非白内容」外接框四边的最大差（px）。
- `edge_bidirectional_mean_distance_px`：双向结构边缘距离（px，来自 `check.py`）。
- `text_similarity`：`document.body.innerText` 折叠空白后的相似度（difflib Ratio）。

两个判定口径：

- **像素一致**：`visible_diff_ratio ≤ 1%`。
- **结构一致**（宽松口径，容忍字形抗锯齿）：文本相似度 ≥ 0.98，内容外接框差 ≤ 2 px，双向边缘距离 ≤ 1.5 px。

像素口径对字体光栅化极其敏感：同一页面在 Chromium 里换一个 font hinting 参数（`--font-render-hinting=none`）就能让 4% 以上的像素变化，所以看结果时两个口径都要看。

## 样本

- `fixtures/*.html`：86 个确定性 CSS 布局回归样本（来自 Obscura 上游 `render-repros/`），外加 5 个自建页面（字体、表单控件、SVG、媒体元素、脚本文案布局）。`checks.json` 是这批样本对应的几何断言（纯色块的预期坐标/尺寸），`check.py` 是上游断言脚本，原样搬来。
- `sites.txt`：15 个公开页面，以静态、正文为主的站点为主，避免 bot 墙干扰。

## 注意

- 公网页面会漂移，且不同出口 IP 可能拿到不同内容；结果表要连日期和出口一起看。
- Obscura 走 `--allow-private-network` 访问本机 fixture 服务（SSRF 防护默认拦 127.0.0.1）。
- `check.py` 需要 scipy；它只做断言和指标输出，本身不给聚合「一致率」结论，聚合口径在 `summarize.py`。
