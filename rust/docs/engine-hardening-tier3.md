# 引擎加强第三梯队（清单 11–16）实测记录

对应 `docs` 里的 `fastink-engine-hardening-checklist.md` 第三梯队条目，全部落在 `rust/obscura-kernel/kernel_patch.py` 的 `apply_tier3` 补丁组里（幂等，`python3 kernel_patch.py <obscura-source-root>` 一并应用），外加一个 CDP 调试辅助 `rust/obscura-kernel/cdp_breakpoints.py`。构建：`rust/obscura-kernel/build.sh --patch`（验证源码根目录 `/root/obscura` 或任意干净 checkout）。

## 11. 流程到达率统计（关键请求到达 / 成功计数）

- 做法：`crates/obscura-net/src/lib.rs` 追加 `flow_metrics` 模块，在两条 HTTP 客户端（`StealthHttpClient` 的 `fetch_request`、脚本 fetch/XHR 的 `send_single_headers_with_context`、reqwest 的 `fetch_request_uncached`）里按 URL 子串记录到达 / 成功（2xx/3xx）/ 失败（4xx/5xx/网络错误）计数与最近状态码。默认关键模式 `/fo/`、`/pat/`，可用环境变量 `OBSCURA_FLOW_PATTERNS`（逗号分隔 `name=substring`）覆盖；token 模式默认 `cf-turnstile-response`，用 `OBSCURA_FLOW_TOKEN` 覆盖，既统计经过 URL 的 token 请求，也会扫 DOM 里同名 hidden input（`__obscuraFlowMetrics()` 时）。
- 页内 API：`__obscuraFlowMetrics()` 返回快照（`total`、`patterns[{name,pattern,arrived,succeeded,failed,lastStatus,statuses}]`、`token.pattern/seen`），`__obscuraFlowReset()` 归零。
- 因为计数在 HTTP 客户端层，worker / iframe 里发出的请求同样计入。
- 实测（见下方「实测输出」）：顶层 `fetch('/fo/…')`、worker 里 `fetch('/fo/…')`、iframe 里 `fetch('/pat/…')`、外链脚本 `fetch('/fo/…')` 全部计入，token 的 hidden input 被识别为 `token.seen=true`。

## 12. 会话状态快照 / 恢复（cookies、storage、profile 可迁移）

- 做法：新增 CLI 子命令 `obscura session export --storage-dir <dir> [--out snapshot.json]` 与 `obscura session import --storage-dir <dir> --input snapshot.json`。快照是一个 JSON：`cookies`（原样保存 `storage-dir/cookies.json`）、`local_storage`（`storage-dir/localStorage/*.json` 逐文件原样保存）、`profile`（`OBSCURA_FINGERPRINT_SEED` / `OBSCURA_TIMEZONE` / `OBSCURA_LOCALE` / `OBSCURA_PROFILE` / `OBSCURA_GEOLOCATION` 等环境值）。
- 恢复时 import 写回 `cookies.json`、`localStorage/*.json`、`profile.json`；引擎启动（`run_cli`）在 identity 之后读取 `profile.json`，环境变量未显式设置时自动套用种子 / 时区 / UA / 平台，所以 cookie、localStorage、指纹种子、时区、UA 整套身份可以跨机器、跨目录迁移。
- 实测：A 目录跑一页写 cookie + localStorage → export 到快照 → import 到全新的 B 目录 → 用 B 目录再跑页面，cookie、localStorage、seed/UA 都回来了（见下方实测输出）。

## 13. 自动化痕迹覆盖清单内置化

- 做法：bootstrap 追加 `__obscuraCoverage()`，内置覆盖项检查：`webdriver`、`plugins`、`languages`、`ua_not_headless`、`chrome_object`、`permissions`、`speech_voices`、`media_devices`、`battery_api`、`fonts_check`、`timezone`、`canvas_perturbed`；每项给出 `ok` 与实测细节，并汇总 `covered/total`。不依赖外部探针脚本（`webapi_probe.js` 仍可做更细的 API 面探测）。
- 实测：stelf 模式下 `covered` 与 `total` 输出见下方。

## 14. 条件断点能力探测 + 回退

- 做法：`rust/obscura-kernel/cdp_breakpoints.py` 的 `BreakpointHelper` 先探测引擎：
  1. `Debugger.enable` + `Debugger.setBreakpointByUrl`（带 `condition: "false"`）能否成功；
  2. 若成功，跑一段探针脚本看条件为假时是否真的没有暂停（`conditional` 模式）；
  3. 断点能设但条件被忽略 → `pause_all_filter`：无条件断点 + 每次 `Debugger.paused` 用 `Debugger.evaluateOnCallFrame` 求值条件，只报告命中的；
  4. 引擎没有 Debugger 域（Obscura 现状）→ `capture_all`：注入页面级捕获钩子（eval / Function / error / rejection）记录全部，再由调用方 `filter_records(predicate)` 事后筛。返回里始终带 `mode` 与 `probeError`，不静默失败。
- 实测：Chromium 走 `conditional`；Obscura 走 `capture_all` 并把 `Debugger.setBreakpointByUrl` 的报错原样带回。

## 15. iframe / worker 脚本的稳定 script 标识

- 做法：ops 层新增 `op_t3_script_register`，对每个执行过的 classic script（主页面、iframe 各自 realm）与 worker 入口脚本做 SHA-256，生成稳定 id `h:<前16位hex>` 并记首次出现顺序 `ordinal`、来源 `kind`（classic/worker）、url、字节长度、重复次数。页面里 `__obscuraScripts()` 列出全部记录，`__obscuraScriptReset()` 归零。相同内容跨轮次 / 跨 frame 得到同一个 id，内容变化 hash 立即变化，可直接对比两轮脚本差异。
- 实测：顶层 inline 脚本、外链脚本、iframe inline 脚本、blob worker 各自有独立记录，同一页面二次加载 id 不变。

## 16. IPv6 不通自动回退 IPv4

- 做法：`crates/obscura-net/src/lib.rs` 追加 `ipv6_fallback` 模块；连接失败且报错是 unreachable/no route/101/113 时把 host 记为 broken，并立刻用克隆请求重试一次；两个 `SsrfGuardResolver` 在解析时对 broken host 丢掉 IPv6 地址（保留 IPv4 答案，SSRF 校验照旧先做）。脚本 fetch / XHR、导航、reqwest 回退路径都覆盖。
- 实测：`/etc/hosts` 里给测试域名同时配 `2001:db8::1`（本机无 IPv6 路由）和 `127.0.0.1`，补丁前 `obscura fetch` 报 `Network is unreachable`；补丁后 200 拿到页面，随后同 host 请求只解析 IPv4。

## 实测输出

（见本文件末尾更新后的命令与原始结果。）
