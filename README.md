# FastInk

**三句话定位：**

1. **不收费**：fastink 是免费的自助渲染服务，不卖许可证、不收订阅费、没有付费档位。
2. **MIT 开源**：代码用 [MIT 许可证](LICENSE) 发布，可以自己读、自己改、自己部署。
3. **clone 下来跑 `scripts/reproduce.sh` 就能复现**：本文下面每个通过率数字都由 `scripts/reproduce.sh` 现跑现写回 `bench/detection/results/**/*.json`，再生成表格，不手写数字。

> **⚠️ 红线 1：不过 Kasada / DataDome 的交互挑战。** 检测到挑战一律返回干净的 `409 CHALLENGE_DETECTED`（`challenge_detected=true`），不假装通过、不返回假页面、不换引擎。
>
> **⚠️ 红线 2：不是 Chromium 替代品。** 长尾 CSS、部分 Web API、媒体播放、字体光栅化都和 Chrome 有差异；WPT 目标只定 **60%**（且还没实测），不宣称「和 Chrome 一样」。
>
> **⚠️ 红线 3：WebGL 默认软件渲染。** 默认身份走软件渲染（`Mesa` / `llvmpipe`）；要真 GPU 渲染得自己编 `webgl-swiftshader` feature 并开对应环境变量（见 [rust/docs/webgl-software-rendering.md](rust/docs/webgl-software-rendering.md)）。

fastink = 缓存 + 单一会话渲染服务：**一套自研引擎（Obscura 内核）、两个可执行文件**——服务端 `fastink-engine`（HTTP / CLI / MCP / worker）与引擎 `obscura`（由服务端按需拉起，走 CDP），全程不换引擎、不换身份。运行时不含 Camoufox / Firefox / Chromium。

同一个 URL 的响应在进程内缓存（L0，默认 5 分钟 TTL），未命中才渲染；渲染只用一套自洽的浏览器身份（UA/Client Hints、屏幕与时区、字体、Canvas/音频噪声、WebGL、布局等），进程运行期间不换引擎、不换身份、不回退。

## 基准通过率（policy × 检测项）

<!-- BENCH_TABLE:BEGIN -->
| 组 | 检测项 | economy 通过率 | stealth 通过率 | 未通过项 / 说明 |
| --- | --- | --- | --- | --- |
| 检测站 | CreepJS | 14/14 · 100.0% | 10/11 · 90.9% | stealth: 快照里没有 CreepJS 的结论段 |
| 检测站 | CreepJS Worker 段 | 4/12 · 33.3% | 10/11 · 90.9% | economy: creepjs_worker.confidence；stealth: 快照里没有 CreepJS 的 Worker 段（DedicatedWorkerGlobalScope） |
| 检测站 | BrowserScan | 2/14 · 14.3% | 0/11 · 0.0% | economy: browserscan.deduction.incognito_mode, browserscan.authenticity；stealth: browserscan.deduction.incognito_mode, browserscan.authenticity |
| 检测站 | FingerprintJS demo | 14/14 · 100.0% | 11/11 · 100.0% | — |
| 检测站 | bot.sannysoft | 2/14 · 14.3% | 0/11 · 0.0% | economy: sannysoft.table.webdriver_new, sannysoft.table.webdriver_advanced, sannysoft.table.chrome_new；stealth: sannysoft.table.webdriver_new, sannysoft.table.webdriver_advanced, sannysoft.table.chrome_new |
| 检测站 | AmIUnique | 2/14 · 14.3% | 0/11 · 0.0% | economy: AmIUnique 指纹属性表只有 0 行，页面没算完, AmIUnique 指纹属性表只有 5 行，页面没算完；stealth: AmIUnique 指纹属性表只有 5 行，页面没算完, AmIUnique 指纹属性表只有 0 行，页面没算完 |
| 检测站 | Pixelscan | 0/12 · 0.0% | 0/11 · 0.0% | economy: Pixelscan 停在 Collecting Data…，扫描没完成，拿不到结论；stealth: Pixelscan 停在 Collecting Data…，扫描没完成，拿不到结论 |
| 检测站 | DeviceInfo | 0/10 · 0.0% | 2/10 · 20.0% | economy: deviceinfo.field.canvas_fingerprinting；stealth: deviceinfo.field.canvas_fingerprinting |
| 检测站 | iphey | 0/11 · 0.0% | 0/11 · 0.0% | economy: iphey 一直停在 Analyzing / MX Score 0，测试没跑完；stealth: iphey 一直停在 Analyzing / MX Score 0，测试没跑完 |
| 检测站 | ipleak | 11/11 · 100.0% | 11/11 · 100.0% | — |
| 126 站语料 | 商业站语料（按域名选最优 profile） | 17/126 · 13.5% | 16/126 · 12.7% | 按域名取最优 profile 18/126（对标 BrowserOxide 118/126；过线 = HTTP 200 且无挑战且 ≥15KB 真内容）；未过 108 个 |
| 商业站 | Amazon | 0/3 · 0.0% | 0/3 · 0.0% | economy 未过：HTTP [502, 502, 502]；stealth 未过：HTTP [502, 502, 502] |
| 商业站 | BBC | 3/3 · 100.0% | 3/3 · 100.0% | — |
| 商业站 | Booking.com | 0/3 · 0.0% | 0/3 · 0.0% | economy 未过：HTTP [502, 502, 502]；stealth 未过：HTTP [502, 502, 502] |
| 商业站 | Cloudflare Turnstile demo | 0/3 · 0.0% | 3/3 · 100.0% | economy 未过：HTTP [409, 409, 409] |
| 商业站 | 普通站对照 | 3/3 · 100.0% | 3/3 · 100.0% | — |
| 商业站 | DataDome demo | 0/3 · 0.0% | 0/3 · 0.0% | 诚实标红（已知过不了） |
| 商业站 | GitHub | 0/3 · 0.0% | 0/3 · 0.0% | economy 未过：HTTP [502, 504, 504]；stealth 未过：HTTP [502, 502, 502] |
| 商业站 | Hacker News | 3/3 · 100.0% | 3/3 · 100.0% | — |
| 商业站 | Kasada demo | 0/3 · 0.0% | 0/3 · 0.0% | 诚实标红（已知过不了） |
| 商业站 | MDN | 3/3 · 100.0% | 3/3 · 100.0% | — |
| 商业站 | python.org | 3/3 · 100.0% | 3/3 · 100.0% | — |
| 商业站 | reCAPTCHA v3 demo | 3/3 · 100.0% | 3/3 · 100.0% | — |
| 商业站 | Reddit | 0/3 · 0.0% | 0/3 · 0.0% | economy 未过：HTTP [422, 422, 422]；stealth 未过：HTTP [422, 422, 422] |
| 商业站 | Stack Overflow | 0/3 · 0.0% | 0/3 · 0.0% | economy 未过：HTTP [409, 409, 409]；stealth 未过：HTTP [409, 409, 409] |
| 商业站 | Walmart | 3/3 · 100.0% | 3/3 · 100.0% | — |
| 商业站 | Wikipedia (Web browser) | 3/3 · 100.0% | 3/3 · 100.0% | — |
| 商业站 | Zillow | 3/3 · 100.0% | 3/3 · 100.0% | — |
| Cloudflare | Cloudflare full-page interstitial (nopecha.com/demo/cloudflare) | 0/20 · 0.0% | 0/20 · 0.0% | economy: challenge_detected=20；stealth: challenge_detected=20 |
| Cloudflare | Cloudflare Turnstile demo (demo.turnstile.workers.dev) | 0/20 · 0.0% | 20/20 · 100.0% | economy: challenge_detected=20；stealth: token=20 |
<!-- BENCH_TABLE:END -->

表里每个数字都由 `bench/detection/make_table.py` 从 `bench/detection/results/**/*.json` 生成（不许手写）：检测站按 `bench/detection/results/**` 里实际存在的 seed 目录统计（当前 economy 14 个、stealth 11 个；逐 seed 重启服务换 identity_hash）、126 站语料按域名取最优 profile（`bench/detection/corpus-126.json`，严格门线 ≥15KB 真内容）、商业站矩阵（`rust/bench_sites.json` 的 antibot + commercial 组，3 轮/站）、Cloudflare Turnstile demo 与整页 interstitial（20 轮）。口径与复现步骤见 [bench/detection/README.md](bench/detection/README.md)，一条命令复现：`scripts/reproduce.sh`。

`policy` 是 **profile 难度档**，不是"换一个引擎"：

| policy | profile 档位 | 说明 |
| --- | --- | --- |
| `economy` | 普通消费者设备 | 主流桌面机，有 GPU，常见分辨率与字体；常规站点与检测站对照用这一档 |
| `stealth` | 企业无 GPU / 软件渲染的高匿名设备 | 同一引擎的困难档：企业档设备池（固定 hc4/dm8、企业屏幕池）、WebGL 软件渲染（`Mesa` / `llvmpipe (LLVM 18.1.8, 256 bits)`）、`--stealth-proxy-url` 的更强代理池（未配置时回落到普通代理池），给风控更严的站点用 |

两档同一个引擎、同一份二进制，区别只在「设备档 + 代理档」（profile 分布及随之推出的身份：UA/TLS/Client Hints、屏幕、字体、WebGL 渲染器与噪声种子）。引擎、V8、布局与检测项判定完全一致；启动时由 `--policy` 定档，运行期间不换档、不换引擎、不换身份。逐项差异与实测见 [rust/docs/acceptance.md](rust/docs/acceptance.md)「policy=stealth 档实测」。

使用边界见 [RESPONSIBLE_USE.md](RESPONSIBLE_USE.md)，威胁模型与不做的事见 [THREAT_MODEL.md](THREAT_MODEL.md)，安全问题上报告见 [SECURITY.md](SECURITY.md)，贡献规则见 [CONTRIBUTING.md](CONTRIBUTING.md)，第三方数据与代码的来源、许可证见 [NOTICE.md](NOTICE.md)。构建、配置和验收见 [rust/README.md](rust/README.md)。

## 跟别的项目比：快慢与过不过

同一口径下先看清五家的位置。**本项目实测**的是 fastink 行；其余四行只写上游公开数据或明确标「未实测」，不替别人编数字，也不拿没测过的数据说自己赢。

| 项目 | 快慢 | 反检测 / 反爬过不过（数字出处） | 自家缺点 |
| --- | --- | --- | --- |
| **fastink**（本项目） | **轻**：内存与延迟的实测记录在 [rust/docs/memory-gate.md](rust/docs/memory-gate.md) 与 [rust/docs/benchmark.md](rust/docs/benchmark.md)（这两组数只有文档记录，未入 `results/` JSON） | 全部出自 `bench/detection/results/**/*.json`：CreepJS verdict `pass` / `lies 0`（`economy/*/creepjs.json`、`stealth/*/creepjs.json`）；普通站对照 3/3（`commercial/*/control.json`）；Turnstile **stealth 20/20、economy 0/20**（`cloudflare/{economy,stealth}/turnstile.json`）；**Kasada 0/3、DataDome 0/3，如实写不过**（`commercial/*/kasada.json`、`commercial/*/datadome.json`）；整页 Cloudflare 0/20（`cloudflare/*/interstitial.json`） | 不是 Chromium 替代品（排版对齐是元素级（2px 内）：94 站基线 33.2%（50 计分页、PASS 0）；34 站子集 44.9%（28 计分页、PASS 1）；元素级、两批站点集与参数不同不可互比，尚未达到 95% 目标，见 `bench/layout-results/golden-2027-01-02-expanded.json`、`golden-2027-01-02-fg-r6.json`；媒体播放没实现，字体光栅化有差异）；WPT 没实测、目标只 60%（#73）；只做 Chrome 身份、没有 Firefox/Safari 档（#94）；Kasada / DataDome / 整页 CF 过不去（#71、#72） |
| **Camoufox** | **慢、重**：改过的 Firefox 内核，单实例是 200 MB+ 量级、冷启动秒级（本项目未实测，不写具体数） | 成熟的 Firefox 身份反检测方案，指纹检测通常能过；**但只能是 Firefox，冒充不了 Chrome**；本项目未实测，不替它背书分数 | 重（Firefox 量级）；身份固定是 Firefox，遇到只认 Chrome 的检测会吃亏；需要一份被改过的浏览器二进制 |
| **Obscura**（上游 `h4ckf0r0day/obscura`，本项目引擎底座） | **快、轻**：从零写的 Rust 引擎（V8 做 JS，自研布局与绘制）；上游公开 98 个真实页面渲染成功率 94/98；内存与延迟的数就是 fastink 打补丁后那几行 | 上游公开 WPT Core 83.3% / Relevant 86.8% / Full 67.6%、障碍赛 33/33；**裸引擎没做指纹一致性对齐，直接上检测站会被抓**（fastink 补的就是这块）；Kasada 也过不去 | 长尾 CSS / 媒体播放 / 字体光栅化跟 Chrome 有差异；指纹面本身要大量补丁才能用（不是拿来即用）；没有交互挑战能力 |
| **BrowserOxide** | 从零写的 Rust 引擎（不背 Gecko、不背现成浏览器二进制）；**快慢本项目未实测，不写数字** | 公开成绩检测项 **118/126**；**Kasada 过不去**（公认的共同缺口） | 检测项没满分；同样不是 Chromium 替代品；反爬交互挑战是缺口；没有本项目口径下的独立复测 |
| **Lightpanda** | **最快、最省内存**的一档：Zig 写的超轻无头浏览器，主打给 AI / 爬虫用（官方口径，**本项目未实测**） | **不是反检测工具**：没有身份伪装，无头特征明显，风控严的站基本过不去；本项目未实测 | 定位是抓公开静态内容，既不是 Chrome 兼容、也不是反检测；DOM / 渲染覆盖面窄，遇到重前端页面和指纹检测都不行 |

一句话结论：**轻量反检测这条路 fastink 走得通**（CreepJS 0 谎言、Turnstile stealth 满分），但**交互挑战（Kasada / DataDome / 整页 CF）是这条路上大家一起卡住的地方**，我们照实写不过。

## 版本策略

版本号跟着 **Chrome 大版本** 走：`v0.<chrome_ver>.x`。

- `<chrome_ver>`：当前身份表（UA / Client Hints / TLS / HTTP/2 / profile 分布）里对齐到的**最高 Chrome 稳定大版本**。现在身份池是 Chrome **143–147**，所以当前发布线是 **`v0.147.x`**。
- `x`：同一个 Chrome 大版本内的发布序号，从 0 开始，每次发布 +1。
- Chrome 稳定版换大版本时，开一个迁移 PR 把 UA、`Sec-CH-UA*` 全套、TLS（JA3/JA4）、HTTP/2 SETTINGS 与帧序、profile 分布表**一起**改（清单见 [CONTRIBUTING.md](CONTRIBUTING.md)「版本表要一起动」），合进 `main` 后发布线升到 `v0.<新大版本>.0`。只改一半不算升版。
- 历史标签 `v0.1.0` 与 `obscura-<日期>-<sha>` / `fastink-engine-<日期>-<sha>` 保留不动；新发布一律用 `v0.<chrome_ver>.x`。
- 当前发布线对应的 Release：[`v0.147.0`](https://github.com/Zixuiu/fastink/releases/tag/v0.147.0)（身份池 Chrome 143–147，最高对齐 147）。`v0.147.0` 标签打在 PR #96（W9 开源门面）的合并提交 `fc3ea45` 上；当前 `main` 在这之后又合入了 W0 语言条（PR #97/#98）、W2 TLS（PR #99）与过渡版 runbook（PR #101）等文档/脚本提交，Release 资产仍是上线包 v4 的两个二进制（来源 `e9d52df`）。
- **过渡版 `v5-legacy-obscura` 不是正式版**：Release [`obscura-20270102-4e7efec-legacy`](https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-4e7efec-legacy)（prerelease，基线 `4e7efec`）仍是外置 `obscura` 进程的旧架构，等 W1（CAPY-396 身份原生）合入后用最新 `main` 重编出正式版；过渡版留作部署/回滚，部署说明与验收数字见 [rust/docs/deploy-runbook.md](rust/docs/deploy-runbook.md)「过渡版」一节。

开发者可以直接用：命令行 `fastink render <url>` 输出 Markdown、Python 绑定（PyO3）、MCP server（`fastink mcp`，挂 Claude / Cursor）、Docker 镜像，都在 [clients/README.md](clients/README.md)。

## `fastink mcp` 子命令定义

`fastink mcp` 是一个 stdio 上的 [Model Context Protocol](https://modelcontextprotocol.io) server，把正在运行的 `fastink-engine` 包成一个工具给 Claude Desktop / Cursor 之类的客户端用。它自己不启动引擎、不启动浏览器，每次调用只是一次到 `fastink-engine` 的 `/render` HTTP 请求。

**用法**（`clients/rust/fastink-cli/src/mcp.rs` 的定义）：

```sh
fastink mcp [--endpoint http://127.0.0.1:8793] [--policy economy|stealth]
```

| 选项 | 默认 | 作用 |
| --- | --- | --- |
| `-e` / `--endpoint <url>` | `http://127.0.0.1:8793`（可用环境变量 `FASTINK_ENDPOINT` 替代） | 要连的 `fastink-engine` 地址 |
| `-p` / `--policy economy\|stealth` | 不传（由服务端进程的 `--policy` 决定） | 透传 `policy`；必须与服务端启动档位一致，不一致服务端返回 400，工具调用报 `isError: true` |
| `-h` / `--help` | — | 打印一行用法并退出 |

**传输与协议**

- stdio，一行一条 JSON-RPC 2.0 消息（换行分隔）；空行和非 JSON 行直接忽略；没有 `id` 的通知（如 `notifications/initialized`）不回应。
- 支持并原样回话的协议版本：`2025-06-18`、`2025-03-26`、`2024-11-05`；客户端要别的版本时回最新 `2025-06-18`。
- `initialize` 返回：`protocolVersion`、`capabilities: {"tools": {"listChanged": false}}`、`serverInfo: {"name": "fastink", "title": "FastInk", "version": "<CLI 版本>"}`、一段 `instructions`。
- 支持的 method 只有四个：`initialize`、`ping`（回 `{}`）、`tools/list`、`tools/call`；其余方法返回 JSON-RPC 错误 `-32601`。`tools/call` 找不到工具或缺少 `url` 返回 `-32602`。

**唯一的工具：`render`**

| 字段 | 定义 |
| --- | --- |
| `name` | `render` |
| `title` | `Render a URL to Markdown` |
| `description` | 通过本地 `fastink-engine` 抓一个 http(s) URL 并把页面内容作为 Markdown 返回；用的是引擎固定的那套浏览器身份；挑战或抓取失败作为工具错误返回。 |
| `inputSchema` | `{"type": "object", "properties": {"url": {"type": "string", "description": "Absolute http or https URL to render."}}, "required": ["url"], "additionalProperties": false}` |
| `annotations` | `{"readOnlyHint": true, "openWorldHint": true}` |
| 返回 | 成功：`{"content": [{"type": "text", "text": "<页面 Markdown>"}], "isError": false}`；挑战（`challenge_detected=true`）或 `/render` 失败：`{"content": [{"type": "text", "text": "challenge detected while rendering <url>: ..." / "render failed for <url>: ..."}], "isError": true}` —— 不返回挑战页 HTML。 |

挂 Claude Desktop / Cursor 的 `mcpServers` 片段、CLI 与 Python 绑定的用法、以及 MCP 冒烟脚本 `clients/test_mcp.py` 见 [clients/README.md](clients/README.md)。

## 服务端单二进制怎么跑（一条命令验收）

`fastink-engine` 这**同一个二进制**三个角色都干（引擎是另外一份由它按需拉起的 `obscura` 二进制）：起 axum 服务（`/api/health`、`/stats`、`/render`）、命令行渲染一个 URL（`fastink-engine render <url>`）、以及在 stdio 上说 MCP（`fastink-engine mcp`）。后两个只是到本机 `/render` 的 HTTP 客户端，不另起进程、不启动浏览器。独立的 `fastink` CLI（`clients/rust/fastink-cli`）是同一个协议的另一份客户端实现，输出的 Markdown 转换在它那边；`fastink-engine mcp` 返回的是 `/render` 的 aria 快照文本。

```sh
# 起服务（需要一份 obscura 引擎二进制；默认从 PATH 找 obscura，也可 --engine-executable 指定）
rust/target/release/fastink-engine --port 8793 --policy economy --engine-executable /path/to/obscura
# 同一个二进制做 CLI 与 MCP
rust/target/release/fastink-engine render https://example.com -e http://127.0.0.1:8793
rust/target/release/fastink-engine mcp --endpoint http://127.0.0.1:8793
```

一条命令跑完「起服务 → /api/health → /stats → /render（诚实 409 + 真实页）→ MCP 握手 → 进程/ldd 红线」：

```sh
tools/single-binary-accept.sh [binary] [obscura-executable]
# 或
BIN=rust/target/release/fastink-engine ENGINE=/path/to/obscura tools/single-binary-accept.sh
```

脚本每步都打印原始数字（`identity_hash`、`backend_used`、`challenge_detected`、HTTP 状态），并如实区分三种结果：挑战页必须是 409 `CHALLENGE_DETECTED`（不会为了交差给一个假 200）；真实页渲染 200 就打印四个契约字段，渲染没跑成（502/504）就记 `deferred` 并在末尾写明，不伪造；MCP 的 `initialize` / `tools/list` / `tools/call` 握手走的是同一个二进制。

`/render` 的 HTTP 语义（脚本逐条核对）：`200` 正常渲染（必带 `backend_used` / `policy` / `session_id` / `identity_hash` / `challenge_detected`）；`400` 请求里的 `policy` 与进程启动档位不一致（或缺少 `url`）；`404` 未知目标；`409` 检测到挑战（`CHALLENGE_DETECTED`，连续 3 次被烧是 `BLOCKED_CHALLENGE`）；`422` 源站拒绝但不是挑战页；`502` 上游/传输失败；`504` 渲染超时（服务不打 408）。


## 验收线

下面每条都是可测的，用仓库里的脚本或命令复现；没有实测数，就不写进发布说明。

| # | 验收项 | 通过条件 | 怎么测 |
| --- | --- | --- | --- |
| 1 | 单引擎（服务端单二进制） | `ldd` 不依赖 `libmozjs` / `libxul` / 任何 Camoufox 的 `.so`；`ps` 里没有 `camoufox`、`firefox` 进程；server / CLI / MCP 三个角色来自同一个 `fastink-engine` 二进制；渲染引擎只有一个 `obscura` 进程（由 `fastink-engine` 拉起） | `tools/single-binary-accept.sh`（一条命令：起服务 → `/api/health` → `/stats` → `/render` 诚实 409 + 真实页 → `fastink-engine render` / `fastink-engine mcp` 握手 → `ldd` / `ps`）；也可单独看 `ldd target/release/fastink-engine \| grep -Ei 'mozjs\|xul\|firefox\|camou'` 无输出、渲染期间 `ps -eo comm,args \| grep -Ei 'camoufox\|firefox'`（排除 grep 自身）无输出 |
| 2 | 内存 | 10 页渲染（10 个不同 profile）PSS：**稳态 ≤110 MB、峰值 ≤110 MB**（重度检测页 CreepJS 单列，见下面内存实测） | `rust/memory_pss.py`（或 `smem -P fastink-engine`）报每实例 PSS，取 10 页的 95 分位；没装 smem 时读 `/proc/<pid>/smaps_rollup` 的 `Pss` 并在输出里标来源 |
| 3 | CreepJS | **lie < 5**，且 **layout 一项 0 红**（layout 相关条目全绿） | CreepJS 检测页，`policy=economy`，10 个 seed，逐 seed 记录 `lies` 与 layout 段红项数 |
| 4 | FingerprintJS | **10 个 seed 的指纹哈希两两不同**，且 **同一个 seed 跑 10 次哈希完全一致** | FingerprintJS demo 页，10 seed × 1 次对唯一性，抽 1 个 seed × 10 次对稳定性 |
| 5 | 反爬站 | 5 站各 20 次：**普通站 ≥ 95%**；**Cloudflare Turnstile demo ≥ 60%**；**Kasada / DataDome 允许 0%，并且如实写「不过」** | `rust/benchmark.py --group antibot`，每站 20 次；Kasada / DataDome 没过的照原样写「不过」，不美化口径、不从表里删行 |
| 6 | 速度 | 静态页 p50 **< 150 ms**；JS 页 p50 **< 400 ms**（warm，不是冷启动） | `rust/benchmark.py` 串行档（静态 30 次、轻动态 20 次），预热后取值；排队时长不算并发值 |

反爬线读法：普通站与 Cloudflare Turnstile demo 是必须够到的线；Kasada / DataDome 现在是公认的开放缺口（见 [CONTRIBUTING.md](CONTRIBUTING.md) 的能力定位），没通过就写「不过」，失败必须带 `challenge_detected=true`。

## 当前验收数字（两档，全部来自 `results/` 下的真实 JSON）

`economy` 与 `stealth` 是同一引擎、同一份二进制。下表每一格都能在仓库里的 JSON 结果文件里逐字对上（不是手抄、不是转述）：

| 验收项 | economy | stealth | JSON 出处 |
| --- | --- | --- | --- |
| CreepJS | 14/14 seed `pass`，`lies 0` | 10/11 seed `pass`，`lies 0`（1 个 seed 的快照没有结论段） | `bench/detection/results/economy/*/creepjs.json`（14 个 seed 目录）、`bench/detection/results/stealth/*/creepjs.json`（11 个 seed 目录） |
| FingerprintJS demo | `pass` | `pass` | `bench/detection/results/economy/*/fingerprintjs.json`、`bench/detection/results/stealth/1eef38b0…/fingerprintjs.json` |
| 普通站对照（3 次） | **3/3** | **3/3** | `bench/detection/results/commercial/{economy,stealth}/control.json` |
| Cloudflare Turnstile demo（20 次） | **0/20**（20 次都是 `challenge_detected` → 409） | **20/20**（`token_rate_pct` 100.0） | `bench/detection/results/cloudflare/{economy,stealth}/turnstile.json` |
| 整页 Cloudflare 质询（20 次） | **0/20**（20 次 `challenge_detected`） | **0/20**（20 次 `challenge_detected`） | `bench/detection/results/cloudflare/{economy,stealth}/interstitial.json` |
| Kasada demo（3 次） | **0/3**，`honest_red=true` | **0/3**，`honest_red=true` | `bench/detection/results/commercial/{economy,stealth}/kasada.json` |
| DataDome demo（3 次） | **0/3**，409 `CHALLENGE_DETECTED` | **0/3**，409 `CHALLENGE_DETECTED` | `bench/detection/results/commercial/{economy,stealth}/datadome.json` |
| V8 行为探针（en-US 会话） | **50/50** | （本次没有单独存档） | `bench/detection/loop/2027-01-02/raw/v8-economy.json`（`total: 50, pass: 50, fail: 0`） |

说明：

- 上表只列有 JSON 出处的数字。其他实测（CreepJS `chromium:false` / `headless 0%` 等探针字段、browserleaks fonts 的哈希、10 profile 的 PSS 内存、静态页 / 轻动态页延迟）只有过程文档记录、没有落成 `results/` JSON，所以不写进这张验收表；各自的口径与记录在 [rust/docs/acceptance.md](rust/docs/acceptance.md)、[rust/docs/memory-gate.md](rust/docs/memory-gate.md)、[rust/docs/benchmark.md](rust/docs/benchmark.md)。
- JSON 结果由 `scripts/reproduce.sh` 现跑现写：它起 economy / stealth 两个服务各一份，跑检测站矩阵、商业站矩阵、Cloudflare 专项，最后用 `bench/detection/make_table.py` 把 `bench/detection/results/**/*.json` 重新汇总成上面的「基准通过率」表和 `bench/detection/benchmark-baseline-<日期>.json`。换机器、换出口 IP 重跑，数字会变化，以最新 JSON 为准。
- 结果口径是「过就是过、不过就写不过」：Kasada / DataDome 的 `honest_red=true` 表示这行就是承认过不去，检测到挑战返 409，而不是伪造通过。

## 已上线版本

- 引擎 `obscura`：**`e00706ae`**（87,768,144 字节，sha256 `e00706ae1811208d3948830b4f2a55b123e4228c733dc5401fa8fd728592fb74`，Release 资产 `obscura-linux-x64-e00706ae`）
- 服务端 `fastink-engine`：**`2daa492c`**（19,459,600 字节，sha256 `2daa492c6f0d761da74253b53970d89f224eedc10847d45ab46aeffa20d33820`，Release 资产 `fastink-engine-linux-x64-2daa492c`）
- GitHub Release：上线包 v4 `obscura-20270102-e9d52df`（<https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-e9d52df>，对应 main `e9d52df`）；按新版本命名规则，这条发布线现在是 [`v0.147.0`](https://github.com/Zixuiu/fastink/releases/tag/v0.147.0)（标签打在 PR #96 的合并提交 `fc3ea45`，比当前 `main` 少其后合入的 W0/TLS/runbook 文档与脚本提交，二进制资产未变）。部署步骤见 [rust/docs/deploy-runbook.md](rust/docs/deploy-runbook.md)。
- 过渡版：`v5-legacy-obscura`（Release `obscura-20270102-4e7efec-legacy`，prerelease，基线 `4e7efec`）仍是外置 `obscura` 进程的旧架构，只作过渡期部署/回滚，未部署到生产，正式版等 W1（CAPY-396）合入后重编；验收（2027-01-02，CAPY-393 实测）：`cargo test 63 passed`、V8 探针 67/67、CreepJS `lies 0`、`rust/memory_pss.py` 稳态 p95 **50.3 MiB**、峰值 p95 **75.9 MiB**（stealth，10 profile 轮转 example.com/example.org）。
- 本页「基准通过率」与「当前验收数字」两张表里的数字，全部出自 `bench/detection/results/**/*.json` 与 `bench/detection/loop/2027-01-02/raw/v8-economy.json`（由 `scripts/reproduce.sh` 产出），不来自发布说明抄录。Probe 过程记录（CreepJS `chromium:false`、browserleaks fonts、PSS 内存）见 [rust/docs/acceptance.md](rust/docs/acceptance.md)、[rust/docs/memory-gate.md](rust/docs/memory-gate.md)。

## 已知缺口（known-gap）

下面每条都单独建了 GitHub issue，打上 `known-gap` 标签，看板上能直接点开：

| # | 缺口 | issue |
| --- | --- | --- |
| 1 | Kasada / DataDome / Shape 交互挑战不过（如实返 409） | [#71](https://github.com/Zixuiu/fastink/issues/71) |
| 2 | 整页 Cloudflare 质询与真实 sitekey Turnstile 0 通过 | [#72](https://github.com/Zixuiu/fastink/issues/72) |
| 3 | WPT 一致率未实测（目标只定 60%） | [#73](https://github.com/Zixuiu/fastink/issues/73) |
| 4 | browserleaks Font Metrics 指纹格为空 | [#74](https://github.com/Zixuiu/fastink/issues/74) |
| 5 | 媒体播放未实现（`canPlayType` 空 / 无 `MediaSource`） | [#75](https://github.com/Zixuiu/fastink/issues/75) |
| 6 | Chrome 159 的 TLS 档位沿用 143–147（wreq-util 上限 148） | [#76](https://github.com/Zixuiu/fastink/issues/76) |
| 7 | 多 session 共享 V8 isolate 未做（每槽 35–40 MiB 固定开销） | [#77](https://github.com/Zixuiu/fastink/issues/77) |
| 8 | 可选 `webgl-swiftshader` feature 未单独编译实测 | [#78](https://github.com/Zixuiu/fastink/issues/78) |
| 9 | AI 检测闭环暂无逐 seed 检测数据 | [#79](https://github.com/Zixuiu/fastink/issues/79) |
| 10 | 只做 Chrome 身份档（没有 Firefox / Safari profile 档） | [#94](https://github.com/Zixuiu/fastink/issues/94) |
| 11 | 布局与真 Chrome 的像素级一致率未达标（元素级（2px 内）：94 站基线 33.2%（50 计分页、PASS 0）；34 站子集 44.9%（28 计分页、PASS 1）；元素级、两批站点集与参数不同不可互比；未达 95%；W4/CAPY-394、CAPY-405，见 `bench/layout-results/golden-2027-01-02-expanded.json`、`golden-2027-01-02-fg-r6.json`） | [#95](https://github.com/Zixuiu/fastink/issues/95) |
| 12 | W8 内核去外置（`fastink-native` 后端）搁置：`browser_oxide` 与 `wreq` 同链 BoringSSL（`links = "boringssl"`）冲突，无法与现有 `fastink-engine` 链进同一二进制 | [#100](https://github.com/Zixuiu/fastink/issues/100) |

已知缺口指向 issue #100（W8 内核去外置因 BoringSSL links 冲突搁置）。

Kasada / DataDome / Shape 的交互挑战不过，需要真人或商业打码，不在本项目范围。渲染后检测到挑战一律返回干净的 409 `CHALLENGE_DETECTED`（`challenge_detected=true`），不返回假 HTML，也不换引擎。

## 目前的实测性能

统一口径（指标、样本数、并发档位、复现命令）见 [rust/docs/perf-standard.md](rust/docs/perf-standard.md)，Linux 用 `rust/benchmark.py` 采集：缓存命中预热 1 次后同 URL 50 次；串行静态页 30 次、轻动态页 20 次；并发档位 N=4 / N=8，各 16 个请求且每次用**互不相同**的 URL，判定为 HTTP 200 且快照内容校验通过。看数时连同 `backend_used`、`worker_slots` 一起看。

### 三组数

性能不用「串行 / 并发 4 / 并发 8 的同一 URL p50/p95」那种表：同一 URL 的并发请求会先在缓存的 single-flight 上排队，那个表量的是排队时长，不是并发能力，**绝不许把排队 p50 写成并发 p50**。口径、脚本和实测记录在 [rust/docs/benchmark.md](rust/docs/benchmark.md)：

1. **检测站组**：CreepJS、BrowserScan、bot.sannysoft、FingerprintJS demo、AmIUnique 五站，每站 10 个不同 profile，截图存 `benchmark/`。验收线见上面第 3、4 行。
2. **反爬站组**：Cloudflare Turnstile demo、Kasada demo、DataDome demo、reCAPTCHA v3 demo + 一个普通站对照，每站 20 次。验收线见上面第 5 行：普通站 ≥ 95%，CF Turnstile demo ≥ 60%，Kasada / DataDome 允许 0% 并如实写「不过」。
3. **内存实测**：`smem -P fastink-engine`（没装时 `rust/memory_pss.py` 读 `/proc/<pid>/smaps_rollup` 的 `Pss`），报告每个实例的 PSS，取 10 页 95 分位。一个槽位一个引擎进程（单 V8 isolate），实测见下面。

### 内存实测（2027-01-02，4 核临时机）

同一组 10 个 profile、同一把尺子（`rust/memory_pss.py`，每 50 ms 读 `/proc/<pid>/smaps_rollup` 的 Pss）：

| 运行 | 稳态 PSS | 峰值 PSS |
| --- | --- | --- |
| 第二轮优化前 | 68.7–122.7 MB，95 分位 **122.7 MB** | 68.1–131.9 MB，95 分位 **131.9 MB** |
| 第二轮后第 1 轮 | 68.0–107.2 MB，95 分位 **107.2 MB** | 68.1–126.6 MB，95 分位 **126.6 MB** |
| 第二轮后第 2 轮 | 67.6–107.9 MB，95 分位 **107.9 MB** | 74.2–130.1 MB，95 分位 **130.1 MB** |
| 第三轮基线（同机复测） | 71.2–115.6 MB，95 分位 **115.6 MB** | 79.3–131.4 MB，95 分位 **131.4 MB** |
| 第三轮后第 1 轮 | 37.8–64.1 MB，95 分位 **64.1 MB** | 37.7–89.9 MB，95 分位 **89.9 MB** |
| 第三轮后第 2 轮 | 37.4–63.5 MB，95 分位 **63.5 MB** | 39.8–82.0 MB，95 分位 **82.0 MB** |

第二轮（稳态进 110 MB）：服务在 /render 响应后把 glibc 释放的空闲页还给系统（`malloc_trim(0)`），引擎进程带上 `MALLOC_TRIM_THRESHOLD_` / `MALLOC_MMAP_THRESHOLD_` / `OBSCURA_COMPACT_CDP=1`（大回复后触发一次 GC + trim）；稳态 95 分位 122.7 → 107.2–107.9 MB。

第三轮（峰值也进 110 MB）：引擎 `serve` 每 25 ms 对自身可执行文件的只读（文件偏移 0）和可执行映射做 `madvise(MADV_DONTNEED)`，把静态 V8 那约 50 MB 被触过的代码/只读页还给系统（下次执行时按需从磁盘重载，`OBSCURA_CODE_RECLAIM_MS` 可调、0 关闭；RELRO 是私有脏页不回收），默认 V8 参数加 `--heap-growing-percent=30` 让老生代更早回收。峰值 95 分位 131.4 → **82.0–89.9 MB**，稳态 115.6 → **63.5–64.1 MB**。无退化：`tools/v8_behavior_probe.py` 50/50、CreepJS `chromium: false` / `headless 0%` / `like headless 0%` / `stealth 0%` / lies 0、browserleaks fonts `4cc91b2b…`（445 fonts / 5 unique metrics）与 Unicode Glyphs `273c4817` 不变、`cargo test --locked --release` 57 passed。构成明细与前后对比见 [rust/docs/memory-gate.md](rust/docs/memory-gate.md)「2027-01-02 阶段 7 第三轮」。

过渡版 `v5-legacy-obscura`（CAPY-393 实测，2027-01-02，临时机 e043b9d7c006，同一把尺子 `rust/memory_pss.py` 但页面轮转 example.com / example.org，非上面 5 个重页口径）：stealth 档 10 profile 稳态 p95 **50.3 MiB**（49.4–50.3）、峰值 p95 **75.9 MiB**（50.3–75.9），都低于门线 110/110；口径与上面的 64.1/82.0–89.9 MB 不同，不能直接对比。记录见 [rust/docs/memory-gate.md](rust/docs/memory-gate.md)「过渡版 v5-legacy-obscura 实测」与 [rust/docs/deploy-runbook.md](rust/docs/deploy-runbook.md)「过渡版」一节。

### 内存实测（2027-01-01，4 核临时机）

`rust/memory_pss.py --profiles 10 --pages <5 个页面>`：10 个不同 profile 各起一个服务实例渲染 1 页（CreepJS、BrowserLeaks Canvas、FingerprintJS demo、bot.sannysoft、example.com 轮换），每 50 ms 采样服务进程树的 PSS（本机没装 smem，来源 `/proc/<pid>/smaps_rollup`）。

| 模型 | 稳态 PSS | 峰值 PSS |
| --- | --- | --- |
| 改前：一个引擎进程挂 4 条 CDP 连接（= 4 个 V8 isolate，同机四页并发） | 176.9 MB | 222.5 MB |
| 改后：一个槽位一个引擎进程（单 V8 isolate） | 68.8–120.5 MB，95 分位 120.5 MB | 69.2–131.1 MB，95 分位 131.1 MB |

最重的是 CreepJS（两个 profile 稳态 110.2 / 120.5 MB，峰值 113.1 / 131.1 MB），其余四页稳态 68.8–99.4 MB、峰值 69.2–102.8 MB。按实测如实写：稳态多数落在 60–110 MB，CreepJS 会到 110–120 MB；峰值已从 172–205 MB 压到 ≤131.1 MB（第二轮复跑 132.5 MB），**没有**进到 110 MB 以内，所以门线写「稳态 60–110 / 峰值 ≤180」。同一 profile 重跑 CreepJS 有 ±50 MB 波动（单跑一次 111.5、另一次 180.2 MB 峰值）；固定这 10 个 profile 连跑两轮：稳态 95 分位 120.5 / 120.4 MB，峰值 95 分位 131.1 / 132.5 MB，两轮一致，上表是第一轮。

另给缓存命中延迟（命中缓存的 p50/p95/p99）与静态页 / 轻动态页在并发 N=4、N=8（互不相同的 URL）的 p50/p95/p99 和实测 RSS。

**不测自动换层，因为没有换层**：只有一个引擎，`policy` 只决定用哪一档 profile，失败就带 `challenge_detected` 如实返回。响应字段：`backend_used`、`policy`、`session_id`、`identity_hash`、`challenge_detected`、`snapshot`、`refs`。

single-flight 是**去重**不是并发：同一缓存 key 的并发请求只渲染一次，其余等待后拿同一份结果。细节见 [rust/docs/benchmark.md](rust/docs/benchmark.md) 与 [rust/docs/concurrency-claims-review.md](rust/docs/concurrency-claims-review.md)。

## 会话与缓存

- 一次请求只用一套身份，落在启动时定的那一档 profile 上（`--policy economy|stealth`）；运行期间不换档、不升级、不回退。
- 会话 = 一套身份指纹 + 一个代理 + 一个 cookie jar + 一个引擎 context。TTL 默认 40 分钟（`--session-ttl-seconds`），到期整体重建；遇到挑战页 / 403 / 429 / 422 也会把当前会话标记 burned 并整体重建（新种子、新指纹、新代理、空 cookie），**烧毁重建不换档**。
- 连续 3 次被质询（中间没有成功渲染）返回 409 `BLOCKED_CHALLENGE`，由调用方自己决定要不要换 policy；任何一次成功渲染都会把连续计数清零。
- 交互挑战三层（都在 fastink-engine 进程内，不换身份、不换引擎）：① 检测层：渲染完扫 HTML 里的 `cf-challenge` / Turnstile / `px-captcha` / DataDome 标记，命中就带 `challenge_detected=true` 返回 409 `CHALLENGE_DETECTED`；② 轻量自解只在 `policy=stealth` 试：`elementFromPoint` 找 Turnstile checkbox 派 pointerdown/mousedown/pointerup/mouseup/click 全序列，等 5–15 秒轮询 `cf_clearance`，拿到就同一会话同一 profile 带着 cookie 重跑原请求，没拿到返回 409 `CHALLENGE_DETECTED`（`policy=economy` 不试，允许失败）；③ Kasada / DataDome / Shape 不做自解，明确写「不过」。
- 缓存是进程内 L0 LRU（`--cache-max-mib` 默认 16 MiB，TTL 默认 5 分钟）。缓存 key = `sha256(url + Accept + Accept-Language + 出口 IP + policy)`，所以 `policy=stealth` 的结果永远不会给 `policy=economy` 用。
- single-flight 是**去重**不是并发：同一个缓存 key 的并发未命中只让一个请求进渲染，其余等待后拿同一份结果；并发上限是下面的 worker 槽位。

## 并发槽位

- `--workers=N` 每个槽位预留 110 MiB（按峰值门线算），默认 4；一个槽位是一个独立引擎进程（单 V8 isolate）。
- 槽位数启动时按 cgroup v2 内存上限（没有 cgroup 时看 `/proc/meminfo` 的 `MemTotal`）自动算成可承受的值，`session::slot_limit` 是纯函数并有单元测试。
- 真正并行要跨 URL：同一 URL 的并发会在 L0 去重上排队，调大槽位也没用。

```sh
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group detection,antibot,memory
python3 rust/accept_session.py --base-url http://127.0.0.1:8793 --policy stealth
```

## 渲染会话（Rust 侧）

旧的 Python 渲染层（`session.py`、`browser_runtime.py`、`fingerprint.py`、`obscura_forged_runner.py`、`rust/browser_worker.py` 等）已在 2027-01-01 单引擎重构（`fade478`）中删除。当前会话与渲染路径全在 `rust/src`：

- 服务 `fastink-engine` 用它自己的 `worker` 子命令起一个 Rust worker 进程，二者走 stdin/stdout 的逐行 JSON 协议（`rust/src/browser.rs`）。
- worker 用 CDP 驱动唯一的引擎进程 `obscura serve`（回环端口 + WebSocket，`rust/src/worker/engine.rs`）；一个槽位一个引擎进程。
- 身份由服务下发的 `FASTINK_DEVICE_PROFILE` / `FASTINK_IDENTITY` / `TZ` 环境变量交给 worker，再由引擎的原生 V8 getter 安装，不再注入页面侧 spoof 脚本。
- 设备 Profile 分布数据由 `rust/device-profile` 与 `profile_gen.py` 生成；`extract.py` 仍是离线 HTML → 正文/Markdown 工具。

每个响应都带 `backend_used` / `policy` / `session_id` / `identity_hash` / `challenge_detected`（成功时还有 `snapshot` / `refs`）。架构说明见 [rust/docs/architecture.md](rust/docs/architecture.md)，进程与通信细节见 [rust/docs/worker-protocol.md](rust/docs/worker-protocol.md)。

## 用法与接口

服务绑定 `127.0.0.1`，除渲染与状态四个接口外，还有 `POST /dom/query` 与交互式 `POST /page/*`（路由见 `rust/src/service.rs::serve`，`/render` 的参数与校验见 `render_request`）：

| 方法 | 路径 | 作用 |
| --- | --- | --- |
| `GET` | `/render?url=<样本名 \| 目标名 \| URL>[&policy=economy\|stealth]` | 渲染一个页面并返回快照。**只有这一种渲染入口**：旧的分路由 `/render/<名字>` 已经移除，现在会 404。 |
| `GET` | `/stats` | 请求计数、会话状态、渲染/缓存统计与内存水位。 |
| `GET` | `/api/health` | 存活检查，返回 `{"ok": true}`。 |
| `POST` | `/cache/invalidate[?url=<URL 编码的 URL>]` | 清空 L0 缓存（给 `url` 时只清该目标），返回 `{"invalidated": N}`。 |
| `POST` | `/dom/query` | DOM 元素查询（static / live 后端），见 [rust/docs/browser-core-dom.md](rust/docs/browser-core-dom.md)。 |
| `POST` | `/page`、`/page/<op>` | 交互式页面控制（open / navigate / snapshot / click / fill / type_text / press_key / scroll / screenshot / close 共 10 个 op），见 [rust/docs/browser-page-control.md](rust/docs/browser-page-control.md)。 |

`/render` 的约定：

- `url`（也接受旧参数名 `target` / `name`）：可以是内置样本名、`targets.json` 里的目标名，或者 `http://` / `https://` 开头的完整 URL；两端斜杠会被去掉。
- `policy` 可省略；**如果传了就必须与进程启动时的 `--policy` 一致**，否则直接 400，不会换档。
- 成功响应（200）必含：`snapshot`（渲染快照）、`refs`（快照里的引用表）、`backend_used`（唯一引擎，固定值）、`policy`、`session_id`、`identity_hash`、`challenge_detected`（bool）。失败响应是 `{"error": "..."}`，可能带 `challenge_detected`。
- 挑战检测命中时返回 **409 `{"error": "CHALLENGE_DETECTED", "challenge_detected": true}`**，不返回假 HTML、不换引擎；同样，连续烧毁会话也会拿到 409 `BLOCKED_CHALLENGE`。

```sh
# economy 档起服务（stealth 档把 --policy 换成 stealth，请求里的 policy 也要跟着换）
./target/release/fastink-engine --port 8793 --policy economy

# 渲染一个内置样本（或 targets.json 里配置的目标名）
curl -sS 'http://127.0.0.1:8793/render?url=static&policy=economy'

# 直接渲染一个 URL（注意 URL 要做 URL 编码）
curl -sS --get 'http://127.0.0.1:8793/render' \
  --data-urlencode 'url=https://example.com/' --data-urlencode 'policy=economy'
```

错误码：

| 状态 | 什么时候返回 | 含义 |
| --- | --- | --- |
| 200 | 渲染成功或 L0 命中 | 响应体含上面列出的全部字段。 |
| 400 | `policy` 与进程 `--policy` 不一致（`{"error":"policy is fixed for this process and session","policy":"<进程档位>"}`）；缺少 `url`（`Missing url parameter`）；`url` 不是 http/https（`url must be http or https`） | 请求写错了，修请求，不会改变服务档位。 |
| 404 | `/render?url=<未知名字>`（`Unknown fixture, target or endpoint`）；旧路由 `/render/<名字>` 或任何未知路径（`Unknown fixture or endpoint`） | 目标名/样本名不存在，或者用了已移除的旧接口。 |
| 409 | 渲染后检测到挑战：`{"error":"CHALLENGE_DETECTED","challenge_detected":true}`；连续 3 次被质询（中间没有成功渲染）：`{"error":"BLOCKED_CHALLENGE"}` | 站点把这次渲染拦成了挑战页，服务不返回假 HTML、不换引擎、不换档；调用方可以自己决定换 `policy` 或稍后重试。 |
| 422 | 样本/目标被拒绝（`The origin denied access`）或 403/429 之类的拒绝响应 | 上游明确拒绝访问，本次结果不计为成功，会话标记 burned 后重建（档位不变）。 |
| 502 / 504 | 引擎或运行时报错 / 单次渲染超时（70 秒） | 基础设施或渲染失败；502 还会带 `RuntimeError` 等错误名。 |

每次渲染服务都会打印一行日志：`render kind=... resource=... policy=... backend_used=... session_id=... identity_hash=... challenge_detected=... status=...`；Python 侧约定见 [rust/docs/python-renderer-api.md](rust/docs/python-renderer-api.md)。

## 运行

服务只跑一个二进制：

```sh
./target/release/fastink-engine --port 8793 --policy economy
```

默认本地端口 8792，可用 `--port` 更改；HTTP 仅使用标准请求。构建参数和环境准备见 [rust/README.md](rust/README.md)。

## 验收

| 请求 | 预期结果 |
| --- | --- |
| `GET /render?url=static&policy=economy` | 静态样本走 HTTP 直取，快照包含 `Version 1`，有 `e1` 引用；响应必带 `backend_used` / `policy` / `session_id` / `identity_hash` / `challenge_detected` 与 `snapshot` / `refs`。 |
| `GET /render?url=changed` | 静态样本内容变更，渲染器生成包含 `Version 2` 的新快照。 |
| `GET /render?url=dynamic` | 运行页面脚本，快照包含 `Rendered by JavaScript`。 |
| `GET /render?url=challenge` | 检测到挑战页，返回 409 `{"error":"CHALLENGE_DETECTED","challenge_detected":true}`，不返回假 HTML、不换引擎。 |
| `GET /render?url=denied`、`url=busy` | 返回 422（拒绝/忙），累计计入 `blocked`，当前会话标记 burned 后整体重建（档位不变）。 |
| `GET /render?url=dynamic&policy=stealth`（服务以 `--policy economy` 启动） | `policy` 必须与启动时的 `--policy` 一致，不一致返回 400。 |
| `GET /render?url=nonexistent` 或旧路由 `GET /render/static` | 返回 404（未知目标 / 已移除的旧接口）。 |
| `GET /stats` | 查看 HTTP 命中、会话状态、渲染计数、L0 缓存、RSS 和回收次数。 |

通过状态及拒绝页检查后，批准的静态样本只有在内容类型和响应字节摘要都匹配录制时才复用快照。动态页面和内容变化进入引擎渲染。可追加 `--capture` 重新录制静态样本并退出。

并发请求各用一个 context。默认空闲 120 秒或进程树 RSS 达到 256 MiB 时，在活动 context 收尾后回收，下一次需要时再起。

运行整套回归测试。

```sh
python3 -m unittest -v test_mvp
```

测试使用本地固定样本。其命中率取决于样本比例，真实流量命中率需要接入原服务后测量。
