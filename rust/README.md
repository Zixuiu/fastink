# Linux Rust 渲染服务

FastInk 的 Rust 服务 = 响应缓存 + 单一会话渲染服务：启动时用 `--engine obscura` 或 `--engine camoufox` 选一个引擎，整个进程都用它和它的同一套身份渲染，不在引擎之间切换。

服务绑定到 `127.0.0.1`，保留 `GET /render/{fixture}`、`GET /stats` 和 `{"snapshot": "...", "refs": {...}}`。用 `--targets /path/to/targets.json` 注册授权页面。配置格式和 `record --target` 见[录制说明](docs/recording.md)。

## 运行

编译所在的机器与并发限制（临时机 4 核，只用 `-j 4`，一台机同一时间只跑一个编译）见[构建说明](docs/build.md)。

在 `rust/` 目录运行。需要稳定版 Rust、C 工具链、Python 3.11+、Playwright。安装 Obscura 0.3.0 后，Obscura 默认通过 CDP 使用它，路径可用 `--obscura-executable` 指定。服务找不到 Obscura 时使用 Chromium。Chromium 也用于录制参考。

```sh
python3 -m pip install -r ../requirements.txt
python3 -m playwright install chromium
cargo build --locked --release
./target/release/camoufox-replay --port 8792
```

用 `--port 0` 让系统分配空闲端口。`--engine obscura`（默认）走 Obscura，`--engine camoufox` 走 Camoufox，两者都需要对应的可执行文件（`--obscura-executable` / `--camoufox-executable`）。

Obscura 伪装：`--obscura-stealth` 用带 stealth 特性的 Obscura 启动 `--stealth`；`--spoof camoufox` 给每个 Obscura context 生成随机且自洽的身份（UA/Client Hints、屏幕/窗口、时区/语言、字体、语音、媒体设备、canvas/音频噪声），默认关闭，详见 [docs/spoof-camoufox.md](docs/spoof-camoufox.md)。

Obscura 内核伪装：`rust/obscura-kernel/` 把 canvas/音频噪声、WebGL vendor/renderer、时区/语言、字体与语音表直接下到 `--stealth` 构建的 V8 bootstrap（按 `OBSCURA_FINGERPRINT_SEED` 每会话稳定、跨会话变化），无需每 context 注入脚本；`--obscura-stealth` 启动时自动按进程生成种子。构建与对照数据见 [docs/obscura-kernel-stealth.md](docs/obscura-kernel-stealth.md)。WebGL 的 SwiftShader 软件渲染怎么开、实测边界（上下文/参数/着色器可用，绘制/回读在本机 SwiftShader 崩）和伪装层假 WebGL 的补齐见 [docs/webgl-software-rendering.md](docs/webgl-software-rendering.md)；整页 Cloudflare 质询过不去的实测与可行路径见 [docs/cloudflare-challenge-status.md](docs/cloudflare-challenge-status.md)。

渲染一致性（Obscura 与 Chromium 的逐页截图、像素差、结构差、几何断言）：对拍脚本在 `tools/render-parity/`，实测结果与差异归因见 [docs/render-parity.md](docs/render-parity.md)。

## 请求层与统计

- 缓存是进程内 LRU 缓存，容量 256 个条目，键由 URL、Accept、Accept-Language 和出口 IP 组成，TTL 默认 30 秒（`--cache-ttl-seconds`，传 0 关闭）。所有返回 200 的结果——内置样本（含 `/render/dynamic`）和授权目标的 HTTP / JS / 浏览器渲染结果——都写回同一个缓存，TTL 内重复请求直接命中、不访问上游也不进入浏览器；授权目标可在 targets JSON 里用 `ttl_seconds` 单独覆盖 TTL（0 表示该目标不缓存，上限 86400）。失效策略：TTL 到期失效；静态样本过期后用 ETag 或 Last-Modified 做条件请求，304 时刷新条目并计入 `revalidated_304`；错误或回退时移除条目；请求带 `Cache-Control: no-cache` / `no-store`（或 `Pragma: no-cache`）时跳过缓存并刷新；`POST /cache/invalidate` 清空全部条目，带 `?url=<URL 编码后的 URL>` 只清该 URL 的条目，返回 `{"invalidated": n}`。`/stats` 的 `cache` 字段给出 `ttl_seconds`、`max_entries`、`entries`、`approx_bytes`、`evictions`。缓存读取路径带跨请求 single-flight，同一 key 的并发请求只由一个请求访问上游，其余等待后重查缓存。
- HTTP 直取使用标准 HTTP(S)，响应体上限 1 MiB。状态为 200、内容类型为 HTML 且字节摘要匹配时，复用已批准的快照。短响应计入 `thin_http_responses`。
- JS 转换使用内嵌的 rquickjs（QuickJS 绑定），不是 veri。每次转换创建独立 QuickJS 上下文，内存上限 16 MiB，脚本时限约 100 ms，转换函数只接收响应正文数据。当前正文摘要和已审核摘要一致，且快照与引用逐字段相等时，才返回转换结果并计入 `l1_5_js`。其他情况交给浏览器渲染。
- HTTP 拒绝、挑战识别和限流返回 422。配置 `--cfsolve-bin` 与 `--cfsolve-profiles` 后，Cloudflare 挑战页先由 cfsolve 子进程换取 `cf_clearance` 并重试一次 HTTP 直取，clearance 按 host 与出口 IP 缓存；cfsolve 未能解决时交给渲染引擎。profile 轮换与重录见 [docs/profile-recording.md](docs/profile-recording.md)。
- Obscura 复用一个 Obscura 进程，每个并发槽位使用独立 CDP 连接与 context（连接数等于 `--l3-contexts`，默认取 CPU 核数和 4 中较小者）。服务在回环地址启动 CDP，通过同源 HTTP 客户端检查和回填响应。同时传入 `--enable-l4` 与 `--camoufox-executable` 后，授权目标遇到 Obscura 的 502 或 504 时进入 Camoufox。Camoufox 有独立信号量，上限取 CPU 核数和 2 中较小者，Gecko 兼容适配器串行打开 context。
- Obscura 样本回退计入 `l3_engine`，显式 Chromium 回放的样本回退计入 `legacy_chromium_requests`。显式 `--engine camoufox` 的样本回放计入 `l4_camoufox`。`/stats` 的 `browser.engine` 和 `l3_browser.engine` 显示实际引擎。
- 服务启动后会异步预热 Obscura 浏览器（含一个已建好的 context 和预热页面），缩短首个请求的冷启动；预热同样受 `--idle-seconds` 空闲回收和 `--rss-mib` 水位约束，传 `--no-prewarm` 可关闭。授权目标每次渲染使用独立 context；本地样本回放每个并发槽位复用各自的 context 和预热页面，同一页面每渲染 4 次后重建，避免页面复用的内存增长。导航等到 `DOMContentLoaded`，上限 15 秒。worker 默认空闲 120 秒，或浏览器进程树 RSS 达到本层回收阈值时，在活动任务完成后回收。普通 worker 的 `--rss-mib` 默认 256 MiB（Windows 上 Chromium 为 512 MiB）；Camoufox 默认关闭，开启后其 `--l4-memory-mib` 默认 1536 MiB。
- 以下 Camoufox 行为仅在开启 `--enable-l4` 时生效。Camoufox 父进程存在 Juggler 内存不回收问题，除水位回收外还会按 `--l4-restart-contexts`（默认 20 个已关闭 context）或 `--l4-restart-seconds`（默认 300 秒）在无活动任务时强制重启，累计次数见 `l4_browser.restart_closures`。Obscura 也支持同样的周期重启，参数为 `--l3-restart-contexts`（默认 50）和 `--l3-restart-seconds`（默认 600），传 0 关闭，计数见 `l3_browser.restart_closures`。安装 `camoufox` Python 包时，Camoufox 通过其 Camoucat 启动器和指纹 context（`os=linux`、`CAMOU_CONFIG_1`/`CAMOU_PREFS_1`、`geoip=False` 跳过离线 IP 地理查询以缩短冷启动、排除 UBO 扩展以省约 200 MiB 并让浏览器能在 1536 MiB 水位内保持热复用）启动浏览器；未安装时退回 Playwright 直接启动并写入压缩内存的 `user.js` prefs（`dom.ipc.processCount=1`、禁用磁盘/内存缓存、关闭合成动画等）。
- 授权目标在 Camoufox 渲染时放行 `challenges.cloudflare.com` 的挑战脚本，页面内嵌 Turnstile 组件会在超时内等待 token；未自动通过时 1.2 秒后关闭 cookie 提示并点击组件复选框，之后每 2 秒重试、按 100 毫秒轮询 token，再继续生成快照。单个 Camoufox 目标请求上限 52 秒，worker 整次渲染上限 50 秒，目标请求总预算 70 秒。拦截到的响应以 `accept-encoding: identity` 重新拉取，避免 zstd/gzip 响应体在回填时重复编码。Obscura 的 CDP 引擎遇到未通过的 Turnstile 只等待 1 秒即按 504 超时返回（页面没有 Turnstile 组件或挑战标题时不再空等这一秒），把这次超时当作渲染失败返回；同一目标 URL 在 10 分钟内会记住这次超时。 Camoufox 目标不拦截文档响应，允许整页式 Cloudflare 质询先正常加载，拿到 token 后再等待质询页清除（最长 12 秒）；iframe 内优先按 checkbox/button/label 定位点击，坐标点击兜底。 开启 Camoufox 时服务启动后也会异步预热一个 Camoucat 浏览器（同样受 120 秒 idle 回收与 1536 MiB 水位约束），Camoufox 关闭时不预热、不启动任何 Camoufox 进程；目标可在 JSON 中配置 `allow_images: true` 允许同源图片加载以得到更完整画面（默认拦截），字体、媒体和 tracker 始终拦截。目标配置支持可选 `actions` 数组，在拿到 Turnstile token 后按顺序执行：`fill`（配 `value` 或 `value_env` 环境变量名）、`click`、`wait_selector`、`wait_ms`，开启 Camoufox 时，已有 `actions` 的目标会跳过 Obscura 直接走 Camoufox；例如 Pirten 登录可配置填邮箱/密码并点击提交。
- `/stats` 约每 250 ms 采样一次。`avg_rss_mb` 和 `peak_rss_mb` 统计服务、缓存与渲染引擎的 RSS，`peak_rss_with_l4_mb` 统计服务及全部子进程在同一次采样的总峰值，`l4_peak_rss_mb` 统计 Camoufox worker 子树的独立峰值。数值均以 MiB 计。RSS 采样在 Linux 读取 `/proc`，在 Windows 使用 ToolHelp 进程快照配合 `GetProcessMemoryInfo` 读取工作集。
- 代码结构：`platform` 收口各平台差异（Linux cgroup v2、Windows Job Object、RSS 采样）；`fallback` 是目标请求的状态机（HTTP/cfsolve → 渲染），每次状态迁移都是纯函数；`browser::Engine` 与 `l2_cfsolve::Solver` 是浏览器层和解题层的接口，`service.rs` 里的 mock 测试不需要启动真实浏览器。

## Camoufox 硬内存上限

```sh
./target/release/camoufox-replay --port 8792 \
  --enable-l4 \
  --camoufox-executable /path/to/camoufox \
  --l4-cgroup-root /sys/fs/cgroup/path-to-delegated-parent
```

委派父级需要是可写的 cgroup v2，`cgroup.subtree_control` 中须启用 `memory`。将服务放在该父级下的独立叶子组，并授予服务账号向同级组迁移进程的权限。传入 `--main-cgroup /sys/fs/cgroup/path-to-main-leaf` 后，服务确认该叶子只包含自身，按 `--rss-mib` 设置 `memory.max`（默认 256 MiB）。缓存与渲染引擎 继承此限制。

开启 Camoufox 并配置 Camoufox 时，`--main-cgroup` 的父级会自动用于 Camoufox，也可显式传入同一个 `--l4-cgroup-root`。服务为每个 Camoufox worker 单独建组，默认写入 `memory.max=1610612736` 和 `memory.oom.group=1`，在 worker 执行前将其移入组。`--l4-memory-mib` 同时调整 Camoufox 硬上限和软回收阈值。Camoufox OOM 后本次请求失败，下次 Camoufox 请求会创建新 worker，累计值见 `l4_browser.cgroup_oom_kills`。

给服务叶子组设置 256 MiB 硬上限前，先实测目标 Obscura 引擎。当前 Chromium 在本地样本的进程树峰值可超过 256 MiB。未配置委派父级时，Camoufox 使用独立的 RSS 回收阈值。

## 验收

```sh
cargo test --locked
cargo build --locked
python3 -B test_integration.py ./target/debug/camoufox-replay
python3 -B test_integration.py ./target/debug/camoufox-replay \
  --obscura-executable /path/to/obscura
python3 -B test_integration.py ./target/debug/camoufox-replay \
  --camoufox-executable /path/to/camoufox
./target/debug/camoufox-replay record
```

集成测试使用本地授权站点，覆盖缓存再验证、浏览器回收、授权目标录制及层级统计。线上命中率和回退比例需要在部署后读取 `/stats`。

本地样本的 `/stats` 验收数据（含 `avg_rss_mb`、`peak_rss_mb`、`l4_ratio` 等）可用 `python -B measure_stats.py ./target/release/camoufox-replay` 复现（不传二进制时按平台自动取 `target/release/camoufox-replay[.exe]`），实测结果与 aarch64 检查记录见 [docs/acceptance.md](docs/acceptance.md)。这些数字来自本地固定样本，不是真实流量。

## 性能验收

性能按 [docs/benchmark.md](docs/benchmark.md) 的三组数测：检测站组（5 站 × 10 profile，CreepJS lies < 5、FingerprintJS 哈希全不同且稳定）、反爬站组（5 站 × 20 次，失败必须带 `challenge_detected`）、内存实测（`smem -P obscura-forged` / `smem -P camoufox` 的每实例 PSS），另附缓存命中延迟与 economy 的并发 N 延迟/RSS。口径见 [docs/perf-standard.md](docs/perf-standard.md)。

- **single-flight 是去重，不是并发**：同一缓存 key 的并发请求只渲染一次；并发档位用互不相同的 URL，**绝不许把排队 p50 写成并发 p50**。
- **不测自动降级，因为没有降级**：`policy=economy` 固定 Obscura，`policy=stealth` 固定 Camoufox。
- 会话一致性（同 session_id 身份一致、TTL 重建不混用、日志 `backend_used` 单值）用 `rust/accept_session.py` 验收，见 [docs/acceptance.md](docs/acceptance.md)。

```sh
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group detection,antibot,memory
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group antibot --policy stealth
python3 rust/accept_session.py --base-url http://127.0.0.1:8793 --policy stealth
```

## Windows

Windows 原生构建运行 `camoufox-replay.exe`。缓存与渲染引擎 行为与 Linux 相同；Camoufox 的每 worker cgroup v2 在 Windows 上替换为 Job Object（`memory.max` 对应 `--l4-memory-mib`），`--main-cgroup` 与 `--l4-cgroup-root` 在 Windows 上会直接报错。worker 进程使用 `python` 启动。使用 Camoucat/Camoufox 内核时需要 Playwright 1.49.x（新版 Juggler 协议不兼容），可在独立目录安装后用 `PYTHONPATH` 指定。

```sh
cargo build --locked --release
./target/release/camoufox-replay.exe --port 8792 --engine camoufox --camoufox-executable C:/path/to/camoucat.exe
```
