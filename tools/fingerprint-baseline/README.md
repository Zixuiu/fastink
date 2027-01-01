# 指纹 / 性能指标基线（可复跑）

> **口径说明**：本文是历史记录，写于单二进制单引擎合入之前。文中的「Camoufox」/「Obscura」是当时并排跑的对照臂（用来量差距和抄算法与分布数据），不是现在的交付物。现在的 fastink 只有一个可执行文件 `fastink-engine`、一个引擎；`policy=economy|stealth` 是同一引擎的两档 profile 难度（`economy` 普通消费者设备 / `stealth` 企业无 GPU、软件渲染的高匿名设备），不是两个后端。

用公开的浏览器指纹检测项目给 FastInk 的两个引擎（Obscura、Camoufox）打一把尺子，
后面「轻量化」「伪装」两个板块改完都用这里同一套脚本复测。

只用 Python 3 标准库：不装 pip 包、不装 Playwright、不需要 Node，临时机 8 GB 也能跑。
（Obscura 通过手写的最小 CDP 客户端驱动，Camoufox 通过 WebDriver BiDi 驱动，均见 `wsclient.py`。）

## 测什么

| 维度 | 来源 | 字段 |
| --- | --- | --- |
| 本地指纹探针 | `probe.js`（自建，字段对齐 BrowserLeaks / CreepJS 同类项） | 12 组信号：navigator / screen / timezone / canvas / webgl / audio / fonts / mediaDevices / speech / stealth / storage / misc，每组一个哈希 + 总哈希 |
| 公开项目：CreepJS | https://abrahamjuliot.github.io/creepjs/ | `FP ID`、`like headless %`、`headless %`、`stealth %`、`trust score` |
| 公开项目：BrowserLeaks Canvas | https://browserleaks.com/canvas | canvas `Signature`、`Uniqueness %`、PNG 字节数 |
| 公开项目：FingerprintJS（开源版 demo） | https://fingerprintjs.github.io/fingerprintjs/ | `Visitor identifier`、计算耗时 ms、confidence |
| 每页耗时 | 本地探针页 + 三个公开页面 | `probe_s`（导航到探针算完）、`reload_s`（同 context 刷新再算一次） |
| 内存 | `/proc/<pid>/status` 进程树 RSS，每 0.25 s 采样 | `rss_peak_mb`、`rss_after_probe_mb` |
| 一致性 | 每次 run 重新拉起引擎进程 + 探针刷新一次 | 跨 run 的 ID 唯一数、同 context 刷新后 ID 是否不变、逐组是否稳定 |

## 跑

```sh
# 一次跑全（Obscura 裸 / Obscura --stealth / Camoufox），默认 5 轮
OBSCURA=/root/obscura-base \
CAMOUFOX=/path/to/camoufox-bin \
RUNS=5 ./run-all.sh

# 单跑某个引擎（--fingerprint-seed 固定身份种子，用于复测 Canvas 同种子稳定/跨种子不同）
python3 run_baseline.py --engine obscura --binary /root/obscura-base --runs 5 --public --out results/obscura-bare.json
python3 run_baseline.py --engine obscura --binary /root/obscura-base --stealth --runs 2 --public --fingerprint-seed 123 --out results/obscura-stealth-seed123.json
python3 run_baseline.py --engine obscura --binary /root/obscura-base --stealth --runs 5 --public --out results/obscura-stealth.json
python3 run_baseline.py --engine camoufox --binary /path/to/camoufox-bin --runs 5 --public --out results/camoufox.json

# 不加 --public 只跑本地探针（约 1 秒 / 轮）
```

`--engine obscura` 还可以加 `--platform host|windows|macos|linux|android`（传给 Obscura 的 `--stealth --platform`），
`--extra "..."` 可以把任意引擎参数原样透传进去；`--fingerprint-seed <整数>` 会为每次运行设置
`OBSCURA_FINGERPRINT_SEED` 并写进结果 JSON，`run-all.sh` 里用环境变量 `SEED=<整数>` 传入。

Camoufox 用的是官方 release 里的 `camoufox-bin`（`--headless --remote-debugging-port`）。
裸进程不注入 `CAMOU_CONFIG`，所以这里的数字是「未配置伪装」的 Camoufox 基线；
如果是走 Playwright + camoufox 包（会生成 `CAMOU_CONFIG`），数字会不同，需要另行用同一脚本复测。

## 输出

`run_baseline.py --out` 写出 JSON：

- `summary`：聚合（跨 run 唯一 ID 数、各组是否稳定、耗时中位数/p95、RSS 中位/峰值、公开项目结果）
- `runs[]`：每轮的探针原始字段 `probe.raw`、组哈希、刷新结果、公开项目字段与 RSS

归档的实测数字见 `rust/docs/fingerprint-baseline.md`，原始 JSON 在 `results/`。

## 内存门线（memory gate）

`memory_gate.py` 用同一份基线脚本跑 5 轮，取进程树 RSS 的峰值 / 稳态，和历史基线
（`results/memory-baseline.json`）对比，并按门线判定（峰值 ≤ 250 MiB、稳态 ≤ 100 MiB）：

```sh
python3 memory_gate.py --engine obscura --binary /opt/obscura/obscura --runs 5 --public
python3 memory_gate.py --engine obscura --stealth --binary /opt/obscura/obscura --runs 5 --public
python3 memory_gate.py --from-json results/rerun-20261230/obscura-stealth.json
```

通过退出码 0，任一项超线退出码 1 并在输出里标 `EXCEEDED`。口径、当前结果和优化清单见
`rust/docs/memory-gate.md`。

## 已知限制

- 分数是公开页面前端算的，站点改版会改字段名（解析正则见 `run_baseline.py` 的 `EXTRACTORS`）。
- 探针的 UI 与「像不像真人」无关，只看信号本身是否自洽、跨次是否稳定。
- Obscura 没有离线音频里的 `createDynamicsCompressor`、没有 WebGL，探针会把它们记成 `err:` / `available: false`，本身就是要看的信号。
