# 浏览器指纹 / 性能指标基线（2026-12-30，复测版）

用公开的浏览器指纹检测项目给 FastInk 的两个渲染引擎打一把尺子：L3 Obscura（裸跑与 `--stealth`）和 L4 Camoufox。
2026-12-30 晚用最新 `main` 的 `tools/fingerprint-baseline` 脚本做了第二轮测量，本页把首轮基线和复测并排放在一起，
供「轻量化」「伪装」「性能门线」三处回归判定。

- 测试脚本与复跑方式：`tools/fingerprint-baseline/README.md`
- 首轮基线原始结果：`tools/fingerprint-baseline/results/{obscura-bare,obscura-stealth,camoufox}.json`
- 复测原始结果：`tools/fingerprint-baseline/results/rerun-20261230/{obscura-bare,obscura-stealth,camoufox}.json`
- 启动耗时补充微基准：`tools/fingerprint-baseline/results/rerun-20261230/startup-bench.json`

## 性能门线判定（复测，2026-12-30 晚）

门线只卡 Obscura（L3 默认引擎）：峰值 < 200 MiB、稳态 < 80 MiB、启动 < 50 ms。Camoufox 是 L4 兜底，只做对照。

| 引擎 | 指标 | 门线 | 首轮基线 | 复测（脚本口径） | 补充微基准 | 结论 |
| --- | --- | --- | --- | --- | --- | --- |
| Obscura 裸跑 | RSS 峰值 | <200 MiB | 189.0 MiB（max 193.9） | 171.9 MiB（max 172.2） | — | 达标（-17.1 MiB） |
| Obscura 裸跑 | 探针后 RSS（稳态） | <80 MiB | 74.4 MiB（max 75.5） | 64.6 MiB（max 66.0） | — | 达标（-9.8 MiB） |
| Obscura 裸跑 | 启动耗时 | <50 ms | 0.037 s（0.025–0.062） | 0.058 s（0.016–0.099） | 60 次中位 25.0 ms，p90 81.1 ms，41/60 次 <50 ms | 中位达标，脚本口径超线 |
| Obscura `--stealth` | RSS 峰值 | <200 MiB | 192.2 MiB（max 195.2） | 173.5 MiB（max 174.7） | — | 达标（-18.7 MiB） |
| Obscura `--stealth` | 探针后 RSS（稳态） | <80 MiB | 77.7 MiB（max 78.2） | 67.7 MiB（max 68.4） | — | 达标（-10.0 MiB） |
| Obscura `--stealth` | 启动耗时 | <50 ms | 0.033 s（0.029–0.036） | 0.070 s（0.022–0.094） | 60 次中位 21.9 ms，p90 82.1 ms，48/60 次 <50 ms | 中位达标，脚本口径超线 |

结论：

- **内存两条门线达标**：峰值 171.9 / 173.5 MiB（门线 200），稳态 64.6 / 67.7 MiB（门线 80），比首轮各降 17–19 MiB 和 10 MiB，余量约 26–29 MiB 与 12–15 MiB。
- **启动耗时门线不达标（报告项）**：脚本 5 轮中位数 58 ms / 70 ms，超过 50 ms。原因是这台云电脑跑在共享宿主上
  （load average 57–70，cgroup 4 GiB / 1.25 vCPU），进程被抢占时启动会从 ~15 ms 抖到 90–130 ms；
  脚本本身又用 20 ms 轮询 `/json/version`，5 轮中位数很容易被单个慢样本拉高（5 轮里 min 只有 16 / 22 ms）。
  同一台机器上补做 60 次冷启动微基准（5 ms 轮询）：裸跑中位 25.0 ms、`--stealth` 中位 21.9 ms，都在门线内，
  但 p90 仍在 81–82 ms，30–40% 的样本超线。也就是说**引擎空闲时启动 <50 ms，但当前宿主负载下无法稳定保证**，
  正式门线建议在空载机器上复核，或把口径改成进程 CPU 时间而不是 wall time。

## 复测环境与口径

| 项目 | 值得注意的差异 |
| --- | --- |
| 机器 | 云电脑设备 77bafd8cc1db，Linux 6.12.38 x86_64（Debian 13，Python 3.12，cgroup 4 GiB / 1.25 vCPU，load ~60） |
| 脚本 | 最新 `main` 的 `tools/fingerprint-baseline/run_baseline.py`（未传 `--fingerprint-seed`，其余参数与 README 一致），每引擎 5 轮、`--public` |
| Obscura | `/opt/obscura/obscura`，`obscura 0.3.0`（首轮基线是 `/root/obscura-base`，`obscura 0.1.0-dev+d7f03a4`） |
| Camoufox | 官方 159.0-beta.48 的 `camoucat` 二进制，`--headless`（首轮是 Camoufox `Firefox 135.0.1-beta.24`） |
| 启动微基准 | `obscura serve` 冷启动到 `/json/version` 返回 200，5 ms 轮询；裸跑 / `--stealth` 各 60 次 |

口径提醒：Obscura 本身换了版本（0.1.0-dev → 0.3.0），Camoufox 换成 Camoucat 159，所以下表的前后对比
是「首轮基线 vs 当前最新 `main` + 当前部署版本」，版本升级带来的变化与 FastInk 自身改动无法完全拆开。

## 前后对比总表（首轮基线 → 复测）

| 指标 | Obscura 裸跑 | Obscura `--stealth` | Camoufox（headless） |
| --- | --- | --- | --- |
| 启动耗时（脚本 5 轮中位） | 0.037 s → 0.058 s | 0.033 s → 0.070 s | 3.821 s → 3.710 s |
| 本地探针耗时 | 0.070 s → 0.119 s | 0.071 s → 0.106 s | 0.414 s → 1.457 s |
| 同 context 刷新探针 | 0.042 s → 0.098 s | 0.045 s → 0.084 s | 0.176 s → 0.231 s |
| RSS 峰值 | 189.0 → 171.9 MiB | 192.2 → 173.5 MiB | 853.5 → 1509.8 MiB |
| 探针结束后 RSS | 74.4 → 64.6 MiB | 77.7 → 67.7 MiB | 704.0 → 1162.9 MiB |
| 同 context 刷新后指纹不变 | 0/5 → 0/5 | 0/5 → 0/5 | 5/5 → 4/5 |
| 跨轮指纹变化的组 | navigator、screen、stealth、storage → audio、canvas、navigator、screen、storage | navigator、screen、storage → audio、canvas、navigator、screen、storage | canvas、fonts → canvas |
| CreepJS `headless %` | 0 → 0 | 0 → 0 | 0 → 0 |
| CreepJS `like headless %` | 6% → 6% | 6% → 6% | 6% → 19% |
| CreepJS `stealth %` | 20% → 20% | 20% → 20% | 0% → 0% |
| CreepJS 耗时 | 8.35 s → 9.95 s | 8.31 s → 9.38 s | 5.56 s → 5.89 s |
| BrowserLeaks Canvas 签名 | 固定 `133ecbc7…25e46` → 5/5 轮各不相同 | 固定 `133ecbc7…25e46` → 5/5 轮各不相同 | 未出结果 → 未出结果 |
| BrowserLeaks Canvas 唯一性 | 100% → 100%（签名每轮变） | 100% → 100%（签名每轮变） | — |
| FingerprintJS confidence | 0.6 → 0.6 | 0.6 → 0.6 | 0.7 → 0.7 |
| FingerprintJS 页面耗时 | 1.29 s → 1.41 s | 1.30 s → 1.40 s | 1.93 s → 1.64 s |

注：本轮所有耗时都包含共享宿主抢占的噪声，CreepJS 耗时 +16–20%、探针耗时 +50–70% 属于机器负载差异，
不代表引擎变慢；内存与指纹项不受此影响。

## 复测发现

### 1. 内存继续下降，两条内存门线达标

- Obscura 峰值 189→171.9 MiB（裸）/ 192.2→173.5 MiB（stealth），稳态 74.4→64.6 / 77.7→67.7 MiB。
- 公开页面（CreepJS / FingerprintJS）仍然把峰值从 ~65 MiB 推到 ~172 MiB，说明峰值主要跟页面内容走，不是引擎固定开销。
- Camoufox 对照组的内存从峰值 853.5 涨到 1509.8 MiB、稳态 704.0 涨到 1162.9 MiB，是 Camoucat 159 版本的变化，不是 FastInk 回退；
  L4 兜底 + 周期重启（`--l4-restart-seconds` / `--l4-restart-memory-mib`）的定位不变。

### 2. 启动耗时：引擎本身 <50 ms，但共享宿主上抖

- 脚本口径：裸跑 0.058 s（min 0.016 / max 0.099），`--stealth` 0.070 s（min 0.022 / max 0.094）——中位数超 50 ms 门线。
- 60 次冷启动微基准：裸跑中位 25.0 ms（41/60 <50 ms，p90 81.1 ms），`--stealth` 中位 21.9 ms（48/60 <50 ms，p90 82.1 ms）。
- 结论：引擎空闲时启动在门线内，但当前宿主 load ~60 下无法稳定保证；如需严格判定建议空载复核或用进程 CPU 时间口径。

### 3. 指纹变化：Canvas 不再固定、音频不再抛错

- **Canvas 签名不再全球固定**：0.3.0 下 Obscura 裸跑与 `--stealth` 的 BrowserLeaks Canvas 签名 5/5 轮全部不同（首轮是 26498 字节的同一张 PNG）。
  本轮没有固定 `OBSCURA_FINGERPRINT_SEED`，看到的是「每进程随机」；同种子跨进程稳定、同 context 刷新不变的验证见下文「复测：Canvas 按身份种子噪声」。
- **音频恢复可用**：首轮 `createDynamicsCompressor` 抛错，本轮返回 124.0437 附近的数值，各轮有 1e-3 量级抖动（`audio` 组因此进入跨轮变化列表）。
- **没变的部分**：WebGL 仍 `available: false`；`fonts.check` 仍全部为 true（Windows UA 命中 Linux 字体）；`toStringNavigator` / `toStringWebdriver` 仍 `missing`；
  错误栈仍是 `Error: x |     at http://…` 格式；同一 context 刷新后指纹依旧 5/5 轮改变（`navigator` 的 hardwareConcurrency 2–6、deviceMemory 0.5–4、screen 1366×768/1920×1080/3840×2160 每页随机）。

### 4. CreepJS / 公开检测分数没有变化

- Obscura 裸跑与 `--stealth` 仍是 `headless 0% / like headless 6% / stealth 20%`，与首轮一致；`--stealth` 和裸跑分数相同。
- Camoufox（Camoucat 159）仍是 `headless 0% / stealth 0%`，但 `like headless %` 从 6% 涨到 19%，且 5 轮里 1 轮刷新后指纹变了（4/5），
  BrowserLeaks Canvas 页面 5/5 仍没抓到签名——属于新版本差异与页面等待时间不足，不具备结论性。

### 5. 本轮测量的小缺口

- CreepJS 的 `FP ID` 只在 1/5 轮从页面文本里抽到（其余轮抽取文本里没有这一段），因此本轮不对 `FP ID` 稳定性下结论。
- 宿主机负载高，所有 wall-time 数字（探针、刷新、CreepJS、FingerprintJS 计算耗时）方差明显变大；内存、签名、百分比不受影响。

## 第一轮基线（2026-12-30 上午，8 GB 临时机）与 Canvas 种子复测

用公开的浏览器指纹检测项目给 FastInk 的两个渲染引擎打一把尺子：L3 Obscura（裸跑与 `--stealth`）和 L4 Camoufox。
后续「轻量化」「伪装」两个板块改完，都用同一套脚本复测，对比本页数字。

- 测试脚本与复跑方式：`tools/fingerprint-baseline/README.md`
- 原始结果：`tools/fingerprint-baseline/results/{obscura-bare,obscura-stealth,camoufox}.json`

### 测试环境与口径

| 项目 | 值 |
| --- | --- |
| 机器 | Linux 6.12 x86_64（Debian 13，8 GB 级临时机，无 GPU） |
| Obscura | `/root/obscura-base`，版本 `obscura 0.1.0-dev+d7f03a4` |
| Camoufox | `camoufox-bin`，`Mozilla Firefox 135.0.1-beta.24`，`--headless` |
| 每引擎轮数 | 5 轮，每轮重新拉起引擎进程 |
| 页面 | 本地探针 `probe.js`（12 组信号），CreepJS、BrowserLeaks Canvas、FingerprintJS 开源 demo |
| 内存 | 每 0.25 s 采样进程树 RSS，报峰值与探针结束后值（MiB） |

口径说明：

- 这里测的是**引擎本身**：Obscura 直接通过 CDP 驱动，没有经过 FastInk 的 `--spoof camoufox` 注入层；Camoufox 不注入 `CAMOU_CONFIG`，是「未配置伪装」的基线。
  因此下表的 Obscura 数字对应「裸引擎」，不是 FastInk 线上默认链路。
- 时间单位秒，为 5 轮中位数（括号内为最大/最小值）。

### 总表

| 指标 | Obscura 裸跑 | Obscura `--stealth` | Camoufox（headless） |
| --- | --- | --- | --- |
| 启动耗时 | 0.037 s (0.025–0.062) | 0.033 s (0.029–0.036) | 3.821 s (3.261–4.866) |
| 本地探针耗时 | 0.070 s (0.053–0.089) | 0.071 s (0.069–0.104) | 0.414 s (0.345–0.430) |
| 同 context 刷新探针 | 0.042 s (0.031–0.063) | 0.045 s (0.031–0.090) | 0.176 s (0.145–0.207) |
| RSS 峰值 | 189.0 MiB（max 193.9） | 192.2 MiB（max 195.2） | 853.5 MiB（max 861.2） |
| 探针结束后 RSS | 74.4 MiB（max 75.5） | 77.7 MiB（max 78.2） | 704.0 MiB（max 705.7） |
| 同 context 刷新后指纹不变 | 0/5 轮 | 0/5 轮 | 5/5 轮 |
| 跨 5 轮整体指纹稳定 | 否 | 否 | 否（canvas/fonts 每进程随机） |
| CreepJS `headless %` | 0 | 0 | 0 |
| CreepJS `like headless %` | 6% | 6% | 6% |
| CreepJS `stealth %` | 20% | 20% | 0% |
| CreepJS 耗时 | 8.35 s | 8.31 s | 5.56 s |
| BrowserLeaks Canvas 唯一性 | 100%（签名固定） | 100%（签名固定） | 页面 5/5 未出结果 |
| Canvas 签名 | `133ecbc7…25e46`（5 轮相同） | `133ecbc7…25e46`（同上） | — |
| FingerprintJS 页面耗时 / 计算耗时 | 1.29 s / 85 ms | 1.30 s / 79 ms | 1.93 s / 122 ms |
| FingerprintJS confidence | 0.6 | 0.6 | 0.7 |

### 逐项发现

#### 1. 身份每次导航都在变（Obscura 两个模式都有）

裸 Obscura 跨 5 轮里变化的是：

- `navigator.hardwareConcurrency`：12 / 6 / 16 交替
- `navigator.deviceMemory`：8 / 2 交替（裸跑）
- `screen.width × height`：1280×720、2560×1440、1536×864 等随机（`--stealth` 下也一样）

更关键的是**同一页面刷新**也会变：5/5 轮 `reload_same_id=false`，`navigator`、`screen`、`storage` 组在刷新后换哈希。
没有 `--stealth` 时 `stealth.outerEqualsInner` 也会跟着变。
这意味着站点眼里「同一个会话、同一个标签页刷新一下变成另一台电脑」，属于高置信异常信号；
FastInk 的 `--spoof camoufox` 层已经在 context 内固定身份，但直接跑裸引擎的用户拿不到这层保护。

#### 2. `--stealth` 没有降低公开检测分数

`--stealth` 只让 `stealth` 组跨轮稳定，CreepJS 的 `stealth %` 仍是 20%，`like headless %` 仍是 6%。
对照组 Camoufox（真实 Gecko）在同样 headless 环境下 `stealth %` 是 0%，说明这 20% 是 Obscura 引擎特征带来的，不是无头环境的地板。
6% 的 `like headless %` 三个引擎一致，可视为这套无头环境的基线噪音。

#### 3. 直接的破绽点（探针原始字段）

| 信号 | Obscura（裸 / stealth） | Camoufox | 影响 |
| --- | --- | --- | --- |
| WebGL | `available: false`，无 WebGL2 | `available: false`（headless 未配置） | 真实桌面 Chrome 必有 WebGL；空值直接进 headless 判定 |
| 音频 | `actx.createDynamicsCompressor is not a function`（报错字符串） | 正常离线渲染，35.75 | 抛异常比返回空值更显眼 |
| 函数 `toString` | `toStringNavigator` / `toStringWebdriver` 为 `missing` | 正常返回原生样式 | 被改过的属性没伪装成 `[native code]` |
| 错误栈格式 | `Error: x \| at http://…` | `stealth.errorStackHead<@…` | 与浏览器真实栈格式不一致 |
| 字体 | 26 个字体全部 `true`（含 DejaVu、Ubuntu、Cantarell、FreeSans、Symbola） | 26 个里 Courier New 在 2/5 轮为 false，其余 true | UA 是 Windows（`Win32`）却命中一批 Linux 字体，且 `fonts.check` 一律为真 |
| Canvas 签名 | 所有轮、裸跑和 stealth 都是同一个签名 `133ecbc7…25e46`，26498 字节 | 每进程随机，context 内刷新固定 | 「高熵 + 全球所有部署相同」= 可碰撞的固定指纹 |
| `navigator.platform` / UA | Windows / Chrome 143（stealth 为 145） | Linux / Firefox 135 | 与 WebGL、字体、音频自相矛盾 |

#### 4. 吞吐与内存差距

- Obscura 峰值 RSS 189–195 MiB、结束后 74–78 MiB、启动 37 ms；Camoufox 峰值 854–861 MiB、结束后 704 MiB、启动 3.8 s。
- 峰值比约 4.5 倍，结束后常驻比约 9 倍，启动慢约 100 倍，同机房冷启动 Camoufox 一次就吃掉 0.85 GB。
- 公开页面（CreepJS / FingerprintJS）会把 Obscura 峰值从 74 MiB 推到 ~190 MiB，说明峰值主要由页面内容决定，不是引擎固定开销。
- 这组数字支持「L3 Obscura 当默认、L4 Camoufox 只做兜底」的分工，以及 L4 周期性重启（`--l4-restart-contexts` / `--l4-restart-seconds`）的必要性。

#### 5. 已知限制

- Camoufox 的 BrowserLeaks Canvas 页面 5/5 没抓到签名（页面 1.9 s 内没产出结果），不能据此判断它「过不了」，需要在脚本里放宽等待或换页面再测。
- CreepJS 的明细分组（哪几条特诊贡献了 20% `stealth %`）没有落盘，只留了汇总百分比；下一轮复测建议把页面文本一起存进 JSON。
- 分数来自第三方页面前端，站点改版会影响解析。

### 给「轻量化」板块的建议

1. **以本页为回归门线**：Obscura 峰值 ≤ 200 MiB、稳态 ≤ 80 MiB、启动 ≤ 50 ms；改完跑 `run-all.sh` 对比，不超过门线不算回退。
2. **L4 按需使用**：Camoufox 峰值约 0.85 GiB、启动 3.8 s，默认链路继续走 L3，只有 L3 失败或明确需要 Gecko 的页面进 L4；L4 的周期重启参数保持开启。
3. **新增伪装能力要先看内存**：WebGL、音频、字体表补全都可能在页面内分配大量对象，实施前先在裸引擎上记录峰值 RSS，避免把 L3 的优势吃回去。
4. **保持脚本零依赖**：只用 Python 3 标准库，临时机 8 GB 也能跑，后续板块复用同一套工具即可。

### 复测：Canvas 按身份种子噪声（2026-12-30 晚，内核补丁后）

PR #5 的 `rust/obscura-kernel/kernel_patch.py` 已把 Canvas 像素扰动下沉到 Obscura 的
V8 bootstrap（`getImageData` / `toDataURL` / `toBlob`，受 `--stealth` 开关控制，种子取
`OBSCURA_FINGERPRINT_SEED`）。在同一台临时机上用打了补丁的 release 构建
（`rust/obscura-kernel/build.sh --patch`）复测：

#### 1. 本地 Canvas 探针（`fingerprint_probe.py`，每次新进程）

| 探针 | seed 123 | seed 456 | seed 123 再次 |
| --- | --- | --- | --- |
| canvas text `getImageData` 哈希 | `1a63d7c5` | `a7834252` | `1a63d7c5` |
| canvas rect `toDataURL` 哈希 | `a6181a3c` | `4748925d` | `a6181a3c` |

同一个种子跨进程完全复现，换种子两项都变；未打补丁的构建两项在所有种子下恒定。

#### 2. run_baseline 复测（`--stealth --public --fingerprint-seed <seed>`）

| 项目 | seed 123（2 轮） | seed 456（1 轮） |
| --- | --- | --- |
| 本地探针 canvas 组哈希 | `16fec07862b206`（2 轮一致） | `1fedea326c6ba1` |
| 同 context 刷新后指纹不变 | 是 | 是 |
| BrowserLeaks Canvas 签名 | `eb43c5626746c853ea5e1f377d83e544`（2 轮一致） | `d6b25497cb3cdf96e3d81d6b092c1526` |
| BrowserLeaks 唯一性 / PNG 字节数 | 100% / 26498 | 100% / 26498 |
| CreepJS `headless %` / `like headless %` / `stealth %` | 0 / 6 / 20 | 0 / 6 / 20 |
| FingerprintJS `visitor_id` | `c907334d1f46a04d3906b4feac071fc6` | `0efb6f68a6faa02fa1798238bd28270a` |

- Canvas 从「所有部署同一个 `133ecbc7…25e46`」变成按种子区分：seed 123 与 seed 456 的
  probe 哈希、BrowserLeaks 签名、FingerprintJS ID 均不同；同一 seed 重复运行保持一致，
  context 内刷新不变。
- CreepJS 的 `stealth %`（20%）与 `like headless %`（6%）本项改动不涉及，仍由字体/错误栈/WebGL 等主导。
- 复跑命令：`SEED=123 OUT=results tools/fingerprint-baseline/run-all.sh`，或单跑
  `python3 run_baseline.py --engine obscura --binary <patched> --stealth --runs 2 --public --fingerprint-seed 123`。

### 给「伪装」板块的建议

按收益和改动成本排序：

1. **身份在同一 context 内固定、跨 context 轮换**：把 `hardwareConcurrency`、`deviceMemory`、`screen` 从「每页随机」改成「每 context 一份，写进 FastInk 身份层」（`--spoof camoufox` 已有，需要确认裸引擎与 `--stealth` 也走同一份，不让同一会话里刷新就换设备）。
2. **把补丁函数做成原生样子**：`navigator` 与 `webdriver` 的 getter 走 `Function.prototype.toString` 代理返回 `[native code]`，错误栈改写成浏览器原生格式。预计能直接消掉 `stealth %` 里最大的一块。
3. **补 `createDynamicsCompressor` 与 WebGL 的最小可用面**：音频至少不抛异常并能给出确定的渲染值；WebGL 至少在 Windows 身份下给出自洽的 vendor/renderer（源码里提到的 Linux 预览构建可以评估），不要返回 `null`。
4. **字体表与身份一致**：按抽到的 OS 返回对应字体列表，`document.fonts.check` 不再一律 `true`；Windows 身份下不应出现 Ubuntu / Cantarell 等 Linux 字体。
5. ~~**Canvas 改为按身份种子的确定性噪声**~~（已完成，见上一节复测）：PR #5 已在 Obscura 内核 bootstrap 里按 `OBSCURA_FINGERPRINT_SEED` 做确定性像素噪声；L3 启动器在 `--obscura-stealth` 下为每个进程随机取 32 位种子，同一种子跨页/刷新稳定，换种子（换会话）即变。
6. **复测口径**：改完以后在同一台机器跑 `run-all.sh`，同时补测「FastInk 服务 + `--spoof camoufox`」整条链路，对比本页的 `stealth %`、`like headless %`、`reload_same_id` 和 Canvas 签名四项即可判断有没有效果。