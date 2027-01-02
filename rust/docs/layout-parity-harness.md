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

## 2027-01-02 第四、五轮：滚动条槽、行内盒子几何、closed details（临时机 e09483，CAPY-405）

round-3 之后接力（分支 `feat/capy394-layout-r4`）在 `layout_patch.py` 里加了两个 round（marker
`__OBSCURA_LAYOUT_PARITY_R4__` / `_R5__`，各带独立 marker，可增量重复跑），本轮在全新临时机编译后跑同一批 34 站。

### 引擎侧改了什么

| 轮次 | 缺口 | 修法 |
| --- | --- | --- |
| R4 | 引擎不预留经典滚动条槽 → 所有 `overflow-y` 溢出的页面整页宽 15px、所有块偏移 7.5px | `dom.rs` 两遍布局：第一遍正常算，`viewport_reserves_classic_scrollbar()` 判断文档纵向溢出且根/body 不裁剪时，第二遍给初始包含块留 1 个 15px 根槽（`root_gutter`） |
| R4 | 纯行内盒子（`<a>`/`<span>`/`<b>` 里只有文本）在 taffy 没有自己的盒，`getBoundingClientRect` 全 0 | `synthesize_flat_inline_rects()`：用后代 `text_runs` 与已落地盒子的并集反推每个行内盒的边框盒 |
| R5 | 行内盒里含 replaced 原子（`<img>`/`<svg>`/控件）时上面那只函数的 pieces 漏掉原子 → 仍 0 尺寸 | flat inline 的 pieces 里把非行内/replaced 后代也算进去 |
| R5 | closed `<details>` 的折叠内容被 `rendered_children` 整个剔掉 → Chromium 里这些子元素其实还占盒（`content-visibility: hidden`） | `rendered_children` / 后代遍历不再按 closed details 过滤；`mark_closed_details_content_hidden()` 只在 paint 层把它们标成 `effectively_invisible` |

### 34 站 golden 写前 / 写后

同一台临时机（e09483，4 vCPU，Chromium **161** + DejaVu 字体），口径与 round-3 完全一致
（同 UA、Chromium 不隐藏滚动条、1280x800、`--wait-ms 800`、`--timeout-ms 40000`）：

| 指标 | round-3（基线，f6b864） | round-4/5（本轮，e09483） |
| --- | ---: | ---: |
| 页面分类（34） | PASS 1 / FAIL 26 / STRUCT 6 / ERROR 1 | PASS 1 / FAIL 25 / STRUCT 8 / ERROR 0 |
| 计分页元素-元素对 | 13847 | 12584 |
| 2px 内元素 | 2445 | **5570** |
| **元素通过率（只算非 STRUCT / 非 ERROR 页）** | **17.7%** | **44.3%** |
| 2px 内元素 / 全部计分+STRUCT 页（参考） | 25.8%（5522/21426） | 37.5%（7144/19076） |

同一台机、同一个新二进制、**还没装 DejaVu 字体**（只有 Liberation）时跑的是 **38.1%**（4966/13038，27 计分页）：
字体环境（Chromium 的 `sans-serif` 落到 DejaVu 还是 Liberation）一项就值 6 个百分点，
所以基线 17.7%（f6b864，当时只装了 Liberation）与 44.3% 之间，至少 6 个点的差是环境而不是补丁。
本轮结果落在 `bench/layout-results/golden-2027-01-02-r5.{json,md}`（基线仍是 `golden-2027-01-02.{json,md}`）。

页面分类漂移（STRUCT 6→8、djangoproject 超时→可跑）来自站点内容和出口网络，两轮对比有噪声。

### 逐页（本轮 2px 内 / 总元素；超阈值数）

| 页面 | 2px 内 | 总 | 超阈值 |
| --- | ---: | ---: | ---: |
| blog.rust-lang.org | 175 | 1765 | 1590 |
| news.ycombinator.com | 1 | 773 | 772 |
| lobste.rs | 50 | 805 | 755 |
| books.toscrape.com | 127 | 522 | 395 |
| geeksforgeeks.org | 8 | 399 | 391 |
| developer.mozilla.org | 314 | 655 | 341 |
| lwn.net | 24 | 343 | 319 |
| apache.org | 295 | 560 | 265 |
| danluu.com | 368 | 632 | 264 |
| postgresql.org | 105 | 351 | 246 |
| djangoproject.com | 43 | 264 | 221 |
| docs.python.org | 231 | 450 | 219 |
| kernel.org | 131 | 301 | 170 |
| nginx.org | 16 | 168 | 152 |
| go.dev | 441 | 591 | 150 |
| quotes.toscrape.com | 3 | 135 | 132 |
| pypi.org | 132 | 252 | 120 |
| sqlite.org | 86 | 202 | 116 |
| freebsd.org | 483 | 581 | 98 |
| debian.org | 156 | 245 | 89 |
| iana.org | 89 | 175 | 86 |
| paulgraham.com | 22 | 73 | 51 |
| openbsd.org | 64 | 94 | 30 |
| www.rust-lang.org | 168 | 197 | 29 |
| jvns.ca | 2034 | 2047 | 13 |
| httpbin.org/html | 4 | 4 | 0（PASS） |

### 还没对齐的差距（按贡献排序，本轮实测）

1. **表格自动列宽**（blog.rust-lang.org 1590 里约 684 个元素的根因）：`table.post-list` 两列，
   引擎给第 0 列 188px、Chromium 157.56px，余量错给到另一列，连带整张表所有行的 x/宽度。
   HN 的嵌套表格更重：内层 `<tr>`/`<td>`/`<br>` 37 个元素整个是 0 尺寸（`synthesize_row_rects` 拿不到内层 cell 的 rect）。
2. **百分比 margin 的基准宽度**（blog.rust-lang.org footer 3 列）：skeleton 的 `.four.columns`（宽 30.67% + `margin-left: 4%`）
   引擎把 4% 算在 1241 上（父层的 cb 宽），Chromium 算在 1128 上（行盒自身宽），第三列被挤换行、footer 高 604 vs 394。
3. **SVG 子元素几何**（MDN 121、rfc-editor 57、freebsd 48、nodejs）：引擎只给根 `<svg>` 一个盒，
   `<path>/<g>/<text>/<tspan>` 全是 0 尺寸；Chromium 按形状 bbox × viewBox 变换出矩形。
4. **行内盒零尺寸**：`<br>` 在「整段 run 折成一个 shaped leaf」的快路径上不会生成自己的 rect（danluu 260 里大量 y 差的老源头）；
   lobste.rs 的 `a.domain` 这类行内盒仍有个别没合成出来。
5. **文字流累计高度**（books 395 / quotes 132 / apache 265 / postgres 246 / lwn 319 / danluu 264 / djangoproject 221）：
   整页高度差 15–300px，来自行高/字距/边距折叠的细小差（浮动块、`h1` 的 UA 外边距、`<small>` 等），
   大多数元素只是被父级 y 位移带偏（`rect.y` 仍是最大失败属性 5773 次）。
6. **floats/clear 与 flex 交互**（lobste.rs 755：`.voters` float 宽度与 `.details` 高度；quotes.toscrape 的 bootstrap 栅格）：浮动盒旁边文本行宽和高度还没对上。
7. **`details`/`summary` 内部盒宽**（lobste.rs）：closed details 的宽度引擎给 249、Chromium 50.7（`content-visibility: hidden` 的尺寸约束还没模拟）。

## 2027-01-02 第六轮：字体回退链与度量对齐（临时机 e09483，CAPY-410）

### 量出来的差异（Chromium 161 vs 引擎，16px、`The quick brown fox … 0123456789`）

| CSS family | Chromium 实际用的字体 | 引擎（改之前） | 结论 |
| --- | --- | --- | --- |
| `sans-serif` / `Arial` / `Helvetica` | Liberation Sans | Liberation Sans | 一致 |
| `serif` / `Times New Roman` | Liberation Serif | Liberation Serif | 一致 |
| `monospace` | **DejaVu Sans Mono**（529.80） | Liberation Mono（528.09） | 差 1.7px，且行高 18 vs 19 |
| `system-ui` | DejaVu Sans | DejaVu Sans | 一致 |
| `DejaVu Sans` / `DejaVu Serif` | DejaVu Sans / DejaVu Serif | 没内置 DejaVu Serif；canvas 路径被改写成 Liberation Sans | 宽度差 57px |
| `Verdana` / `Tahoma` | 没装 → 落到栈里下一个 generic（Liberation Sans） | 被别名成 DejaVu Sans | 差 57px |
| `Georgia` | 没装 → Liberation Serif | Gelasio/DejaVu Serif | 差 10px |
| `Segoe UI` / `Consolas` | 没装 → Liberation Sans / Mono | Carlito / Cousine | 差 20–42px |
| 任何没装的名字且栈里没有 generic | 默认字族 = Liberation Serif | `resolve_font_family` 兜底 Liberation Serif | 一致（改后） |

两个结构性毛病：

1. **别名表在瞎猜**：`font_family_lookup_candidates` 把 Verdana/Tahoma/Georgia/Segoe UI/Consolas 等
   映射到「长得像」的字体，Chromium 不这么干——fontconfig 只有 Arial↔Liberation Sans、
   Times↔Liberation Serif、Courier↔Liberation Mono 这几组度量兼容别名，其余没装的名字一律跳过。
2. **canvas 与布局两套解析**：`BundledCanvas::resolve` 的白名单只认 6 个字族名，其余落到
   `bundled_family_for_css_token` 的旧规则（`contains("sans")` 之类），所以 `ctx.measureText('"DejaVu Sans"')`
   拿到的是 Liberation Sans 的宽度，和同一页 DOM 里的宽度不一样。

### 引擎侧改法（`rust/obscura-kernel/font_patch.py` 新增幂等段，marker `__OBSCURA_FONT_CHROMIUM_FALLBACK__`）

- 内置字体加 6 个面：`DejaVu Sans Mono`（regular/bold/oblique/boldoblique）和 `DejaVu Serif`（regular/bold），
  源文件放在 `rust/obscura-kernel/fonts/`，由补丁脚本拷进 `crates/obscura-render/assets/` 并写 provenance。
  `BUNDLED_TEXT_FONTS` 14 → 20。
- `bundled_family_for_css_token` 改成唯一一张「Chromium on Linux」表：generic + fontconfig 度量别名，
  没装的名字返回 `None`（交给栈里下一个 token，兜底 Liberation Serif）。
- `font_family_lookup_candidates`（宿主机字体目录开启时的候选链）改成以同一张表打头，
  再补 metric-compatible 备选（monospace → Liberation Mono、sans-serif → Arimo/DejaVu Sans …）。
- `bundled_font_bytes` / `bundled_face_metrics` / `text_input_width` / `textarea_columns_width`
  补上 `DejaVu Sans Mono`（ascent 1901 / descent 483 / lineGap 0，2048 upem）和 `DejaVu Serif` 分支，
  行高 `normal` 因此和 Chromium 对齐（16px monospace 19px）。
- `BundledCanvas::resolve` 的 family 白名单改成调 `bundled_family_for_css_token`，
  canvas 和布局走同一套解析。

### 复测工具

`python3 tools/font-metrics-diff.py --obscura-bin <obscura> [--browserleaks]`
逐字体栈对比 canvas 宽度、DOM 宽度、`line-height: normal` 行盒高度、220px 折行高度，并可抓
browserleaks Font Metrics / Unicode Glyphs 的文本输出。

### 复测结果（2027-01-02，临时机 e09483，同一 34 站 golden）

**字体度量探针**（`tools/font-metrics-diff.py`，Chromium 161 vs 引擎，16px）：

| family | Chromium canvas / DOM | 改前 canvas / DOM | 改后 canvas / DOM |
| --- | --- | --- | --- |
| `sans-serif` / `Arial` | 414.48 / 414.48 | 414.48 / 415 | 414.48 / 415 |
| `monospace` | 529.80 / 529.81（行高 19，折行 76） | 528.09 / 529（18 / 72） | **529.81 / 530（19 / 76）** |
| `system-ui` | 471.84 / 471.84 | 448.24 / 472 | **471.84 / 472** |
| `DejaVu Sans` | 471.84 / 471.84 | 414.48 / 472 | 414.48* / 472 |
| `DejaVu Sans Mono` | 529.80 / 529.81 | 414.48 / 529 | 414.48* / 530 |
| `DejaVu Serif` | 476.65 / 476.66 | 414.48 / 381 | 414.48* / 477 |
| `Verdana` / `Tahoma` | 414.48 / 414.48 | 475.40 / 472 | **414.48 / 415** |
| `Georgia` | 380.38 / 380.38 | 390.26 / 381 | **380.38 / 381** |
| `Segoe UI` / `Consolas` | 414.48 / 529.80 | 393.75 / 487.42 | **414.48 / 529.81** |

`*` 只剩 canvas 一处：stealth 下身份字体池（`__obscura_identity_fonts` / `profile_font_allowed`）仍然把
Linux 专属家族名（DejaVu/Liberation）按 Windows 身份挡掉；DOM 一边所有栈都对齐到 1px 内。
粗体/斜体的 canvas 与 DOM 也都一致（`bold monospace` 530.00 vs 528.09 这类差异消失）。

**34 站 golden**（同一套 `tools/layout_diff.py`，1280×800、`--wait-ms 800`）：

| 环境 | 页分类 | 2px 内元素 | 通过率 |
| --- | --- | --- | --- |
| r5 基线（DejaVu+Liberation，旧二进制） | 1/25/8/0 | 5570/12584 | 44.3% |
| r6 装字体（本轮二进制） | 1/27/6/0 | 5307/13455 | 39.4% |
| r6 不装 DejaVu（fontconfig 只留 Liberation） | 1/29/4/0 | 5807/15138 | 38.4% |

同一批 25 个计分页对齐比较：44.3% → 39.5%（-4.8pp）。变化集中在两页：

- `blog.rust-lang.org`（1765 元素）由 171 → 14：日期列 146 vs Chromium 156 的微小差把
  `table.post-list` 自动列宽带偏，标题列从 940 缩到 226，419 行整页高度翻倍。
- `pypi.org` 118 → 65（同类列宽/折行连锁）。
- 变好：`sqlite.org` 86 → 170、`postgresql.org` 105 → 120；`danluu.com` / `openbsd.org` /
  `lwn.net` 在补齐「默认 serif 兜底 = Liberation Serif」后恢复（中间一版曾因内置 DejaVu Serif
  被兜底优先选中而整体变宽 25%）。

结论：**字族匹配与字体度量已经和 Chromium 对齐（探针全绿），但页面级 golden 反而略降**——
原因是引擎的表格自动列宽对字宽极其敏感，之前 940 的结果是「错字宽 + 错列宽」互相抵消出来的。
下一步要么把表格自动列宽（`table-layout: auto` 的 max-content 列宽分配）按 Chromium 实现，
要么先在 1px 级字宽上与 Chromium 对齐（当前引擎 415 vs 414.48 的 0.5px 取整差也要修）。

### browserleaks 读数（同机、同二进制）

`python3 tools/font-metrics-diff.py --obscura-bin <obscura> --browserleaks`，
打开 https://browserleaks.com/fonts 取 `#fonts-metrics-output` / `#fonts-glyphs-output` / 两个 hash：

- Chromium：Font Metrics 文本有 13 组读数（`sans-serif, Arial, Arimo, Helvetica, Liberation Sans 4342,143`、
  `system-ui, DejaVu Sans, DejaVu Sans Light 4827,149`、`monospace 3790,149` …），
  Unicode Glyphs 表 22 行、hash `✔ 458e40c2`。
- Obscura：Unicode Glyphs 表同结构生成，hash 同为 `✔ 458e40c2`；**Font Metrics 文本框在 6s 内没填出来**
  （该面板先做字体探测再逐族量宽，还没排到），所以这一项只能算「结构一致、读数需下次复核」。

## 2027-01-02 flex/grid 专项轮（临时机 e8b8efc63863，CAPY-441）

本轮只做 flex / grid（不碰表格自动列宽、百分比 margin、浮动、SVG、文字流，那是 CAPY-412 的线）。
环境：新临时机全量装依赖后自编 obscura（release-dist，Debian 13，Chromium 156，DejaVu 字体已装），
34 站口径与 round-5 完全一致（同 UA、Chromium 不隐藏滚动条、1280×800、`--wait-ms 800`、`--timeout-ms 40000`）。

### 测法：把 34 站失败按 flex / grid 分类

量测用的 harness 副本额外收集了 `align-content` / `align-self` / `justify-items` / `justify-self` /
`flex-grow` / `flex-shrink` / `flex-basis` / `order` / `grid-template-rows` / `grid-auto-flow` /
`row-gap` / `column-gap`，并把每个元素按「自己的 display 是不是 flex/grid」和
「父级的 display 是不是 flex/grid」分成 `flex_container` / `flex_item` / `grid_container` /
`grid_item` / `other` 五桶（一个元素可同时入两桶），逐桶统计 2px 内通过率。

修前基线（本机，DejaVu，Chromium 156）：

| 桶 | 2px 内 / 总数 | 通过率 |
| --- | ---: | ---: |
| 全站元素 | 6692 / 15133 | 44.2% |
| `flex_container` | 467 / 912 | 51.2% |
| `flex_item` | 818 / 1716 | 47.7% |
| `grid_container` | 104 / 165 | 63.0% |
| `grid_item` | 2138 / 2320 | 92.2% |
| `other` | 3382 / 10463 | 32.3% |

### 引擎侧改动（`layout_patch.py` round-6，marker `__OBSCURA_LAYOUT_PARITY_R6__`，幂等）

**百分比 `gap` 的基准算错了**。原来 `row-gap` / `column-gap` 的百分比统一拿元素
**包含块（父级内容宽）**当基准解析（`dom.rs` 样式下行里 `inh.cb_width`），于是
`display:flex; width:500px; gap:5%` 的列间距算成 50px（5% × 1000，父级宽）而不是 24.9px（5% × 498 自身内容宽）。
按 CSS Box Alignment / Chromium 实测口径：

- `column-gap` 百分比 → 元素**自身内容盒宽**（弹 `padding`/`border` 之后）；
- `row-gap` 百分比 → 自身内容盒高，高度确定时才有值；不确定时（`flex-direction: column` 且 `height:auto`）为 0；
- 网格自动高度时 Chromium 用「不含 gap 的各行总高」当基准（本补丁未做这个二次迭代，见剩余差距）。

补丁把两项百分比 gap 的解析挪到 `dom.rs` 里 `child_cb_width` / `child_cb_height` 算完之后，
分别用 `child_cb_width` 和 `child_cb_height`（仅当本元素高度确定，否则 0）作基准。
不用百分比的值（`px`/`em`/`rem`/`vw`/`calc`）仍走原来的解析路径。

隔离探针（`tools/layout-diff/flexgrid-probes/`，Chromium 156 当参照、逐元素矩形比 2px）：

| 探针页 | 修前不一致 | 修后不一致 |
| --- | ---: | ---: |
| `01-gap-percent.html`（行/列 flex、grid、padding+border 下的百分比 gap） | 1 / 60 | **0 / 60** |
| `02-flex-grid-edges.html`（baseline、margin:auto、minmax、aspect-ratio、overflow 等） | 2 / 38 | **1 / 38** |
| `03-inline-flex-wrap.html`（inline-flex 原子在块流里折行） | 1 / 21 | 1 / 21 |
| `04-mixed-cases.html`（wrap-reverse、order、百分比 basis、grid-auto-flow 等） | 0 / 45 | 0 / 45 |

02 页剩下的 1 项、03 页的 1 项都不是 gap：见下面「剩余差距」。

### 34 站 golden 写前 / 写后

同一台临时机、同一份 Chromium/字体、同一口径，写前 / 写后两个二进制：

| 指标 | 修前（base） | 修后（R6） |
| --- | ---: | ---: |
| 页面分类（34） | PASS 1 / FAIL 29 / STRUCT 4 / ERROR 0 | PASS 1 / FAIL 27 / STRUCT 6 / ERROR 0 |
| 计分页元素-元素对 | 15133（30 计分页） | 13650（28 计分页） |
| 2px 内元素 | 6692 | 6130 |
| **元素通过率** | **44.2%** | **44.9%** |

两轮之间 nodejs.org、geeksforgeeks 两页从 FAIL 漂成 STRUCT（页面内容/出口网络漂移，不计分），
所以整表数字不可直接比。**只取两轮都计分的 28 个页面**对比：

| 指标（共同 28 计分页） | 修前 | 修后 |
| --- | ---: | ---: |
| 元素-元素对 | 13647 | 13650 |
| 2px 内元素 | 6129 | 6130 |
| 元素通过率 | 44.9% | 44.9% |
| `flex_container` | 421 / 730 = 57.7% | 421 / 730 = 57.7% |
| `flex_item` | 742 / 1375 = 54.0% | 742 / 1375 = 54.0% |
| `grid_container` | 99 / 157 = 63.1% | 99 / 157 = 63.1% |
| `grid_item` | 2075 / 2235 = 92.8% | 2075 / 2235 = 92.8% |

也就是：**这 34 个站点上没有页面用到百分比 `gap`**，补丁在真站上的 delta 只有 rfc-editor 的 +1 个元素；
flex/grid 的尺寸算法在这批站点上已经和 Chromium 基本对齐，探针页能证明的 gap 缺陷在真站上不出现。
结果文件：`bench/layout-results/golden-2027-01-02-fg-base.{json,md}` /
`golden-2027-01-02-fg-r6.{json,md}`（带上面的分桶统计）。

### 剩余差距分类（本轮实测，按来源归到别的线）

1. **页面级纵向位移（占了 flex/grid 失败的大头）**：danluu 258、mozilla.org 202、MDN 137 等页的 flex/grid
   失败都是「`rect.y` 整体偏 20–100px」，源头是文字流/行高/浮动/表格在别处的高度差（CAPY-412 的线）；
   元素自身尺寸和 Chromium 一致。
2. **SVG 子元素 0 尺寸（rfc-editor 54、nodejs、freebsd）**：`<svg>` 里的 `<path>/<g>` 和
   flex 项里的 inline `<svg>`（go.dev `Footer-listItem` 宽差 18px、lobste.rs `.upvoter` 宽差 12.2px）
   都是 SVG 子元素几何没有盒（CAPY-412 的线）。
3. **行内原子盒（nodejs 页脚 10 个 `inline-flex` 链接）**：引擎把 10 个原子放一行、边距也没算进折行，
   Chromium 折成两行居中；属于 inline 布局那条线（`inline.rs` 的原子行内盒）。
4. **CSS 级联没匹配到（MDN 的 `mdn-language-switcher` 宽 260 vs 132.5、`white-space: nowrap` 没继承到；
   pypi 的 `nav` 读不到 `flex-shrink: 0`）**：是样式匹配/媒体查询那条线，不是 flex 算法。
5. **flex `align-items: baseline`**：探针 02 里两项字号不同（20px / 10px）时第二项 y 差 4px ——
   taffy 0.12 的叶节点没有文字基线（`LeafMeasure` 只回尺寸），要在 taffy 里加基线接口才能对齐；
   这轮没做。
6. **grid 自动高度下的百分比 `row-gap`**：Chromium 用「不含 gap 的各行总高」当百分比基准（所以
   `grid-auto-rows` 场景要二次布局才知道），这轮把不确定高度按 0 处理，和 Chromium 在
   「显式高度或行高固定」时一致，自动高度时会偏小。

## 2027-01-02 flex/grid 第 7 轮：flex baseline + grid 自动高度百分比 row-gap（临时机 e8b8efc63863，CAPY-461）

在 round-6（CAPY-441）基础上补齐报告里列出的两个 flex/grid 真缺陷，改动仍是只走引擎侧
`rust/obscura-kernel/layout_patch.py`（round-7 两段，marker
`__OBSCURA_LAYOUT_PARITY_R7_BASELINE__` / `__OBSCURA_LAYOUT_PARITY_R7_GRID_GAP__`，幂等）。

### 引擎侧改法

| 缺口 | 修法 |
| --- | --- |
| flex `align-items: baseline` 把文本项按底边对齐（探针差 4px） | `vendor/taffy/src/tree/taffy_tree.rs` 给 `LeafMeasure` 增加 `measure_with_baseline` / `measure_with_block_context_and_baseline`；`compute/leaf.rs` 把叶节点第一基线写进 `first_baselines.y`；`compute/block.rs` 把首个 in-flow 文本子块的基线传回块容器；`inline.rs` 用 cosmic-text 第一行 `run.line_y` 作文本叶子的基线（替换元素仍回落到下边框边） |
| grid 自动高度下百分比 `row-gap` 被当成 0 | `dom.rs` 新增 `apply_grid_percentage_row_gaps()`：第一次布局得到「不含 gap 的行总高」当百分比基准，再把解析出的 gap 写回 taffy 并钉住容器第一遍的 auto 高度重跑布局。与 Chromium 实测一致：`grid-auto-rows:50px` ×3 行、`row-gap:10%` → 行距 15px、容器高仍 150px；显式高度、padding+border、min-content、flex column auto 高度与嵌套 grid 都按同一口径 |

### 隔离探针（Chromium 156 参照，逐元素 2px 内 / 总元素）

新增 `tools/layout-diff/flexgrid-probes/05-grid-rowgap-percent.html` 与 `06-flex-baseline.html`：

| 探针页 | round-6（写前） | round-7（写后） |
| --- | ---: | ---: |
| `01-gap-percent.html` | 60 / 60 | 61 / 61 |
| `02-flex-grid-edges.html` | 37 / 38 | **39 / 39** |
| `03-inline-flex-wrap.html` | 20 / 21 | 21 / 22 |
| `04-mixed-cases.html` | 45 / 45 | 46 / 46 |
| `05-grid-rowgap-percent.html` | 23 / 39 | **39 / 39** |
| `06-flex-baseline.html` | 5 / 25 | **23 / 25** |

06 页剩 2 项都是 `scrollHeight`（大字号文本行盒比 Chromium 多 5–8px），与 baseline 位置对齐无关。

### 34 站 golden 写前 / 写后

同一台临时机、同一份 Chromium 156 + DejaVu、`--wait-ms 800 --timeout-ms 40000`，
34 个 URL 取自 CAPY-441 基线 JSON（当前 main 的 `real-sites.txt` 已扩到 94 站，本轮回退用 34 站口径）：

| 指标 | 修前（round-6 二进制） | 修后（round-7 二进制） |
| --- | ---: | ---: |
| 页面分类（34） | PASS 1 / FAIL 26 / STRUCT 7 / ERROR 0 | PASS 1 / FAIL 26 / STRUCT 7 / ERROR 0 |
| 计分页元素-元素对 | 6116 / 13193 = **46.4%** | 6116 / 13190 = **46.4%** |
| `flex` 桶（同一 27 计分页） | 2878 / 5766 = 49.9% | 2878 / 5763 = 49.9% |
| `grid` 桶（同一 27 计分页） | 1998 / 2255 = 88.6% | 1998 / 2255 = 88.6% |

两轮没有页面分类漂移；`lobste.rs` 总元素数少 3 个（结构漂移），通过元素数完全相同。
结论：和 round-6 一样，这 34 个站点没有页面使用 `align-items: baseline` 或自动高度百分比 `row-gap`，
真站数字不动；隔离探针证明两个缺陷已经修掉。结果文件：
`bench/layout-results/golden-2027-01-02-fg-r7-base.{json,md}` / `golden-2027-01-02-fg-r7.{json,md}`。

## 2027-01-02 第 8 轮：SVG 子元素几何 + 折行行内片段（临时机 e8b8efc63863，CAPY-481）

只改引擎侧 `rust/obscura-kernel/layout_patch.py`（round-8 两个独立 marker，幂等：
`__OBSCURA_LAYOUT_PARITY_R10_SVG__` / `__OBSCURA_LAYOUT_PARITY_R10_OPS__` /
`__OBSCURA_LAYOUT_PARITY_R10_JS__` / `__OBSCURA_LAYOUT_PARITY_R10_INLINE__`；R8/R9 已被别的线占用，这轮用 R10 前缀）。

### 引擎侧改法

| 缺口 | 修法 |
| --- | --- |
| SVG 子元素几何全为 0×0（`<svg>` 里的 `<rect>/<circle>/<g>/<line>/<polygon>/<path>` 查不到盒） | `paint.rs` 新增 `PreparedRender::svg_element_rect()`：把最近的 `<svg>` 子树按「CSS 使用尺寸」序列化（根节点 width/height 换成布局后的内容盒 px，目标节点挂合成 id），交给 usvg 解析后用 `abs_bounding_box()` 拿到含 viewBox / preserveAspectRatio / transform 的用户坐标盒，加回 svg 内容盒原点和 svg 根自身的 CSS transform；`ops.rs` 的 `op_layout_geometry` 在节点没有 CSS 盒时回落到它（`clientWidth/clientHeight` 记 0，`getClientRects()` 返回这一个盒子） |
| SVG 的 CSSOM 指标和 Chromium 不一致 | `bootstrap.js`：`offsetWidth/offsetHeight` 对 `SVGElement` 返回 `undefined`（Chromium 的 SVG 没有 HTMLElement 的这两个属性）；非根 SVG 元素的 `clientWidth/clientHeight/scrollWidth/scrollHeight` 返回 0 |
| 折行的行内元素多出一个跨两行的零宽片段（`<a>/<span>` 的 rect 高度变成两行，把每个折行段落的行内标签都撑大） | `inline.rs` 的 `inline_owner_line_fragments()`：非空行内 owner 只有在当前视觉行确实包含它范围内的 glyph 时才生成片段，避免 wrap 正好落在 owner 边界时相邻行各多一条 0 宽片段 |

### 隔离探针（Chromium 156 + DejaVu，逐元素 2px 内 / 总元素）

新增 `tools/layout-diff/flexgrid-probes/07-svg-child-size.html`（rect/circle/g/line/polygon/path，
含 viewBox、translate、inline svg 与 flex 里的 svg）和 `08-inline-atomic-wrap.html`
（折行行内链接、`inline-flex` 页脚、`inline-block` 卡片、居中行）：

| 探针页 | 写前（main #141 二进制） | 写后（round-8 二进制） |
| --- | ---: | ---: |
| `01-gap-percent.html` | 61 / 61 | 61 / 61 |
| `02-flex-grid-edges.html` | 39 / 39 | 39 / 39 |
| `03-inline-flex-wrap.html` | 21 / 22 | 21 / 22 |
| `04-mixed-cases.html` | 46 / 46 | 46 / 46 |
| `05-grid-rowgap-percent.html` | 39 / 39 | 39 / 39 |
| `06-flex-baseline.html` | 23 / 25 | 23 / 25 |
| `07-svg-child-size.html`（新增） | 4 / 18 | **18 / 18** |
| `08-inline-atomic-wrap.html`（新增） | 21 / 29 | **27 / 29** |

07 写前 SVG 子元素全为 0×0（`offsetWidth` 在 svg 根上还和 Chromium 不一致），写后 18/18 PASS；
08 修掉折行行内元素的跨行零宽片段后，从 21/29 到 27/29，剩下 2 项是 `inline-flex` 文本宽度被
`ceil` 到整像素后 5 个链接累加的 2.8px 误差（不是折行错误）。旧探针 01–06 数字完全不变，无退化。

### 34 站 golden 写前 / 写后（同机、Chromium 156 + DejaVu，同 CAPY-461 口径）

同一台临时机 e8b8efc63863，`--wait-ms 800 --timeout-ms 40000`，34 个 URL 取自 CAPY-461 基线 JSON 的
`config.urls`。因为部分站点本身按请求返回不同内容，写前/写后各用同一旧/新二进制重新跑了一遍：

| 指标（全 34 站） | 写前（main #141 二进制） | 写后（round-8 二进制） |
| --- | ---: | ---: |
| 页面分类（34） | PASS 1 / FAIL 26 / STRUCT 7 / ERROR 0 | PASS 1 / FAIL 27 / STRUCT 6 / ERROR 0 |
| 计分页元素-元素对 | 6670 / 13500 = 49.4% | 6209 / 13594 = 45.7% |

全量数字受 3 个动态站点（news.ycombinator、nodejs.org、geeksforgeeks）页面分类在两次加载间抖动影响
（HN STRUCT→FAIL、nodejs FAIL→STRUCT、geeksforgeeks STRUCT→FAIL）。只看两次都在计分的 **26 个共同页**
（元素对数两边都是 12413，口径完全一致）：

| 指标（26 个共同计分页） | 写前 | 写后 |
| --- | ---: | ---: |
| 元素-元素对 | 6115 / 12413 = 49.3% | **6200 / 12413 = 49.9%** |
| `svg` 桶 | 179 / 425 = 42.1% | **249 / 425 = 58.6%** |
| `flex` 桶 | 2878 / 5765 = 49.9% | 2892 / 5765 = 50.2% |
| `grid` 桶 | 1998 / 2255 = 88.6% | 1998 / 2255 = 88.6% |
| `table` 桶 | 282 / 2133 = 13.2% | 282 / 2133 = 13.2% |
| `text-flow` 桶 | 600 / 975 = 61.5% | 601 / 975 = 61.6% |
| `float` 桶 | 178 / 860 = 20.7% | 178 / 860 = 20.7% |

8 个页面通过元素变多、0 个页面变少：example.com 0→5、MDN 314→318、iana.org 89→90、go.dev 441→449、
djangoproject 43→47、postgresql 105→110、apache 295→303、freebsd 483→533（nodejs 在新一轮为
STRUCT，但元素通过数 555→626）。结果文件：
`bench/layout-results/golden-2027-01-02-fg-r8-base.{json,md}`（写前）与
`bench/layout-results/golden-2027-01-02-fg-r8.{json,md}`（写后）。
