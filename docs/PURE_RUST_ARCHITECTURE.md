# FastInk 纯 Rust 架构（现状盘点 · 目标蓝图 · 迁移路线）

> 版本基线：`main` @ `067a8a0`（2027-01-02）。本文只记录仓库里能查到的事实（Cargo.toml / Cargo.lock / 源码 / 文档），不写推测数字。
> 结构：① 现状盘点 → ② 目标架构 → ③ 技术边界 → ④ Trait 草案 → ⑤ 迁移顺序与风险。
> 注：CAPY-419 / CAPY-420 的交互能力只读审计报告（`~/.capy/artifacts/captain-captain/reports/CAPY-419.md`、`CAPY-420.md`）在本文写作时尚未落盘，落盘后需补一节「交互能力现状」；本文第 2 节的「缺失」清单只基于当前仓库源码。

## 0. 红线（最高约束，任何 PR 都不得违反）

1. **新功能一律 Rust 实现**：Browser Control API、PageState、DOM 操作、元素定位、鼠标键盘事件、滚动导航、Action Verification、Error Recovery、Workflow Engine、AI Agent Runtime、Session Manager、Worker Pool、Task Scheduler、HTTP Server、MCP Server、Cache、Logging、Metrics、Benchmark、SDK/CLI。
2. **禁止**：Python 当浏览器控制层；Node.js 当执行层；Playwright / Puppeteer / Selenium；用子进程把核心逻辑丢给外部脚本；把别的语言框架包成 Rust API。
3. **允许**：Rust 侧内嵌 JS 运行时（V8 / QuickJS），页面里的 JS 照常执行（CDP 的 `Runtime.evaluate`、`Page.addScriptToEvaluateOnNewDocument` 等）。
4. **新增依赖必须登记**：名称 / 版本 / 用途 / 许可证 / 是否原生 Rust / 是否依赖外部运行时 / 有无替代方案。登记表在本文第 1 节，PR 中新增 crate 时同步更新。

当前仓库对照红线的自查（基于源码 grep，2027-01-02）：
- `rust/src/worker/` 无任何 `Command::new("python*")`（`lang-gate` 作业里有一条 grep 守卫）。
- 全仓唯一在 `rust/src` 里 spawn python 的代码是 `rust/src/platform/mod.rs` 的 `#[cfg(test)]` 单元测试（造一个子进程测 RSS 归属），不进运行路径。
- `rust/src` 的 `Command::new` 只有四处：`browser.rs`（`current_exe` 起 `fastink-engine worker`）、`worker/engine.rs`（起 Obscura 引擎二进制）、`platform/cgroup.rs` 测试用 `/bin/true`、`l2_cfsolve.rs`（可选 `--cfsolve-bin`，默认关）。
- Playwright 只出现在 `requirements.txt` 与 `tools/`、`rust/obscura-kernel/` 的参照用脚本里，不进服务运行路径。

---

## 1. 现状盘点

### 1.1 仓库结构与清单

| 清单文件 | package | 版本 | 作用 |
| --- | --- | --- | --- |
| `rust/Cargo.toml` | `fastink-engine` | 0.1.0 | 主交付物：单二进制（HTTP 服务 / worker / MCP / CLI） |
| `rust/device-profile/Cargo.toml` | `device-profile` | 0.1.0 | 设备指纹 profile 库 + 原生 V8 getter 绑定（rlib + cdylib） |
| `clients/rust/Cargo.toml` | workspace：`fastink-client` / `fastink-cli` / `fastink-py` | 0.1.0 | Rust SDK / CLI（`fastink`）/ PyO3 绑定 |
| `browser-shell/Cargo.toml` | `fastink-browser` | 0.1.0 | Windows 默认浏览器薄壳（零三方 crate，只用 winhttp/advapi32/kernel32） |

`rust/Cargo.lock` = 362 个 package 条目；`clients/rust/Cargo.lock` = 31；`rust/device-profile/Cargo.lock` = 100；`browser-shell/Cargo.lock` = 1（仅本包）。四个清单去重后 **357 个外部 crate**。

### 1.2 直接依赖（逐条：名称 / 锁定版本 / 用途 / 许可证 / 原生 Rust / 外部运行时 / 替代方案）

许可证取自 crates.io 版本元数据（`/api/v1/crates/<name>/<ver>`，2027-01-02 抓取）。

#### fastink-engine（`rust/Cargo.toml`）

| crate | 版本 | 用途 | 许可证 | 是否原生 Rust | 是否依赖外部运行时 | 替代方案 |
| --- | --- | --- | --- | --- | --- | --- |
| axum | 0.8.9 | HTTP Server（`/render`、`/stats`、`/cache/invalidate`、`/api/health`） | MIT | 是 | 否 | hyper（axum 下游）/ poem / actix-web |
| tokio | 1.55.1 | 异步运行时、进程/网络/信号 | MIT | 是 | 否（OS 线程） | smol / async-std（生态弱） |
| clap | 4.6.10 | CLI 参数解析 | MIT OR Apache-2.0 | 是 | 否 | argh / lexopt |
| libc | 0.2.192 | Unix 系统调用（setrlimit、/proc 等） | MIT OR Apache-2.0 | 是（薄 FFI 绑定） | 否（libc） | rustix（更纯 Rust，可作后续替换） |
| reqwest | 0.12.28 | 探测/回退 HTTP 客户端（`rustls-tls`，不链 OpenSSL） | MIT OR Apache-2.0 | 是 | 否（纯 Rust TLS：rustls/ring） | wreq（本仓已用）/ hyper client |
| wreq | 0.16.5 | 带浏览器 TLS/HTTP2 指纹的 HTTP 客户端（L1） | Apache-2.0 | 是 | 否（依赖 C 编译的 btls 见 §1.3） | 无等价纯 Rust 指纹客户端（替代会掉 TLS 指纹一致性） |
| wreq-util | 0.2.1 | wreq 的指纹档位/编码模拟 | Apache-2.0 | 是 | 否 | 手写档位 |
| futures-util | 0.3.34 | 异步流/组合子 | MIT OR Apache-2.0 | 是 | 否 | futures-core 手写 |
| flate2 | 1.2.0 | gzip/deflate 解压 | MIT OR Apache-2.0 | 是 | 否（`rust_backend` 为纯 Rust miniz_oxide） | 已用纯 Rust 后端 |
| brotli | 8.0.4 | Brotli 解压 | BSD-3-Clause AND MIT | 是 | 否 | 无（必须） |
| rquickjs | 0.11.0 | QuickJS 绑定：运营方 `transform` 静态提取（`extract.rs`） | MIT | **否**（`rquickjs-sys` 内含 QuickJS C 源码，cc 编译） | 否（静态链入，无独立进程） | deno_core（V8），已作为 `engine-js-v8` 可选项 |
| deno_core | 0.412.0（可选 feature `engine-js-v8`，默认关） | 用 V8 跑 `transform` | MIT | 是（Rust 侧；底层 V8 是 C++） | 否（静态链入 V8） | rquickjs |
| scraper | 0.24.0 | HTML/CSS 解析（静态提取、aria 快照处理） | ISC | 是 | 否 | html5ever + selectors 直用（scraper 即其封装） |
| serde | 1.0.230 | 序列化 | MIT OR Apache-2.0 | 是 | 否 | 无 |
| serde_json | 1.0.158 | JSON | MIT OR Apache-2.0 | 是 | 否 | simd-json |
| sha2 | 0.10.9 | 身份/缓存 key 哈希 | MIT OR Apache-2.0 | 是 | 否 | blake3 |
| tokio-tungstenite | 0.29.0 | worker ↔ 引擎的 CDP WebSocket | MIT | 是 | 否 | fastwebsockets |
| base64 | 0.22（锁到 0.22.1；传递另有 0.23.1） | CDP 载荷编解码 | MIT OR Apache-2.0 | 是 | 否 | data-encoding |
| url | 2.5.9 | URL 解析（SSRF 守卫等） | MIT OR Apache-2.0 | 是 | 否 | 无 |
| device-profile | 0.1.0（path） | 本仓设备指纹库 | 本仓 MIT | 是 | 否 | — |
| windows-sys | 0.61.2（`cfg(windows)`） | Job Object / 进程快照 | MIT OR Apache-2.0 | 是（薄 FFI） | 否（Windows 系统库） | windows crate |

#### device-profile（`rust/device-profile/Cargo.toml`）

| crate | 版本 | 用途 | 许可证 | 原生 Rust | 外部运行时 | 替代 |
| --- | --- | --- | --- | --- | --- | --- |
| serde / serde_json | 1.0.230 / 1.0.158 | profile 数据集 | MIT OR Apache-2.0 | 是 | 否 | — |
| flate2 | 1.2.0（`rust_backend`） | 压缩数据集 | MIT OR Apache-2.0 | 是 | 否 | — |
| v8 | 150.4.0（可选 feature `v8-bindings`） | 在 V8 上注册原生 getter（window viewport / NavigatorUAData） | MIT | 是（Rust 绑定） | **构建期需要 C++ 工具链与 V8 源码**（静态链接，无独立进程） | 无（换引擎即换 V8 版本，红线允许 V8 binding） |

#### clients/rust（workspace）

| crate | 版本 | 用途 | 许可证 | 原生 Rust | 外部运行时 | 替代 |
| --- | --- | --- | --- | --- | --- | --- |
| serde_json | 1.0.158 | HTTP/JSON | MIT OR Apache-2.0 | 是 | 否 | — |
| pyo3 | 0.23.5（`fastink-py`） | 把 Rust 客户端暴露给 Python 调用方（**输出**绑定，不是控制层） | MIT OR Apache-2.0 | 是 | 运行期在 Python 里加载（只发 HTTP） | 纯 Rust SDK；若按红线收紧可只保留 `fastink-client` + `fastink-cli` |

#### browser-shell

无三方 crate；仅 Windows 系统库。它可选地 `Command::new("chrome")` 走 `--chromium` 图形壳（用户机器上的浏览器，仅 Windows 桌面壳，不进服务路径），默认路径是自绘原生窗口。

### 1.3 传递依赖里的「非纯 Rust」编译件（必须知情）

| crate | 版本 | 许可证 | 说明 | 处理方式 |
| --- | --- | --- | --- | --- |
| v8 | 150.4.0 | MIT | V8 引擎（C++），构建期要 C++ 工具链；`deno_core`、`device-profile/v8-bindings` 都吃它 | 允许（红线明确 V8 binding 可用）；CI 缓存 V8 产物 |
| deno_core / deno_v8 / deno_ops | 0.412 / 0.4 / 0.288 | MIT | deno 的 V8 封装 | 同上；默认不编（feature 关） |
| rquickjs-sys | 0.11.0 | MIT | 内含 QuickJS C 源码，用 `cc` 编译 | 允许（运行时库，不是外部进程）；若统一到 V8 可去掉 |
| btls / btls-sys | 0.5.6 | Apache-2.0 / MIT | BoringSSL（C/汇编），cmake 构建；`wreq` 用它做 TLS 指纹 | 允许（编译进二进制的库）；注意与 `ring` 的 `links` 冲突（roadmap W9 已记） |
| ring | 0.17.14 | Apache-2.0 AND ISC | TLS/密码学（汇编） | 允许 |
| bindgen / clang-sys | 0.72.1 / 1.9.1 | BSD-3-Clause / Apache-2.0 | 构建期生成 FFI 绑定（v8/btls） | 构建期工具 |
| cmake / cc | 0.1.58 / 1.16.0 | MIT OR Apache-2.0 | 构建期脚本 | 构建期工具 |
| zstd-sys | 2.2.1 | BSD-3-Clause AND BSD-2-Clause | 压缩（wreq 依赖链） | 允许 |

许可证总体分布（357 个去重 crate，按 crates.io 元数据）：MIT/Apache 双许可系 187、MIT 单许可 78、Unicode-3.0 25、Apache-2.0 系 13、BSD-3-Clause 7、MPL-2.0 5、ISC 5、其它 24、本仓自有 package 6。**无 GPL/AGPL/SSPL** 类传染性许可证。

### 1.4 仓库中的非 Rust 代码

全仓文件数：`.py` 81、`.js` 4、`.sh` 14、`.cmd` 3。按角色分类：

| 分类 | 位置 | 数量 / 说明 | 去留 |
| --- | --- | --- | --- |
| ① 工具/测试/基准（可保留） | `tools/`（27 py）、`bench.py`、`bench/`、`extract.py`、`profile_gen.py`、`test_*.py`、`clients/bench_cli.py`、`clients/test_mcp.py`、`rust/bench_*.py`、`rust/test_*.py`、`rust/measure_stats.py`、`rust/memory_pss.py`、`rust/cdp_multicontext.py`、`rust/accept_session.py` | 只做对照、抓 fixture、跑验收，**不进运行路径** | **保留不动**。Playwright 只在这里（`requirements.txt` 也是给它们用的） |
| ② 构建期补丁脚本（建议逐步 Rust 化） | `rust/obscura-kernel/*.py`：`kernel_patch.py`、`font_patch.py`、`layout_patch.py`、`memory_patch.py`、`perf_patch.py`（+ 幂等测试 `test_kernel_patch_idempotency.py`） | 在编译 Obscura 上游源码前做幂等文本补丁 | **可保留为构建工具**（不参与运行时，不属「核心功能」）；建议在 `build.sh` 之外提供 Rust 版 `fastink-kernel-patch` 子命令后废除 |
| ② 探针脚本 | `rust/obscura-kernel/*_probe.py`、`tools/*probe*.py`、`tools/device_profile_surface_probe.py`、`tools/v8_behavior_probe.py` | 检测页/探针，用于验收 | 保留（工具） |
| ③ JS 探针 | `rust/obscura-kernel/fp_probe.js`、`webapi_probe.js`、`webgl_identity_probe.js`、`tools/fingerprint-baseline/probe.js` | 注入页面的检测代码（被测对象，不是执行层） | 保留（测试数据） |
| ④ Shell / cmd 脚本 | `scripts/`（anti-regression / lang-gate / deploy / package / reproduce）、`clients/*.sh`、`tools/**/*.sh`、`browser-shell/*.cmd` | 守门、部署、打包 | 保留（CI/运维） |
| ⑤ Python 客户端绑定 | `clients/python/` | 只是 `fastink-py`（PyO3）的 `__init__.py` 与冒烟测试；只发一次 HTTP，不含控制逻辑 | 保留（输出端 SDK）；若红线要求「SDK 只有 Rust」，可作为可选发布物 |
| ⑥ **核心能力里的非 Rust 代码** | — | **当前 0 处**。仓库里不存在 `browser_worker.py` 之类的 Python 控制层；worker 是 `fastink-engine worker` 子命令，浏览器内核是 Rust 的 Obscura（`rust/obscura-kernel/` 只是拼装期补丁） | 必须保持为 0（由 `source-guard` / `lang-gate` / `binary-guard` 三道检查兜底） |

需要注意的两条既有「可配置缺口」（文档已记录，见 `rust/docs/acceptance-matrix.md`）：
- `--cfsolve-bin` / `--cfsolve-profiles` 会 spawn 一个外部 `cfsolve` 求解二进制（默认关，需显式传两个参数）。
- `browser-shell` 的 `--chromium` 模式起本机 Chromium 做图形壳（仅 Windows 桌面壳，默认路径不启用）。

文档里出现过、但当前 `main` 上**已不存在**的文件：`browser_worker.py`（只有旧文档引用）。若在别的分支/临时机还能找到，一律不得合回 `main`。

---

## 2. 目标架构

### 2.1 模块图与现状对照

```mermaid
flowchart TD
  subgraph Edge["入口层"]
    HTTP["HTTP API<br/>axum · 已有"]
    MCP["MCP Server<br/>已有(仅 render)"]
    SDK["Rust SDK / CLI<br/>已有"]
  end
  subgraph Control["控制层（Rust）"]
    Sess["Session Manager<br/>已有"]
    Pool["Worker Pool<br/>部分"]
    Sched["Task Scheduler<br/>缺"]
    WF["Workflow Engine<br/>缺"]
    Agent["AI Agent Runtime<br/>缺"]
    Rec["Error Recovery<br/>部分(resilience)"]
    Cache["Cache L0<br/>已有"]
    Log["Logging<br/>部分"]
    Met["Metrics<br/>部分(stats)"]
  end
  subgraph Page["页面层（Rust + CDP）"]
    BC["Browser / BrowserBackend<br/>已有"]
    PageC["Page / PageController<br/>部分"]
    DOM["DOM 操作<br/>仅 evaluate"]
    Loc["ElementLocator<br/>缺"]
    PS["PageState<br/>部分(evaluate/aria/refs)"]
    EvD["Event Dispatcher<br/>缺"]
    JS["JS Runtime<br/>V8 / QuickJS 已有"]
    AE["Action Engine<br/>部分(human_click/type/scroll)"]
    Ver["Verification Engine<br/>缺"]
  end
  subgraph Kernel["引擎层"]
    Obs["Obscura 内核（Rust）"]
    V8["V8 嵌入（C++）"]
    GPU["SwiftShader / llvmpipe / tiny-skia"]
  end
  HTTP --> Sess --> Pool --> BC --> Obs
  MCP --> HTTP
  SDK --> HTTP
  Pool --> PageC --> BC
  PageC --> JS
  AE --> PageC
  PS --> PageC
  Loc --> PageC
  Ver --> PS
  Rec --> AE
  WF --> AE
  Agent --> WF
  Sched --> Pool
  Cache --> HTTP
```

### 2.2 逐模块现状（已有 / 缺失 / 建在哪里）

| # | 目标模块 | 现状 | 现有落点 | 要做什么 |
| --- | --- | --- | --- | --- |
| 1 | **Browser / BrowserBackend** | ✅ 已有 | `rust/src/browser.rs`（`Browser`、`Config`、`BrowserStats`、`start()` → `fastink-engine worker`）、`rust/src/worker/engine.rs`（`Kind::Obscura`，CDP 启动） | 抽成 `BrowserBackend` trait；`Kind::Chromium` 收紧为 `#[cfg(test)]` 或 `bench` feature |
| 2 | **Page / PageController** | 🟡 部分 | `rust/src/worker/page.rs`（`Page::goto / evaluate / aria_snapshot / refs / close`）、`PageContext` | 补：`wait_for`、`url/title`、`back/forward/reload`、帧/弹窗/下载事件；`goto` 之外的多步导航语义 |
| 3 | **DOM 操作** | 🟡 部分 | 只有 `Page::evaluate`（JS 表达式） | 加 `Dom` 适配层：`query_selector_all`、`outer_html`、`get_attribute`、`is_visible`、`bounding_box`（用 CDP `DOM.*` / `Runtime.callFunctionOn`，别让调用方写 JS 字符串） |
| 4 | **ElementLocator** | ❌ 缺 | 只有 `refs()`（aria ref 编号）与 `aria_snapshot` | 写 `ElementLocator` trait + 默认实现：css / xpath / role+name / text / aria-ref / 兜底 `evaluate`；返回稳定的 `ElementHandle` |
| 5 | **JS Runtime** | ✅ 已有 | 页面侧：Obscura 内嵌 V8；宿主侧：`rquickjs`（`extract.rs`）、可选 `deno_core`（`engine-js-v8`）、`device-profile/v8-bindings` | 保持；页面 JS 照常执行 |
| 6 | **Event Dispatcher** | ❌ 缺 | `worker/page.rs` 已 subscribe 了 CDP 事件（network、target 等），未抽象成对外事件流 | 定义 `PageEvent`（`Navigated`/`DomMutated`/`Dialog`/`Request`/`Console`/`Crash`）+ broadcast 订阅接口 |
| 7 | **PageState** | 🟡 部分 | `aria_snapshot()`、`refs()`、`evaluate()`、`attributed_requests()`、`targets()` | 组合成 `PageState { url, title, refs, dom_hash, ready_state, visible_text, element_map }`，带 `state_id` 供 Action/Verification 引用 |
| 8 | **Action Engine** | 🟡 部分 | `human_click / human_type / human_scroll / click_turnstile`（`worker/page.rs`）+ `humanize.rs`（Fitts 路径、击键、滚轮） | 提升为对外 `ActionExecutor` trait：click / dblclick / hover / type / press_key / select / scroll_to / drag / wait_for_selector |
| 9 | **Verification Engine** | ❌ 缺 | 无（渲染层只有 `challenge_detected` 分类） | `ActionVerifier`：以 `PageState` 前后 diff 判定动作生效（DOM 变更 / URL 变化 / 目标元素状态 / 可配置断言） |
| 10 | **Error Recovery** | 🟡 部分 | `resilience.rs`、`challenge.rs`、`l2_cfsolve.rs`、`session.rs` 的 burn/backoff、`worker/guard.rs`（RSS/上下文回收） | 抽出统一的 `RecoveryEngine`：分类（网络/挑战/超时/崩溃/引擎失活）→ 策略（重试、重建会话、重启 worker、降级）→ 记录 |
| 11 | **Workflow Engine** | ❌ 缺 | 无 | 新 crate `rust/workflow/`（或 `rust/src/workflow/`）：步骤 DSL（JSON/YAML）、顺序/分支/循环、动作执行 + 验证 + 恢复、可断点续跑 |
| 12 | **AI Agent Runtime** | ❌ 缺 | 无 | 建立在 Workflow/ElementLocator/PageState 之上：观察→决策→动作→验证的循环；**模型调用只走 Rust HTTP 客户端**，不得引入 Python/Node |
| 13 | **Session Manager** | ✅ 已有 | `rust/src/session.rs`（`SessionManager`、`Session`、`Identity`、`Policy`、`slot_limit`）、`l0_cache.rs` | 抽 `SessionStore` trait（内存/持久化两实现） |
| 14 | **Worker Pool** | 🟡 部分 | `browser.rs` 的 worker 槽位 + `SessionManager` 的 `Semaphore` 槽位；一槽一进程 | 显式化 `WorkerPool`：健康探测、按策略分池（economy/stealth）、优雅回收 |
| 15 | **Task Scheduler** | ❌ 缺 | 无（目前一个 HTTP 请求一条渲染） | 新 `TaskScheduler`：有界队列、优先级、超时、取消、并发上限（复用 `slot_limit` 的计算） |
| 16 | **HTTP API** | ✅ 已有 | `rust/src/service.rs`（`serve`）：`GET /render`、`GET /stats`、`POST /cache/invalidate`、`GET /api/health` | 扩到控制面：`POST /sessions`、`POST /pages/{id}/actions`、`GET /pages/{id}/state`、`POST /workflows`、`GET /tasks/{id}` |
| 17 | **MCP Server** | 🟡 部分 | `rust/src/mcp.rs`（stdio，只有 `render` 一个 tool）+ `clients/rust/fastink-cli/src/mcp.rs` | 加工具：`navigate / click / type / snapshot / page_state / workflow`，与 HTTP 控制面同源（都调内部 Service，不复制逻辑） |
| 18 | **Rust SDK** | ✅ 已有 | `clients/rust/fastink-client`（HTTP + markdown 转换）、`fastink-cli` | 加控制面类型与 builder；保持 `fastink-client` 零重依赖 |
| 19 | **Cache** | ✅ 已有 | `rust/src/l0_cache.rs`（LRU、single-flight、按容量淘汰） | 只需给控制面结果加可选缓存 |
| 20 | **Logging** | 🟡 部分 | `eprintln!` + `--quiet` | 换 `tracing` + `tracing-subscriber`（都是 MIT；新增依赖需登记） |
| 21 | **Metrics** | 🟡 部分 | `rust/src/stats.rs`、`/stats` | 增 Prometheus 文本导出（纯 Rust 手写或 `metrics` crate） |
| 22 | **Benchmark** | 🟡 部分 | `bench.py`、`rust/bench_*.py`、`tools/**`（Python） | 保留 Python 基准；新增基准入口用 Rust（`fastink-engine bench` 子命令） |

### 2.3 建议目录（在现有 `rust/src` 上生长，不推翻）

```
rust/src/
  main.rs            # 子命令：serve / worker / mcp / bench / kernel-patch(新)
  service.rs         # HTTP API（已有）
  mcp.rs             # MCP Server（已有）
  browser.rs         # BrowserBackend（已有，抽 trait）
  session.rs         # SessionManager / SessionStore（已有）
  worker/            # Page / CDP / snapshot / guard / engine / js（已有）
  l0_cache.rs        # Cache（已有）
  resilience.rs      # → 并入 recovery/（保留旧 API 转调）
  recovery/          # 新：RecoveryEngine
  control/           # 新：PageState / ElementLocator / ActionExecutor / Verifier / EventDispatcher
  scheduler/         # 新：TaskScheduler / WorkerPool
  workflow/          # 新：Workflow Engine
  agent/             # 新：AI Agent Runtime
  platform/          # 已有：cgroup / rss / job
```

---

## 3. 技术边界（无法纯 Rust 的部分与处理方式）

| 边界 | 为什么不能纯 Rust | 可接受的处理 | 不许做的事 |
| --- | --- | --- | --- |
| **JS 引擎（V8）** | V8 是 C++；页面要照常跑 JS | 用 Rust 绑定（`v8` crate / `deno_core`），静态链进二进制；`rquickjs` 作为宿主侧小脚本引擎 | 不许起 node 进程；不许把页面 JS 搬到外部解释器 |
| **TLS 指纹（BoringSSL）** | 真 Chrome 的 ClientHello 细节依赖 BoringSSL 分支 | `wreq` + `btls`（Rust 封装，C 库静态编译） | 不许为了「纯 Rust」退回 rustls（会掉 JA4 一致）；不许把指纹外包给外部程序 |
| **图形/光栅（WebGL、canvas、字体）** | 需要 SwiftShader / llvmpipe 这类 GPU 软件光栅器与系统字体库 | 以动态库/helper 形式随分发（已有：`obscura-webgl-helper`、`webgl_runtime.sh`、`canvas_skia.rs` tiny-skia） | 不许为了渲染起 Chromium/Firefox |
| **Obscura 内核源码** | 内核源码在仓库外（`SRC=/root/obscura`），靠 `build.sh` + patch 拼装 | 继续「构建期补丁」；把补丁脚本逐步改写成 Rust 子命令 | 不许改用外部二进制替代 Obscura；`--cfsolve-bin`、`--chromium` 壳路径不能进服务默认路径 |
| **OS 级能力** | cgroup / Job Object / WinHTTP / GDI | 薄 FFI（`libc`、`windows-sys`），全部 Rust 代码调用 | 不许用 shell 命令拼 |
| **可选外部求解器** | `--cfsolve-bin` 现在会 spawn 外部进程 | 默认关；路线图上把它判定为「红线外挂」，要么 Rust 内化，要么从发行配置中删除 | 不许在默认配置启用 |
| **Python 绑定（PyO3）** | 它只是把 Rust 客户端暴露给 Python 调用方 | 保留为可选发布物；它不含任何控制逻辑 | 不许把任何控制逻辑放到 Python 侧 |
| **构建期工具链** | V8/BoringSSL 需要 C++、cmake、bindgen、clang | 只在 CI/临时机构建；产物缓存 | 不许在永久机编译（本机规则） |

---

## 4. Trait 草案（以现有结构为基础）

约定：全部用 `async_trait` 风格的 `Send + Sync`；错误类型先复用现有的 `WorkerError` / `String`，不新造大而全的错误体系。下面的签名是**草案**，落地时允许按调用方需要微调，但方法粒度尽量保持。

```rust
// ── 1. BrowserBackend：对应 browser.rs + worker/engine.rs ─────────────────
pub trait BrowserBackend: Send + Sync {
    fn kind(&self) -> Backend;                      // session::Backend
    async fn launch(&self, cfg: &browser::Config) -> Result<BrowserHandle, WorkerError>;
    async fn shutdown(&self, h: &BrowserHandle) -> Result<(), WorkerError>;
    fn stats(&self) -> BrowserStats;
}

// ── 2. PageController：对应 worker/page.rs 的 Page ────────────────────────
pub trait PageController: Send + Sync {
    async fn goto(&self, url: &str, timeout: Duration) -> Result<NavResponse, WorkerError>;
    async fn url(&self) -> Result<String, WorkerError>;
    async fn title(&self) -> Result<String, WorkerError>;
    async fn back(&self) -> Result<(), WorkerError>;
    async fn reload(&self) -> Result<(), WorkerError>;
    async fn evaluate(&self, js: &str) -> Result<serde_json::Value, String>;
    async fn close(&self) -> Result<(), WorkerError>;
}

// ── 3. ElementLocator：新；落在 control/locator.rs ────────────────────────
pub enum Selector {
    Css(String),
    XPath(String),
    AriaRef(String),
    Role { role: String, name: Option<String> },
    Text { text: String, exact: bool },
}

pub struct ElementHandle {
    pub selector: Selector,     // 回放用
    pub ref_id: Option<String>, // aria refs() 的编号
    pub box_: Option<Rect>,     // 点击/滚轮目标
}

pub trait ElementLocator: Send + Sync {
    async fn locate(&self, page: &dyn PageController, sel: &Selector) -> Result<ElementHandle, WorkerError>;
    async fn locate_all(&self, page: &dyn PageController, sel: &Selector) -> Result<Vec<ElementHandle>, WorkerError>;
    async fn wait_for(&self, page: &dyn PageController, sel: &Selector, timeout: Duration)
        -> Result<ElementHandle, WorkerError>;
}

// ── 4. ActionExecutor：把 human_click / human_type / human_scroll 提升为契约 ─
pub enum Action {
    Click { target: Selector },
    DblClick { target: Selector },
    Hover { target: Selector },
    Type { target: Selector, text: String },
    PressKey { key: String },
    Scroll { target: Option<Selector>, delta_px: i64 },
    WaitFor { target: Selector, timeout: Duration },
}

pub trait ActionExecutor: Send + Sync {
    async fn perform(&self, page: &dyn PageController, action: &Action) -> Result<ActionResult, WorkerError>;
    fn seed(&self) -> u64;                       // humanize 的确定性种子
}

// ── 5. StateObserver：产出 PageState，供定位/验证复用 ─────────────────────
pub struct PageState {
    pub id: String,                               // 本次快照的稳定 id
    pub url: String,
    pub title: String,
    pub ready_state: String,
    pub aria: String,                             // aria_snapshot()
    pub refs: serde_json::Value,                  // refs()
    pub dom_hash: String,                         // 归一化 DOM 的 sha256
    pub visible_text_len: usize,
}

pub trait StateObserver: Send + Sync {
    async fn observe(&self, page: &dyn PageController) -> Result<PageState, WorkerError>;
    async fn diff(&self, before: &PageState, after: &PageState) -> StateDiff;
}

// ── 6. ActionVerifier：动作是否真的生效 ───────────────────────────────────
pub struct StateDiff {
    pub url_changed: bool,
    pub dom_changed: bool,
    pub text_changed: bool,
    pub added_nodes: usize,
    pub removed_nodes: usize,
}

pub enum Expectation {
    UrlContains(String),
    DomChanged,
    TextAppears(String),
    ElementPresent(Selector),
    ElementGone(Selector),
    NetworkRequest { url_contains: String },
}

pub trait ActionVerifier: Send + Sync {
    async fn verify(&self, page: &dyn PageController, before: &PageState,
                    exp: &Expectation, timeout: Duration) -> Result<bool, WorkerError>;
}

// ── 7. SessionStore：对应 session.rs 的 SessionManager ────────────────────
pub trait SessionStore: Send + Sync {
    async fn acquire(&self, policy: Policy) -> Result<Arc<Session>, String>;
    async fn burn(&self, session: &Arc<Session>, class: BlockClass) -> u64;
    async fn note_success(&self, session: &Session);
    async fn report(&self) -> serde_json::Value;
}

// ── 8. TaskScheduler：新；有界队列 + 并发受 slot_limit 约束 ────────────────
pub struct TaskId(pub String);

pub enum Task {
    Render { url: String, policy: Policy },
    Action { session_id: String, action: Action, verify: Option<Expectation> },
    Workflow { spec: serde_json::Value },
}

pub struct TaskHandle {
    pub id: TaskId,
    pub submitted_at: Instant,
}

pub trait TaskScheduler: Send + Sync {
    async fn submit(&self, task: Task, priority: u8) -> Result<TaskHandle, &'static str>;
    async fn cancel(&self, id: &TaskId) -> bool;
    fn status(&self, id: &TaskId) -> Option<TaskStatus>;
}
```

落地原则：**trait 只是边界，不是新层**。第一版让现有 `Browser`、`Page`、`SessionManager`、`Service` 直接实现它们，不写第二套实现；`Kind::Chromium` 与 `l2_cfsolve` 不进 trait 实现。

---

## 5. 迁移顺序与风险

### 5.1 顺序（每步可独立成 PR，均可独立验证）

| 阶段 | 内容 | 产出 | 风险 |
| --- | --- | --- | --- |
| **M0（本文）** | 只加 `docs/PURE_RUST_ARCHITECTURE.md`；把红线写进 CI 建议 | 文档 + PR | 无 |
| **M1 控制面骨架** | 在 `rust/src/control/` 落 `PageState`、`ElementLocator`、`ActionExecutor`、`ActionVerifier`、`EventDispatcher`；对现有 `Page` 加薄包装，**不动** `service.rs` 的既有路由 | 新模块 + 单元测试（用 `worker`/mock CDP 测试） | 别让 `evaluate` 的任意 JS 字符串成为对外 API；统一走 `Selector` |
| **M2 HTTP 控制面** | 新路由 `POST /pages/{id}/actions`、`GET /pages/{id}/state`、`POST /sessions`；`MCP` 加 tool 与 HTTP 同源 | `service.rs` + `mcp.rs` 增量 | 兼容旧的 `/render` 契约（四个必含字段）不能动；`policy` 必须一致 |
| **M3 调度与恢复** | `TaskScheduler` + `WorkerPool`；把 `resilience.rs` 的策略统一进 `RecoveryEngine` | `scheduler/`、`recovery/` | 并发上限复用 `slot_limit`（按 cgroup 内存），别新开一套上限；别破坏单二进制单引擎 |
| **M4 Workflow / Agent** | `workflow/` 步骤 DSL + 断点续跑；`agent/` 观察-决策循环 | 新 crate/模块 + 文档 | 模型调用必须是 Rust HTTP；**不得**拉 Python/Node |
| **M5 工具链 Rust 化** | 把 `obscura-kernel/*.py` 补丁脚本改写成 `fastink-engine kernel-patch`；把 `cfsolve` 路径要么内化要么从发行配置移除 | 新子命令 + 删除脚本 | 补丁必须幂等（已有 `test_kernel_patch_idempotency.py` 作对照） |
| **M6 观测与基准** | `tracing` 日志、Prometheus metrics、`fastink-engine bench` | 依赖登记后引入 | 新增依赖要登记（见 §1.2 表格格式） |

### 5.2 先保留不动的东西

- `tools/**`、`bench/**`、`rust/bench_*.py`、`rust/test_*.py`、`clients/bench_cli.py`、`clients/test_mcp.py`：都是**工具/测试/基准**，Playwright 只在这些脚本里做参照，不在运行时。保持现状，等 M5 之后按需迁。
- `rust/obscura-kernel/*.py`：构建期补丁，短期保留（M5 再迁）。
- `clients/python` + `fastink-py`：输出端绑定，保留。
- `browser-shell`：Windows 壳，独立 crate，不参与主引擎。

### 5.3 风险与红线守卫

1. **Python 控制层回潮**：任何在 `rust/src` 里出现的 `Command::new("python*")`（`#[cfg(test)]` 之外）都应被 CI 拦。现有守卫只覆盖 `rust/src/worker/`，建议扩到整个 `rust/src`，并加上 `node`、`npx`、`playwright`。
2. **外部进程外挂**：`--cfsolve-bin`（默认关）与 `browser-shell --chromium` 是现存的「可配置缺口」；建议 M5 处理，并在 `acceptance-matrix.md` 保持记录。
3. **Node.js 执行层**：当前仓库无 Node 代码（无 `.js` 运行时代码，只有 4 个探针 JS 文件）；`.github` 里也只有 `setup-python`，无 `setup-node`。新增 workflow 时不要引入 Node 步骤作为功能实现。
4. **语言占比（lang-gate）**：新增 Python/JS 核心代码会把 Rust 占比拉低（当前门槛 90%）；所以 M1–M4 必须写 Rust。
5. **同机编译**：V8/BoringSSL 构建重；按班组规则只在临时机加 `-j2/-j4` 并用 `flock` 串行，永久机不编译。
6. **测试真实性**：新增 trait 的测试用现有 `service.rs` 里的 `MockEngine` / mock CDP 模式，不要求起真浏览器；真浏览器验证放临时机 + 脱敏数据。

### 5.4 「新增依赖登记」模板（PR 必填）

| crate | 版本 | 用途 | 许可证 | 原生 Rust | 外部运行时 | 替代方案 |
| --- | --- | --- | --- | --- | --- | --- |
