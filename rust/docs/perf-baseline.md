# L2 性能基准（延迟 / 吞吐 / 内存）

`rust/src/control/perf_bench.rs` 是可复跑的 L2 性能基准：在真引擎（Obscura 二进制）+ 本机 fixture 页上，把八个动作的延迟分位、快照元素规模的影响、并发会话吞吐和引擎 PSS 固定下来，供后续改动比对。

- 延迟与吞吐用 L2 `worker::page_ops`（BrowserPage 同一实现）量，和 `control::acceptance` 的八个动作同名。
- 引擎是本机 fixture（`127.0.0.1` / `::1`）上的真实 CDP 动作，不做任何返回值 mock。
- 结果 JSON 落在 `bench/perf/baseline-<日期>-<主机名>.json`，本文件是它的表格摘要。

## 复跑

```sh
cd rust
OBSCURA_ALLOW_PRIVATE_NETWORK=1 OBSCURA_SSRF_ALLOWLIST=127.0.0.1,::1 \
FASTINK_OBSCURA_BIN=/root/work/rel/obscura \
cargo test --release --locked --bin fastink-engine control::perf_bench \
  -- --ignored --nocapture --test-threads=1
```

- `FASTINK_PERF_ITERS`：每个动作的样本数（最小 20，默认 25）。
- `FASTINK_PERF_OUT`：结果 JSON 路径（默认 `bench/perf/baseline-<日期>-<主机名>.json`）。
- 建议在空闲机器上复跑：本次采样时共享宿主机 `loadavg` 约 247（160 vCPU），`navigate` / `click` 的尾延迟被调度放大。

## 口径

| 项目 | 口径 |
| --- | --- |
| 延迟 | 每个动作先热身 1 次不计入，然后连续 n=25 次计时；p50 / p95 / p99 用 nearest-rank（升序第 `ceil(p/100×N)` 个样本） |
| 动作实现 | `worker::page_ops::{navigate,snapshot,click,fill,type_text,press_key,scroll,screenshot}`，含人化输入（`fill`/`type_text` 逐字延迟、`scroll` 平滑滚动），所以 `fill` / `scroll` 是「人化节奏」的耗时，不是纯 CDP 往返 |
| 快照规模 | 同一引擎、同一会话：小页 3 个可交互元素（refs=3） vs 大页 303 个可交互元素（refs=303），各 25 次 |
| 并发吞吐 | N 个独立 `PageContext`/页面并行跑同一序列（8×(fill + click) = 16 动作/会话），共用一条引擎 CDP 连接（与生产 `worker::runtime` 的每引擎单连接一致） |
| 内存 | 引擎进程树 `/proc/<pid>/smaps_rollup` 的 `Pss` 求和；峰值取全流程（延迟 / 快照 / 并发 / 30 轮）最大值；稳态为 30 轮 × 8 动作的 PSS 中位数与 p95 |

## 本次基线（2027-01-02，临时机 ac0f001b5f78）

环境：Debian 13，160 vCPU（共享宿主机，采样时 loadavg 247），引擎 `obscura 0.1.0-dev+d7f03a4`，release 构建，n=25。

### 1. 八个动作延迟（毫秒）

| 动作 | n | p50 | p95 | p99 | max |
| --- | --- | --- | --- | --- | --- |
| navigate | 25 | 208.1 | 357.1 | 396.1 | 396.1 |
| snapshot | 25 | 52.1 | 81.8 | 93.8 | 93.8 |
| click | 25 | 205.4 | 312.3 | 427.3 | 427.3 |
| fill | 25 | 1258.2 | 1383.8 | 1431.5 | 1431.5 |
| type_text | 25 | 157.8 | 178.7 | 184.1 | 184.1 |
| press_key | 25 | 85.3 | 105.7 | 106.5 | 106.5 |
| scroll | 25 | 1094.1 | 1106.7 | 1110.3 | 1110.3 |
| screenshot | 25 | 24.4 | 35.5 | 39.5 | 39.5 |

### 2. 快照规模

| 页面 | 元素数（refs） | n | p50 | p95 | p99 |
| --- | --- | --- | --- | --- | --- |
| 小页（/control） | 3 | 25 | 41.4 | 71.3 | 104.2 |
| 大页（/large，400 个节点、303 个可交互元素） | 303 | 25 | 253.8 | 468.2 | 635.4 |

大页 / 小页 p50 比 = **6.1×**（元素数 101×）。

### 3. 并发吞吐（同一序列 16 动作/会话）

| 并发会话 N | 总动作数 | 总耗时 (ms) | 吞吐 (动作/秒) |
| --- | --- | --- | --- |
| 1 | 16 | 13621 | 1.175 |
| 2 | 32 | 13572 | 2.358 |
| 4 | 64 | 27395 | 2.336 |

N=2 相对 N=1 基本线性（×2.0）；N=4 没有再上去（×1.99），在共享宿主机 + 单 CDP 连接的条件下已到当前拐点。序列由人化 `fill` / `click` 组成，耗时主要在逐字延迟，不是 CPU 瓶颈。

### 4. 引擎 PSS（MiB）

| 指标 | 值 |
| --- | --- |
| 启动基线 | 12.7 |
| 全流程峰值 | 58.2 |
| 30 轮稳态中位 | 44.0 |
| 30 轮稳态 p95 | 47.0 |
| 前 1/3 p95 → 后 1/3 p95 | 47.1 → 46.6（增长 -0.5） |

现有内存门线（稳态 p95 ≤ 110、峰值 ≤ 110、增长 ≤ 10）本次全部通过，且余量在一倍以上。

## 后续回归门线建议

基准门线用**相对基线比例**，绝对值只在同一台机器 / 同一口径下比对：

| 项 | 建议门线 | 本次基线对应的绝对阈值 |
| --- | --- | --- |
| 每个动作的 p95 | ≤ 基线 p95 × 1.30 报警 | navigate ≤ 464 ms；snapshot ≤ 106 ms；click ≤ 406 ms；fill ≤ 1799 ms；type_text ≤ 232 ms；press_key ≤ 137 ms；scroll ≤ 1439 ms；screenshot ≤ 46 ms |
| 每个动作的 p99 | ≤ 基线 p99 × 1.50 报警 | navigate ≤ 594 ms；snapshot ≤ 141 ms；click ≤ 641 ms；fill ≤ 2147 ms；type_text ≤ 276 ms；press_key ≤ 160 ms；scroll ≤ 1665 ms；screenshot ≤ 59 ms |
| 快照元素规模 | 大页 p50 ≤ 小页 p50 × 9（基线 6.1）且大页 p95 ≤ 610 ms | 按上表 p95 口径再加规模项 |
| 并发吞吐 | N=2 吞吐 ≥ 基线 × 0.70（≥ 1.65 动作/秒）；N=4 ≥ N=2 的 90% | 防止并发路径退化成串行 |
| 内存 | 沿用现有验收门线：稳态 p95 ≤ 110 MiB、峰值 ≤ 110 MiB、30 轮增长 ≤ 10 MiB | 本次峰值 58.2 MiB |

执行建议：

1. 把「动作 p95 / 快照规模 / 并发吞吐 / PSS」四项写进发布前的性能回归：同一台临时机上跑 `control::perf_bench`，与 `bench/perf/` 里最近一次基线 JSON 比。
2. 触发报警时先在同一口径（相同构建、相同引擎版本、loadavg < 8）复测一次，排除共享宿主机噪声；连续两次超线再当回归处理。
3. 引擎升级（`obscura` 版本变更）后重跑并把新结果另存为新的基线 JSON，旧基线保留 `date` 字段可追溯。
