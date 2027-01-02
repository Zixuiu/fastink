# Linux Rust 渲染服务

FastInk 的 Rust 服务是「Cache + 单一会话渲染器」：**一个二进制 `fastink-engine`、一个引擎**。进程启动时选定一档 profile 难度（`--policy economy|stealth`），之后每个会话只用这一套身份跑到底。没有自动升级，没有自动换档，也没有第二个引擎；渲染失败就如实返回失败。

> 文档口径：本仓库文档按最终规格书写（单二进制 `fastink-engine`、单引擎、`policy` 是 profile 难度档）。命令行参数名与 `/stats` 字段以源码为准。

```mermaid
flowchart LR
  R[请求 /render] --> C{Cache L0}
  C -- 命中 --> O[返回]
  C -- 未命中 --> S[Session<br/>固定 profile 档 + 固定身份]
  S --> REN[Renderer<br/>只调这一个引擎]
  REN --> W[写回 Cache]
  W --> O
```

`policy` 两档都在同一个引擎里，区别只在 profile：

| policy | profile 档位 |
| --- | --- |
| `economy` | 普通消费者设备（主流桌面机、有 GPU、常见分辨率与字体） |
| `stealth` | 企业无 GPU / 软件渲染的高匿名设备（企业档屏幕池 / hc4 dm8、WebGL 软件渲染 `Mesa` / `llvmpipe (LLVM 18.1.8, 256 bits)`、`--stealth-proxy-url` 更强代理池） |

服务绑定到 `127.0.0.1`，接口：

- `GET /render?url=<样本名 | 目标名 | URL>&policy=economy|stealth`：渲染一个页面（唯一的渲染入口，旧的分路由 `/render/<名字>` 已移除、会 404）。`policy` 可省略；如果传入值不同于进程启动时的 `--policy`，返回 400。返回体必含 `backend_used`、`policy`、`session_id`、`identity_hash`、`challenge_detected`（bool），再加原有的 `snapshot` / `refs`（或 `error`）。未知目标 404；检测到挑战返回 409 `{"error":"CHALLENGE_DETECTED","challenge_detected":true}`；连续 3 次被质询返回 409 `BLOCKED_CHALLENGE`；被拒绝 422；超时 504。
- `GET /stats`：请求计数、会话状态、渲染后端统计和 L0 缓存统计。
- `POST /cache/invalidate[?url=<URL 编码后的 URL>]`：清空 L0 缓存。
- `GET /api/health`：存活检查。

```sh
curl -sS 'http://127.0.0.1:8792/render?url=static&policy=economy'
curl -sS --get 'http://127.0.0.1:8792/render' \
  --data-urlencode 'url=https://example.com/' --data-urlencode 'policy=economy'
```

用 `--targets /path/to/targets.json` 注册授权页面。配置格式和 `record --target` 见[录制说明](docs/recording.md)。整体架构见[单会话渲染架构](docs/architecture.md)，Python 侧对接约定见 [docs/python-renderer-api.md](docs/python-renderer-api.md)。

## 运行

编译所在的机器与并发限制（临时机 4 核，只用 `-j 4`，一台机同一时间只跑一个编译）见[构建说明](docs/build.md)。

在 `rust/` 目录运行。需要稳定版 Rust 与 C 工具链。

```sh
cargo build --locked --release
# policy=economy：普通消费者设备档
./target/release/fastink-engine --port 8792 --policy economy
# policy=stealth：企业无 GPU / 软件渲染高档
./target/release/fastink-engine --port 8792 --policy stealth
```

启动第一行日志会打印 `policy= backend= worker_slots= memory_limit_mib= session_ttl_seconds=`。

同一个 `fastink-engine` 二进制还带两个客户端子命令（只是到运行中服务 `/render` 的 HTTP 请求，不启动引擎、不启动浏览器）：

```sh
./target/release/fastink-engine --policy economy render https://example.com -e http://127.0.0.1:8792
./target/release/fastink-engine --policy economy mcp --endpoint http://127.0.0.1:8792   # stdio MCP
```

`render` 打印 `/render` 的 aria 快照文本（`--json` 打原始 JSON）；`mcp` 在 stdio 上说 MCP（`initialize` / `ping` / `tools/list` / `tools/call`，唯一工具 `render`），四字段与 `/render` 一致，挑战返回工具错误而不是页面内容。一条命令验收（起服务 → `/stats` → `/render` → MCP 握手 → `ldd` / `ps` 红线）见 `tools/single-binary-accept.sh`，口径见根目录 [README.md「单二进制怎么跑」](../README.md#单二进制怎么跑一条命令验收)。

## 会话

一个会话 = 一套身份指纹 + 一个代理 + 一个 cookie jar + 一个引擎 context（一个 worker 槽位）。

- 会话在第一次需要渲染时创建，同进程内后续请求全部复用同一个会话（`session_id` 不变），所以同一会话内 UA、时区、WebGL vendor/renderer、canvas 噪声、音频噪声完全一致。
- 身份由会话种子派生：Rust 侧用种子生成完整的身份参数（`session::Identity`），把参数一起交给 worker（`FASTINK_IDENTITY`、`FASTINK_IDENTITY_SEED`、`OBSCURA_FINGERPRINT_SEED`），于是页面读到的值和 `identity_hash`（身份参数加引擎版本的 SHA-256）一一对应。
- 会话默认 40 分钟到期（`--session-ttl-seconds`，建议 1800–2700，即 30–45 分钟）。到期后整体重建：新种子、新指纹、新代理、新 context。
- 遇到挑战页 / 403 / 429 / 422 → 把当前会话标记 burned → 整体重建；**档位不变**，本次请求如实返回错误（`challenge_detected=true`）。
- 连续 3 次 burned（中间没有成功渲染）→ 返回 `{"error": "BLOCKED_CHALLENGE"}`，让调用方自己决定要不要换 policy；服务内部绝不偷偷换档。任何一次成功渲染会把连续计数清零。
- 代理由 `--proxy-url` 指定（可重复），每新建一个会话轮换一个；worker 进程同时拿到 `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY`。
- cookie 由会话自己的 context 持有，会话之间不共享。

## 并发与去重

- worker 槽位：`--workers=N`（每槽位预留 110 MiB，按峰值门线算），默认 4；一个槽位对应一个引擎进程（单 V8 isolate），槽位之间不共享进程，所以单实例峰值得以压在 110 MiB 以内；启动时按 cgroup v2 内存上限（没有 cgroup 时看 `/proc/meminfo` 的 `MemTotal`）自动算出可承受的槽位数，`session::slot_limit` 是纯函数并有单元测试。
- L0 读取路径的 single-flight 是**去重**：同一个缓存 key 的并发未命中只让一个请求进入渲染，其余等它写回缓存再读，它不是并发上限，也不是并发控制；真正的并发上限是 worker 槽位。

## 缓存与请求路径

- L0 是进程内 LRU 缓存，容量按 `--cache-max-mib`（默认 16 MiB）。缓存 key = `sha256(url + Accept + Accept-Language + 出口 IP + policy)`，所以 `policy=stealth` 的结果永远不会给 `policy=economy` 用。TTL 默认 5 分钟（`--cache-ttl-seconds`，默认 300，传 0 关闭）。所有返回 200 的结果都写回同一个 L0 缓存，TTL 内重复请求直接命中、不访问上游也不进入渲染器；授权目标可在 targets JSON 里用 `ttl_seconds` 单独覆盖 TTL（0 表示该目标不缓存，上限 86400）。失效策略：TTL 到期失效；静态样本过期后用 ETag 或 Last-Modified 做条件请求，304 时刷新条目并计入 `revalidated_304`；请求带 `Cache-Control: no-cache` / `no-store`（或 `Pragma: no-cache`）时跳过缓存并刷新；`POST /cache/invalidate` 清空全部条目。
- 渲染前还有一次轻量 HTTP 探测：已审核指纹（`approved.sha256`）命中就直接返回；`transform` 走静态提取 `extract_static(html)`——它只在 QuickJS 里跑运营方给的转换函数，读响应正文的字符串，**不执行页面 JS**（页面里的 `<script>` 永远不会被求值），结果不匹配审核摘要就交给渲染器。
- 可选挑战解题器（`--cfsolve-bin` + `--cfsolve-profiles`，cfsolve）只在渲染前换一次 clearance 或 token，然后把 token 交给当前会话的渲染器；它不是另一个后端，也不改变 policy 选择。
- 渲染器只调用这一个引擎，失败如实返回（502/504/422）。服务日志每渲染一次打印一行：`render kind=... resource=... policy=... backend_used=... session_id=... identity_hash=... challenge_detected=... status=...`。

## 统计

`/stats` 约每 250 ms 采样一次内存。字段：

- `session`（当前会话：`id`、`identity_hash`、`proxy`、`cookies`、`age_seconds`、`expires_in_seconds`、`renders`、`burned`，以及 `policy`、`ttl_seconds`、`rebuilds`、`consecutive_burns`）。
- `requests`、`http_hits`、`browser_requests`、`browser_hits`、`blocked`、`failed`、`l0_cache`、`l1_http`、`static_extract`、`l2_cfsolve`、`render_count`、`revalidated_304`、`thin_http_responses`。
- `browser`：`engine`、`launches`、`active_contexts`、`idle_closures`、`rss_closures`、`restart_closures` 等。
- `avg_rss_mb`、`peak_rss_mb`、`peak_rss_with_backend_mb`、`backend_peak_rss_mb`（MiB）。
- `cache`：`ttl_seconds`、`max_entries`、`entries`、`approx_bytes`、`evictions`。

## 内存与 cgroup

```sh
./target/release/fastink-engine --port 8792 \
  --policy economy \
  --cgroup-root /sys/fs/cgroup/path-to-delegated-parent
```

委派父级需要是可写的 cgroup v2，`cgroup.subtree_control` 中须启用 `memory`。将服务放在该父级下的独立叶子组，并授予服务账号向同级组迁移进程的权限。传入 `--main-cgroup /sys/fs/cgroup/path-to-main-leaf` 后，服务确认该叶子只包含自身，按 `--rss-mib` 设置 `memory.max`（默认 256 MiB）。

服务为每个 worker 单独建组，写入 `--backend-memory-mib`（默认 1536 MiB）的 `memory.max` 和 `memory.oom.group=1`，worker 执行前移入组；OOM 后本次请求失败，下次请求建新 worker，累计见 `browser.cgroup_oom_kills`。`--cgroup-root` 也可显式传入同一个父级。

worker 默认空闲 120 秒，或进程树 RSS 达到阈值时在活动任务完成后回收；`--restart-contexts` / `--restart-seconds` 控制周期重启（传 0 关闭），计数见 `browser.restart_closures`。

## 验收

```sh
cargo test --locked
cargo build --locked
./target/debug/fastink-engine --port 8792 --policy economy
```

单元测试覆盖：身份是种子的纯函数（同种子同哈希、不同种子不同哈希）、同一会话 10 次请求同一个 `session_id` / `identity_hash`、TTL 到期整体重建且重建后身份不混用、challenge/403 烧毁会话后重建但档位不变、连续 3 次 burned 返回 `BLOCKED_CHALLENGE`、请求级 `policy` 不可改、worker 槽位按内存上限裁剪、L0 去重与失效、缓存 key 带 policy（stealth 结果不给 economy 用）。线上命中率读取 `/stats`。

端到端验收线（单二进制、内存 PSS 60–110 MB、CreepJS / FingerprintJS / 反爬五站、速度 p50）见仓库根目录 [README.md「验收线」](../README.md#验收线)。历史实测数据和差异归因见 [docs/acceptance.md](docs/acceptance.md)、[docs/perf-standard.md](docs/perf-standard.md)、[docs/render-parity.md](docs/render-parity.md)。

## Windows

Windows 原生构建运行 `fastink-engine.exe`；每 worker 的 cgroup v2 在 Windows 上替换为 Job Object（`memory.max` 对应 `--backend-memory-mib`），`--main-cgroup` 与 `--cgroup-root` 在 Windows 上会直接报错。
