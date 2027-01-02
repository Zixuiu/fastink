# 单会话渲染架构

FastInk 的 Rust 服务只有一条渲染路径：**L0 Cache → Session → Renderer → 写回 Cache**。

```mermaid
sequenceDiagram
  participant C as 客户端
  participant S as 服务
  participant K as Cache L0
  participant SS as Session
  participant B as Renderer（固定后端）
  C->>S: GET /render?url=...&policy=economy|stealth
  S->>K: 查缓存（key = sha256(url + 关键请求头 + 出口 IP + policy)）
  K-->>S: 命中 → 直接返回
  S->>SS: acquire()（过期/烧毁则整体重建）
  SS->>B: render（只用启动时选定的 backend）
  B-->>SS: snapshot + refs（或 409 BLOCKED_CHALLENGE）
  SS-->>S: 附加 backend_used / session_id / identity_hash / challenge_detected
  S->>K: 200 结果写回
  S-->>C: 返回
```

## 三条不可违反的原则

1. **不自动升级，不自动换挡。** 只有一个引擎（单二进制 `fastink-engine`）；`--policy economy|stealth` 选的是 profile 难度档：`economy` = 普通消费者设备，`stealth` = 企业无 GPU / 软件渲染的高匿名设备。请求、会话、重试都不改变档位；渲染失败就返回失败（502/504/422/409），不会换另一个引擎再试。请求里的 `policy` 参数只能和启动值一致，否则 400。
2. **身份自洽。** 一个会话 = 一套指纹 + 一个代理 + 一个 cookie jar + 一个后端实例。会话内每次请求都复用同一套身份（`session_id` 与 `identity_hash` 不变）；会话之间不共享 cookie、不交叉身份。
3. **失败如实报错，不换层。** 唯一的自动反应是「烧毁会话」：遇到挑战页 / 403 / 429 / 422 时把当前会话标记 burned 并丢掉，下一次请求用同一个后端、新身份重建会话；本次请求原样返回错误且 `challenge_detected=true`。连续 3 次被质询（中间没有成功渲染）就返回 `409 {"error": "BLOCKED_CHALLENGE"}`，让调用方自己决定要不要换 policy；worker 自己返回的 409 与四个契约字段会原样透传，不会转成 500。

## Session 生命周期

- 创建：第一次需要渲染时由 `SessionManager::acquire()` 创建。种子来自时钟 + 序号，`Identity::generate(seed)` 用确定性 PRNG 派生 OS、Chrome 版本、UA、平台、locale/时区/语言、WebGL vendor/renderer、canvas/audio 噪声种子、屏幕、CPU 核数、内存；`identity_hash` 是这些参数加 backend 的 SHA-256。
- 传递：`Browser` 启动 `fastink-engine worker` 时带上 `--policy economy|stealth`，并通过环境变量下发身份与代理：`FASTINK_IDENTITY`、`FASTINK_IDENTITY_SEED`、`OBSCURA_FINGERPRINT_SEED`、`FASTINK_DEVICE_PROFILE`、`TZ`、`FASTINK_PROXY` / `HTTP_PROXY` / `HTTPS_PROXY` / `ALL_PROXY`。身份由引擎的原生 V8 getter 安装（不再有页面侧 spoof 脚本）；请求本身只带目标与动作字段，不带档位字段。
- 到期：`--session-ttl-seconds` 默认 2400 秒（40 分钟，处于 30–45 分钟区间）。到期后整体重建，旧 worker 关闭。
- 烧毁：`dispatch::burns_session(status, body)` 为真即烧毁；重建后仍是同一个后端，`backend_used` 不变。
- 会话状态在 `/stats` 的 `session` 字段里可见：`id`、`backend`、`identity_hash`、`proxy`、`cookies`、`age_seconds`、`expires_in_seconds`、`renders`、`burned`，以及 `policy`、`ttl_seconds`、`rebuilds`、`consecutive_burns`。

## 缓存

- key = `sha256(url + Accept + Accept-Language + 出口 IP + policy)`，`stealth` 的结果永远不会给 `economy` 请求用。
- 默认 TTL 5 分钟（`--cache-ttl-seconds`，默认 300），容量按 `--cache-max-mib`（默认 16 MiB）LRU 淘汰。
- single-flight（`l0_cache::Flight`）：只做**去重**——同一个缓存 key 的并发未命中只放一个请求进入渲染，其余等缓存写回后读缓存；它不是并发上限。

## 并发模型

worker 槽位由 `--workers=N` 配置（每槽预留 110 MiB，即一个槽位一个引擎进程，进程里只有一个 V8 isolate），默认 4。启动时用 `session::slot_limit(backend, requested, memory_limit_bytes())` 按 cgroup v2 内存上限（无 cgroup 时用 `/proc/meminfo`）裁到能承受的槽位数；`memory_limit_bytes()` 读取进程 cgroup 的 `memory.max`。

## 接口

| 接口 | 说明 |
| --- | --- |
| `GET /render?url=<样本名｜目标名｜URL>&policy=economy｜stealth` | 渲染；返回体必含 `backend_used`、`session_id`、`identity_hash`、`challenge_detected` |
| `GET /stats` | 计数、会话、缓存 |
| `POST /cache/invalidate[?url=...]` | 清空 / 按 URL 清 L0 |
| `GET /api/health` | 存活检查 |

静态提取（`extract_static(html)`）只用于运营方提供的 `transform`：它在 QuickJS 里读响应正文的字符串，不执行页面 JS。
