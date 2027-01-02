# 性能与通过率基准（policy=economy|stealth）

FastInk 现在是「Cache + 单一会话渲染器」：请求进 L0 缓存，命中即返回；没命中就交给这唯一一个引擎跑到底——`policy=economy|stealth` 只是 profile 难度档（普通消费者设备 / 企业无 GPU 软件渲染设备），不是两个后端。响应里带 `backend_used`、`session_id`、`identity_hash`、`challenge_detected`。

**不测自动降级，因为没有降级**：一个请求只走一个后端，失败就带 `challenge_detected` 如实返回，不会换后端、不会偷偷升级。

## 两组必须分清的口径

- **single-flight 是去重，不是并发**：同一个缓存 key（URL + Accept + Accept-Language + 出口 IP + policy）的并发请求只渲染一次，其余等待后拿同一份结果。**绝不许把排队 p50 写成并发 p50**：旧版那张「串行 / 并发 4 / 并发 8 的同一 URL p50/p95」表已删除，它量的是排队时长。并发档位一律用互不相同的 URL 测，并注明并发数 N。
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

用 `smem -P fastink-engine` 报告每个实例的 PSS（10 页渲染取 95 分位，验收线 60–110 MB）；没装 smem 时脚本退回读 `/proc/<pid>/smaps_rollup` 的 `Pss`，并在输出里标明来源。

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
  --binary rust/target/release/fastink-engine \
  --service-arg=--engine --service-arg=obscura \
  --service-arg=--obscura-executable --service-arg=/opt/obscura/obscura \
  --out /tmp/benchmark.json
```

渲染入口只有 `/render?url=...&policy=economy|stealth` 一个；脚本对更早的分路由只做兼容（JSON 里记 `api: legacy`，只有 cache / latency 两组可用）。`--policy-param mode` 可对接旧参数名。

## 本次实测记录

### 2027-01-02 10:10 UTC，临时机 e09483（126 站语料 L1 抓取链路修复）

**改前基线**（`bench/detection/results/corpus/summary.json`，08:56 UTC，机器 e043，出口 IP 23.109.214.189）：按域名取最优 **18/126**（economy 17、stealth 16）。economy 单档 126 次失败分类：内容不足 27、409 挑战 27、超时 22、`HTTP 502: Expected a 200 HTML response` 16、422 拒绝 13、`ValueError` 4。

**根因**：`rust/src/l1_http.rs` 的 L1 预检客户端不跟随重定向（`Policy::none()`，301/302 直接变成 502）、超时只有 3s、HTML 超过 1MB 直接报 `TooLarge`（502 ValueError）、只解 gzip/brotli 不解 deflate；`rust/src/service.rs` 的 `probe_http` 把非 200 / 非 HTML 的回复直接 502 而不交给渲染器（例如 202 的 JS 挑战页）；`rust/src/challenge.rs` 把只加载了 Turnstile 脚本、没有 token 字段的普通页误判成挑战。

**修复**：
- `l1_http.rs`：`redirect(Policy::limited(10))`、超时 3s→8s、超过 1MB 截断继续分类（不再报 `TooLarge`）、补 deflate 解压。
- `service.rs`：L1 预检非 200 / 非 HTML / 传输错误都转交渲染器判断；`probe_http` 的 502 短路删除。
- `challenge.rs`：`turnstile_pending` 只在存在空 token 字段（`token_length == 0`）时成立，只有脚本不算挑战。
- 单测：新增 4 个（重定向跟随、202 进渲染器、大页面截断、只有 Turnstile 脚本不判挑战）。

**改后复测**（本机 e09483，出口 IP 89.38.97.116，economy 单档，`--cache-ttl-seconds 0 --workers 1`，`run_corpus.py --policies economy`）：**26/126**（较基线 economy 17 提高 9 个域名，无回退；修复前 16 个 `Expected a 200 HTML response` 全部消失）。
失败分类（economy，126 次）：内容不足 34、409 挑战 22、超时 22、422 拒绝 14、`ValueError` 7、其他 1。

补充：同机同服务再用本地最新 main + 全部内核补丁编译的 obscura（与另一条排版线程并行、机器负载较高）复跑，economy **19/126**，其中 7 个站点从 200 变成 CDP 20s `TimeoutError`（nytimes、washingtonpost、cloudflare、nike、kayak、dice、gitlab）；两次运行共同的新通过域名：aliexpress、linkedin、spiegel、theguardian。引擎对照：v0.147.0 发布引擎（e00706ae）V8 探针 62/67（旧于 CAPY-381），本地最新引擎 67/67。

**回归**（本机，economy 实例 + 本地最新 obscura）：
- `cargo test --release --locked -j4`：**72 passed, 0 failed**。
- V8 行为探针 `tools/v8_behavior_probe.py --base-url http://127.0.0.1:18892 --policy economy`：**67/67 pass**。
- CreepJS：`chromium: false`、`0% like headless`、`0% headless`、`0% stealth`、`lies 0`（verdict pass）。

### 2027-01-02 04:2x UTC，临时机 e043b9d7c006（economy 门线复测）

环境：临时机 e043b9d7c006（Linux x86_64，32 核 / 187 GiB），出口 IP 23.109.214.189；main `91f0a15` + 本轮 `bench_sites.json` 判定标记修正；二进制 obscura `ff931224` + fastink-engine `ed07665b`（Release `obscura-20270102-7c8b0a3`）。服务按验收口径起：`--port 8915 --policy economy --spoof identity --workers 1 --cache-ttl-seconds 0 --idle-seconds 900 --no-prewarm`（端口避开 8793/9222/9333，L0 关闭以便每次都真渲染）。

命令：`python3 rust/benchmark.py --base-url http://127.0.0.1:8915 --group antibot --policy economy --antibot-runs 20 --keep-samples`。

**反爬站组（economy，每站 20 次，修正判定标记后）**

| 站点 | 通过/总数 | 通过率 | 95% Wilson 区间 | challenge_detected | 失败但未标 challenge | 响应分布 | 门线 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Cloudflare Turnstile demo | 0/20 | 0.0% | 0.0%–16.1% | 20 | 0 | 20×409 `CHALLENGE_DETECTED` | 允许失败，失败必须标 challenge ✅ |
| Kasada demo | 0/20 | 0.0% | 0.0%–16.1% | 0 | 20 | 20×422 `The origin denied access` → 已修正为 20×409，见下一节 | 允许失败，失败必须标 challenge（修正后 ✅） |
| DataDome demo | 0/20 | 0.0% | 0.0%–16.1% | 20 | 0 | 20×409 `CHALLENGE_DETECTED` | 允许失败，失败必须标 challenge ✅ |
| reCAPTCHA v3 demo | 20/20 | 100.0% | 83.9%–100.0% | 0 | 0 | 20×200 | 无经济档门线 |
| **普通站对照（example.com）** | **20/20** | **100.0%** | 83.9%–100.0% | 0 | 0 | 20×200，p50 175.2 ms / mean 192.6 ms | **≥95% ✅** |

- **economy 普通站门线 20/20 = 100%**（Wilson 下界 83.9%，点是 100%）。
- **409 干净率**：本轮全部失败请求 60 次，其中 40 次（Turnstile + DataDome）是干净的 409 `CHALLENGE_DETECTED`（没有一次用 200 + 页面文字混过去）；余下 20 次是 Kasada 的 422。按「挑战型站点」口径两项 40/40 = 100%。
- **Kasada 422 的归因**：失败发生在 L1 HTTP 预检（无渲染日志，耗时 15–30 ms，回包 `{"error":"The origin denied access"}`）。同一出口 IP 上 burst 到第 17 次开始全部 422，静置 4 分钟后恢复 200；同一时刻同 IP 的 `curl` 25 连发全 200——所以不是出口 IP 被整段拉黑，而是我们的 L1 预检请求（wreq Chrome147 模拟、不带 cookie/JS）在突发下被 Kasada 判定并 403，而 403 回包不带任何 challenge 标记，服务按既有规则回 422（不是 409）。这条在 economy 门线里不扣分，但「失败必须带 challenge_detected」这一条对 Kasada 目前是 0/20 达标。
- 第一轮（修正标记前）Kasada 还过了 16/20（200），另外 4 次就是同样的 422。

**判定标记修正（本轮改的，属基准自身问题）**

- `control` 的 pass marker 原为 `Example Domain`：example.com 已改版，页面只剩一段无 `h1` 的说明文字，正文里是 `documentation examples`。旧标记让「渲染完全成功（20×200、正文完整）」的请求被判成 0/20。已改为 `documentation examples`。
- `recaptcha_v3` 的 pass marker 原为 `reCAPTCHA`，页面实际文案是 `Sample Form with ReCAPTCHA`（首字母大写 ReCAPTCHA），已对齐。
- 两处都只是基准标记与实际页面文本不一致，引擎侧 20/20 都是 200 且有正文。

**补充：普通站扩样（每站 20 次，同一服务、同一参数）**

仓库清单里经济档只有 example.com 一个对照站，为了验证「普通站 ≥95%」不是单站运气，另用同一服务扩测 11 个常见站点（`~/.capy/work/econ-bench/ordinary.py`，判定 = 200 且无 challenge 且快照含页面正文关键词）：

| 站点 | 通过/总数 | 平均耗时 |
| --- | --- | --- |
| example.com | 20/20 | 192.8 ms |
| example.org | 20/20 | 206.9 ms |
| iana.org/domains/reserved | 20/20 | 334.5 ms |
| en.wikipedia.org/wiki/Web_browser | 20/20 | 2734.7 ms |
| developer.mozilla.org | 20/20 | 878.5 ms |
| docs.python.org/3 | 20/20 | 303.7 ms |
| python.org | 20/20 | 2122.1 ms |
| news.ycombinator.com | 20/20 | 1285.3 ms |
| rust-lang.org | 20/20 | 396.7 ms |
| lobste.rs | 20/20 | 1401.4 ms |
| debian.org | 20/20 | 941.4 ms |
| gnu.org | 2/20 | 1244.9 ms（成功样本） |

- 扩样合计 **222/240 = 92.5%**；扣掉 gnu.org 后 **220/220 = 100%**。
- `gnu.org` 20 次里 18 次是 502（超时，~20 s），原因是这个出口 IP 被 gnu.org 拖死：同一时刻从本机 `curl https://www.gnu.org/` 三次全部超时（`000`）。属出口 IP / 对方站点问题，不是渲染失败。
- `www.rust-lang.org` 会 301 到 apex 域，L1 预检不跟随重定向会 502；换 apex 域后 20/20。这是已知行为（`redirect(Policy::none())`），扩样时按最终 URL 测。

### 2027-01-02 04:4x UTC，临时机 e043b9d7c006（Kasada 403 改判 409 后复测）

上一节留下的 Kasada 20×422 违反「失败必须干净返回 409 `CHALLENGE_DETECTED`」的验收规则，本轮修掉后在同一台机、同一服务参数（`--port 8925 --policy economy --spoof identity --workers 1 --cache-ttl-seconds 0`）下复测三站，每站 20 次：`python3 rust/benchmark.py --base-url http://127.0.0.1:8925 --group antibot --policy economy --antibot-runs 20 --keep-samples`。

| 站点 | 修正前 | 修正后 | challenge_detected | 失败未标 challenge |
| --- | --- | --- | --- | --- |
| Kasada demo（`www.kasada.io`） | 20×422 `The origin denied access` | **20×409 `CHALLENGE_DETECTED`** | 20 | 0 |
| DataDome demo | 20×409 | 20×409（不变） | 20 | 0 |
| Cloudflare Turnstile demo | 20×409 | 20×409（不变） | 20 | 0 |
| 普通站对照 example.com | 20×200 | 20×200（不变） | 0 | 0 |

- **根因**：Kasada demo 站在本轮拿到的 403 回包其实是 Vercel 边缘的质询页（`<title>Vercel Security Checkpoint</title>`），但它带 `Content-Encoding: gzip`，L1 探测流式读到的还是压缩字节，`challenge_page()` 在压缩字节里找不到任何明文标记，于是按「普通拒绝」回 422。回包本身不含 `Kasada` / `kpsdk` 字样。
- **修复**：`l1_http.rs` 读完正文后按 `Content-Encoding` 解压 gzip / brotli（有界、失败回退原字节）；`challenge.rs` 硬标记加 `vercel security checkpoint`；新增 `denied_challenge()`——只在 401/403/407/429/451 上再认 `kpsdk` / `x-kpsdk` / `kasada` / `the origin denied access` 这类反爬拒绝特征（不在 200 页面上生效，避免把正文提到 Kasada 的正常页误判）。服务层分类改为 `challenge_page() || denied_challenge() || cf-mitigated` 归 409，无任何特征的普通 403（如正文只有 `Access denied`）仍是 422。
- 单测：`l1_http`（gzip 解码、Kasada 仅限拒绝状态、普通 403 不算 challenge）+ `service`（gzip 的 Vercel checkpoint 403 与裸 `kpsdk` 403 都回 409 且不进渲染器），`cargo test -j4` 61 passed。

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

- 检测站组（10 profile × 5 站）、内存实测（smem）、反爬站组 stealth 一轮：economy 反爬站组已于 2027-01-02 在 e043b9d7c006 跑完（见上一节），其余三组待补。

## 会话一致性验收

见 [acceptance.md](acceptance.md) 的「会话一致性验收」一节和脚本 `rust/accept_session.py`。
