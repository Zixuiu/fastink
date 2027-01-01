# FastInk

fastink = 缓存 + 单一会话渲染服务，启动时选 Obscura 或 Camoufox，全程不换身份。

同一个 URL 的响应在进程内缓存（默认 30 秒 TTL），未命中才渲染；渲染只用启动时选定的那个引擎（`--engine obscura` 或 `--engine camoufox`），并配上它自己的一套自洽浏览器身份（UA/Client Hints、屏幕与时区、字体、Canvas/音频噪声等），进程运行期间不换引擎、不换身份。

Rust 服务支持配置授权页面、录制正文差异，并可为浏览器子进程设置 cgroup v2 内存上限。使用边界见 [RESPONSIBLE_USE.md](RESPONSIBLE_USE.md)，安全问题上报见 [SECURITY.md](SECURITY.md)。构建、配置和验收见 [rust/README.md](rust/README.md)。

## 目前的实测性能

统一口径（指标、样本数、并发档位、复现命令）见 [rust/docs/perf-standard.md](rust/docs/perf-standard.md)，Windows 与 Linux 都用同一个脚本 `rust/bench_render.py` 采集：每路由预热 1 次后串行采样（static 30 次、dynamic 20 次），并发档位 4×12、8×16，判定为 HTTP 200 且快照内容校验通过。跨平台对照时请连同实际渲染引擎和 `browser.context_limit` 一起看。

### Linux 基线（2026-12-31 03:35 UTC，云电脑 x86_64 共享宿主机 load ~115，引擎=Obscura（1234 二进制，`--worker rust --obscura-stealth --spoof camoufox`，fixture 复用预热页面），`--base-url http://127.0.0.1:8793`）

口径更新：`/render/dynamic` 的串行/并发样本带 `Cache-Control: no-cache` 绕开缓存量 Obscura 真实耗时，另单列一组「串行(带缓存)」量同 URL 命中缓存的端到端延迟（见 [rust/docs/perf-standard.md](rust/docs/perf-standard.md)）。

| 路由 | 模式 | 样本数 | p50 | p95 | p99 | 最小 / 最大 | 结果 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `/render/static` | 串行 | 30 | 0.7 ms | 3.0 ms | 6.8 ms | 0.3 / 6.8 ms | 30/30 200，内容校验通过 |
| `/render/dynamic` | 串行(no-cache) | 20 | 23.6 ms | 41.1 ms | 42.8 ms | 18.1 / 42.8 ms | 20/20 200，内容校验通过 |
| `/render/dynamic` | 串行(带缓存) | 20 | 0.8 ms | 1.6 ms | 3.1 ms | 0.3 / 3.1 ms | 20/20 200 |
| `/render/static` | 并发 4 | 12 | 2.2 ms | 3.4 ms | 3.4 ms | 1.1 / 3.4 ms | 12/12 200 |
| `/render/dynamic` | 并发 4(no-cache) | 12 | 98.3 ms | 245.9 ms | 245.9 ms | 18.3 / 245.9 ms | 12/12 200 |
| `/render/static` | 并发 8 | 16 | 2.8 ms | 7.9 ms | 7.9 ms | 1.7 / 7.9 ms | 16/16 200 |
| `/render/dynamic` | 并发 8(no-cache) | 16 | 77.9 ms | 321.4 ms | 321.4 ms | 16.6 / 321.4 ms | 16/16 200 |

`/stats` 增量：requests +129、l0_cache +79、l1_http +1、l3_engine +49、l4_camoufox +0、failed +0；`avg_rss_mb` 40.7、`peak_rss_mb` 60.8、`browser.launches` 2、`context_limit` 1。

- dynamic 的 Obscura 真实耗时串行 p50 23.6 ms（上一版 230.9 ms / -90%）；命中缓存后 0.8 ms。并发档因为 `context_limit=1` 排队，数值随宿主负载波动较大。
- 与上一轮（2026-12-31 02:55 UTC，`--worker rust` 未开 stealth/spoof，load 78–87）的串行 p50 24.3 ms 基本一致：开 `--obscura-stealth --spoof camoufox` 后耗时没有可见劣化。指纹对比见下文。
- 并发档口径说明（2027-01-01 复核，见 [rust/docs/concurrency-claims-review.md](rust/docs/concurrency-claims-review.md)）：同一 URL 的并发请求受缓存 single-flight 串行化（设计如此），基准里的并发 p50 是排队时长（并发 4 p50 ≈ 4.2 × 串行 p50，与上表 98.3 / 23.6 一致），不代表引擎并行能力；跨 URL 并发见同文档第 2 节，并修复了 Rust worker 把 Obscura 活跃槽位写死成 1 的问题（修后 `--l3-contexts N` 真的并行，4 并发墙钟 5.72 s → 1.46 s）。

### Obscura 内核轻量化（2026-12-30 22:05 UTC，云电脑 x86_64，load ~364/160 核，CPU 时间口径）

单次冷启动 `obscura fetch --quiet --eval <canvas/font/voice 探针> data:text/html,...`，交替采样 12 次（剔除宿主机排队噪声后看进程 CPU 时间与峰值 RSS）：

| 变体 | CPU p50 | 峰值 RSS p50 / max | 二进制大小 |
| --- | --- | --- | --- |
| 基线 release（`/root/obscura-base`） | 133.8 ms | 44.5 / 48.9 MB | 131.6 MiB |
| release-dist（`opt-level=s` + `lto=fat` + `strip`） | 140.0 ms | 45.1 / 47.8 MB | 82.0 MiB（-37.7%） |
| release-dist + `--v8-flags="--max-old-space-size=1024 --max-semi-space-size=1 --optimize-for-size"` | 140.5 ms | 42.7 / 45.2 MB | 82.0 MiB |

- V8 内存参数把峰值 RSS 再降 5.3%（对比同二进制默认），启动 CPU 时间基本不变；`--jitless` 可再降到约 35 MB，但会拖慢页面 JS，未采用。`browser_runtime.py` 启动 Obscura 时默认带上上述 `--v8-flags`。
- 上一轮（CAPY-144）同机测得默认峰值 52–55 MB、加参数 48.2 MB（-13%）；本次 release-dist 二进制体积从 131.6 MiB 降到 82.0 MiB，加参数后峰值 RSS 42.7 MB。

### 同进程多 context 并行（2026-12-30 23:23 UTC，云电脑 x86_64，4 vCPU，引擎=Obscura）

- 单条 CDP 连接上的多个 context 不会并行：Obscura 每条 CDP 连接独占一个渲染线程与 V8 isolate。改为同一个 Obscura 进程内每个并发槽位开一条 CDP 连接（`--max-connections N`，仍是单个浏览器进程）后，`/render/dynamic` 并发 4 吞吐 1.18 → 2.08 rps（p50 2968.9 → 1549.1 ms），并发 8 吞吐 1.09 → 3.42 rps（p50 6247.8 → 1950.7 ms）；串行 p50 在宿主机波动范围内，avg RSS 218.9 → 241.1 MB、peak RSS 253.3 → 299.8 MB。
- 机制、直接对比和复现命令见 [rust/docs/multi-context-concurrency.md](rust/docs/multi-context-concurrency.md)；2027-01-01 复核（CDP 直测 + Rust worker 槽位修复 + 跨 URL 并发）见 [rust/docs/concurrency-claims-review.md](rust/docs/concurrency-claims-review.md)。

### Windows 基线（2026-12-30 15:33 UTC，本机 x86_64，release 二进制，引擎=Chromium，`--engine chromium --rss-mib 2048`）

| 路由 | 模式 | 样本数 | p50 | p95 | p99 | 最小 / 最大 | 结果 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `/render/static` | 串行 | 30 | 0.4 ms | 0.6 ms | 0.6 ms | 0.4 / 0.6 ms | 30/30 200，内容校验通过 |
| `/render/dynamic` | 串行 | 20 | 39.0 ms | 136.2 ms | 141.1 ms | 28.9 / 141.1 ms | 20/20 200，内容校验通过 |
| `/render/static` | 并发 4 | 12 | 1.6 ms | 8.9 ms | 8.9 ms | 1.2 / 8.9 ms | 12/12 200 |
| `/render/dynamic` | 并发 4 | 12 | 101.9 ms | 244.9 ms | 244.9 ms | 59.1 / 244.9 ms | 12/12 200 |
| `/render/static` | 并发 8 | 16 | 2.6 ms | 4.5 ms | 4.5 ms | 1.2 / 4.5 ms | 16/16 200 |
| `/render/dynamic` | 并发 8 | 16 | 235.1 ms | 355.8 ms | 355.8 ms | 136.0 / 355.8 ms | 16/16 200 |

`/stats` 增量：requests +108、l0_cache +58、l1_http +1、l3_engine +0（Chromium 回放计入 `legacy_chromium_requests`）、l4_camoufox +0、failed +0；`avg_rss_mb` 1024.1、`peak_rss_mb` 1712.9、`browser.launches` 1、`context_limit` 4。

两边对照要点：

- static 两边都是缓存命中（Linux 0.7 ms / Windows 0.4 ms）。Windows 不固定 `--rss-mib` 时浏览器在采样中反复回收（`launches` 28），static 会升到约 10 ms、dynamic 约 748 ms；标准因此固定 `--rss-mib 2048`。
- dynamic 串行差异来自引擎：Linux Obscura p50 230.9 ms，Windows Chromium p50 39.0 ms（热页面复用）；只与同一引擎的历史值比较。
- 并发 dynamic：Linux `context_limit=1` 全部排队（并发 8 p50 1.86 s），Windows `context_limit=4`（并发 8 p50 235 ms）。
- `--worker rust` 的 Camoufox 尝试值（曾测出 15946 ms，已回滚）不进入正式基线。

### Linux wave2 历史记录（2026-12-30 10:48 UTC）

- 多次复跑波动范围（共享宿主机 load 约 90–170）：CAPY-116 优化前 dynamic p50 360–909 ms、p95 415–1143 ms、static p50 2–16 ms；wave2 上线后 dynamic p50 230.6–277.6 ms、static p50 2.8–3.5 ms。宿主机负载会显著放大 p95/p99。
- 2026-12-30T10:33Z（线程 CAPY-116）：移除请求路径里同步的 RSS 采样（改为后台 1 Hz 线程采样），并为 Obscura 的本地样本渲染复用热页面（不再每请求 `new_page` + `page.close`）。同机交叉 A/B 串行 dynamic p50 404.1 → 197.9 ms（-51%，各 10 次），live 8 次交叉采样 p50 187.3 ms（load ~108）。
- 2026-12-30T10:47Z（线程 CAPY-110 wave2 复测，load ~88）：`/render/dynamic` p50 277.6 ms、p95 385.1 ms、p99 394.4 ms，min 117.6 ms，15/15 200；`/render/static` p50 3.5 ms、p95 94.7 ms，20/20 200；并发 4 dynamic 4.67 rps（p50 797 ms），进程树 RSS 峰值 391.5 MB；层计数 `l0_cache` 32、`l1_http` 1、`l3_engine` 28、`l4_camoufox` 0、`failed` 0。
- 2026-12-30T10:48Z（线程 CAPY-118 回归哨兵全量，load ~88→109）：串行 static 30 次 p50 2.8 ms / p95 62.4 ms / p99 70.9 ms；dynamic 20 次 p50 230.6 ms / p95 452.2 ms / p99 519.3 ms（min 113.1 / max 536.1 ms）；116/116 200 且内容校验通过；并发 4 static 133 rps（p50 5.6 ms）、dynamic 2.86 rps（p50 1.12 s）；并发 8 static 165 rps（p50 4.8 ms）、dynamic 2.85 rps（p50 2.50 s）；层计数 `l0_cache` 65、`l1_http` 2、`l3_engine` 55、`l4_camoufox` 0、`failed` 0。
- 冷启动：空闲后首次 `/render/static` 约 10–13 ms，首次 `/render/dynamic`（唤起 Obscura 浏览器）约 0.6–2.1 s，之后进入上表的热请求区间。
- 并发 4（每路由 12 个请求）：static 133–1096 rps（p50 2.7–14.4 ms）；dynamic 1.1–4.67 rps（p50 0.80–3.5 s，Obscura 并发上限 1 时请求排队串行；wave2 复测 2.86 rps、p50 1.12 s）。
- 资源：服务进程树 RSS 峰值约 347–392 MB（稳态约 150 → 390 MB，含常驻 Obscura worker），请求期间进程树平均 CPU 约 12–14%；预热的 Camoufox 子树独立峰值约 1.2 GB，Camoufox 浏览器常驻时整棵进程树约 790–844 MB（此时串行 dynamic 更慢，p50 约 900 ms）。
- 层计数（`/stats` 增量，最近一次 116 个采样请求）：`l0_cache` 65、`l1_http` 2、`l3_engine` 55、`l4_camoufox` 0、`failed` 0。
- 成功率：所有采样请求均返回 200 且快照内容校验通过（100%，`failed` 计数 0）；响应体约 static 195 B、dynamic 145 B。
- 并发 8（每路由 16 个请求）：static 165–1012 rps（p50 3.7–7.7 ms）；dynamic 0.8–2.85 rps（p50 2.50–9.5 s，Obscura 串行排队；wave2 复测 2.85 rps、p50 2.50 s）。
- 稳定性：连续 40 次 dynamic 采样后进程树 RSS 335 → 323 MB，无上涨、无失败、无 OOM（`cgroup_oom_kills` 0）。
- 与优化前对比：`/render/dynamic` p50 1025.6 → 496.5 ms（-51.6%）、p95 1676.2 → 583.8 ms（-65.2%）；`/render/static` p50 7.0 → 3.0 ms；RSS 峰值 429.9 → 368.5 MB。
- 真实公网授权目标（本机出口 IP，走 Camoufox）：Pirten 登录页 `/render/pirten-login` 连续两次 200，首跳 17.2 s、热 context 复用后 12.1 s；Camoufox 进程树约 766 MB，Camoufox 子树峰值约 1.53 GB。Cloudflare 演示页 `/render/nopecha-cf`、`/render/coingecko-cf` 返回 422（origin denied，约 3.8–14.9 s），该出口 IP 被拦时无法通过；本地 `/render/l4-check` 1.7 s 200（Obscura）。
- 2026-12-30T10:55Z（线程 CAPY-117，Camoufox / 真实站点路径）：内嵌 Turnstile 只在整页质询或带 `actions` 的目标等 token，纯渲染直接取快照；关闭首访同意弹层后等页面内容就绪；Camoufox 首跳不再对 document/xhr/fetch 经 Python 双取；热 context 内复用同一页面。Pirten 登录页 `/render/pirten-login`（独立端口完整服务）：首跳 6.1 s、后续 5 次 p50 2.99 s（2.7–4.5 s），5/5 200 且快照为登录表单；直连 worker 热请求 p50 1.4–3.5 s（改前 12.1 s）。Camoufox 子树峰值 1.53 GB → 1.17 GB。

以上为本地样本与单机串行数字；真实公网目标可能包含 Cloudflare 挑战等待，耗时会到秒级。

## 本地浏览器回放原型

下文的 Python 原型接受内置样本名，服务和样本站均绑定 `127.0.0.1`。原型返回示例格式 `{"snapshot": "...", "refs": {...}}`。

## 渲染会话（Python 侧）

Python 侧拆成七块，不再有跨引擎回退，入口统一为 `/render?url=...&policy=economy|stealth`：

- `device_profile.py`：设备 Profile 分布系统。按 BrowserForge / fpgen 的真实配比（哪个 OS 配哪些 GPU、哪些分辨率真实存在、locale 配哪些时区与语言、字体包按 OS 与 locale 排好序）生成一份完整 JSON（os、ua、完整 Sec-CH-UA-* client hints、platform、hardware_concurrency、device_memory、screen、timezone、locale、languages、有序 fonts、WebGL vendor/renderer/extensions、canvas/audio 噪声种子、do_not_track），禁止交叉拼档；`validate_profile` 校验一份 profile，`validate_identity` 校验由它推出的身份并拒绝串档。CLI：`python3 device_profile.py --profile random` 或 `--profile fixed=xxx.json`。
- `fingerprint.py`：把一份 device profile 转成引擎身份（含 context options 里的 Sec-CH-UA-* 头与 document-start init 脚本），不再自带分布表。
- `obscura_forged_runner.py`：只负责启动 Obscura 二进制并连 CDP（`economy` 策略，后端 `obscura_forged`）。
- `camoufox_runner.py`：只用会话身份启动 Camoufox（`stealth` 策略，后端 `camoufox`）。
- `session.py`：把身份 + 代理 + cookie jar + TTL 绑成一个会话；TTL 默认 40 分钟，到期或遇到 403/质询/验证码标记即整体重建（新身份、下一个代理、空 cookie），后端保持不变；连续 3 次烧毁返回 `BLOCKED_CHALLENGE`，由调用方自己换策略。
- `extract.py`：纯离线把 HTML 变成正文与 Markdown。
- `browser_runtime.py`：浏览器进程生命周期与并发槽位，`BrowserRuntime(sessions=...)` 把会话身份与 cookie 注入每个 context，新会话第一次使用前先访问目标站首页/about 热身。

每个响应都带 `backend_used` / `session_id` / `identity_hash` / `challenge_detected`。与 Rust `/render` 的约定见 [rust/docs/python-renderer-api.md](rust/docs/python-renderer-api.md)。

## 脚本会话（CDP）

`browser_runtime.py --cdp-port` 用同一个 Chromium 启动一个可被外部脚本接管的浏览器，通过 `--cdp-port` 暴露回环 CDP 端口，就绪后输出一行 `{"cdp": "http://127.0.0.1:<port>", "pid": ...}`。会话期间浏览器保持运行，进程退出时关闭，不经过缓存和 `/stats`。

```sh
python3 browser_runtime.py --cdp-port 9334
```

外部脚本用 Playwright 的 `connect_over_cdp` 或任意 CDP 客户端连上后自行新建 context 和页面，适合走多步表单、登录等需要脚本逐步操作的流程。

## 运行

使用 Python 3.11 或更新版本。在已安装 Playwright 及其 Chromium 的环境中，直接运行以下命令。

```sh
python3 mvp.py
```

缺少依赖时，执行 `python3 -m pip install -r requirements.txt` 和 `python3 -m playwright install chromium`。已安装 Camoufox 时，也可以用现有可执行文件运行。

```sh
python3 mvp.py --engine camoufox --camoufox-executable /path/to/camoufox
```

## 验收

| 请求 | 预期结果 |
| --- | --- |
| `GET /render/static` | 快照包含 `Version 1`，有 `e1` 引用。首次单独请求后，`/stats` 的 `browser.launches` 仍为 0。 |
| `GET /render/changed` | 静态样本内容变更，浏览器生成包含 `Version 2` 的新快照。 |
| `GET /render/dynamic` | 运行页面脚本，快照包含 `Rendered by JavaScript`。 |
| `GET /render/denied`、`/render/challenge`、`/render/busy` | 全部返回 422，累计计入 `blocked`，浏览器请求数不增加。 |
| `GET /stats` | 查看 HTTP 命中、浏览器调用和成功数、浏览器调用占比、RSS 和回收次数。 |

默认本地端口为 8792。可用 `--port` 更改。HTTP 仅使用标准请求。通过状态及拒绝页检查后，批准的静态样本只有在内容类型和响应字节摘要都匹配录制时才复用快照。动态页面和内容变化进入浏览器。可追加 `--capture` 重新录制静态样本并退出。

浏览器按需启动。并发请求共享浏览器进程，各用一个 context。Camoufox 兼容模式依次运行各 context。浏览器只访问本地样本站，拦截图片、媒体、字体和站外请求。默认空闲 120 秒或进程树 RSS 达到 256 MiB 时，在活动 context 收尾后关闭，下一次需要浏览器时再启动。RSS 为浏览器子进程的 RSS 总和，可能重复计入共享内存页。可用 `--idle` 和 `--rss-mib` 调整阈值。

运行整套回归测试。

```sh
python3 -m unittest -v test_mvp
REPLAY_CAMOUFOX_EXECUTABLE=/path/to/camoufox python3 -m unittest -v test_mvp
```

测试使用本地固定样本。其命中率取决于样本比例，真实流量命中率需要接入原服务后测量。

本机 Camoufox 在默认配置下成功渲染动态样本，进程树 RSS 峰值约 712 MiB，随后触发水位回收。低于单次渲染峰值的阈值会增加冷启动次数。复用测试使用了较高水位，以独立验证并发请求共用一个浏览器。
