# 2026-12-30 FastInk 收口说明（F1–F6）

> **口径说明**：本文是历史记录，写于单二进制单引擎合入之前。文中的「Camoufox」/「Obscura」是当时并排跑的对照臂（用来量差距和抄算法与分布数据），不是现在的交付物。现在的 fastink 只有一个可执行文件 `fastink-engine`、一个引擎；`policy=economy|stealth` 是同一引擎的两档 profile 难度（`economy` 普通消费者设备 / `stealth` 企业无 GPU、软件渲染的高匿名设备），不是两个后端。

> 本轮交付不再以 Camoufox 进程存在为前提，Camoufox 只贡献 profile 分布数据。

基线：`d4a3b78`（CAPY-129：动态页热 context 复用、预热保温、闲置 Camoufox worker 退出）
当前 main：`9cf11d8`

## 本轮合并的 PR / commit

| PR | 主要 commit | 内容 |
| --- | --- | --- |
| #2 | `46bbbff` | `session.py`：暴露可被脚本接管的 Chromium CDP 会话，`browser_runtime.launch` 支持可选 `cdp_port`。 |
| #4 | `a1cc45a` | `--spoof camoufox`：Obscura 按 context 生成自洽身份（UA/Client Hints、屏幕、时区语言、字体、语音、媒体设备、Canvas/音频噪声）；`--obscura-stealth` 启动 stealth 引擎。 |
| #4 轨迹 | `05b47fb` | Obscura 无 Turnstile 组件时不再空等 1 秒；Camoufox 收紧同意弹窗与 Turnstile 点击/轮询节奏。 |
| #5 | `b47cd31`、`9a3b3d4` | `rust/obscura-kernel/` 内核补丁：按身份种子扰动 Canvas（`getImageData`/`toDataURL`/`toBlob`）、音频离线渲染、时区语言、字体探测、语音列表和 WebGL 最小面；Obscura stealth 进程注入随机 `OBSCURA_FINGERPRINT_SEED`。 |
| #6 | `ed8374b` | `rust/docs/fingerprint-baseline.md` 与 `tools/fingerprint-baseline/`：Obscura 裸跑、`--stealth`、Camoufox 三引擎指纹/内存/启动基线及复现探针。 |
| #7 | `2cf1259` | Obscura 默认加 `--v8-flags`（限制堆并优化体积）；README 记录 release-dist 轻量化基线（二进制 -37.7%，峰值 RSS 42.7 MB）。 |
| #8 | `f9219db` | 固定 Canvas 噪声种子并重测，补记到指纹基线文档与基线工具。 |
| #9 | `f2df814` | 伪装层补最小 WebGL、音频 `createDynamicsCompressor`，getter 的 `toString` 返回原生样式。 |
| #10 | `f3f9c41` | 字体与伪装后的 OS 一致（Canvas 字体度量、`document.fonts.check`）。 |
| #3 | `70916e4` | `rust/docs/perf-standard.md` 增补 Linux/Windows 统一的优化方向与要盯的指标。 |

合并提交：`92d2549`（#2）、`a79ee6f`（#4）、`3c8be09`（#6）、`44e6855`（#7）、`01f9eef`（#5）、`660e2b6`（#8）、`b40f990`（#3）、`759c03a`（#9）、`9cf11d8`（#10）。

## 改动主线

- 身份伪装：从 Obscura Python 层（`camoufox_spoof.py`）扩展到 Obscura 内核层（`rust/obscura-kernel/kernel_patch.py`），并补全字体、WebGL、音频与原生 getter 外观。
- 轻量化：Obscura V8 堆上限与 release-dist 构建参数落到 `browser_runtime.py`，Obscura/Camoufox 维持惰性启动、热复用和空闲回收。
- 稳定性：Obscura 去掉了无组件时的空等，Camoufox Turnstile 点击改为更快节奏；`session.py` 提供可脚本驱动的 CDP 会话。
- 测量与文档：统一性能标准（`perf-standard.md`）、三引擎指纹基线（`fingerprint-baseline.md`）、本轮收口说明。

## 验证（截至 `9cf11d8`）

- `cargo check --locked -j1`：在 `44e6855` 通过；`44e6855..9cf11d8` 之间 `rust/src`、`Cargo.toml` 无改动，编译检查仍适用。
- 集成测试（使用最新 main 的 `browser_worker.py`/`browser_runtime.py` 与预置二进制）：
  - `test_integration.py --obscura-executable /opt/obscura/obscura`：通过（RC=0）。
  - `test_integration.py`（Chromium）：通过（RC=0）。
- 真实目标（8793/8795，Linux）：
  - 动态样本渲染：200，约 1.2 s（负载较高时 2.7 s）；当时入口还是重构前的分路由，现已统一为 `/render?url=...&policy=...`。
  - `/render/pirten-login`：504 `Render timed out`（约 54–70 s）；日志显示 Camoufox 已加载 `free.pirten.com/login` 与 Turnstile 资源，但点击循环至 42 s 仍未拿到 token。同一时间旧脚本（8793）与最新 main 脚本（8795）结果一致，属于当前出口 IP/站点的 Turnstile 外部失败，不是本轮代码报错；需要换出口或等风控恢复后复测。

## 尚未合入 / 边界

- F2（CAPY-157，同会话身份稳定）与 F6（CAPY-155，前后指标复测与性能门线）在收口时尚未产出 PR；后续落地后可在本表追加。
- 真实 `/render/pirten-login` 的 Turnstile 通过率受出口环境影响，本轮无法给出 200 复验。
- Obscura WebGL 内核补丁的运行时验证仍受宿主机 bwrap 权限限制（见 `docs/obscura-kernel-stealth.md`）。
