# Layout / DOM 对齐测试台（§2.8）

工具：`tools/layout_diff.py`，内置 20 个确定性 fixture 页（`tools/layout-diff/fixtures/`）。
它在 **真 Chromium** 和 **Obscura / FastInk 引擎** 两边打开同一批 URL，跑同一段采集脚本，
逐元素比几何尺寸与常用 computed style，按「**>2px 才算失败**」判定，并输出 markdown 报告。

这一版只做测试台，不改任何引擎代码；后面修 §2.8 的 layout 差异时，用它出「差异最大的前 20 个站点/元素」清单。

## 采集什么

对页面里每个元素（`document.body` 及全部后代，上限 4000 个），两边收集：

| 类别 | 字段 |
| --- | --- |
| `getBoundingClientRect()` | `x`, `y`, `width`, `height` |
| 盒子尺寸 | `offsetWidth`, `offsetHeight`, `clientWidth`, `clientHeight`, `scrollWidth`, `scrollHeight` |
| `getComputedStyle` | display / position / float / clear / box-sizing / overflow / visibility / opacity / z-index、字体与行高、颜色与背景、四条边框宽度与颜色、margin / padding 四边、width / height / min / max、top / right / bottom / left、flex / grid 相关、transform 等 53 个属性（完整列表见 `tools/layout_diff.py` 的 `STYLE_PROPS`） |
| 页面级 | viewport 宽高、`devicePixelRatio`、`documentElement` 的 scroll/client 宽高 |

元素用结构路径做 key（例如 `body:0/div:0/main:1/p:2`），两边同 key 才逐属对比。
加载完成后等 `--wait-ms`（默认 300ms）并注入禁用动画/过渡的样式，再开始采集。

## 两个后端怎么接

| 后端 | 参数 | 说明 |
| --- | --- | --- |
| Chromium（参照） | 不传 `--chromium-cdp` | 直接 `playwright.chromium.launch(headless=True)` 起自带 Chromium |
| Chromium（复用外部） | `--chromium-cdp http://127.0.0.1:9333` | 连到已有的 Chromium CDP（例如带登录态的调试实例） |
| Obscura（直连） | `--obscura-cdp http://127.0.0.1:9222` | 连到 `obscura serve --host 127.0.0.1 --port 9222 --stealth` 或 FastInk Rust worker 暴露的 CDP endpoint |
| Obscura（自动起） | `--obscura-bin /opt/obscura/obscura`（可加 `--obscura-stealth`） | 脚本自己起 `obscura serve --host 127.0.0.1 --port 0 --ready-file ...`，从 ready 文件拿端口后连 CDP |

关于本机 FastInk 8793：它对外是 HTTP 渲染/提取接口（`/render?url=<fixture>&policy=economy|stealth`，返回快照/正文 JSON），
**不是浏览器 CDP**，没法直接拿来做 `getBoundingClientRect` 对比。要做几何对齐，必须让两边都跑在真浏览器渲染上：

- Obscura 侧用 `obscura serve` 的 CDP 端点（FastInk 的 Rust worker 也是走这条路径，参数见 `engine.rs` 的 `--remote-debugging-port`）；
- 如果想用 FastInk 服务托管的 fixture HTML，把 `--fixture-base` 指向 8793 的统一渲染入口（`http://127.0.0.1:8793/render?url=`），
  内置的 20 个 fixture 名会拼成该入口的 `url=` 参数（前提是 8793 上已注册同名 fixture；policy 走服务启动时的 `--policy`）。

参数关系：

- `--obscura-cdp` 和 `--obscura-bin` 必须二选一（都没有会直接报错）。
- 两个 `--*-cdp` 都支持 `http://host:port`（脚本自己去 `/json/version` 取 ws 地址）或直接 `ws://.../devtools/browser/<id>`。
- 外部连入的浏览器不会被脚本关掉；`--obscura-bin` 子进程会在结束时被终止。

## 输入

- 不传 URL：跑内置 20 个 fixture（`file://` 直开）。
- 传 URL 或本地文件：`python3 tools/layout_diff.py --obscura-cdp ... https://example.com/ path/to/page.html`。
- 传 `--urls-file sites.txt`：一行一个 URL，`#` 开头是注释（格式同 `tools/render-parity/sites.txt`）。

内置 fixture（覆盖 §2.8 要看的布局面）：
01 块级流式、02 行内文本、03 flex 横排、04 flex 竖排、05 grid、06 table 自动列宽、
07 absolute 定位、08 fixed/sticky、09 float/clear、10 overflow 滚动、
11 transform、12 断行/省略号、13 表单控件、14 border/padding/box-sizing、15 图片与比例、
16 列表标记、17 z-index 层叠、18 inline-block/vertical-align、19 line-height、20 vw/vh/百分比。

## 怎么判失败

- **像素项 > 2px 即失败**：上面所有像素字段和 px 值的 computed style（如 `font-size: 16px` vs `18px`）逐项取绝对差，只要任一元素任一属性差 >2px，该元素进失败清单，该页判 `FAIL`。
- **元素缺失/多余判 `STRUCT`，不计入通过率**：结构路径只在一边出现说明两边 DOM 本身不同（站点按 UA / 登录态返回了另一套页面），逐元素没有可比性，单独列在 `missing in A / missing in B` 里，页面记 `STRUCT`，**不算 PASS 也不算 FAIL，不进入通过率的分母**。
- **两边强制同一 UA**：`--user-agent`（默认一个 Chrome UA 常量）同时传给两个后端；否则引擎不发 UA，站点返回另一份 HTML，比出来的全是「两页不同」。
- **Chromium 不隐藏滚动条**：Playwright 默认给无头 Chromium 加 `--hide-scrollbars`，而引擎保留经典 16px 滚动条槽，页面整体位移 15–16px；现在 launch 时去掉这个默认参数，两边都占滚动条槽。
- **非像素样式差异（categorical）只做提示**：例如 `display: block` vs `flex`、颜色值不同、`transform` 字符串不同，计入 `categorical style diffs` 列但不单独触发 `FAIL`（按「>2px 才算」的口径；如果它真的导致盒子变化，像素项会同时报出来）。
- 页面加载/采集报错（超时、evaluate 失败）单独标 `ERROR`，退出码非 0。
- 退出码：全部通过 `0`，有页 FAIL/ERROR `1`，harness 缺依赖或参数错误 `2`。

## 输出

默认写到 `--out`（默认 `layout-diff-out/`）：

- `layout-diff.md`：总表 + 详情。结构：
  1. **Top 20 worst page/element pairs** —— 全站汇总后按最大像素误差排序的前 20 个「页面 × 元素」，后续只修 CreepJS 标红项时先看这张表；
  2. **Per-page summary** —— 每页元素数、最大像素误差、超 2px 元素数、缺失数、categorical 数、PASS/FAIL；
  3. **Per-property worst pixel error** —— 哪个属性全局最差（快速定位是字体度量还是 flex/grid 之类）；
  4. **Failing elements** —— 每页失败元素的明细（哪个属性、两边值、差值）。
- `layout-diff.json`：同样的数据，机器可读，字段 `config / pages / top`，另加 `summary`：
  `pages / pass / fail / struct / error / pages_scored / elements_compared / elements_within / element_pass_rate`。
  通过率按元素算（`elements_within / elements_compared`，只算非 STRUCT、非 ERROR 的页）。

## 跑法

```sh
# 依赖（云电脑/临时机都已装）
python3 -c "import playwright" || pip install playwright && playwright install chromium

# 1) 自动起 Obscura + 自带 Chromium（推荐，改完引擎后测）
python3 tools/layout_diff.py --obscura-bin /opt/obscura/obscura --obscura-stealth --out /tmp/layout-out

# 2) 两个后端都复用外部 CDP
python3 tools/layout_diff.py \
  --chromium-cdp http://127.0.0.1:9333 \
  --obscura-cdp http://127.0.0.1:9222 \
  --out /tmp/layout-out

# 3) 只测某个站点或自己的 URL 列表
python3 tools/layout_diff.py --obscura-cdp http://127.0.0.1:9222 \
  --urls-file tools/render-parity/sites.txt --out /tmp/layout-out

# 4) fixture 由 FastInk 服务托管
python3 tools/layout_diff.py --obscura-cdp http://127.0.0.1:9222 \
  --fixture-base http://127.0.0.1:8793/render --out /tmp/layout-out
```

其他参数：`--viewport 1280x800`（默认）、`--wait-ms 300`、`--timeout-ms 30000`。
视口固定、DPR=1、`en-US`，两边共用同一 URL —— 这保证差异只来自引擎本身。

## 已验证

2027-01-01 在永久机 77bafd8cc1db 上做过自对拍（同一个 Playwright Chromium 151 同时当 A、B 两个后端，`--chromium-cdp` 与 `--obscura-cdp` 指向同一个临时 headless Chromium）：

- 20 个内置 fixture 全部跑完，每页 4–15 个元素，**20/20 PASS、最大像素误差 0.0、缺失 0、categorical 0**，耗时约 48s。
- 另用单元测试验证 `diff_page`：把某个元素右移 5px、宽度改 9px、padding 改 4px 时，`over 2px` 与 `top` 正确列出对应属性；多一个元素时 `missing_in_a` 正确报出并判 FAIL。

未在永久机上跑「Chromium vs 真 Obscura」的完整对拍（永久机禁止编译、也不该起重型浏览器）；
需要在临时机上用 `--obscura-bin` 或 `--obscura-cdp` 复跑一次，得到第一份真实差异清单。

## 2027-01-01 实测：Chromium vs Obscura（临时机 cd11）

跑法（临时机，playwright chromium 当参照，`obscura serve` 当被测）：

```
python3 tools/layout_diff.py --obscura-bin /root/obscura/target/release-dist/obscura \
  --out /tmp/layout-out            # 20 个 fixture 全跑，约 45–100s
```

第一版要先把 fixture 的 `file://` 打开权限放给 Obscura（`--allow-file-access`，脚本里已自动加），
否则 20 页全 ERROR；`add_style_tag` 在 Obscura 上会因执行上下文重建而失败（3s 超时后跳过，fixture 本身就没有动画）。

差异清单（修前 / 修后）：

| 指标 | 修前 | 修后 |
| --- | ---: | ---: |
| 失败页数（>2px 或元素缺失） | 20 / 20 | 5 / 20 |
| 最大像素误差 | 727px | 259px |
| 超阈值元素-属性对 | 47 | 19 |
| categorical 样式差异 | 589 | 8 |

修前每条页面都挂在 `body` 上：`offsetWidth/Height`、`scrollWidth/Height` 被当成视口尺寸（800 而非内容高度），
行内元素 `offsetWidth/Height` 恒为 0，`word-spacing` 串成空字符串，`min-width/height` 串成 `auto`，
`font-family` 默认值少了 `Times New Roman` 引号，表格单元格串成 `block`、`<li>` 串成 `block` 等。

修复都在 `rust/obscura-kernel/layout_patch.py`（幂等，`build.sh --patch` 会一起打）：

- JS（bootstrap.js）：视口尺寸 quirk 只归 `documentElement`（`body` 用自身盒子）；行内元素 `offsetWidth/Height` 回落到
  `getBoundingClientRect`；`<br>`/`<wbr>` 例外；默认 `font-family` 串成 `"Times New Roman"`。
- CSSOM 序列化（paint.rs / style.rs）：`word-spacing`、`gap` 简写、`min-width/height` 的 used 值（flex/grid item 仍是 `auto`）、
  `table-cell`/`list-item`/`option` 的 display 串、`flex-direction`/`align-items` 在表格内部 flex 中间层上还原成初始值、
  transform matrix 6 位小数、`font-family` 引号、`vertical-align` 关键词。
- UA 默认（style.rs / dom.rs）：`<th>` 居中；`img/select/textarea` 的 overflow（`clip`/`auto`）；`<option>` 的 UA 盒子（display block、nowrap、gap 7px、min 24px）；
  checkbox/radio 的 13×13 边框盒、0 padding、透明背景、黑边框与 Chromium 的四边 margin（radio 下边 0、左边 5）。
- 形状化行内片段（inline.rs）：给 `<br>` 断行记号登记零宽 owner box，`<br>` 才有 Chrome 那样的零宽矩形。

仍未对齐的 5 页（都是更深的布局算法差距，不是 CSSOM 上报）：

- `09-float-clear`：浮动块与 clear 的纵向位置差 14px，p 的 scrollWidth 把浮动的行外内容算进去了（259px）。
- `11-transform-2d`：元素自身 transform 的包围盒没有计入它自己的 scrollWidth/scrollHeight（旋转 25° 那格差 37px）。
- `13-form-controls`：`<input size=20>` 的内在宽度公式与 Blink 的平均字符宽度算法差 16px；inline-block 控件的行盒基线（行高 19 vs 16、按钮 y 差 7px）。
- `18-inline-block`：inline-block 的 baseline 对齐（line box 基线）差 13px。
- `20-viewport-units`：相对初始包含块定位的绝对定位元素被算进 body 的滚动尺寸（800 vs 622）。

## 2027-01-01 第二轮：剩余 5 页的根因（临时机 cd11，同一天）

第二轮把这 5 页的算法差距修掉，**20 / 20 全 PASS**：

| 指标 | 第一轮后 | 第二轮后 |
| --- | ---: | ---: |
| 失败页数（>2px 或元素缺失） | 5 / 20 | 0 / 20 |
| 最大像素误差 | 259px | 2.0px |
| 超阈值元素-属性对 | 19 | 0 |
| categorical 样式差异 | 8 | 8（06/13/17 页的颜色与字体串，不影响几何） |

改动仍然全部落在 `rust/obscura-kernel/layout_patch.py`（新增 round-2 段，带独立 marker
`__OBSCURA_LAYOUT_PARITY_R2__` / `_BASELINE` / `_SPACE`，在已打过第一轮的源码上可增量打、可重复跑）：

- **滚动溢出改成各盒自身坐标系**（dom.rs `scroll_tree`）：`overflow_bounds` 存的是「该盒自身坐标」下的
  并集，子盒贡献按 `inverse(本盒累积 transform) ∘ 子盒累积 transform` 换回本盒坐标；元素自身的
  rotate / skew / scale 不再撑大自己的 `scrollWidth` / `scrollHeight`（11-transform-2d）。
- **绝对定位后代只在包含块内计入滚动溢出**：`position:absolute` 的盒子若包含块在本盒之外（典型是相对初始
  包含块的 `bottom:0` 条），不再计入 body 的 `scrollHeight`，但仍计入文档根（20-viewport-units）。
- **浮动行宽双计**（inline.rs `scrolling_bounds`）：绕排浮动的行，`first.x` 与 `run.line_w` 都带浮动缩进，
  宽度改从字形左缘量起（09-float-clear 的 p scrollWidth 759→500）。
- **clear 的 clearance 位置**（vendor/taffy block.rs）：clearance 要跟前一个兄弟折叠后的 margin 一起取
  「假想边框位置」与「浮动底部」的最大值，原实现把 margin 叠在浮动底部之上，多出 1em（09-float-clear 的 14px）。
- **`<input size=N>` 的内在宽度**（inline.rs `text_input_width`）：改成 Blink 的
  `ceil(size × 平均字符宽 + gutter)` 公式（比例字体 0.5816em/字符 + 2.775em，等宽 0.603em + 0.697em），
  14px sans-serif 的 `size=20` 由 186 → 202 内容宽（含边距 216 对齐 Chromium）。
- **原子行内盒的基线对齐**（dom.rs `align_atomic_baselines`）：给每个原子盒算出「基线以上/以下」量
  （有文字的 inline-block 与表单控件用内部行盒基线、replaced/空盒用下外边距边、`vertical-align: middle`
  用 盒高/2 ± x-height/2、`top`/`text-top` 挂行顶），再统一按该行的最大 ascent/descent 补 margin，
  一次解决 13-form-controls 的多控件 label 与 18-inline-block 的 middle/baseline 对齐。
  taffy style 里的是作者声明的 content box，算边框盒时要把 padding/border 补回来。
- **行内原子后面的文本节点保留前导空格**（dom.rs `build_shaped_word_leaves`）：折行后的文本节点首字符若是
  空格，会被分成一个纯空白 token 并被丢掉；当它前面还有行内盒时，把这个分隔空格的宽度补到首个可见词上
  （18-inline-block 的 4.39px）。

## 2027-01-02 第三轮：34 个真站 golden + computed style 全量（临时机 f6b864，CAPY-388）

前两轮只跑 20 个内置 fixture；这一轮第一次在 **34 个真实站点**（`tools/layout-diff/real-sites.txt`）上跑 golden，
同时修掉测试台的三处系统性偏差，并把 computed style 的全量属性、简写展开、伪元素和 `elementsFromPoint` 对齐。

### 测试台口径（这一轮改的）

- **两边同一个 UA**：`--user-agent`（默认一个 Chrome UA 常量）同时传给两个后端。之前引擎不发 UA，
  站点返回另一套 HTML，比的是「两页不同」。
- **Chromium 不再隐藏滚动条**：Playwright 的无头默认参数带 `--hide-scrollbars`，而引擎保留经典滚动条槽；
  launch 时去掉它，两边都占滚动条位，整页不再偏 15–16px。
- **DOM 结构不同 → `STRUCT`**：结构路径只在一边出现（两边拿到的 DOM 不一样），页面记 `STRUCT`，
  **不算 PASS 也不算 FAIL，不进通过率的分母**。
- **元素通过率**：`summary.elements_within / summary.elements_compared`，只算非 STRUCT、非 ERROR 页（`FAIL` 计 0）。
- 视口 1280x800、DPR 1、`en-US`、UTC、`--wait-ms 800`、`--timeout-ms 40000`。

### 引擎侧（`rust/obscura-kernel/layout_patch.py` round-3，幂等，marker `__OBSCURA_LAYOUT_PARITY_R3__`）

| 缺口 | 修法 |
| --- | --- |
| computed style 只枚举 90 个属性，Chromium 156 枚举 479 个 longhand | bootstrap.js 带一张 Chromium 全量属性名 + 初值表，`length`/`item()` 补齐，渲染器不解析的属性读初值 |
| 简写 `getPropertyValue('margin'/'border'/'font'/'background'/'flex'/'inset'/'list-style'/'grid-template'…)` 读不到 | 由 longhand 按 Chromium 的串法拼（四边折叠；`border` 只有四边完全一致才非空；`font` 省略 normal 的 style/variant/weight/stretch） |
| `getComputedStyle(el, '::before')` 回落到宿主尺寸 | 伪元素不再用 `el.getBoundingClientRect()`，`width`/`height` 回 `auto`、`display` 缺省 `inline`，继承属性取宿主 |
| `elementsFromPoint` 只返回命中元素 | 返回命中元素 + 祖先链，穿 Shadow DOM（走 host），跳过 `pointer-events: none` |
| 未知/自定义标签按块级布局 | UA 默认改 `display: inline`（`style.rs ua_style`，只给已知 HTML 块级标签 block） |

在自检页上与 Chromium 逐项对照：`getComputedStyle().length` 479 = 479（改前 90），15 个简写串逐字一致，
`<my-widget>` 读到 `inline`，`elementsFromPoint` 返回 `['span','div','body','html']` 与 Chromium 相同。

### golden 结果

跑法（临时机，`--chromium-bin /usr/bin/chromium`，Chromium 156）：

```sh
python3 tools/layout_diff.py --obscura-bin /root/obscura/target/release-dist/obscura \
  --chromium-bin /usr/bin/chromium --urls-file tools/layout-diff/real-sites.txt \
  --wait-ms 800 --timeout-ms 40000 --out /tmp/layout-golden
```

结果 JSON 与报告落在 `bench/layout-results/golden-2027-01-02.{json,md}`。

### 内置 20 个 fixture 在新口径下的复跑（2027-01-02，临时机 f6b864）

新口径（两边同 UA、Chromium 显示滚动条）下 20 个 fixture 是 **17/20 通过**（改前口径 20/20），
失败 3 页全部是「引擎不预留滚动条槽」这一既有差异，与 round-3 补丁无关
（用写前的 pre-r3 二进制复跑这三页结果完全相同）：

| fixture | 差异 | 说明 |
| --- | --- | --- |
| `08-position-fixed-sticky` | body 宽 1265 vs 1280（15px） | Chromium 15px 滚动条，引擎不占槽 |
| `10-overflow-scroll` | 滚动容器 clientWidth 185 vs 200（15px） | 同上 |
| `13-form-controls` | `<input size=20>` 宽 Chromium 195 vs 引擎 216（21px） | 引擎内容宽 202、Chromium 156 给 181（`font:inherit` 14px）；与滚动条无关，是 Chromium 156 的 input 内在宽度口径变化 |

（`13-form-controls` 这页用写前 pre-r3 二进制复跑结果相同，属于另一条待查项，不是这轮补丁引入。）

写前 / 写后（同一测试台口径；写前 = 06:19 的 release-dist 二进制，写后 = 打上 round-3 之后重编的二进制）：

| 指标 | 写前 | 写后 |
| --- | ---: | ---: |
| 页面分类（34） | PASS 1 / FAIL 26 / STRUCT 7 / ERROR 0 | PASS 1 / FAIL 26 / STRUCT 6 / ERROR 1 |
| 计分页元素-元素对 | 13027 | 13847 |
| 2px 内元素 | 2110 | 2445 |
| **元素通过率（只算非 STRUCT / 非 ERROR 页）** | **16.2%** | **17.7%** |
| 含 STRUCT 页的元素通过率（参考） | 26.3%（5703/21684） | 25.8%（5522/21426） |

两轮之间有两个页面分类漂移（nodejs.org `STRUCT → FAIL`、djangoproject `FAIL → ERROR` 超时），
所以 delta 有噪声；但两轮口径、站点、视口完全一致。通过率低的主因不是 computed style，
而是真站上引擎的布局本身（典型是引擎给元素算出 0 尺寸 / 整块高度差上万 px，HN 的嵌套表格、
Wikipedia 的长页面），computed style 侧的缺口（属性枚举、简写、伪元素、祖先链、未知标签）这轮已经补齐。
