# Linux Rust 渲染服务

FastInk 的 Rust 服务是「Cache + 单一会话渲染器」：进程启动时选定一个后端（`mode=fast` → Obscura，`mode=stealth` → Camoufox），之后每个会话只用这一个后端跑到底。没有自动升级，没有自动改走；渲染失败就如实返回失败。

```mermaid
flowchart LR
  R[请求 /render] --> C{Cache L0}
  C -- 命中 --> O[返回]
  C -- 未命中 --> S[Session<br/>固定 backend + 固定身份]
  S --> REN[Renderer<br/>只调这一个 backend]
  REN --> W[写回 Cache]
  W --> O
```

服务绑定到 `127.0.0.1`，接口：

- `GET /render?url=<样本名 | 目标名 | URL>&mode=fast|stealth`：渲染一个页面。`mode` 可省略；如果传入值不同于进程启动时的 `--mode`，返回 400。返回体在 `snapshot`/`refs` 之外带 `backend_used`、`session_id`、`identity_fingerprint_hash`。
- `GET /stats`：请求计数、会话状态、渲染后端统计和 L0 缓存统计。
- `POST /cache/invalidate[?url=<URL 编码后的 URL>]`：清空 L0 缓存。
- `GET /api/health`：存活检查。

用 `--targets /path/to/targets.json` 注册授权页面。配置格式和 `record --target` 见[录制说明](docs/recording.md)。整体架构见[单会话渲染架构](docs/architecture.md)。

## 运行

编译所在的机器与并发限制（临时机 4 核，只用 `-j 4`，一台机同一时间只跑一个编译）见[构建说明](docs/build.md)。

在 `rust/` 目录运行。需要稳定版 Rust、C 工具链、Python 3.11+、Playwright。

```sh
python3 -m pip install -r ../requirements.txt
python3 -m playwright install chromium
cargo build --locked --release
# mode=fast：固定 Obscura
./target/release/camoufox-replay --port 8792 --mode fast --obscura-executable /path/to/obscura
# mode=stealth：固定 Camoufox
./target/release/camoufox-replay --port 8792 --mode stealth --camoufox-executable /path/to/camoufox
```

`--mode` 还可以用 `--obscura-stealth` 打开 Obscura 的 stealth 特性、`--spoof camoufox` 把会话身份注入页面（会话身份始终会通过 `FASTINK_IDENTITY` 注入，`--spoof` 只为兼容旧参数保留），详见 [docs/spoof-camoufox.md](docs/spoof-camoufox.md)。

## 会话

一个会话 = 一套身份指纹 + 一个代理 + 一个 cookie jar + 一个后端实例（一个 worker 进程）。

- 会话在第一次需要渲染时创建，同进程内后续请求全部复用同一个会话（`session_id` 不变），所以同一会话内 UA、时区、WebGL vendor/renderer、canvas 噪声、音频噪声完全一致。
- 身份由会话种子派生：Rust 侧用种子生成完整的身份参数（`session::Identity`），把参数一起交给 worker，于是页面读到的值和 `identity_fingerprint_hash`（身份参数的 SHA-256，带 backend 前缀）一一对应。
- 会话默认 40 分钟到期（`--session-ttl-seconds`，建议 1800–2700，即 30–45 分钟）。到期后整体重建：新种子、新指纹、新代理、新浏览器上下文，旧会话的 worker 关掉。
- 遇到挑战页 / 403 / 429 / 422 → 把当前会话标记 burned → 整体重建；**后端不变**，本次请求如实返回错误，不重试、不换后端。
- 代理由 `--proxy-url` 指定（可重复），每新建一个会话轮换一个；worker 进程同时拿到 `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY`。
- cookie 由会话自己的浏览器实例持有（每个会话一个全新上下文/进程），会话之间不共享。

## 并发与单飞

- worker 活跃槽位默认 4，`--worker-slots` 可调，上限由 cgroup v2 内存（没有 cgroup 时看 `/proc/meminfo` 的 `MemTotal`）自动算出：Camoufox 每槽 220 MiB、Obscura 每槽 40 MiB。启动日志第一行会打印 `mode= backend= worker_slots= session_ttl_seconds=`。
- L0 读取路径的 single-flight 是**去重**：同一个缓存 key 的并发未命中只让一个请求进入渲染，其余等它写回缓存再读，它不是并发上限；真正的并发上限是 worker 槽位。

## 缓存与请求路径

- L0 是进程内 LRU 缓存，容量按 `--cache-max-mib`（默认 16 MiB），键由 URL、Accept、Accept-Language 和出口 IP 组成，TTL 默认 30 秒（`--cache-ttl-seconds`，传 0 关闭）。所有返回 200 的结果都写回同一个 L0 缓存，TTL 内重复请求直接命中、不访问上游也不进入渲染器；授权目标可在 targets JSON 里用 `ttl_seconds` 单独覆盖 TTL（0 表示该目标不缓存，上限 86400）。失效策略：TTL 到期失效；静态样本过期后用 ETag 或 Last-Modified 做条件请求，304 时刷新条目并计入 `revalidated_304`；请求带 `Cache-Control: no-cache` / `no-store`（或 `Pragma: no-cache`）时跳过缓存并刷新；`POST /cache/invalidate` 清空全部条目。
- 渲染前还有一次轻量 HTTP 探测：已审核指纹（`approved.sha256`）命中就直接返回；`transform` 走静态提取 `extract_static(html)`——它只在 QuickJS 里跑运营方给的转换函数，读响应正文的字符串，**不执行页面 JS**（页面里的 `<script>` 永远不会被求值），结果不匹配审核摘要就交给渲染器。
- 可选挑战解题器（`--cfsolve-bin` + `--cfsolve-profiles`，cfsolve）只在渲染前换一次 clearance 或 token，然后把 token 交给当前会话的渲染器；它不是另一层后端，也不改变后端选择。
- 渲染器只调用会话的固定后端，失败如实返回（502/504/422）。服务日志每渲染一次打印一行：`render kind=... resource=... mode=... backend_used=... session_id=... identity_fingerprint_hash=... status=...`。

## 统计

`/stats` 约每 250 ms 采样一次内存。字段：

- `backend`（`obscura` 或 `camoufox`）、`session`（当前会话：`id`、`backend`、`identity_fingerprint_hash`、`proxy`、`cookies`、`age_seconds`、`expires_in_seconds`、`renders`、`burned`，以及 `mode`、`ttl_seconds`、`rebuilds`）。
- `requests`、`http_hits`、`browser_requests`、`browser_hits`、`blocked`、`failed`、`l0_cache`、`l1_http`、`static_extract`、`l2_cfsolve`、`obscura_renders`、`camoufox_renders`、`revalidated_304`、`thin_http_responses`。
- `browser`：worker 的 `engine`、`launches`、`active_contexts`、`idle_closures`、`rss_closures`、`restart_closures` 等。
- `avg_rss_mb`、`peak_rss_mb`、`peak_rss_with_backend_mb`、`backend_peak_rss_mb`（MiB）。
- `cache`：`ttl_seconds`、`max_entries`、`entries`、`approx_bytes`、`evictions`。

## 内存与 cgroup

```sh
./target/release/camoufox-replay --port 8792 \
  --mode stealth \
  --camoufox-executable /path/to/camoufox \
  --cgroup-root /sys/fs/cgroup/path-to-delegated-parent
```

委派父级需要是可写的 cgroup v2，`cgroup.subtree_control` 中须启用 `memory`。将服务放在该父级下的独立叶子组，并授予服务账号向同级组迁移进程的权限。传入 `--main-cgroup /sys/fs/cgroup/path-to-main-leaf` 后，服务确认该叶子只包含自身，按 `--rss-mib` 设置 `memory.max`（默认 256 MiB）。

stealth 模式下服务为每个 worker 单独建组，写入 `--backend-memory-mib`（默认 1536 MiB）的 `memory.max` 和 `memory.oom.group=1`，worker 执行前移入组；OOM 后本次请求失败，下次请求建新 worker，累计见 `browser.cgroup_oom_kills`。`--cgroup-root` 也可显式传入同一个父级。

worker 默认空闲 120 秒，或进程树 RSS 达到阈值时在活动任务完成后回收；`--restart-contexts` / `--restart-seconds` 控制周期重启（传 0 关闭），计数见 `browser.restart_closures`。

## 验收

```sh
cargo test --locked
cargo build --locked
python3 -B test_integration.py ./target/debug/camoufox-replay --obscura-executable /path/to/obscura
./target/debug/camoufox-replay record
```

单元测试覆盖：身份是种子的纯函数（同种子同指纹、不同种子不同指纹）、会话 10 次请求同一 `session_id`/`identity_fingerprint_hash`、TTL 到期整体重建且重建后身份不混用、challenge/403 烧毁会话后重建但后端不变、`mode` 请求级不可改、worker 槽位按内存上限裁剪、并发缓存去重与失效。线上命中率读取 `/stats`。

历史实测数据和差异归因见 [docs/acceptance.md](docs/acceptance.md)、[docs/perf-standard.md](docs/perf-standard.md)、[docs/render-parity.md](docs/render-parity.md)。

## Windows

Windows 原生构建运行 `camoufox-replay.exe`；stealth 模式的每 worker cgroup v2 在 Windows 上替换为 Job Object（`memory.max` 对应 `--backend-memory-mib`），`--main-cgroup` 与 `--cgroup-root` 在 Windows 上会直接报错。worker 进程使用 `python` 启动。
