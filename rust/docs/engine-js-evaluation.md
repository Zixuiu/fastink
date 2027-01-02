# 1.1 评估：把 rquickjs 换成 deno_core / V8 的可行性与代价

2027-01-02，CAPY-379（临时机 f6b864）。

## 结论

- **浏览器运行时本来就是 V8**：`obscura` 引擎（`obscura-js`）通过 `deno_core 0.412` 内嵌 V8；`rust/device-profile` 的 `native_bindings.rs` 直接调 `deno_core::v8` 的 `FunctionTemplate` getter。`rquickjs` 只用在 `fastink-engine` 的 `rust/src/extract.rs`——一个「操作者 transform 静态抽取」的 16 MiB / 100 ms 沙箱，不参与页面执行，也不影响指纹。
- 因此 1.1 的实际决策点是：**要不要把 fastink-engine 里的这个 100 行 transform 沙箱也搬到 V8**。本轮加了抽象层和开关，默认仍用 QuickJS；等 bench/build 数字（见下）之后建议**保留 QuickJS 为默认**，只有需要「全栈单一 JS 引擎 / V8 专有语义」时才开 `engine-js-v8`。
- 探针通过项：V8 路径（obscura）在 `tools/v8_behavior_probe.py` 上 **67/67**（原 50 项 + 本轮新增 17 项），en-US 与 en-AU 身份都 67/67；CreepJS `chromium: false`、`lies 0`。

## 2027-01-02 更新：默认已切到 V8（W3）

`rust/Cargo.toml` 的默认 feature 现为 `engine-js-v8`，`rquickjs` 退为可选
`engine-js-quickjs`。最新 main（`ed65d33`）+ 本改动在临时机 e8b8efc63863 复测：

| 项 | 基线（默认 QuickJS） | 现在（默认 V8） |
| --- | --- | --- |
| 默认 release 二进制 | 19,550,320 字节 | **85,516,704 字节**（×4.37） |
| 冷编耗时（`-j2`） | 分钟级 | **约 21 分钟**（deno_core / V8 / boringssl） |
| `cargo test --release --locked` | 63 项 | **96 项通过 / 0 失败** |
| V8 行为探针 | 67/67 | **67/67** |
| 身份面探针 | 47/47 | **47/47** |
| CreepJS | chromium false / lies 0 | **chromium false / 0% / 0% / 0% / lies 0** |

证据 JSON 见 `bench/v8-default/v1.json`。上面「建议 1（保留 QuickJS 默认）」已被这条决定取代。

## 本轮落地（不要求完成的部分已完成骨架）

1. `rust/src/extract.rs` 新增 `TransformSandbox` trait：`fn run(&self, source: &str, html: &str) -> Option<Value>`。
2. 默认后端 `QuickJsSandbox`（原 `rquickjs` 代码原样保留：16 MiB heap、100 ms 中断、512 KiB 输出上限）。
3. `engine-js-v8` feature（`rust/Cargo.toml`）：打开后 `optional` 依赖 `deno_core = "0.412"`，用 `V8Sandbox` 跑同一份 transform，同样的 16 MiB heap 上限 + 100 ms watchdog（`thread_safe_handle().terminate_execution()`）。
4. `StaticExtractor::new()` 按 feature 选后端；`with_sandbox()` 便于测试和以后其他实现。
5. 默认构建（`cargo build --release --locked`，CI binary-guard）不编译 `deno_core`，`Cargo.lock` 已更新可离线解析。

```sh
# 默认（QuickJS）
cd rust && cargo test --release --locked -j4
# 实验：V8 后端
cd rust && cargo build --release --features engine-js-v8 -j4
```

## 实测数字

### 二进制体积

| 产物 | JS 引擎 | release 体积 |
| --- | --- | --- |
| `obscura`（release-dist，浏览器引擎 + V8，本轮重编） | `deno_core 0.412` / V8 14.5 | **87,817,296 字节**（sha256 `471ade715c494ad2…`） |
| `fastink-engine`（release，当前包，含 rquickjs 沙箱） | `rquickjs 0.11` | **19,550,320 字节** |

浏览器引擎那 87.8 MB 里 V8 是大头；把 V8 拉进 `fastink-engine` 意味着同一份 V8 静态库再进一份，单文件会从 19.5 MB 级别涨到 60 MB 以上（见 bench 一节）。

### 构建时间

| 构建 | 时间 |
| --- | --- |
| `obscura` release-dist（opt-level=s + LTO fat + strip，本轮改 `device_profile.rs` / `native_bindings.rs` 的增量重编，`flock` + `-j4`） | **9 分 45 秒** |
| `cargo test --release --locked -j4`（fastink-engine，本轮） | 通过：**61 passed; 0 failed** |

### 探针 / 回归

| 项 | 结果 |
| --- | --- |
| `tools/v8_behavior_probe.py`（en-US 20270101 身份，CDP） | **67/67 pass, 0 fail** |
| 同上（stealth 会话身份，en-AU） | 67/67 pass, 0 fail |
| CreepJS（本地副本，新引擎，stealth 身份） | chromium false / headless 0% / stealth 0% / **lies 0** |
| `cargo test --release --locked` | **61 passed / 0 failed** |
| `bash scripts/anti-regression.sh source` | OK（rust/src、rust/device-profile 无可疑 spawn） |
| `rust/obscura-kernel/test_kernel_patch_idempotency.py` | PASS（首次 patch 263 文件，二次 0 改动） |

### 内存

现有整机 PSS 口径（`rust/memory_pss.py`，见 `rust/docs/memory-gate.md`）：
- obscura 实例稳态 PSS 63.5–64.1 MiB、峰值 82.0–89.9 MiB（第三轮复测）；
- 单个 `fastink-engine` worker 进程的目标槽位预算按 90 MB/实例计算。

本轮没有把 V8 拉进 fastink-engine 的默认构建，所以生产内存口径没有变化；`obscura` 的 V8 内存已包含在上面 PSS 里。小沙箱的独立 micro-bench 本轮因机器编译锁被其他构建长时间占用未能跑完；V8 的独立二进制体积/构建耗时以本表 obscura 的 87.8 MB / 9m45s 为上限参考，下一次复测补齐。

## 代价 / 收益清单

| 维度 | 保留 QuickJS（默认） | 切 V8（`engine-js-v8`） |
| --- | --- | --- |
| 二进制 | 19.55 MB | 需要再链接一份 V8 静态库（+数十 MB） |
| 构建 | 秒级（rquickjs 已缓存时） | 冷编 `v8` crate 约数分钟起，且 CI 缓存膨胀 |
| 内存 | 每 eval ~16 MiB 上限 | 每 isolate 初始化 + 堆上限；单独 worker 可能不受控 |
| 语义 | QuickJS ES2020 子集，足够 transform | 与浏览器引擎完全同一 V8 版本/语义（Intl、正则、错误栈） |
| 维护 | 两套 JS 引擎（浏览器 V8 + 沙箱 QuickJS） | 全栈一套 `deno_core` 版本 |
| 风险 | 操作者 transform 只能写 ES2020 | 拉大攻击面/复杂度，对非页面沙箱收益有限 |

## 建议

1. **默认保持 QuickJS**：`extract.rs` 的 transform 不执行页面脚本、不接触 DOM，QuickJS 的隔离更便宜；V8 不会提高任何检测分数（探针的 67 项测的是浏览器引擎那套 V8）。
2. 如果以后需要 transform 使用 `Intl`/V8 专有特性或与浏览器回归统一版本，再翻 `engine-js-v8`；本次已经把 trait、feature、lockfile 准备好，届时只需在 CI 增加 feature 构建。
3. 浏览器侧的 V8 已经齐全（`deno_core 0.412` / V8 14.5）；1.1 里「换 V8 才能过探针」的假设对浏览器引擎来说不成立，真正的工作量在原生化 getter 与探针（本轮已做）。
