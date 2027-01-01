# 单会话渲染架构

FastInk 的 Rust 服务只有一条渲染路径：**L0 Cache → Session → Renderer → 写回 Cache**。

```mermaid
sequenceDiagram
  participant C as 客户端
  participant S as 服务
  participant K as Cache L0
  participant SS as Session
  participant B as Renderer（固定后端）
  C->>S: GET /render?url=...&mode=fast|stealth
  S->>K: 查缓存
  K-->>S: 命中 → 直接返回
  S->>SS: acquire()（过期/烧毁则整体重建）
  SS->>B: render（只用启动时选定的 backend）
  B-->>SS: snapshot + refs
  SS-->>S: 附加 backend_used / session_id / identity_fingerprint_hash
  S->>K: 200 结果写回
  S-->>C: 返回
```

## 三条不可违反的原则

1. **不自动升级，不自动回退。** 后端在进程启动时由 `--mode` 选定：`mode=fast` → Obscura，`mode=stealth` → Camoufox。请求、会话、重试都不改变后端；渲染失败就返回失败（502/504/422），不会换一个后端再试。请求里的 `mode` 参数只能和启动值一致，否则 400。
2. **身份自洽。** 一个会话 = 一套指纹 + 一个代理 + 一个 cookie jar + 一个后端实例。会话内每次请求都复用同一套身份（`session_id` 与 `identity_fingerprint_hash` 不变）；会话之间不共享 cookie、不交叉身份。
3. **失败如实报错，不换层。** 唯一的自动反应是「烧毁会话」：遇到挑战页 / 403 / 429 / 422 时把当前会话标记 burned 并丢掉，下一次请求用同一个后端、新身份重建会话；本次请求原样返回错误。

## Session 生命周期

- 创建：第一次需要渲染时由 `SessionManager::acquire()` 创建。种子来自时钟 + 序号，`Identity::generate(seed)` 用确定性 PRNG 派生 OS、Chrome 版本、UA、平台、locale/时区/语言、WebGL vendor/renderer、canvas/audio 噪声种子、屏幕、CPU 核数、内存；`identity_fingerprint_hash` 是这些参数加 backend 的 SHA-256。
- 传递：`Browser` 启动 worker 时带上环境变量 `FASTINK_IDENTITY`（身份 JSON，worker 的 spoof 脚本原样写入页面）、`FASTINK_IDENTITY_SEED`、`OBSCURA_FINGERPRINT_SEED`，以及代理的 `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY`。
- 到期：`--session-ttl-seconds` 默认 2400 秒（40 分钟，处于 30–45 分钟区间）。到期后整体重建，旧 worker 关闭。
- 烧毁：`dispatch::burns_session(status, body)` 为真即烧毁；重建后仍是同一个后端，`backend_used` 不变。
- 会话状态在 `/stats` 的 `session` 字段里可见：`id`、`backend`、`identity_fingerprint_hash`、`proxy`、`cookies`、`age_seconds`、`expires_in_seconds`、`renders`、`burned`。

## 并发模型

- worker 槽位：默认 4，`--worker-slots` 可调，上限按 cgroup v2 内存（无 cgroup 时用 `/proc/meminfo`）自动算：Camoufox 每实例 220 MiB，Obscura 每实例 40 MiB。`slot_limit(backend, requested, memory)` 是纯函数，有单元测试。
- single-flight（`l0_cache::Flight`）：只做**去重**——同一个缓存 key 的并发未命中只放一个请求进入渲染，其余等缓存写回后读缓存；它不是并发上限。

## 接口

| 接口 | 说明 |
| --- | --- |
| `GET /render?url=<样本名｜目标名｜URL>&mode=fast｜stealth` | 渲染；返回体多 `backend_used`、`session_id`、`identity_fingerprint_hash` |
| `GET /stats` | 计数、会话、缓存 |
| `POST /cache/invalidate[?url=...]` | 清空 / 按 URL 清 L0 |
| `GET /api/health` | 存活检查 |

静态提取（`extract_static(html)`）只用于运营方提供的 `transform`：它在 QuickJS 里读响应正文的字符串，不执行页面 JS。
