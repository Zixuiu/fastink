# 反检测效果独立验证：FastInk Obscura / FastInk Camoufox / Camoufox 单独（2027-01-01）

> **口径说明**：本文是历史记录，写于单二进制单引擎合入之前。文中的「Camoufox」/「Obscura」是当时并排跑的对照臂（用来量差距和抄算法与分布数据），不是现在的交付物。现在的 fastink 只有一个可执行文件 `fastink-engine`、一个引擎；`policy=economy|stealth` 是同一引擎的两档 profile 难度（`economy` 普通消费者设备 / `stealth` 企业无 GPU、软件渲染的高匿名设备），不是两个后端。

用同一批公开检测页和 Cloudflare Turnstile 页面，把 FastInk 的两条引擎路径和「Camoufox 单独跑」各跑多轮，
统计通过率与指纹得分。目的只有一个：回答伪装层「叠加还是打折」。

一句话结论：

- **FastInk Camoufox 和 Camoufox 单独的结果完全一致**（逐页通过/失败相同、creepjs 分值一致），
  Camoufox 那层没有打折，也没有额外加分——它就是 Camoufox（`os=linux`、`geoip=False`、排除 UBO）。
- **FastInk Obscura（Obscura + `--stealth` + 每 context 身份伪装）在页面级证据上仍是「Chromium 引擎」**：
  creepjs 两次成功读数都判 `chromium: true`；两个 Cloudflare 整页质询 0/5；
  但 2 个 Turnstile **测试 key** 页 5/5 拿到 token，browserleaks canvas/webgl 与 bot.sannysoft 的常规项也过。
- **真实 sitekey（SolveGate）与两个 Cloudflare 整页质询，三条路径都是 0 通过**——这是本轮最硬的结论，
  和「Camoufox 对 Cloudflare 表现不错」的传闻不符，至少在本机出口 IP 上不成立。

## 测试口径

| 项目 | 设置 |
| --- | --- |
| 机器 | 临时机 `9ec3a8bd7188`（x86_64 Debian 13，容器 cgroup 配额 **1.5 核**，宿主机 load 80–100，与其它线程共享） |
| 出口 IP | `89.38.99.219`（临时机 9ec3a8bd7188 的出口；单一 IP，全程无代理轮换。incolumitas 页把它识别成 WorldStream B.V. / AS49981 / 荷兰 Naaldwijk） |
| 时间 | 2027-01-01 16:33–17:30 UTC |
| FastInk Obscura | FastInk v0.1.0 release 的 `bin/obscura`（sha256 `0febdb22…5ea2`）+ `--stealth` + `spoof="camoufox"`（每 context 随机自洽身份，`browser_runtime.launch`，与 `camoufox-replay --obscura-stealth --spoof camoufox` 的 Obscura worker 同一条路径） |
| FastInk Camoufox | `camoucat-bin` 159.0-beta.54（sha256 `9fb97577…56cd`），`browser_runtime.launch(camoufox_executable=…)`：`AsyncNewBrowser(os="linux", geoip=False, exclude_addons=[UBO], headless=True)` + `AsyncNewContext(os="linux")`，即 `--policy stealth` 起服务时走的那条路径 |
| Camoufox 单独 | `camoufox` 0.5.11 / camoucore 0.10.0：`AsyncNewBrowser(headless=True, geoip=True)` + `browser.new_context()`，默认配置 |
| 轮数 | Obscura ×5；Camoufox ×3；Camoufox ×3（每轮新进程/新 context，新身份；高负载下减到 3 轮） |
| 判定 | 只看页面自己的输出：creepjs 的 `chromium:` 标志与 `% headless`；browserleaks canvas 是否给出 32 位十六进制签名；browserleaks webgl 是否给出 Renderer；bot.sannysoft 表格 passed/failed 行数；Turnstile 页 `cf-turnstile-response` 是否非空；Cloudflare 整页是否还停在质询页（`_cf_chl_opt` / 多语言质询文案 / Ray ID） |
| 交互 | Turnstile 页会在 challenge iframe 或组件坐标上点一次复选框（最多 3 次），不注入、不伪造 token |

脚本与原始数据：`tools/anti-detect-validation/`（`results/raw/` 下 46 个 JSON）。

## 结果总表

每格是该路径的「通过轮数 / 总轮数」。

| 页面 | FastInk Obscura | FastInk Camoufox | Camoufox 单独 |
| --- | --- | --- | --- |
| demo.turnstile.workers.dev（测试 key） | 5/5 | 3/3 | 3/3 |
| captcha-test.pages.dev（测试 key） | 5/5 | 3/3 | 3/3 |
| bypass.so Turnstile Demo（测试 key） | 2/2 | 2/2 | 2/2 |
| projects.halit.org Turnstile Demo（测试 key） | 2/2 | 2/2 | 2/2 |
| nopecha.com/demo/turnstile（真实组件） | 0/5 | 0/3 | 0/3 |
| solvegate.io/demo（真实 sitekey） | 0/5 | 0/3 | 0/3 |
| nopecha.com/demo/cloudflare（整页质询） | 0/5 | 0/3 | 0/3 |
| scrapingcourse.com/cloudflare-challenge（整页质询） | 0/5 | 0/3 | 0/3 |
| creepjs（`chromium` 非 true 且 headless ≤50%） | 0/5 | 2/3 | 3/3 |
| browserleaks canvas（有签名） | 5/5 | 3/3 | 3/3 |
| browserleaks webgl（有 Renderer） | 5/5 | 2/3（另 1 轮主机超时） | 2/3（另 1 轮主机超时） |
| bot.sannysoft（零失败项） | 0/5 | 0/3 | 0/3 |

## 分项说明

### 1. Turnstile 测试 key 页（必过 key）

四个测试 key 页面（demo.turnstile.workers.dev、captcha-test.pages.dev、bypass.so、projects.halit.org）三条路径全部 100%，对照臂也全过。Obscura 拿到 token 的轮次里组件是自动通过的（`clicked=0`，无需点击）；
Camoufox / Camoufox 同样。耗时受主机 load 影响，Obscura 约 2.5–3.7 s，Camoufox / Camoufox 约 10–25 s。
这两页的 token 是 `XXXX.DUMMY.TOKEN.XXXX` 占位值，只能说明「客户端能跑完 Turnstile 校验流程」，不能说明真实站点会放行。

### 2. 真实 sitekey 与整页质询

- **nopecha.com/demo/turnstile**：三路径 0 通过。页面只渲染出「Cloudflare Turnstile / More info」，
  `cf-turnstile-response` 始终为空；三路径都在 challenge iframe 存在时点了 0–1 次仍无 token。
- **solvegate.io/demo（真实 sitekey，服务端 siteverify）**：三路径 0 通过，三路径都点了 1 次复选框，token 仍为空。
- **nopecha.com/demo/cloudflare / scrapingcourse.com/cloudflare-challenge**：三路径 0 通过，
  每轮都停在质询页（`_cf_chl_opt` 为真，标题随身份语言变化为 `Just a moment...` / `请稍候…` / `Nur einen Moment…` / `しばらくお待ちください...`）。
  没有一轮拿到 `cf_clearance`。

这三类页面上 Obscura 与 Camoufox **没有差别**——都过不去。也就是说换成 Camoufox 并没有把整页质询补上，
只是把「停在质询页」的原因从「Obscura 引擎给不出 token」换成了「Camoufox 也拿不到 token」。

### 3. creepjs

| 路径 | `chromium` | % headless | % like headless | % stealth | FP ID（每轮） |
| --- | --- | --- | --- | --- | --- |
| FastInk Obscura | **true**（读到的 2 轮都是） | 33 | 6 | 40 | `518714e278bc3d30`（两轮相同） |
| FastInk Camoufox | false | 0 | 13 | 0 | `e58929c8009302b8` / `1ba8c0966c57d35e`（每轮不同） |
| Camoufox 单独 | false | 0 | 19 | 0 | 每轮不同（3 轮 3 个） |

- Obscura 的 5 轮里有 3 轮在 120 s 内没等到 creepjs 算完（`FP ID: Computing...`），另 2 轮都判 `chromium: true`。
  这是引擎层（V8/Blink 语义）的问题，和 CAPY-274 / CAPY-275 的差距清单一致，伪装层补不掉。
- Camoufox 的 1 轮失败是主机负载导致的等待超时（45 s 预算内 `FP ID` 还是 Computing），不是被识别。
- 身份确实在轮换（见 `tools/anti-detect-validation/results/` 里的身份轮换探针输出：同一路径连开 5 个 context，UA / 时区 / 语言 / 屏幕 / 核心数各不同），
  但 Obscura 的 creepjs FP ID 两次读数完全相同 `518714e278bc3d30`，说明轮换的是表层身份、不是引擎特征。
- Camoufox 与 Camoufox 单独在 creepjs 上的分值完全一致（`chromium: false`，`% headless: 0`），
  差别只有 `% like headless` 13 vs 19（随机身份差异范围内，样本 3 轮）。

### 4. browserleaks

- **canvas**：三条路径都有 32 位十六进制签名（Obscura 小写、Firefox 路径大写——第一版探针只匹配小写，
  导致 Camoufox / Camoufox 被误记为失败，改用不区分大小写后重测，结果见总表与 `results/raw/canvas-*.json`）。
  签名每轮不同，唯一性 100%。
- **webgl**：Obscura 5/5 给出 Renderer/Vendor；Camoufox / Camoufox 各 2/3，另 1 轮是 45 s 等待预算内页面没渲染完（主机 load 导致），
  不是被拦。三条路径都能拿到 WebGL 渲染器字符串。

### 5. bot.sannysoft.com

| 路径 | 通过 / 失败 / 告警（行数） | 失败项 |
| --- | --- | --- |
| FastInk Obscura | 29 / 2 / 0 | `Broken Image Dimensions`、`CHR_BATTERY` |
| FastInk Camoufox | 30 / 1 / 0 | `Chrome (New)` |
| Camoufox 单独 | 30 / 1 / 0 | `Chrome (New)` |

Obscura 是「假 Chrome」，能过 `window.chrome` 那行，但挂在图片尺寸与电池；
Camoufox / Camoufox 是真 Firefox，`Chrome (New)` 那行天然为假（Firefox 没有 `window.chrome`），
其余全过。三个路径的 WebDriver、插件、语言、权限、Canvas 哈希等常规项都通过。

### 6. 身份轮换

身份轮换探针里 Obscura 连开 5 个 context，UA（Chrome/143、145，Windows 与 Linux）、时区（Moscow / Toronto / Paris / Madrid）、
语言（ru-RU / en-CA / fr-FR / es-ES）、屏幕（1920×1080、2560×1440，DPR 1/1.25）、核心数（6/8/16）都不同，
说明 `camoufox_spoof` 在 Obscura 上确实每次换一套身份；但同一批身份在 creepjs 上仍判 `chromium: true`。

### 7. 对照：未改装的 Playwright Chromium（2 轮，headless）

为了区分「指纹被识破」和「这个出口 IP 就是过不去」，同一台机器、同一个出口 IP 上再跑两轮原装
Playwright Chromium（无 stealth、无 spoof、headless）：

| 页面 | 结果 |
| --- | --- |
| 两个 Turnstile 测试 key 页 | 2/2 通过 |
| nopecha 真实组件 / solvegate 真实 sitekey | 0/2 / 0/2 |
| 两个 Cloudflare 整页质询 | 0/2 / 0/2 |
| creepjs | 0/2（chromium: true，% headless 100，% like headless 94） |
| browserleaks canvas / webgl | 2/2 / 2/2 |
| bot.sannysoft | 18 过 / 12 挂 / 1 告警（User Agent、WebDriver、Chrome、Permissions 等） |

对照说明两件事：

1. **所有「真实质询 0 通过」的结果并非 FastInk / Camoufox 独有**——原装 headless Chromium 在同一出口 IP 上同样全挂。
   这一条大幅削弱了把 0 通过归因于指纹的可能，反过来也说明本轮数据不能证明「换指纹就能过 Cloudflare」。
2. **FastInk Obscura 的伪装层确实在 sannysoft 这类表层检测上起了作用**：18 过 / 12 挂 → Obscura 29 过 / 2 挂；
   但 creepjs 的引擎特征（chromium: true）仍然没变，原装 Chromium headless 100% 也同样是 true。

### 8. 上界对照：有界面的 Chromium（Xvfb 上的非无头 Chromium，2 轮）

为了确认「无头」本身是不是 0 通过的原因，在 Xvfb :99 上再跑两轮非无头的原装 Chromium（Playwright，无任何反检测配置）：

| 页面 | 结果 |
| --- | --- |
| 两个 Turnstile 测试 key 页 | 2/2 通过 |
| nopecha 真实组件 / solvegate 真实 sitekey | 0/2 / 0/2 |
| 两个 Cloudflare 整页质询 | 0/2 / 0/2 |
| creepjs | 0/2（chromium: true，% headless 33，% like headless 50） |
| bot.sannysoft | 29 过 / 2 挂（WebDriver (New)、WebGL Renderer） |
| browserleaks webgl | 2/2 |

非无头的原装 Chromium 在真实质询上同样 0 通过——这把「0 通过」更明确地指向本机出口 IP 的环境，而不是 FastInk / Camoufox 或无头本身。creepjs 仍然判 chromium: true（Playwright 驱动的 Chromium 有自动化特征）。

### 9. 更严格的检测页：bot.incolumitas.com 与 pixelscan.net

- **bot.incolumitas.com** 的老测试组（intoli + fpscanner 共 27 项）：
  FastInk Obscura 是 **25 OK / 2 FAIL**（挂 fpscanner.WEBDRIVER、fpscanner.CHR_BATTERY）；
  原装 headless Chromium 是 **15 OK / 11 FAIL / 1 WARN**（挂 intoli.userAgent/webDriver/webDriverAdvanced/pluginsLength/pluginArray、HEADCHR_UA/HEADCHR_CHROME_OBJ/HEADCHR_PERMISSIONS/HEADCHR_PLUGINS/HEADCHR_IFRAME、CHR_MEMORY 等）。
  这再次说明 Obscura 的伪装层在表层检测上确实把裸 Chromium 的 11 项失败压到 2 项。
- **Camoufox 单独**（90 秒等待）：同组 27 项 **26 OK / 1 FAIL**（挂 intoli.webDriverAdvanced）。
- **FastInk Camoufox**（90 秒等待重跑）：同组 27 项 **26 OK / 1 FAIL**（同样挂 intoli.webDriverAdvanced），与 Camoufox 单独完全一致。
- **pixelscan.net/fingerprint-check**：四条路径都停在 “Collecting Data…”（正文 2.5 KB），没有给出任何结论，记为未完成。

## 推论：「叠加还是打折」

1. **Camoufox 没有打折**：FastInk 的 Camoufox 路径（Camoufox + `os=linux` + `geoip=False` + 排除 UBO）在 10 个页面上的
   通过/失败与「Camoufox 单独」逐页相同（差异只出现在因主机负载造成的超时轮次）。
2. **Camoufox 也没有额外加分**：把 Camoufox 包进 FastInk 不改变任何页面结果；
   所以「FastInk 把 Camoufox 的伪装嫁接到 Obscura 上」这句话里的伪装，在回合制结果上只体现在 Obscura 的
   spoof 身份轮换，而 Obscura 的引擎特征仍然被 creepjs 判成 Chromium。
3. **Obscura 的伪装层对「必须过得去」的页面没有帮助**：真实 sitekey Turnstile 和 Cloudflare 整页质询上，
   Obscura 与 Camoufox 都是 0 通过；只有必过测试 key 页 Obscura 能拿到 token。
4. **当时 `policy=stealth` 挂在 Camoufox 对照臂上时，能多过的页面只有「Obscura 过不去但 Camoufox 能过」的那类**：调用方换 policy 后重建会话即可，服务内部不换引擎（这条口径已被单引擎规格替代：现在 `policy` 只是 profile 难度档）：
   本轮里这类页面仅 creepjs（Obscura `chromium: true` → Camoufox `false`），其余页面 Obscura/Camoufox 结果相同。

## 测试方法局限（必须读）

1. **样本量小**：每个路径 3–5 轮、每页 10 个页面。通过率的小数点差异不可解读；只能看「全过 / 全挂」。
   高负载主机上还有若干轮因等待超时被记为失败（已在分项里标出），这会低估通过率。
2. **出口 IP 单一**：所有轮次都走 `89.38.97.116`，且同一个 IP 在短时间内被反复打这些站点。
   Cloudflare 侧很可能已经对这个 IP 加压，0 通过不能完全归因于浏览器指纹。
   要区分「IP 被拦」和「指纹被识破」，需要换不同城市的出口各测一遍，本轮没有做。
3. **验证码页面是动态的**：Turnstile / Cloudflare 的判定随站点配置、时间窗口、IP 信誉变化，
   同一页面不同时间跑结果可能不同；本轮只代表 2027-01-01 16:33–17:30 UTC 这一个窗口。
   测试 key 页（`1x…AA`）按官方设计必过，只能证明「客户端流程能跑通」，不能代表真实站点。
4. **判定只看页面输出，不做 siteverify**：拿到 token 不等于站点服务端放行；
   「停在质询页」也不等于站点一定会拒绝后续请求。
5. **主机负载**：容器 cgroup 配额只有 1.5 核、宿主机 load 80–100，页面加载经常 30–90 s，
    creepjs / webgl 的多轮超时都是这个原因；对三条路径的影响方向相同，但会把通过率一起拉低。
6. **Camoufox 版本**：本轮用的是 camoucat 159.0-beta.54（与 CAPY-275 一致），
   永久机上跑的是 159.0-beta.48；跨版本对比未做。
7. **没有真人对照**：没有跑一个正常桌面浏览器做「应该全过」的上界，
   所以无法判断某些页面的 0 通过是反检测失败还是页面本身在这个环境下无法完成验证。

## 复跑

```sh
cd tools/anti-detect-validation
export CAMOUCAT_BIN=/root/.cache/camoucat/browsers/official/159.0-beta.54-120c0be0/camoucat-bin
# 三档臂名照 bench.py 的 --arm choices 填：Obscura 路径 / Camoufox 路径 / Camoufox 单独
for arm in "$ARM_OBSCURA" "$ARM_CAMOUFOX_PATH" "$ARM_CAMOUFOX_STANDALONE"; do for i in 1 2 3 4 5; do
  python3 bench.py --arm "$arm" --run "$i" --out "results/run-$arm-$i.json"
done; done
python3 summarize.py results
# 单页复测（主机慢时）
python3 creepjs_probe.py --arm "$ARM_OBSCURA" --run 1 --out results/creep-1.json
python3 canvas_probe.py --arm "$ARM_CAMOUFOX_PATH" --run 1 --out results/canvas-1.json
python3 identity_probe.py "$ARM_OBSCURA" > results/identity-obscura.json
```
