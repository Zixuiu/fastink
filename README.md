# FastInk

fastink = 缓存 + 单一会话渲染服务，启动时选 Obscura 或 Camoufox，全程不换身份。

同一个 URL 的响应在进程内缓存（L0，默认 5 分钟 TTL），未命中才渲染；渲染只用启动时选定的那个 policy（`--policy economy` → Obscura-Forged，`--policy stealth` → Camoufox），并配上它自己的一套自洽浏览器身份（UA/Client Hints、屏幕与时区、字体、Canvas/音频噪声等），进程运行期间不换后端、不换身份。

Rust 服务支持配置授权页面、录制正文差异，并可为浏览器子进程设置 cgroup v2 内存上限。使用边界见 [RESPONSIBLE_USE.md](RESPONSIBLE_USE.md)，安全问题上报见 [SECURITY.md](SECURITY.md)。构建、配置和验收见 [rust/README.md](rust/README.md)。

## 目前的实测性能

统一口径（指标、样本数、并发档位、复现命令）见 [rust/docs/perf-standard.md](rust/docs/perf-standard.md)，Windows 与 Linux 都用同一个脚本 `rust/benchmark.py` 采集：缓存命中预热 1 次后同 URL 50 次；串行静态页 30 次、轻动态页 20 次；并发档位 N=4 / N=8，各 16 个请求且每次用**互不相同**的 URL，判定为 HTTP 200 且快照内容校验通过。跨平台对照时请连同 `backend_used`（实际后端）和 `worker_slots` 一起看。

### 三组数

性能不再用「串行 / 并发 4 / 并发 8 的同一 URL p50/p95」那张表：同一 URL 的并发请求会先在缓存的 single-flight 上排队，那个表量的是排队时长，不是并发能力，**绝不许把排队 p50 写成并发 p50**。口径、脚本和实测记录在 [rust/docs/benchmark.md](rust/docs/benchmark.md)：

1. **检测站组（policy=economy）**：CreepJS、BrowserScan、bot.sannysoft、FingerprintJS demo、AmIUnique 五站，每站 10 个不同 profile，截图存 `benchmark/`。验收线：CreepJS 的 lie 项 < 5；FingerprintJS 哈希 10 个 profile 全不同且各自稳定。
2. **反爬站组**：Cloudflare Turnstile demo、Kasada demo、DataDome demo、reCAPTCHA v3 demo + 一个普通站对照，每站 20 次。验收线：economy 普通站 ≥ 95%，CF / Kasada / DataDome 允许失败但失败必须返回 `challenge_detected`；stealth 下 CF Turnstile ≥ 70%、Kasada / DataDome ≥ 50%。
3. **内存实测**：`smem -P obscura-forged` 与 `smem -P camoufox`，报告每个实例的 PSS。

另给缓存命中延迟（命中缓存的 p50/p95/p99）与 economy 下静态页 / 轻动态页在并发 N=4、N=8（互不相同的 URL）的 p50/p95/p99 和实测 RSS。

**不测自动换层，因为没有换层**：`policy=economy` 固定 Obscura，`policy=stealth` 固定 Camoufox，失败就带 `challenge_detected` 如实返回。响应字段：`backend_used`、`session_id`、`identity_hash`、`challenge_detected`。

single-flight 是**去重**不是并发：同一缓存 key 的并发请求只渲染一次，其余等待后拿同一份结果。细节见 [rust/docs/benchmark.md](rust/docs/benchmark.md) 与 [rust/docs/concurrency-claims-review.md](rust/docs/concurrency-claims-review.md)。

## 会话与缓存

- 一次请求只用一个后端、一套身份：`policy=economy` 固定 Obscura-Forged，`policy=stealth` 固定 Camoufox；进程启动就定死，运行期间不换后端、不升级、不回退。
- 会话 = 一套身份指纹 + 一个代理 + 一个 cookie jar + 一个后端 worker。TTL 默认 40 分钟（`--session-ttl-seconds`），到期整体重建；遇到挑战页 / 403 / 429 / 422 也会把当前会话标记 burned 并整体重建（新种子、新指纹、新代理、空 cookie），**烧毁重建不换后端**。
- 连续 3 次被质询（中间没有成功渲染）返回 409 `BLOCKED_CHALLENGE`，由调用方自己决定要不要换 policy；任何一次成功渲染都会把连续计数清零。
- 缓存是进程内 L0 LRU（`--cache-max-mib` 默认 16 MiB，TTL 默认 5 分钟）。缓存 key = `sha256(url + Accept + Accept-Language + 出口 IP + policy)`，所以 `policy=stealth` 的结果永远不会给 `policy=economy` 用。
- single-flight 是**去重**不是并发：同一个缓存 key 的并发未命中只让一个请求进渲染，其余等待后拿同一份结果；并发上限是下面的 worker 槽位。

## 并发槽位

- `--obscura-workers=N` 每个槽位预留 80 MiB，`--camoufox-workers=M` 每个槽位预留 220 MiB，默认都是 4。
- 槽位数启动时按 cgroup v2 内存上限（没有 cgroup 时看 `/proc/meminfo` 的 `MemTotal`）自动算成可承受的值，`session::slot_limit(backend, requested, memory)` 是纯函数并有单元测试。
- 真正并行要跨 URL：同一 URL 的并发会在 L0 去重上排队，调大槽位也没用。

```sh
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group detection,antibot,memory
python3 rust/accept_session.py --base-url http://127.0.0.1:8793 --policy stealth
```

## 本地浏览器回放原型

下文的 Python 原型接受内置样本名，服务和样本站均绑定 `127.0.0.1`。原型返回示例格式 `{"snapshot": "...", "refs": {...}}`。

## 渲染会话（Python 侧）

Python 侧拆成七块，不再有跨引擎改走，入口统一为 `/render?url=...&policy=economy|stealth`：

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
| `GET /render?url=static&policy=economy` | 静态样本走 HTTP 直取，快照包含 `Version 1`，有 `e1` 引用；响应必带 `backend_used` / `session_id` / `identity_hash` / `challenge_detected`。 |
| `GET /render?url=changed` | 静态样本内容变更，渲染器生成包含 `Version 2` 的新快照。 |
| `GET /render?url=dynamic` | 运行页面脚本，快照包含 `Rendered by JavaScript`。 |
| `GET /render?url=denied`、`url=challenge`、`url=busy` | 返回 422 并带 `challenge_detected=true`，累计计入 `blocked`，当前会话标记 burned 后整体重建（后端不变）。 |
| `GET /render?url=dynamic&policy=stealth`（服务以 `--policy economy` 启动） | `policy` 必须与启动时的 `--policy` 一致，不一致返回 400。 |
| `GET /stats` | 查看 HTTP 命中、会话状态、各后端渲染计数、L0 缓存、RSS 和回收次数。 |

默认本地端口为 8792。可用 `--port` 更改。HTTP 仅使用标准请求。通过状态及拒绝页检查后，批准的静态样本只有在内容类型和响应字节摘要都匹配录制时才复用快照。动态页面和内容变化进入浏览器。可追加 `--capture` 重新录制静态样本并退出。

浏览器按需启动。并发请求共享浏览器进程，各用一个 context。Camoufox 兼容模式依次运行各 context。浏览器只访问本地样本站，拦截图片、媒体、字体和站外请求。默认空闲 120 秒或进程树 RSS 达到 256 MiB 时，在活动 context 收尾后关闭，下一次需要浏览器时再启动。RSS 为浏览器子进程的 RSS 总和，可能重复计入共享内存页。可用 `--idle` 和 `--rss-mib` 调整阈值。

运行整套回归测试。

```sh
python3 -m unittest -v test_mvp
REPLAY_CAMOUFOX_EXECUTABLE=/path/to/camoufox python3 -m unittest -v test_mvp
```

测试使用本地固定样本。其命中率取决于样本比例，真实流量命中率需要接入原服务后测量。

本机 Camoufox 在默认配置下成功渲染动态样本，进程树 RSS 峰值约 712 MiB，随后触发水位回收。低于单次渲染峰值的阈值会增加冷启动次数。复用测试使用了较高水位，以独立验证并发请求共用一个浏览器。
