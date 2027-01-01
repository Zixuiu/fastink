# FastInk

FastInk 是 Obscura 轻量引擎 + 伪装内核的结合体：渲染由轻量的 Obscura 内核完成，配合伪装内核给每个会话生成随机且自洽的浏览器身份（UA/Client Hints、屏幕与时区、字体、Canvas/音频噪声等），两者直接组合，不做多引擎之间的分层调度或降级。

Rust 服务支持配置授权页面、录制正文差异，并可为浏览器子进程设置 cgroup v2 内存上限。L4 Camoufox 回退层已弃用，默认关闭；需要时用 `--enable-l4` 显式开启（仍需 `--camoufox-executable`）。L1.5 的 JavaScript 转换使用 rquickjs（QuickJS），不是 veri。构建、配置和验收见 [rust/README.md](rust/README.md)。

## 性能与通过率（三组数）

性能不再用「串行 / 并发 4 / 并发 8 的同一 URL p50/p95」那张表：同一 URL 的并发请求会先在缓存的 single-flight 上排队，那个表量的是排队时长，不是并发能力，**绝不许把排队 p50 写成并发 p50**。现在分三组给数，口径、脚本和实测记录在 [rust/docs/benchmark.md](rust/docs/benchmark.md)：

1. **检测站组（policy=economy）**：CreepJS、BrowserScan、bot.sannysoft、FingerprintJS demo、AmIUnique 五站，每站 10 个不同 profile，截图存 `benchmark/`。验收线：CreepJS 的 lie 项 < 5；FingerprintJS 哈希 10 个 profile 全不同且各自稳定。
2. **反爬站组**：Cloudflare Turnstile demo、Kasada demo、DataDome demo、reCAPTCHA v3 demo + 一个普通站对照，每站 20 次。验收线：economy 普通站 ≥ 95%，CF / Kasada / DataDome 允许失败但失败必须返回 `challenge_detected`；stealth 下 CF Turnstile ≥ 70%、Kasada / DataDome ≥ 50%。
3. **内存实测**：`smem -P obscura-forged` 与 `smem -P camoufox`，报告每个实例的 PSS。

另给缓存命中延迟（命中 L0 的 p50/p95/p99）与 economy 下静态页 / 轻动态页在并发 N=4、N=8（互不相同的 URL）的 p50/p95/p99 和实测 RSS。

**不测自动降级，因为没有降级**：`policy=economy` 固定 Obscura，`policy=stealth` 固定 Camoufox，失败就带 `challenge_detected` 如实返回。响应字段：`backend_used`、`session_id`、`identity_hash`、`challenge_detected`。

single-flight 是**去重**不是并发：同一缓存 key 的并发请求只渲染一次，其余等待后拿同一份结果。细节见 [rust/docs/benchmark.md](rust/docs/benchmark.md) 与 [rust/docs/concurrency-claims-review.md](rust/docs/concurrency-claims-review.md)。

```sh
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group detection,antibot,memory
python3 rust/accept_session.py --base-url http://127.0.0.1:8793 --policy stealth
```

## 本地浏览器回放原型

下文的 Python 原型接受内置样本名，服务和样本站均绑定 `127.0.0.1`。原型返回示例格式 `{"snapshot": "...", "refs": {...}}`。

## 脚本会话（CDP）

`session.py` 用同一个 L3 Chromium 启动一个可被外部脚本接管的浏览器，通过 `--cdp-port` 暴露回环 CDP 端口，就绪后输出一行 `{"cdp": "http://127.0.0.1:<port>", "pid": ...}`。会话期间浏览器保持运行，进程退出时关闭，不经过 L0–L4 缓存和 `/stats`。

```sh
python3 session.py --cdp-port 9334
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
