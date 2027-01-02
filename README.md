# FastInk

fastink = 缓存 + 单一会话渲染服务：**一个可执行文件 `fastink-engine`、一个自研引擎**，全程不换身份。

同一个 URL 的响应在进程内缓存（L0，默认 5 分钟 TTL），未命中才渲染；渲染只用一套自洽的浏览器身份（UA/Client Hints、屏幕与时区、字体、Canvas/音频噪声、WebGL、布局等），进程运行期间不换引擎、不换身份、不回退。

`policy` 是 **profile 难度档**，不是"换一个引擎"：

| policy | profile 档位 | 说明 |
| --- | --- | --- |
| `economy` | 普通消费者设备 | 主流桌面机，有 GPU，常见分辨率与字体；常规站点与检测站对照用这一档 |
| `stealth` | 企业无 GPU / 软件渲染的高匿名设备 | 同一引擎的困难档：软件渲染（SwiftShader 类）WebGL、更克制的指纹面，给风控更严的站点用 |

两档同一个引擎、同一份二进制，区别只在 profile 分布及随之推出的身份（UA/TLS/Client Hints、屏幕、字体、WebGL 渲染器与噪声种子）。启动时由 `--policy` 定档，运行期间不换档、不换引擎、不换身份。

使用边界见 [RESPONSIBLE_USE.md](RESPONSIBLE_USE.md)，安全问题上报告见 [SECURITY.md](SECURITY.md)，贡献规则见 [CONTRIBUTING.md](CONTRIBUTING.md)，第三方数据与代码的来源、许可证见 [NOTICE.md](NOTICE.md)。构建、配置和验收见 [rust/README.md](rust/README.md)。

## 验收线

下面每条都是可测的，用仓库里的脚本或命令复现；没有实测数，就不写进发布说明。

| # | 验收项 | 通过条件 | 怎么测 |
| --- | --- | --- | --- |
| 1 | 单二进制 | `ldd` 不依赖 `libmozjs` / `libxul` / 任何 Camoufox 的 `.so`；`ps` 里没有 `camoufox`、`firefox` 进程 | `ldd target/release/fastink-engine \| grep -Ei 'mozjs\|xul\|firefox\|camou'` 无输出；渲染 10 页期间 `ps -eo comm,args \| grep -Ei 'camoufox\|firefox'`（排除 grep 自身）无输出 |
| 2 | 内存 | 10 页渲染（10 个不同 profile）PSS：**稳态 60–110 MB、峰值 ≤180 MB**（重度检测页 CreepJS 单列，见下面内存实测） | `rust/memory_pss.py`（或 `smem -P fastink-engine`）报每实例 PSS，取 10 页的 95 分位；没装 smem 时读 `/proc/<pid>/smaps_rollup` 的 `Pss` 并在输出里标来源 |
| 3 | CreepJS | **lie < 5**，且 **layout 一项 0 红**（layout 相关条目全绿） | CreepJS 检测页，`policy=economy`，10 个 seed，逐 seed 记录 `lies` 与 layout 段红项数 |
| 4 | FingerprintJS | **10 个 seed 的指纹哈希两两不同**，且 **同一个 seed 跑 10 次哈希完全一致** | FingerprintJS demo 页，10 seed × 1 次对唯一性，抽 1 个 seed × 10 次对稳定性 |
| 5 | 反爬站 | 5 站各 20 次：**普通站 ≥ 95%**；**Cloudflare Turnstile demo ≥ 60%**；**Kasada / DataDome 允许 0%，并且如实写「不过」** | `rust/benchmark.py --group antibot`，每站 20 次；Kasada / DataDome 没过的照原样写「不过」，不美化口径、不从表里删行 |
| 6 | 速度 | 静态页 p50 **< 150 ms**；JS 页 p50 **< 400 ms**（warm，不是冷启动） | `rust/benchmark.py` 串行档（静态 30 次、轻动态 20 次），预热后取值；排队时长不算并发值 |

反爬线读法：普通站与 Cloudflare Turnstile demo 是必须够到的线；Kasada / DataDome 现在是公认的开放缺口（见 [CONTRIBUTING.md](CONTRIBUTING.md) 的能力定位），没通过就写「不过」，失败必须带 `challenge_detected=true`。

最新实测（2027-01-02，含 OffscreenCanvas WebGL 补丁的新编引擎与阶段 7 内存第二轮）：CreepJS `chromium: false`、`headless 0%`、WebGL 段出数据（params 78 / exts 66 / SwiftShader）；10 profile PSS 95 分位稳态 **107.2–107.9 MB**（每个 profile 68–108 MB，重页 CreepJS 也是 106–108 MB）、峰值 **126.6–130.1 MB**（在 ≤180 门线内）——稳态已经进 60–110 MB 区间。逐项数字与出处见 [rust/docs/roadmap.md](rust/docs/roadmap.md)、[rust/docs/memory-gate.md](rust/docs/memory-gate.md)。

已知缺口：Kasada / DataDome / Shape 的交互挑战不过，需要真人或商业打码，不在本项目范围。渲染后检测到挑战一律返回干净的 409 `CHALLENGE_DETECTED`（`challenge_detected=true`），不返回假 HTML，也不换引擎。

## 目前的实测性能

统一口径（指标、样本数、并发档位、复现命令）见 [rust/docs/perf-standard.md](rust/docs/perf-standard.md)，Linux 用 `rust/benchmark.py` 采集：缓存命中预热 1 次后同 URL 50 次；串行静态页 30 次、轻动态页 20 次；并发档位 N=4 / N=8，各 16 个请求且每次用**互不相同**的 URL，判定为 HTTP 200 且快照内容校验通过。看数时连同 `backend_used`、`worker_slots` 一起看。

### 三组数

性能不用「串行 / 并发 4 / 并发 8 的同一 URL p50/p95」那种表：同一 URL 的并发请求会先在缓存的 single-flight 上排队，那个表量的是排队时长，不是并发能力，**绝不许把排队 p50 写成并发 p50**。口径、脚本和实测记录在 [rust/docs/benchmark.md](rust/docs/benchmark.md)：

1. **检测站组**：CreepJS、BrowserScan、bot.sannysoft、FingerprintJS demo、AmIUnique 五站，每站 10 个不同 profile，截图存 `benchmark/`。验收线见上面第 3、4 行。
2. **反爬站组**：Cloudflare Turnstile demo、Kasada demo、DataDome demo、reCAPTCHA v3 demo + 一个普通站对照，每站 20 次。验收线见上面第 5 行：普通站 ≥ 95%，CF Turnstile demo ≥ 60%，Kasada / DataDome 允许 0% 并如实写「不过」。
3. **内存实测**：`smem -P fastink-engine`（没装时 `rust/memory_pss.py` 读 `/proc/<pid>/smaps_rollup` 的 `Pss`），报告每个实例的 PSS，取 10 页 95 分位。一个槽位一个引擎进程（单 V8 isolate），实测见下面。

### 内存实测（2027-01-02，4 核临时机）

同一组 10 个 profile、同一把尺子（`rust/memory_pss.py`，每 50 ms 读 `/proc/<pid>/smaps_rollup` 的 Pss），阶段 7 第二轮的优化前 / 优化后：

| 运行 | 稳态 PSS | 峰值 PSS |
| --- | --- | --- |
| 优化前（2027-01-02 基线） | 68.7–122.7 MB，95 分位 **122.7 MB** | 68.1–131.9 MB，95 分位 **131.9 MB** |
| 优化后第 1 轮 | 68.0–107.2 MB，95 分位 **107.2 MB** | 68.1–126.6 MB，95 分位 **126.6 MB** |
| 优化后第 2 轮 | 67.6–107.9 MB，95 分位 **107.9 MB** | 74.2–130.1 MB，95 分位 **130.1 MB** |

优化前 CreepJS 两个 profile 稳态 121.6 / 122.7 MB，优化后 107.2 / 105.9–107.9 MB；其余四页稳态 67.6–98.9 MB。改的是：服务在 /render 响应后把 glibc 释放的空闲页还给系统（`malloc_trim(0)`），引擎进程带上 `MALLOC_TRIM_THRESHOLD_` / `MALLOC_MMAP_THRESHOLD_` / `OBSCURA_COMPACT_CDP=1`（大回复后触发一次 GC + trim）。稳态 95 分位从 122.7 MB 降到 107.2–107.9 MB，进了 60–110 MB 区间；峰值 126.6–130.1 MB 仍高于 110 MB（大头是 CreepJS 计算时的临时 V8 堆），改用「峰值 ≤180 MB」这条门线。构成明细与前后对比见 [rust/docs/memory-gate.md](rust/docs/memory-gate.md)「2027-01-02 阶段 7 第二轮」。

### 内存实测（2027-01-01，4 核临时机）

`rust/memory_pss.py --profiles 10 --pages <5 个页面>`：10 个不同 profile 各起一个服务实例渲染 1 页（CreepJS、BrowserLeaks Canvas、FingerprintJS demo、bot.sannysoft、example.com 轮换），每 50 ms 采样服务进程树的 PSS（本机没装 smem，来源 `/proc/<pid>/smaps_rollup`）。

| 模型 | 稳态 PSS | 峰值 PSS |
| --- | --- | --- |
| 改前：一个引擎进程挂 4 条 CDP 连接（= 4 个 V8 isolate，同机四页并发） | 176.9 MB | 222.5 MB |
| 改后：一个槽位一个引擎进程（单 V8 isolate） | 68.8–120.5 MB，95 分位 120.5 MB | 69.2–131.1 MB，95 分位 131.1 MB |

最重的是 CreepJS（两个 profile 稳态 110.2 / 120.5 MB，峰值 113.1 / 131.1 MB），其余四页稳态 68.8–99.4 MB、峰值 69.2–102.8 MB。按实测如实写：稳态多数落在 60–110 MB，CreepJS 会到 110–120 MB；峰值已从 172–205 MB 压到 ≤131.1 MB（第二轮复跑 132.5 MB），**没有**进到 110 MB 以内，所以门线写「稳态 60–110 / 峰值 ≤180」。同一 profile 重跑 CreepJS 有 ±50 MB 波动（单跑一次 111.5、另一次 180.2 MB 峰值）；固定这 10 个 profile 连跑两轮：稳态 95 分位 120.5 / 120.4 MB，峰值 95 分位 131.1 / 132.5 MB，两轮一致，上表是第一轮。

另给缓存命中延迟（命中缓存的 p50/p95/p99）与静态页 / 轻动态页在并发 N=4、N=8（互不相同的 URL）的 p50/p95/p99 和实测 RSS。

**不测自动换层，因为没有换层**：只有一个引擎，`policy` 只决定用哪一档 profile，失败就带 `challenge_detected` 如实返回。响应字段：`backend_used`、`session_id`、`identity_hash`、`challenge_detected`。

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

## 渲染会话（Python 侧）

Python 侧拆成几块，入口统一为 `/render?url=...&policy=economy|stealth`：

- `device_profile.py`：设备 Profile 分布系统。按 BrowserForge / fpgen 的真实配比（哪个 OS 配哪些 GPU、哪些分辨率真实存在、locale 配哪些时区与语言、字体包按 OS 与 locale 排好序）生成一份完整 JSON（os、ua、完整 `Sec-CH-UA-*` client hints、platform、hardware_concurrency、device_memory、screen、timezone、locale、languages、有序 fonts、WebGL vendor/renderer/extensions、canvas/audio 噪声种子、do_not_track），禁止交叉拼档；`validate_profile` 校验一份 profile，`validate_identity` 校验由它推出的身份并拒绝串档。CLI：`python3 device_profile.py --profile random` 或 `--profile fixed=xxx.json`。
- `fingerprint.py`：把一份 device profile 转成引擎身份（含 context options 里的 `Sec-CH-UA-*` 头与 document-start init 脚本），不再自带分布表。
- `obscura_forged_runner.py`：只负责启动 `fastink-engine` 引擎并连 CDP。
- `session.py`：把身份 + 代理 + cookie jar + TTL 绑成一个会话；TTL 默认 40 分钟，到期或遇到 403/质询/验证码标记即整体重建（新身份、下一个代理、空 cookie），档位保持不变；连续 3 次烧毁返回 `BLOCKED_CHALLENGE`，由调用方自己换档。
- `extract.py`：纯离线把 HTML 变成正文与 Markdown。
- `browser_runtime.py`：引擎进程生命周期与并发槽位，`BrowserRuntime(sessions=...)` 把会话身份与 cookie 注入每个 context，新会话第一次使用前先访问目标站首页/about 热身。

每个响应都带 `backend_used` / `session_id` / `identity_hash` / `challenge_detected`。与 Rust `/render` 的约定见 [rust/docs/python-renderer-api.md](rust/docs/python-renderer-api.md)。

## 脚本会话（CDP）

`browser_runtime.py --cdp-port` 用同一个引擎起一个可被外部脚本接管的会话，通过 `--cdp-port` 暴露回环 CDP 端口，就绪后输出一行 `{"cdp": "http://127.0.0.1:<port>", "pid": ...}`。会话期间保持运行，进程退出时关闭，不经过缓存和 `/stats`。

```sh
python3 browser_runtime.py --cdp-port 9334
```

外部脚本用 Playwright 的 `connect_over_cdp` 或任意 CDP 客户端连上后自行新建 context 和页面，适合走多步表单、登录等需要脚本逐步操作的流程。

## 运行

服务只跑一个二进制：

```sh
./target/release/fastink-engine --port 8793 --policy economy
```

默认本地端口 8792，可用 `--port` 更改；HTTP 仅使用标准请求。构建参数和环境准备见 [rust/README.md](rust/README.md)。

## 验收

| 请求 | 预期结果 |
| --- | --- |
| `GET /render?url=static&policy=economy` | 静态样本走 HTTP 直取，快照包含 `Version 1`，有 `e1` 引用；响应必带 `backend_used` / `session_id` / `identity_hash` / `challenge_detected`。 |
| `GET /render?url=changed` | 静态样本内容变更，渲染器生成包含 `Version 2` 的新快照。 |
| `GET /render?url=dynamic` | 运行页面脚本，快照包含 `Rendered by JavaScript`。 |
| `GET /render?url=denied`、`url=challenge`、`url=busy` | 返回 422 并带 `challenge_detected=true`，累计计入 `blocked`，当前会话标记 burned 后整体重建（档位不变）。 |
| `GET /render?url=dynamic&policy=stealth`（服务以 `--policy economy` 启动） | `policy` 必须与启动时的 `--policy` 一致，不一致返回 400。 |
| `GET /stats` | 查看 HTTP 命中、会话状态、渲染计数、L0 缓存、RSS 和回收次数。 |

通过状态及拒绝页检查后，批准的静态样本只有在内容类型和响应字节摘要都匹配录制时才复用快照。动态页面和内容变化进入引擎渲染。可追加 `--capture` 重新录制静态样本并退出。

并发请求各用一个 context。默认空闲 120 秒或进程树 RSS 达到 256 MiB 时，在活动 context 收尾后回收，下一次需要时再起。

运行整套回归测试。

```sh
python3 -m unittest -v test_mvp
```

测试使用本地固定样本。其命中率取决于样本比例，真实流量命中率需要接入原服务后测量。
