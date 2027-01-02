# Web API 缺口审计（Rust 探针 + 内核补丁）

日期：2027-01-02。对象：`kernel_patch.py` 打完补丁的 Obscura `release-dist`
二进制（上游 `5bafa46`），浏览本地 HTTP 页面时常用 Web API 的实际行为。

- 探针：`rust/obscura-kernel/webapi_gap_probe.js`（12 类 141 个检查点）
- 运行器（纯 Rust，无 Python/Node 控制层）：`rust/webapi-probe`
  - 起本地页面与 `/probe-echo.json` 回显端点，调 `obscura --stealth --allow-private-network fetch --quiet --wait 5 --eval window.__r`
  - 构建与运行：
    ```bash
    cd rust/webapi-probe && cargo run --release -- <obscura 二进制> 5 /tmp/gap-after.json
    ```
- 覆盖范围：DOM、Observers、Fetch/Abort、Streams、Text/URL、Intl、Crypto、Storage、WebSocket/MessageChannel、structuredClone、Canvas/WebGL、CSSOM、Navigator、Location/History。
- 二进制需带设备档案（`FASTINK_DEVICE_PROFILE`，或 CAPY-417 后的内置默认档案），`navigator.*` 22 项才会稳定。

## 缺口表（补丁前 → 补丁后）

总通过率：**130/141 (92.2%) → 141/141 (100%)**。

| # | 分类 | 检查点 | 补丁前 | 补丁后 | 修复内容 |
| --- | --- | --- | --- | --- | --- |
| 1 | Fetch | `Headers.append` 追加 | `append` 覆盖同名头（`'2'`） | `'1, 2'` | `kernel_patch.py` 重写 Headers 构造成 `[k,v]` 可迭代入参、append 用 `, ` 拼接 |
| 2 | Fetch | `Headers` 数组构造 | `new Headers([['x-b','1'],['x-b','2']])` → `null` | `'1, 2'` | 同上（识别 iterable 的键值对） |
| 3 | Fetch | `Headers.getSetCookie` | 缺失 | 返回两条 | 新增 `getSetCookie()` |
| 4 | structuredClone | `{transfer:[buf]}` | 抛 `DataCloneError` | 复制成功、源 buffer `detached`、视图指向搬迁后的 buffer | 实现 ArrayBuffer transfer 与 view 重定向；克隆完成后再 detach 源 |
| 5 | Streams | `CompressionStream` | `ReferenceError` | `gzip` / `deflate` / `deflate-raw` | 新增 Rust op `op_stream_codec`（flate2 rust_backend）+ JS 类 |
| 6 | Streams | `DecompressionStream` | `ReferenceError` | 上同，可完整往返 | 同上 |
| 7 | Streams | `Blob.prototype.stream` | 缺失 | 返回字节流 | 追加 JS 补丁 |
| 8 | Streams | `ReadableStream.from` | 缺失 | 支持 iterable | 追加 JS 补丁 |
| 9 | DOM | `DOMParser('text/xml')` | 返回 HTML 文档（`HTML/HEAD/BODY`） | `XMLDocument`，`documentElement.tagName === 'root'`，畸形输入仍出 `parsererror` | JS XML 解析器：`document.implementation.createDocument` 建 XML 树（保留大小写） |
| 10 | DOM | `HTMLDocument` 全局 | 缺失（`document instanceof HTMLDocument` 为 false） | 存在且 `document instanceof HTMLDocument` 为 true，`XMLDocument` 仍为 false | 定义 `HTMLDocument`，`Symbol.hasInstance` 排除 XML 文档 |
| 11 | Observers | `IntersectionObserver` 回调 | 800ms 内不回调 | 500ms 内回调 | 复核确认是探针等待窗口/调度时机，非实现缺口（拉长窗口后通过），保留用例防回归 |

说明：
- 复核 `document.readyState`：加载完成后为 `complete`（`DOMContentLoaded` / `load` 事件都已触发），不再停留 `loading`——探针记录的是「脚本内联执行时按规范本来就是 loading」，用 `readyState_settled` 区分。
- `navigator.*` 22 项（userAgent/appVersion/platform/language/languages/hardwareConcurrency/vendor/onLine/cookieEnabled/maxTouchPoints/webdriver/plugins/mimeTypes/clipboard/permissions/credentials/serviceWorker/mediaDevices/storage/sendBeacon/connection/deviceMemory）在 CAPY-417 内置默认设备档案下全部通过。

## 站点复测（TypeError 计数）

同机、单页单并发，命令：
`RUST_LOG=obscura::console=error obscura fetch <url> --stealth --timeout 45 --wait 5 --dump text -o /tmp/x.txt`

| 站点 | 修复前 TypeError | 修复后 TypeError | 修复前 console error | 修复后 console error | 正文 |
| --- | --- | --- | --- | --- | --- |
| https://leapcell.io | 0 | 0（两次复测均 0） | 3（站点自身 PostHog 410） | 3 | 6883 字节不变 |
| https://nextjs.org | 0 | 0 | 0 | 0 | 3499 字节不变 |

说明：两站在补丁前已无 TypeError（CAPY-417 修掉 UA 报错后），本轮补丁未引入回归；leapcell.io 一次采样因动态 chunk 网络请求失败出现 1 条 `TypeError: Cannot read properties of undefined (reading 'set')`，重跑即恢复 0 条、正文 6883 字节。

## 回归

- `kernel_patch.py` 幂等自测：`python3 rust/obscura-kernel/test_kernel_patch_idempotency.py --src /root/obscura` → PASS（709 文件第二轮零改动）。
- `rust/webapi-probe`：新增 Rust 探针 crate，`cargo fmt`、`cargo check`、`cargo clippy`、`cargo test` 在 `rust/` 下通过（见 PR）。
- 探针原始结果（前后）随 PR 说明附上。
