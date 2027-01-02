# kernel_patch 幂等性修复（CAPY-345 收尾发现）

`rust/obscura-kernel/kernel_patch.py` 设计上可以重复运行，但 2027-01-02 在已打过补丁的树上重跑
`build.sh --patch` 时连续 FAIL。三处根因都出在「已打过」判定上，已修复并补了自测脚本。

## 三处根因与修法

### 1. `firefox_identity` 的标记被后置补丁改写

- 现象：`FAIL anchor firefox_identity in bootstrap.js: found 0 times`。
- 根因：`FIREFOX_IDENTITY_PATCHES` 写入的 `_obscuraUaHints` 块，会被后面的
  `apply_device_profile_js` 改写成 `__obscura_ua_data` 块；重跑时旧标记已不存在，原锚点也不存在。
- 修法：该步骤的标记改为 `("_obscuraUaHints", "__obscura_ua_data")` —— 两者任一在文件里都说明
  这一步已经跑过。`apply()` 的语义是「标记命中即整文件跳过」，所以重跑直接 no-op。

### 2. `T3_WREQ_MARKERS` / `T3_CLIENT_MARKERS` 写的是补丁名

- 现象：`FAIL anchor tier3 flow response in wreq_client.rs: found 0 times`（修好第 1 条后暴露），
  之后还有 `FAIL anchor tier3 client … in client.rs`。
- 根因：标记元组里写的是补丁**名字**（`"tier3 flow request"` / `"tier3 client send ipv4"`），
  不是文件里会出现的真实文本，守卫永远不成立。
- 修法：换成补丁真正写入的代码文本（已核对：干净上游里不存在、打完补丁后存在）：
  - `T3_WREQ_MARKERS = ("crate::flow_metrics::record_response(url.as_str(), status.as_u16());",)`
  - `T3_CLIENT_MARKERS = ("crate::flow_metrics::record_response(current_url.as_str(), status.as_u16());", "crate::ipv6_fallback::prefer_ipv4")`

### 3. device profile locale 的 `_patch_once` 标记被后续子步骤扩展

- 现象：`FAIL anchor device profile default locale in runtime.rs: found 0 times`。
- 根因：`_patch_once` 默认拿**替换后的整段文本**当「已打过」标记；但紧接着的
  `device profile timezone` 又把这段 locale 代码改写成带 `TZ` 的版本，旧的整段文本不再出现。
- 修法：
  - `_patch_once(path, name, anchor, replacement, marker=None)` 增加显式 `marker` 参数，
    默认仍为 `replacement`；
  - locale 步用稳定的 `deno_core::v8::icu::set_default_locale(&locale);` 作 marker，
    timezone 步用 `std::env::set_var("TZ", &timezone);` 作 marker；
  - `apply_device_profile` 开头新增 `device_profile_applied()` 快速判断（ops 里的
    `op_install_device_profile`、runtime 的 TZ 写入、bootstrap 的 `__obscura_ua_data`、
    context 的 `device_profile::identity()` 以及 `device_profile.rs` 文件），全部命中就整步 no-op。

## 每个 apply_* 开头的已打过检测

`main()` 里的每个 `apply_*` 入口都会先判断已打过并直接返回 0（重复运行不再写文件）：

- `apply()` 覆盖的 `SOURCE_PATCHES` / `apply_identity` / `apply_webgl2` / `apply_engine_side` /
  `apply_cf_typerror`：标记命中即 `already patched`；
- `apply_net`：`NET_PATCHES[*]["marker"]`；`apply_fetch_headers`：`FETCH_HEADER_MARKERS`；
- `apply_cdp_attribution`：`_obscuraSetFetchMeta`；`apply_tier3`：各文件 markers（已修正）；
- `apply_device_profile`：`device_profile_applied()`，内部每个 `_patch_once` 也各自认标记；
- `apply_forged_noise`：`_obscuraNoiseAlphaRect`；`apply_v8_behavior`：各段独立标记；
- `apply_js_engine` / `apply_js_engine_net` / `apply_residual` / `apply_webgl_identity`：逐补丁/逐段
  检查替换文本或 markers。

第二次运行的输出只会有 `already patched: …` 与最后一行 `done`。

## 自测（不需要编译）

脚本：`rust/obscura-kernel/test_kernel_patch_idempotency.py`

```sh
python3 rust/obscura-kernel/test_kernel_patch_idempotency.py            # 临时目录 clone 上游固定提交
python3 rust/obscura-kernel/test_kernel_patch_idempotency.py --src /path/to/obscura
```

流程：把上游 Obscura 源码复制到临时目录 → 第一次跑 `kernel_patch.py` 必须退出 0 → 记录全树
sha256 → 第二次跑必须退出 0、全树 sha256 完全一致、且输出没有新的 `patched`/`installed`/`FAIL`
行。固定在永久机也能跑（纯 Python，不调用 `build.sh`，不编译）。

2027-01-02 在永久机 77bafd8cc1db 上实测（上游 `5bafa46a8b52a0f55f7bc8b6fc79463decd2dfdd`）：

```
PASS first run (patched files: 240)
PASS second run is a no-op (703 files unchanged)
PASS kernel_patch idempotency
```

同时核对了上述 T3 新标记：在干净上游文件中均不存在，在打完补丁的树中存在。
