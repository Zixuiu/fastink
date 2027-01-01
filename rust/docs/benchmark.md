# 性能与通过率基准（policy=economy|stealth）

FastInk 现在是「Cache + 单一会话渲染器」：请求进 L0 缓存，命中即返回；没命中就交给启动时选定的那一个后端跑到底——`policy=economy` → Obscura，`policy=stealth` → Camoufox。响应里带 `backend_used`、`session_id`、`identity_hash`、`challenge_detected`。

**不测自动降级，因为没有降级**：一个请求只走一个后端，失败就带 `challenge_detected` 如实返回，不会换后端、不会偷偷升级。

## 两组必须分清的口径

- **single-flight 是去重，不是并发**：同一个缓存 key（URL + Accept + Accept-Language + 出口 IP）的并发请求只渲染一次，其余等待后拿同一份结果。**绝不许把排队 p50 写成并发 p50**：旧版那张「串行 / 并发 4 / 并发 8 的同一 URL p50/p95」表已删除，它量的是排队时长。并发档位一律用互不相同的 URL 测，并注明并发数 N。
- p50/p95/p99 用 nearest-rank（升序第 `ceil(p/100 × N)` 个样本）；区间用 95% Wilson。

## 三组数

### 1. 检测站组（policy=economy）

5 个指纹检测站，每站用 **10 个不同 profile**（10 个新 `session_id`）跑，产物（快照文本 / 截图）存到 `benchmark/`：

| 站点 | URL |
| --- | --- |
| CreepJS | `https://abrahamjuliot.github.io/creepjs/` |
| BrowserScan | `https://www.browserscan.net/` |
| bot.sannysoft | `https://bot.sannysoft.com/` |
| FingerprintJS demo | `https://fingerprintjs.github.io/fingerprintjs/` |
| AmIUnique | `https://amiunique.org/` |

验收线：

- economy 模式 **CreepJS 的 lie 项 < 5**；
- **FingerprintJS 哈希 10 个 profile 全不同，且各自稳定**（同一 profile 重复请求哈希不变）。

### 2. 反爬站组

5 个站，每站 **20 次**，每次一个新 `session_id`：Cloudflare Turnstile demo、Kasada demo、DataDome demo、reCAPTCHA v3 demo，外加一个普通站对照。站点与通过 / 拦截标记写在 `rust/bench_sites.json`。

验收线：

| 模式 | 站点 | 要求 |
| --- | --- | --- |
| economy | 普通站对照 | ≥ 95% |
| economy | CF Turnstile / Kasada / DataDome | 允许失败，但每次失败都必须返回 `challenge_detected=true` |
| stealth | Cloudflare Turnstile | ≥ 70% |
| stealth | Kasada / DataDome | ≥ 50% |

### 3. 内存实测

用 `smem -P obscura-forged` 与 `smem -P camoufox` 各取一次，报告每个实例的 PSS；没装 smem 时脚本退回读 `/proc/<pid>/smaps_rollup` 的 `Pss`，并在输出里标明来源。

## 附加：缓存命中与延迟

- **缓存命中**：预热后同一 URL 连续 50 次的端到端 p50/p95/p99。
- **延迟**：economy 下静态页（30 次）与轻动态页（20 次，带 `no-cache` 走真实渲染）的串行 p50/p95/p99，以及并发 N=4、N=8（互不相同的 URL，各 16 个请求）的 p50/p95/p99；同时给并发数 N 与服务进程树实测 RSS。

## 脚本

```sh
# 指向已运行的服务（接口以 main 最新为准）
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group detection,antibot,memory
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group antibot --policy stealth
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group cache,latency

# 自己拉起二进制（临时端口）
python3 rust/benchmark.py \
  --binary rust/target/release/camoufox-replay \
  --service-arg=--engine --service-arg=obscura \
  --service-arg=--obscura-executable --service-arg=/opt/obscura/obscura \
  --out /tmp/benchmark.json
```

脚本先探测 `/render?policy=economy&url=...` 接口；服务还没合入重构接口时自动退回旧的 `/render/static`、`/render/dynamic` 和授权目标路由（JSON 里记 `api: legacy`，只有 cache / latency 两组可用）。`--policy-param mode` 可对接旧参数名。

## 本次实测记录

### 2027-01-01 18:5x UTC，临时机 cd11（重构接口合入前）

环境：cgroup 4 核 / 8 GiB，共享宿主机（同时有另一条编译在跑）；出口 IP 89.38.97.116；二进制 GitHub Release v0.1.0（重构前的 main）+ `--worker rust --obscura-stealth --spoof camoufox`。服务没有 `policy=...` 接口，走 `api: legacy`，所以只有附加的两组数，检测站组 / 反爬站组 / 内存组待重构接口合入后重跑。

**缓存命中延迟**（预热后同一静态页 50 次，全部 200）

| 目标 | 样本 | p50 | p95 | p99 | 实测 RSS（进程树） |
| --- | --- | --- | --- | --- | --- |
| 静态页（命中 L0） | 50 | 11.3 ms | 30.1 ms | 99.0 ms | 42.8 MB |

**economy 延迟（Obscura）**

| 页面 | 并发 N | 样本 | p50 | p95 | p99 | 成功率 | 实测 RSS（进程树） | avg / peak RSS |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 静态页 | 1 | 30 | 14.7 ms | 28.3 ms | 30.8 ms | 30/30 | 42.8 MB | 45.2 / 54.7 MB |
| 轻动态页 | 1 | 20 | 190.6 ms | 351.0 ms | 479.2 ms | 20/20 | 58.0 MB | 67.8 / 80.9 MB |
| 轻动态页 | 4 | 16 | 732.7 ms | 1538.1 ms | 1538.1 ms | 16/16 | 57.9 MB | 71.5 / 81.0 MB |
| 轻动态页 | 8 | 16 | 1091.0 ms | 4070.9 ms | 4070.9 ms | 16/16 | 57.8 MB | 72.3 / 81.3 MB |

说明：这轮二进制的 Obscura 有效槽位还是旧的默认值 1，宿主机同时有编译，所以 N=4 / N=8 的数偏大；重构接口合入、机器空闲时按上面的命令重跑才是正式基线。N 是并发数，这四个数都是「并发 N 下的 p50/p95/p99」，不是排队值（所用 URL 互不相同）。

### 待跑

- 检测站组（10 profile × 5 站）、反爬站组（20 次 × 5 站，economy 与 stealth 各一轮）、内存实测（smem）：本机 Camoufox 缓存已被清空且 GitHub API 限流，起不了 stealth 后端；重构接口合入后在有 Camoufox 的临时机上跑。

## 会话一致性验收

见 [acceptance.md](acceptance.md) 的「会话一致性验收」一节和脚本 `rust/accept_session.py`。
