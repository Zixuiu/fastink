# 参与贡献 FastInk

FastInk 是一个 **单二进制、单引擎** 的反检测渲染服务。下面几条是硬约束，不满足的 PR 不合并，也不讨论折中方案。

## 硬性拒收条款

1. **Camoufox 只贡献算法和分布数据，不贡献二进制。**
   Camoufox / Camoucat 的伪装思路、prefs 与补丁算法、OS / GPU / 分辨率 / locale / 字体分布表，可以学、可以对齐、可以把数据搬过来；但仓库里不放 Camoufox / Camoucat 的可执行文件，也不在运行时把它拉起来。
2. **任何 PR 里出现 `Command::new("camoufox")` 一律直接拒。**
   等价的写法同样拒：`Command::new("camoucat")`、拉起被改过的 Firefox 二进制、`exec` 一个外部浏览器来"兜底"。这不是风格问题，是项目定位问题。
3. **单引擎（服务端单二进制）。** 交付物是服务端一个可执行文件 `fastink-engine` 加它按需拉起的同源引擎 `obscura`，只有一套引擎（Obscura 内核）。不许加"引擎没搞定就换别的浏览器顶上"的路径。
4. **`policy` 不是引擎开关。** `economy` / `stealth` 是同一引擎的两档 profile 难度（见 README），不是两套后端；不要在文档或代码里把它写成"换引擎"。
5. **第三方数据与补丁必须署名。** 搬运或对齐第三方数据、参数表、补丁时，同一提交里同步更新 [NOTICE.md](NOTICE.md)（来源项目、许可证、用到的部分、是否分发二进制）。

## 三条红线（写死，不讨论、不例外）

1. **不许 spawn 外部浏览器。** 任何代码路径都不许拉起第二个浏览器进程：`chromium` / `chrome` / `firefox` / `camoufox` / `camoucat` / Playwright / Puppeteer / CDP 连外部 Chrome，全都不行；`Command::new(...)`、`std::process::Command`、`subprocess`、`execve` 起浏览器的 PR 直接拒。运行时只有 `fastink-engine` 和它自己的引擎进程，`ps` 里多出任何外部浏览器进程就是回归，CI 的 `source-guard` / `binary-guard` 会直接红。测试和基准也不许拿外部浏览器当参照物。
2. **不许用 JS 注入伪装身份。** 身份只能由引擎的原生 getter（`native_bindings.rs`，属性描述符必须是 `[native code]`）加上 `FASTINK_DEVICE_PROFILE` 设备档案产生；不许写页面侧脚本（`bootstrap.js`、`Page.addScriptToEvaluateOnNewDocument`、`Object.defineProperty` 补丁、`navigator.*` 覆盖那一类）去"抹平"指纹，也不许把伪装代码塞进字符串里注入。一个值如果不是引擎真算出来的，就让它红着，补引擎本身，不许在 JS 里化妆。
3. **新 API 必须带 CreepJS 探针。** 新增或改动任何对外 API（HTTP 路由、`fastink` CLI 子命令、Python / Node 绑定方法、MCP 工具、Docker 镜像入口）的 PR，描述里必须贴同一次构建上的 CreepJS 探针实测结果：`chromium: false`、`% headless` / `% like headless` / `% stealth` 三项为 `0%`、`lies 0`（或如实写出剩下的 lie 条目），并附复现命令（`tools/detection-panel`）。没贴探针结果的新 API 不合并；探针变红的，先修引擎再谈 API。

## 验收线（改动的硬门槛，详见 README「验收线」）

- 单引擎：服务端 `fastink-engine` 是单二进制（HTTP / CLI / MCP / worker 同一份）；引擎只有一个 `obscura` 进程由它拉起；两者的 `ldd` 都不依赖 `libmozjs`、`libxul` 或任何 Camoufox 的 `.so`，`ps` 里看不到 `camoufox` / `firefox` 进程。
- 内存：10 页打底，PSS 95 分位落在 **60–110 MB**。
  - 不追 30 MB：那只能靠没有真实 JS / DOM / 布局的"假浏览器"换来，检测站一眼看穿，不是我们要的东西。
  - 也不退 200 MB 以上：那是 Firefox 量级，就不是这个项目了。
- 检测站：CreepJS lie < 5 且 layout 0 红；FingerprintJS 10 个 seed 全不同、同 seed 10 次一致。
- 反爬站：普通站 ≥ 95%，Cloudflare Turnstile demo ≥ 60%，Kasada / DataDome 允许 0% **并且如实写「不过」**。
- 速度：静态页 p50 < 150 ms，JS 页 p50 < 400 ms（warm）。

## 能力定位：能到哪、哪还过不去

- **只做 Chrome 身份档**（没有 Firefox / Safari profile 档，[#94](https://github.com/Zixuiu/fastink/issues/94)）；**布局与真 Chrome 的像素级一致率未达标**（元素级（2px 内）：94 站基线 33.2%（50 计分页、PASS 0）；34 站子集 44.9%（28 计分页、PASS 1）；元素级、两批站点集与参数不同不可互比，[#95](https://github.com/Zixuiu/fastink/issues/95)，原始 JSON 在 `bench/layout-results/golden-2027-01-02-expanded.json`、`golden-2027-01-02-fg-r6.json`）。
- **BrowserOxide 已经证明这条路能走通**：从零写的 Rust 引擎（不背 Gecko、不背任何现成浏览器二进制）能过 **118/126** 项检测。所以"不拉真实浏览器就过不了检测"不成立。
- **Kasada 是这条路的共同开放缺口**：BrowserOxide 也过不去，我们也过不去。文档和 benchmark 里必须如实写「不过」、写 0%，不许写成"接近通过"、不许把那一行从表里删掉、不许换算成别的口径美化。
- **Kasada / DataDome / Shape 已知缺口，需要真人或商业打码，不在本项目范围**：渲染后检测到挑战一律返回干净的 409 `CHALLENGE_DETECTED`（`challenge_detected=true`），不返回假 HTML。Cloudflare Turnstile 走三层：检测层 → stealth 档轻量自解（真实指针事件序列 + 等 `cf_clearance` 后同身份重跑）→ 失败照实返回 409。
- 补缺口的方式是补引擎本身（TLS/JA4/Client Hints 对齐、布局、V8 行为、WebGL 软件渲染等），而不是拿真实浏览器兜底。

## 版本表要一起动

Chrome 大版本要跟 **UA / TLS / Client Hints** 三张表同步：

- UA 字符串（含版本号与平台段）
- `Sec-CH-UA`、`Sec-CH-UA-Mobile`、`Sec-CH-UA-Platform`、`Sec-CH-UA-Platform-Version`、`Sec-CH-UA-Full-Version-List` 全套
- TLS：ClientHello 里的 cipher 列表与 extension 顺序（JA3 / JA4）、ALPN
- HTTP/2：SETTINGS 与帧优先级的顺序
- 引擎内部的分布表（device profile 的各平台/大版本配比）与文档里写的版本号

只动其中一张就是一眼假：UA 说 141、TLS 说 131，检测站直接记一条 lie。升版本的 PR 必须同时改完上面几项，并在描述里贴旧表 → 新表的 diff。

## 版本策略：`v0.<chrome_ver>.x`

- **版本号跟随 Chrome 大版本**：`v0.<chrome_ver>.x`，`<chrome_ver>` 是身份表（UA / Client Hints / TLS / HTTP/2 / profile 分布）对齐到的**最高 Chrome 稳定大版本**。当前身份池是 Chrome 143–147、最高稳定对齐 147，所以当前发布线是 **`v0.147.x`**。
- `x` 是同一 Chrome 大版本内的发布序号，从 0 开始，每次发布 +1；不打「差不多就行」的预发布号。
- 升 Chrome 大版本 = 一个破门 PR：把上面「版本表要一起动」的几项一起改完、贴 diff，合进 `main` 后发布线升到 `v0.<新大版本>.0`；只改一半不许发版。
- 历史标签 `v0.1.0` 与 `obscura-<日期>-<sha>` / `fastink-engine-<日期>-<sha>` 保留不动；新发布一律用 `v0.<chrome_ver>.x`。
- 改版本号的 PR 同时要更新 README「版本策略」里写的当前发布线。

## 多路并行的 orchestrator 硬规则

多路施工（一波一个 worker，同时改不同子系统）时，下面的规则由 orchestrator 强制，违反的 PR 不合并。

### 一波一分支

- 每一波只在自己的分支上干活：`wave/w0` … `wave/w9`，**一个 wave 一条分支**，不从别人的 wave 分支拉分支、不往别人的 wave 分支推。
- PR 从 `wave/wN` 开向 `main`，必须先 `git fetch origin main` 把最新 `main` 合进自己的分支，确认 mergeable 干净再开。
- 每波只动自己名下的文件/目录。**根 `Cargo.toml` 只有 orchestrator 能改**；`rust/docs/acceptance-matrix.md` 不许动；不许改其他 wave 的目录或文件（需要别人改的地方在 PR 描述里写清交给谁）。
- 不许为了「达标」改验收口径：`rust/docs/acceptance-matrix.md` 的措辞、门线数字、基准口径一律只读；不许硬编码期望值让检查变绿；没过就如实写「不过」「0%」「未实测」，不假装过 Kasada / DataDome（诚实的 409 就是合格）。
- 合入流程：推 `wave/wN` → 用 GitHub REST 开 PR → 等 `source-guard` 与 `binary-guard`（以及下面的 `lang-gate`）绿 → 自合；PR 描述必须写清改前数、改后数、复现命令、已知缺口。

### 三道门

每波交付前都要过这三道门，PR 描述里贴出门的实测输出（命令 + 关键数字）。

| 门 | 判什么 | 判定命令（仓库根目录跑） | 合格线 |
| --- | --- | --- | --- |
| `lang-gate` | 仓库语言条以 Rust 为主、工作区卫生 | `bash scripts/lang-gate.sh local`；合并后 `bash scripts/lang-gate.sh api`（= `curl -s https://api.github.com/repos/Zixuiu/fastink/languages`） | Rust ≥ 90%；`rust/src/worker` 里没有 `Command::new("python")` |
| `repro-gate` | 行为基线不回退 | `bash scripts/anti-regression.sh source && bash scripts/anti-regression.sh package-name`；`cd rust && flock /tmp/cargo-build.lock -c 'cargo test --locked -j4'`；`python3 tools/v8_behavior_probe.py --base-url http://127.0.0.1:8793`（en-US 与 en-AU 各一遍；直接起引擎二进制跑要带 `FASTINK_DEVICE_PROFILE` 与 `TZ`）；CreepJS 探针（`tools/detection-panel`） | source/package 两条 OK；`cargo test` 63 passed / 0 failed；v8 行为探针 67/67（en-US、en-AU 都是 67/67）；CreepJS `chromium: false`、`% headless` / `% like headless` / `% stealth` 全 0%、`lies 0` |
| `perf-gate` | 速度与内存不超线 | `rust/memory_pss.py --profiles 10 --pages <5 个页面>`（或 `python3 tools/fingerprint-baseline/memory_gate.py --engine obscura --binary <engine> --runs 5 --public`）；`scripts/reproduce.sh` | 内存 PSS 稳态 ≤ 110 MB、峰值 ≤ 110 MB（10 页 95 分位）；静态页 p50 < 150 ms、JS 页 p50 < 400 ms；检测站矩阵见 `bench/detection/README.md` |

门线数字只以本表与 README「验收线」为准，改了任何一项必须在同一个 PR 里同步改动并贴 diff。

### 证据门

- 每个数字都要有**同一次构建**上跑出来的实测输出（命令 + 原始输出节选），没有跑过的不写、不猜、不用「参考量级」。
- 运行时进程证据：渲染期间 `ps -eo comm | grep -E 'python|camoufox|firefox|chromium'` 必须为空（渲染进程只能是 `fastink-engine` 及其自己的引擎进程），PR 描述里贴 `ps` 输出。
- 产物与临时机：改动随时推到 GitHub 分支；临时机 12 小时清空，只留在临时机上的东西视为没交付。
- 编译纪律：一台机同一时间只放一路编译，用 `flock /tmp/cargo-build.lock -c 'cargo build ... -j4'`；永久机不编译。
- 没过的检查照实写；修掉再开 PR，不许用改测试或改口径的方式让红变绿。

## 诚实边界与 known-gap

- 对外文档、PR 描述、benchmark 里的「过 / 不过」一律按 [THREAT_MODEL.md](THREAT_MODEL.md)：没过就写「不过」写 0%，没实测就写「未实测」，不美化、不删行。
- 已承认的缺口在 GitHub issue 上带 `known-gap` 标签（清单见 README「已知缺口」）；新缺口先建 issue + 打 `known-gap`，再写进文档，不要只在代码注释里提一句。
- 不破解验证码、不做交互挑战自解、不拉外部浏览器兜底；Kasada / DataDome 明确不支持。

## 开发约定

- 数据必须有复现命令和实测记录；没有跑过的数字不写、不猜、不"参考量级"。README 里的通过率 / 验收数字必须能在 `results/` 下真实 JSON 里逐字对上（`scripts/reproduce.sh` 产出），没有 JSON 出处的实测只放过程文档，不写进验收表。
- 文档里不许写"换层""兜底换个引擎顶上"这类说法，也不许写历史分层代号（l3 / l4 / L1.5）；现在只有 `policy` 一档 profile 难度。
- 编译只在临时机上跑：4 核小机一律 `-j4`，一台机同一时间只跑一个编译；永久机不编译。
- 改完立刻推到分支，临时机 12 小时会清空。
