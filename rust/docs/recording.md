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

录制分别获取标准 HTTP 响应和 Chromium 渲染结果，选取正文区域，忽略 `script`、`style`、`template`、`noscript`，折叠 HTML 空白后计算 SHA-256。报告包含 HTTP 状态码、浏览器状态码、两侧正文摘要、HTTP 原始字节摘要和差异字段。正文缺失或变化时退出码为 1，访问被拒绝时终止录制。录制报告仅含名称、状态和摘要。

审查静态页面的录制结果后，可给目标添加 `"approved": {"sha256": "...", "output": {"snapshot": "...", "refs": {}}}`。SHA-256 使用 `http_body_sha256`，输出使用已人工核对的 Chromium 快照及引用。变更后重新运行录制，核对正文、字节摘要和完整输出。

需要 L1.5 时，在目标配置中添加可选的 `transform` 字段，值为 JavaScript 函数表达式，例如 `html => html.includes('Release notes') ? {snapshot: '- heading "Release notes"', refs: {}} : null`。函数接受 UTF-8 HTML 字符串，产出非空快照和引用对象。运行时没有浏览器或网络 API，每次执行使用独立的 QuickJS 上下文，内存限制为 16 MiB，脚本时限约 100 ms。执行失败或返回无效结果时进入 L3。
