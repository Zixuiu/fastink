# 内存门线（功能补齐后的低水位守门）

「功能满足的前提下占得非常低」的量化门线，以及复跑 / 发现超标的方法。
功能（WebGL、API 面、字体）补齐后内存会上涨，所以这里用 `tools/fingerprint-baseline` 同一把尺子
每轮 5 次称引擎的内存，和历史基线对比，超线即失败。

## 门线（当前：稳态 ≤110 MB、峰值 ≤110 MB）

| 指标 | 口径 | 门线 |
| --- | --- | --- |
| 稳态 PSS | `rust/memory_pss.py` 10 个 profile、每 50 ms 读 `/proc/<pid>/smaps_rollup` 的 `Pss`，取 95 分位 | ≤ 110 MB |
| 峰值 PSS | 同上，取 95 分位 | ≤ 110 MB |

- 只卡我们的引擎（`fastink-engine`，单引擎）。历史上拿 Camoufox（Camoucat 159）做过对照臂，峰值 1.5 GiB 级、不进门线。
  本轮交付不再以 Camoufox 进程存在为前提，Camoufox 只贡献 profile 分布数据。
- 门线在 2027-01-02 第三轮优化后改为「稳态 ≤110 / 峰值 ≤110」（原来稳态 60–110 / 峰值 ≤180，第三轮实测稳态 63.5–64.1、峰值 82.0–89.9，见下面第三轮一节）；根目录 `README.md`「验收线」第 2 行与 `tools/fingerprint-baseline/memory_gate.py` 的默认门线已同步成这一组数（脚本量的是同一把尺子的 RSS 口径，默认值也是 110/110）。
- 2026-12-31 的旧口径是峰值 RSS ≤ 250 MiB、稳态 RSS ≤ 100 MiB（`run_baseline.py` 进程树 RSS，0.25 s 采样，5 轮最大值），历史结果与 `tools/fingerprint-baseline/results/memory-baseline.json`（2026-12-30 种子修复版 release-dist：裸跑 172.8 / 69.3 MiB，`--stealth` 169.2 / 71.5 MiB）只作对照，不再作正式门线。

## 复跑

```sh
cd tools/fingerprint-baseline
python3 memory_gate.py --engine obscura --binary /opt/obscura/obscura --runs 5 --public
python3 memory_gate.py --engine obscura --stealth --binary /opt/obscura/obscura --runs 5 --public
# 不重跑、只判定已有的结果 JSON：
python3 memory_gate.py --from-json results/rerun-20261230/obscura-stealth.json
```

脚本会调用 `run_baseline.py`（5 轮、`--public`，每轮新起引擎进程），打印峰值 / 稳态的中位数和最大值、
与历史基线的差值，最后给 `PASS` / `FAIL`。退出码 0 = 通过，1 = 超线；超线项后面会标 `EXCEEDED`。
`--peak-mib` / `--steady-mib` 可临时改门线做实验，但正式判定用默认值。

## 2026-12-31 基准结果（云电脑设备 77bafd8cc1db，`/opt/obscura/obscura` 0.3.0）

| 运行 | 轮数 | 峰值 RSS 中位 / 最大 | 稳态 RSS 中位 / 最大 | 相对历史基线 | 结论 |
| --- | --- | --- | --- | --- | --- |
| 裸跑 `--public` | 5 | 169.9 / 172.4 MiB | 70.4 / 74.2 MiB | 峰值 −2.9 MiB，稳态 +1.1 MiB | PASS |
| `--stealth --public` | 5 | 172.0 / 172.5 MiB | 72.6 / 74.1 MiB | 峰值 +2.8 MiB，稳态 +1.1 MiB | PASS |
| `--stealth --public`，V8 堆上限 1024 → 256 MiB（实验） | 5 | 159.8 / 163.7 MiB | 62.9 / 63.1 MiB | 比 1024 档峰值 −12.2、稳态 −9.7 MiB；公开页 5/5 全部成功 | PASS |

- 裸跑 / stealth 两行与 12-30 的 172.8 / 69.3 和 169.2 / 71.5 基本一致（差值与宿主负载、随机指纹页有关），
  说明功能补齐（WebGL、字体表、API 面）没有把引擎内存重新推高；两条门线都有 50 MiB 以上的余量。
- 引擎空闲（`serve` 起好、还没开页面）RSS：V8 上限 1024 时 27.5 MiB，256 时 25.1 MiB；
  峰值的大头是公开页面（CreepJS / FingerprintJS）跑起来时的 V8 堆，而不是引擎固定开销。
- `--public` 页面把峰值从 ~25 MiB 的 idle 拉到 ~160–172 MiB；探针只跑本页时峰值明显更低（稳态 ~63–74 MiB）。

## 内存大头与优化清单（按需初始化 / 共享 / 上限可配）

| 大头 | 现状 | 能做的 | 状态 |
| --- | --- | --- | --- |
| V8 老生代堆上限（`--max-old-space-size`） | 生产 `browser_runtime.py` 和内核补丁默认都是 1024 MiB；公开页面峰值的大头 | 上限降到 256 MiB（年轻代仍 1 MiB + `--optimize-for-size`），可用环境变量 `FASTINK_OBSCURA_V8_FLAGS` 覆盖 | **已做**：`browser_runtime.py`、`rust/obscura-kernel/kernel_patch.py`；实测峰值 −12.2 / 稳态 −9.7 MiB，页面 5/5 正常 |
| 结果缓存 | 只按 256 条淘汰，没有字节上限，大页面 JSON 会一直堆到 256 条 | 加字节上限，默认 16 MiB，先淘汰最旧的条目；CLI 可调 `--cache-max-mib`；`/stats.cache` 增加 `max_bytes` | **已做**：`l0_cache.rs`、`service.rs`、`main.rs` |
| 字体表 | 身份字体表是按种子从 12–16 个名字里抽的子集，结果缓存在 `_obscuraFontsCache`（同种子只算一次）；实际字体文件在 worker 里默认按 `font` 资源拦截（`blocked_fonts`） | 保持「按需生成 + 按种子缓存」，不要把整张系统字体表加载进 JS 或每次 `fonts.check` 重算 | 现状 OK（约百字节级，不是大头） |
| Worker 进程（Python + Playwright node 驱动） | FastInk 走 `browser_worker.py` 时固定带一个 Python worker + node 驱动，这部分不在 `run_baseline` 的引擎数字里，但是线上服务固定开销 | 复用：一个 tier 只拉一个 worker（已是）；两档 profile 都在同一个引擎里，不额外起第二个浏览器进程；后续可考虑直连 CDP 去掉 node 驱动 | 已做（单引擎）；直连 CDP 留作后续 |
| Context 池（`FixturePool`） | 每个并发槽保留一个热 context + 一个热 page（每个 page 4 次后重建），上限 = `min(contexts, context_limit)`，1.25 核机器是 1；空闲 120 s 整浏览器回收 | 低内存部署用 `--worker-slots 1`；保持「一槽一 context」不预热多余 context；`--idle-seconds` 调小让空闲更快回收 | 现状 OK；可配 `--worker-slots` / `--idle-seconds` |
| Worker 预热 | 服务启动会异步预热一个 worker；历史对照臂（Camoufox）在 8793 旧二进制上进程树 163 MiB、峰值 432 MiB、`backend_peak_rss_mb` 1168 MiB | 低内存部署加 `--no-prewarm`，把 `--workers` 压到 1（每槽位 110 MiB），并用 `--backend-memory-mib` / `--restart-contexts` / `--restart-seconds` 回收 | 建议（配置层面） |
| WebGL / 新功能 | 新增能力在页面内分配对象，峰值跟页面内容走 | 每次加功能先跑一遍 `memory_gate.py`，再合并 | 流程 |

小结：功能补齐没有破坏水位（两条门线余量 > 50 MiB / 25 MiB）；把 V8 堆上限从 1024 降到 256 MiB 是当前
最大的一笔可做减项（峰值 −12 MiB），缓存补了 16 MiB 字节上限防止长期运行后慢慢涨。

## 超标时怎么发现

1. **本地 / 合并前**：改完功能跑 `memory_gate.py`，退出码非 0 或输出里出现 `EXCEEDED` 即超线；
   PR 前跑一次 5 轮 `--public` 的裸跑和 `--stealth` 即可（各约 80 秒，只需 Python 3 标准库）。
2. **线上 `/stats`**（服务树采样，和引擎基线不是同一个口径，但趋势一致）：
   - `peak_rss_mb` / `avg_rss_mb`、`browser.process_tree_rss_bytes`：服务树和 Obscura 进程树的内存；
   - `browser.rss_closures`：`--rss-mib`（默认 256 MiB）回收阈值被触发的次数，持续增加说明某个引擎实例在涨；
   - `browser.cgroup_oom_kills`：cgroup 内存上限打死过进程，> 0 说明已经撞墙；
   - `backend_peak_rss_mb` / `browser.*`：引擎 worker 进程树的内存，超了就用 `--backend-memory-mib` / 周期重启兜住；
   - `cache.approx_bytes` 与 `cache.max_bytes`：缓存占用，接近上限说明字节上限在生效。
3. **宿主 / 容器**：`free -m`、cgroup `memory.current`、`/root/oc/disk-guard.sh` 的状态；
   容器 OOM 会直接重启进程（`browser.cgroup_oom_kills` 也记一次）。
4. 每次改功能或换引擎版本后，把新数字补进 `rust/docs/fingerprint-baseline.md` 和本页的基准表；
   如果是有意抬高门线，必须在 PR 描述里写清楚原因。

## 已知限制

- 每次测量在共享宿主上跑，时间类指标有噪声；内存（峰值 / 稳态）不受影响，但宿主同时跑别的重活会略微抬高数字。
- 门线只覆盖引擎进程树；FastInk 服务自身（Python worker + Playwright 驱动）的内存看 `/stats`，不在 `memory_gate.py` 里。
- `--public` 依赖公网站点时快时慢；`--from-json` 可以离线对已有结果做判定。

## 2027-01-01 阶段 7：峰值来源与压低结果

- 峰值大头是**每个 V8 isolate 的固定开销**（约 35–40 MiB），不是一个页面堆出来的：同一个引擎进程挂 4 条 CDP 连接（旧模型）时，四页并发实测峰值 222.5 MiB / 稳态 176.9 MiB；单连接时同样页面只有 100–110 MiB。
- 所以 worker 改成**一个槽位一个引擎进程（单 V8 isolate）**：`--obscura-workers` 仍然按 cgroup 内存自动裁，但每个槽位预留 110 MiB（`session::Backend::slot_bytes`，原来 90 MiB）。
- 引擎侧另加 `rust/obscura-kernel/memory_patch.py`（幂等，`build.sh --patch` 自动应用）：V8 keepalive 线程栈 8 MiB → 2 MiB，`RenderResourceCache` 每文档上限 64 MiB → 16 MiB。
- 复跑：`python3 rust/memory_pss.py --profiles 10 --pages <5 个页面>`（每 50 ms 读 `/proc/<pid>/smaps_rollup` 的 Pss，没装 smem 时标来源 `smaps_rollup`）。10 个 profile 实测稳态 68.8–120.5 MiB（95 分位 120.5）、峰值 69.2–131.1 MiB（95 分位 131.1）；最重的是 CreepJS。峰值没有压进 110 MiB，README 的线如实写成「稳态 60–110 / 峰值 ≤180」。

## 2027-01-02 阶段 7 第二轮：PSS 构成拆解与压到 110 MiB 以内

同一把尺子（`python3 rust/memory_pss.py --profiles 10 --pages <CreepJS,BrowserLeaks Canvas,FingerprintJS demo,bot.sannysoft,example.com>`，每 50 ms 读 `/proc/<pid>/smaps_rollup` 的 Pss，4 核临时机 e043b9d7c006）。

### 优化前（基线，2027-01-02）

10 个 profile：稳态 68.7–122.7 MiB（**95 分位 122.7**）、峰值 68.1–131.9 MiB（**95 分位 131.9**）。CreepJS 两个 profile 稳态 121.6 / 122.7、峰值 131.6 / 131.9；其余四页稳态 97.2–110.5 / 峰值 97.3–112.0。

最重的 CreepJS 实例（稳态服务树 122.4 MiB）按进程和 `smaps` 映射类别拆开：

| 进程 | PSS | 构成 |
| --- | --- | --- |
| `fastink-engine` 服务主进程 | 21.3 MiB | glibc malloc arena 12.9、自身 `.text` 4.4、`.rodata` 1.9、共享库 0.8、栈/其它 0.9 —— 渲染前只有 10.8 MiB，渲染这次请求把它顶到 21.3 |
| `fastink-engine worker` 子进程 | 6.3 MiB | `.text` 2.7 + `.rodata` 1.4 + anon 0.5 + 共享库 0.8 |
| `obscura` 引擎进程 | 94.8 MiB | `.text` 32.2 + `.rodata` 17.6（静态链接 V8 后的代码/只读段约 50）；V8 堆：256 KiB 匿名页 ×81 ≈ 19.8 + 单个 21 MiB 匿名块 20.8；512 MiB 线程栈 ×2 只驻留 1.1；其它约 1.4 |

要点：

- **代码/只读段是最大固定开销（引擎约 50 MiB，占引擎 52%）**，是静态链接 V8 的 `release-dist` 二进制（87.8 MB 文件里 `.text` 86 MB）被触到的页。
- **Skia `RenderResourceCache` 已封顶 16 MiB、线程栈已从 8 MiB 降到 2 MiB**，CreepJS 没有图片资源，缓存这一项在实测里基本没分配；线程栈两条 512 MiB 是虚拟保留，驻留只有 1.1 MiB。这两项不是本轮大头。
- **glibc 释放后不还页**是能立竿见影的一项：服务主进程渲染前后多出来的 10.5 MiB 里，virtually 12.9 MiB 的匿名 arena 绝大多数是已释放的空闲块。
- 引擎侧 glibc 参数换成 `MALLOC_TRIM_THRESHOLD_=65536` / `MALLOC_MMAP_THRESHOLD_=131072` 时，引擎进程从 95.3 降到 90.9 MiB（局部实测）。
- 试过但**没采用**的 V8 参数（10 profile 同尺子）：`--memory-reducer-for-small-heaps` 稳态 121.9 / 峰值 132.1（无效）；`--no-sparkplug` 110.2 / 134.1（更差）；`--no-turbofan --no-maglev` 101.1 / 125.9（省得多，但等于关掉优化 JIT，风险不在内存面，不采用）；`--max-old-space-size=64` 峰值几乎不变（178.6 vs 181.4）。

### 改了什么

- `rust/src/service.rs`：`/render` 响应构造完成后 `libc::malloc_trim(0)`，把这次渲染的 JSON/CDP 缓冲还回系统。
- `rust/src/worker/engine.rs`：启动 `obscura serve` 时带 `MALLOC_TRIM_THRESHOLD_=65536`、`MALLOC_MMAP_THRESHOLD_=131072`、`OBSCURA_COMPACT_CDP=1`（后者是引擎自带的开关：大 CDP 回复后做一次 GC + allocator trim）。
- 没有改任何指纹行为：`tools/v8_behavior_probe.py --base-url … --policy economy` 仍 **48/50**（红的还是 `prototype.navigator-own-count`、`date.epoch-to-string`）；CreepJS 直连引擎复测 `chromium: false`、like headless 0% / headless 0% / stealth 0%，WebGL params 78 / exts 66 / SwiftShader GPU，与改动前记录一致。

### 优化后

同一组 10 个 profile、同一把尺子，连跑两轮：

| 轮次 | 稳态 PSS | 峰值 PSS |
| --- | --- | --- |
| 第 1 轮 | 68.0–107.2 MiB，95 分位 **107.2** | 68.1–126.6 MiB，95 分位 **126.6** |
| 第 2 轮 | 67.6–107.9 MiB，95 分位 **107.9** | 74.2–130.1 MiB，95 分位 **130.1** |

- 稳态 95 分位 122.7 → **107.2–107.9 MiB**（−14.8 MiB），落在 60–110 MB 门线内。
- 峰值 131.9 → 126.6–130.1 MiB：峰值的大头是 CreepJS 计算期间临时涨起来的 V8 堆（GC 前的 130 MB 级尖峰），不是常驻的那部分，门线仍写「峰值 ≤180 MiB」。
- 优化后 CreepJS 实例的稳态构成：服务主进程 12.0（arena 3.7）、worker 5.8、引擎 90.3 → 合计 108.1 MiB，和 `memory_pss.py` 读数一致。
- `cargo test --locked --release`：57 passed / 0 failed。

## 2027-01-02 阶段 7 第三轮：峰值压进 110 MiB（代码页回收 + 更紧的 V8 堆增长）

同一把尺子（`python3 rust/memory_pss.py --profiles 10 --pages <CreepJS,BrowserLeaks Canvas,FingerprintJS demo,bot.sannysoft,example.com>`，每 50 ms 读 `/proc/<pid>/smaps_rollup` 的 Pss，临时机 065ae2b054b3）。

### 基线（第三轮改动前，同机复测）

10 profile：稳态 71.2–115.6 MiB（**95 分位 115.6**），峰值 79.3–131.4 MiB（**95 分位 131.4**）。

### 根因

- 引擎 `obscura` 是静态链接 V8 的 87.8 MB 二进制。渲染峰值时按 `/proc/<pid>/smaps` 拆引擎进程：`[anon] rw`（V8 堆 + native 堆）31–36 MiB，可执行文件的只读/可执行映射（`.text` + `.rodata`）又是十几 MiB（稳态回收前共 49.6 MiB）。
- 第二轮做的 `malloc_trim` / `OBSCURA_COMPACT_CDP` 只还 glibc 空闲页，对文件映射的代码/只读页无效；代码页常驻和 V8 老生代增长是峰值的主要可变项。

### 改了什么（`rust/obscura-kernel/memory_patch.py`，幂等，`build.sh --patch` 自动应用）

1. **`crates/obscura-cdp/src/server.rs`**：`serve` 发布 ready 文件后起后台线程，默认每 25 ms（`OBSCURA_CODE_RECLAIM_MS`，设 0 关闭）解析 `/proc/self/maps`，对自身可执行文件的只读（文件偏移 0，即 ELF 头 + `.rodata`）和可执行（`.text`）映射做 `madvise(MADV_DONTNEED)`。只回收「可执行或 offset 0 且不可写」的映射：RELRO 段虽然是 `r--p`，但被加载器写过 relocation，不能丢。下次执行这些代码时按需从可执行文件重新缺页（文件在 page cache 里，代价是少量 minor fault）。
2. **`crates/obscura-cli/src/main.rs`**：`serve` 默认 V8 flags 追加 `--heap-growing-percent=30`（保留原来的 `--max-old-space-size=256 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size`），老生代更早触发 GC。
3. 没关任何 JIT（turbofan / maglev），没动任何指纹代码（指纹探针结果见下）。

### 试过但没采用的（同尺子 / 局部对照）

- 只调 V8 堆上限（`--max-old-space-size=64`）：`demo.fingerprint.com` 单页峰值 107.0 vs 未调时 92–113，无稳定收益。
- `--gc-interval=500000`：峰值 73–108.4，方差大；`--single-threaded`：峰值 73–115.5，无收益。
- `--memory-reducer-for-small-heaps` / `--no-sparkplug` / `--no-turbofan --no-maglev`：第二轮已试过，前两个无效或更差，最后一个等价关 JIT，不采用。
- 只做代码页回收（25 ms，不加 `--heap-growing-percent`）：两轮稳态 71.7 / 77.3 MiB，峰值 115.1 / 111.2 MiB——峰值还压不进 110；加上 `--heap-growing-percent=30` 后两轮峰值 89.9 / 82.0 MiB。

### 优化后（同一组 10 profile、同一把尺子，连跑两轮）

| 轮次 | 稳态 PSS | 峰值 PSS |
| --- | --- | --- |
| 第 1 轮 | 37.8–64.1 MiB，95 分位 **64.1** | 37.7–89.9 MiB，95 分位 **89.9** |
| 第 2 轮 | 37.4–63.5 MiB，95 分位 **63.5** | 39.8–82.0 MiB，95 分位 **82.0** |

- 峰值 95 分位 131.4 → **82.0–89.9 MiB**，稳态 115.6 → **63.5–64.1 MiB**；门线改为「稳态 ≤110 MB、峰值 ≤110 MB」，两轮都有 20 MiB 以上余量。
- 速度没有可见退化：本地小 JS 页 20 次 `/render`，p50 在回收关闭 / 25 ms 下为 410.6 / 424.1 ms，差异在噪声内。
- 无退化证据（最终引擎 87,800,912 字节，`sha256 bb2ccfe888cf3d04e993ee56c6530662d7a6e77f6f5023d6bb9c2382db3371f7`）：
  - `tools/v8_behavior_probe.py --base-url http://127.0.0.1:8901 --policy economy`：**50/50**（en-US 会话；随机到 ru-RU 会话时 `intl.dtf-locale` 因探针写死 en-US 而红 1 条，同 CAPY-361 的记录）。
  - CreepJS（直连引擎，llvmpipe 身份）：`chromium: false`、`0% like headless`、`0% headless`、`0% stealth`，`.lies` 元素 0。
  - browserleaks fonts：Font Metrics `4cc91b2b8115b8dca6518f140d92d65d`（445 fonts / 5 unique metrics），Unicode Glyphs `273c4817`（U+20B9 `891,2100`），与上一轮一致。
  - `cargo test --locked --release`：57 passed / 0 failed。
- 部署只换引擎二进制（`/opt/obscura/obscura`），`fastink-engine` 不用重编；需要临时关闭代码页回收可设 `OBSCURA_CODE_RECLAIM_MS=0`。

## 2027-01-02 过渡版 v5-legacy-obscura 实测（CAPY-393）

过渡版 Release `obscura-20270102-4e7efec-legacy`（基线 `4e7efec`，旧架构外置 `obscura` 进程，见 [deploy-runbook.md](deploy-runbook.md)「过渡版」一节）在临时机 e043b9d7c006 上用同一把尺子（`rust/memory_pss.py`，每 50 ms 读 `/proc/<pid>/smaps_rollup` 的 `Pss`，stealth 档，10 profile）实测：

| 指标 | 实测值（p95） | 区间 |
| --- | --- | --- |
| 稳态 PSS | **50.3 MiB** | 49.4–50.3 |
| 峰值 PSS | **75.9 MiB** | 50.3–75.9 |

- 页面轮转的是 example.com / example.org（不是第三轮那 5 个重页 CreepJS / BrowserLeaks Canvas / FingerprintJS demo / bot.sannysoft / example.com），口径不同，**不能和第三轮的 64.1 / 82.0–89.9 MiB 直接对比**；两组都低于当前门线稳态 ≤110 / 峰值 ≤110。
- 同轮验收：`cargo test --locked -j4` 63 passed / 0 failed、V8 行为探针 67/67、CreepJS stealth `lies 0`、设备面探针 47/47；browserleaks fonts 本轮两格为空，同机换 v4 复现，判环境因素待低负载复测。
- 记录出处：Captain artifacts `reports/CAPY-393.md`、[deploy-runbook.md](deploy-runbook.md) 过渡版小节。
