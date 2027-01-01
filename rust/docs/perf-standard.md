# 渲染性能测试标准（Linux / Windows 通用）

性能口径已改为三组数（检测站组 / 反爬站组 / 内存实测，另附缓存命中与并发 N 延迟），说明、脚本和本次实测见 [benchmark.md](benchmark.md)。本文件只保留通用口径。

旧版「串行 / 并发 4 / 并发 8」的同一 URL p50/p95 表已删除：同一 URL 的并发请求会在 缓存的 single-flight 上排队，量到的是排队时长，不是并发能力。**single-flight 是去重，不是并发**——同一个缓存 key 的并发请求只渲染一次，其余等待后拿同一份结果；真正的并发要跨 URL 测。

**不测自动换层，因为没有换层**：只有一个引擎（单二进制 `fastink-engine`），`policy` 只是 profile 难度档（`economy` 普通消费者设备 / `stealth` 企业无 GPU 软件渲染设备），一个请求只走这一个引擎，失败带 `challenge_detected` 如实返回。

**绝不许把排队 p50 写成并发 p50**：并发档位必须用互不相同的 URL，并注明并发数 N。

## 指标定义

- 延迟：客户端从发出请求到读完响应体的耗时（毫秒）。p50/p95/p99 用 nearest-rank 计算，即升序第 `ceil(p/100 × N)` 个样本。
- 串行：无间隔逐条请求，每条前先预热 1 次（不计入样本）。
- 并发：固定客户端数 N，同一轮用 N 个**互不相同**的 URL（不同缓存 key）发出 M 个请求；报告 p50/p95/p99、吞吐 `rps = M / 总耗时`，并注明 N。同一 URL 的并发只算排队，不计入并发档。
- RSS：服务进程树 `/proc` 实时采样值，另附 `/stats` 的 `avg_rss_mb`、`peak_rss_mb`。
- `/stats` 口径：采样前后各读一次，对比请求数、缓存命中数、失败数、RSS 与 `browser` 字段。

## 采样参数

| 项目 | 固定值 |
| --- | --- |
| 缓存命中 | 预热 1 次后同一 URL 50 次 |
| 串行样本 | 静态页 30 次，轻动态页 20 次（轻动态页带 `Cache-Control: no-cache` 走真实渲染） |
| 并发档位 | N = 4、N = 8，各 16 个请求，每次请求用不同 URL |
| 检测站组 | 5 站 × 10 个 profile，产物存 `benchmark/` |
| 反爬站组 | 5 站（4 个反爬 + 1 个对照），每站 20 次，给 95% Wilson 区间 |
| 内存 | `smem -P fastink-engine`，报每实例 PSS（10 页 95 分位，验收线 60–110 MB） |

## 复现命令

```sh
# 自己拉起二进制（临时端口）
python3 rust/benchmark.py --binary rust/target/release/camoufox-replay \
  --service-arg=--engine --service-arg=obscura \
  --service-arg=--obscura-executable --service-arg=/opt/obscura/obscura \
  --out /tmp/benchmark.json

# 指向已经在跑的服务
python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group cache,latency
```

## 注意

- 共享宿主机负载会显著放大 p95/p99；每次复跑都记录日期、宿主机负载和 `/stats` 快照。
- 渲染入口只有 `/render?url=...&policy=economy|stealth` 这一个；脚本对更早的分路由只做兼容并在 JSON 里标 `api: legacy`，检测站组 / 反爬站组只在这个统一接口上可用。
- Windows 上 Chromium 回放需要固定 `--rss-mib 2048`，否则采样中会反复回收重启（曾观察到 `launches` 28、static p50 约 10 ms）；Linux 上 `--rss-mib` 保持默认即可。
