# 回放和正文录制

## 内置样本

在 `rust/` 中运行 `cargo run --locked --release -- record`。该命令逐个对比 Rust 和原 Python 渲染路径。普通样本比较状态码、快照和引用。拒绝访问、挑战页和限流样本校验 422。差异报告包含字段名称和输出摘要，出现差异时退出码为 1。

更新内置静态样本时，在仓库根目录用 `python3 mvp.py --capture` 重新生成 Chromium 基线。Camoufox 基线使用 `python3 mvp.py --engine camoufox --camoufox-executable /path/to/camoufox --capture`。同时更新 `rust/fixtures.json`，重新构建后验证两种引擎。

## 授权页面

准备只包含已授权、无需登录的页面的 JSON 配置。以下示例注册名为 `release-notes` 的目标。正文选择器默认为 `main`。

```json
{
  "release-notes": {
    "url": "https://docs.example.org/releases",
    "main_selector": "main"
  }
}
```

```sh
./target/release/camoufox-replay --targets /path/to/targets.json record --target release-notes
./target/release/camoufox-replay --targets /path/to/targets.json
```

服务接收 `GET /render/release-notes`。调用者通过配置名选择页面，URL 和转换函数由服务配置指定。HTTP 和浏览器均停在重定向响应，浏览器的资源访问限于同源。页面应可通过标准 GET 获取。

录制分别获取标准 HTTP 响应和 Chromium 渲染结果，选取正文区域，忽略 `script`、`style`、`template`、`noscript`，折叠 HTML 空白后计算 SHA-256。使用 Obscura 时，报告里 Obscura 一侧的对照字段校验与 Chromium 的响应状态、快照、引用和正文摘要是否一致（具体键名以 `rust/test_integration.py` 里的断言为准）。配置转换函数时，录制还会比较转换结果与浏览器的完整快照和引用。报告包含状态码、摘要和差异字段。正文缺失、正文变化、Obscura 或转换结果不一致时退出码为 1，访问被拒绝时终止录制。

审查静态页面的录制结果后，可给目标添加 `"approved": {"sha256": "...", "output": {"snapshot": "...", "refs": {}}}`。SHA-256 使用 `http_body_sha256`，输出使用已人工核对的 Chromium 快照及引用。变更后重新运行录制，核对正文、字节摘要和完整输出。

需要 JS 转换 时，在目标配置中添加 `transform`，值为接受 UTF-8 HTML、返回 `{snapshot, refs}` 或 `null` 的 JavaScript 函数表达式。先运行 `record --target`，核对 `transform.matched` 为 `true` 且 HTTP 与浏览器的正文摘要相同，再把 `browser_main_sha256` 存为 `approved.main_sha256`。当 HTTP 字节摘要变化时，服务只有在正文摘要及转换产出的完整快照和引用均通过审核值校验后才采用 JS 转换，否则交给当前会话的渲染器。既有仅含 `sha256` 的 `approved` 配置仍可用于 HTTP 直取。

JS 转换 使用 rquickjs（QuickJS 绑定），不是 veri。每次转换使用独立的 QuickJS 上下文，内存限制为 16 MiB，脚本时限约 100 ms。转换函数只接收响应正文数据。

## cfsolve 挑战求解

配置 `--cfsolve-bin` 与 `--cfsolve-profiles` 后，授权目标命中 Cloudflare 挑战页时先调用 cfsolve 换取 `cf_clearance` 并重试一次 HTTP 直取；`cf_clearance` 按 host 与出口 IP 缓存，Turnstile token 不缓存。profile 录制、轮换与重录步骤见 [profile-recording.md](profile-recording.md)。未配置时行为不变，挑战页仍返回 422。
