# 存活调度混沌基准（W8）

`v1.json` 是 1000 条请求的混沌注入结果，由 `rust/src/resilience.rs` 的
`simulate_chaos` 生成（确定性 seed，可复现）。它测的是调度状态机对随机拦截的
处理，不是对真实反爬站点的实测。

## 混沌模型

- 1000 条请求，混沌源按 seed 确定性地让 10% 的请求被拦截；
- 拦截分级：70% 429（限流）、25% 403（身份被拒）、5% 451（出口 IP 被封）；
- 调度器：状态码分级退避（429 退避后同身份重试、403/451 整组退役）、
  每个出口 IP 一张信誉表（扣分 + 隔离 + 成功/时间恢复，选最健康的出口）、
  会话预算（**线上默认 200 次 render / 1800 秒**主动换组；混沌基准里 1000 请求
  不足 200 次连续 render，预算路径会用 25 次 render 的紧预算探针来验证）；
- 基线：同一混沌流下，朴素处理（任何拦截都烧会话、无退避、轮询出口）的 burned 率。

## 复现

```bash
cd rust
flock /tmp/cargo-build.lock cargo test -j4 chaos -- --nocapture
# 落盘 JSON：
FASTINK_RESILIENCE_OUT=../bench/resilience/v1.json \
  flock /tmp/cargo-build.lock cargo test -j4 tight_render_budget -- --nocapture
```

两个测试都会断言 `scheduler.burned_rate < 0.05`。`v1.json` 是两个场景：

| 场景 | 预算 | 说明 |
| --- | --- | --- |
| `production` | 200 次 render / 1800 秒 | 线上默认配置的 1000 请求混沌结果 |
| `budget_probe` | 25 次 render / 1800 秒 | 同一混沌流，压低 render 预算让「预算主动换组」确定性触发 |

每个场景里 `scheduler` 字段含义：

| 字段 | 含义 |
| --- | --- |
| `scheduler.burned` / `burned_rate` | 触发整组退役的请求数 / 占比（验收指标） |
| `scheduler.rate_limited` / `retries` | 429 被分级退避吸收的次数（不计 burned） |
| `scheduler.forbidden` / `legal_blocked` | 403 / 451 拦截次数（计入 burned） |
| `scheduler.proactive_rotations` | 会话预算触发的主动换组次数 |
| `scheduler.backoff_events` / `backoff_total_ms` | 分级退避触发的次数 / 等待总时长 |
| `scheduler.reputation_switches` | 信誉表选出更健康出口而换出口的次数 |
| `naive.burned_rate` | 同混沌流下朴素处理的 burned 率，作对照 |
