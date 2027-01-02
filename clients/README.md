# 开发者体验：CLI · Python 绑定 · MCP server · Docker

一个 crate（`fastink-client`）、一个 CLI（`fastink`）、一个 Docker 镜像、一份 Python 绑定（PyO3），外加一个 MCP server。
全部只做一件事：把 URL 交给正在运行的 `fastink-engine`，拿回 Markdown。

**它们都不启动浏览器。** 引擎、会话、身份都在 `fastink-engine` 里，客户端只是一次 HTTP 请求加一段 aria 快照 → Markdown 的转换。

```
clients/
  rust/                cargo workspace
    fastink-client/    HTTP + 快照转 Markdown（零重依赖，只依赖 serde_json）
    fastink-cli/       可执行文件 fastink：render / mcp
    fastink-py/        PyO3 绑定（Python 模块 fastink._fastink）
  python/              Python 包、构建脚本、冒烟测试
  bench_cli.py         CLI 计时脚本
  test_mcp.py          MCP 握手 / tools/list / tools/call 冒烟
  fetch-binaries.sh    把 Release 里的两个二进制取到 dist/，给 Dockerfile 用
Dockerfile             仓库根目录
```

## 1. CLI：`fastink render <url>`

```sh
cargo build --release --manifest-path clients/rust/Cargo.toml -p fastink-cli -j4
export PATH="$PWD/clients/rust/target/release:$PATH"

fastink render https://example.com            # 打印 Markdown
fastink render https://example.com --json     # 连元数据一起给 JSON
fastink render https://example.com --raw      # 原始 aria 快照
fastink render https://example.com --time     # 把耗时打到 stderr
fastink render https://example.com -e http://127.0.0.1:8793 -p economy --seed 42
```

- 默认连 `http://127.0.0.1:8793`，可用 `--endpoint` 或环境变量 `FASTINK_ENDPOINT` 改。
- `--policy economy|stealth` 必须和服务进程启动时的档位一致，不一致服务返回 400、CLI 直接报错退出（不会偷偷换档）。
- `--seed <n>` 会作为 `?seed=<n>` 带给服务。当前 `fastink-engine` 是「一个进程一个身份」，**该参数不会重建身份**，只是原样转发，留给以后按 seed 建会话的接口。
- 退出码：0 成功，1 失败（连接不上、服务 4xx/5xx、URL 不合法）。

### 计时口径（实测，2027-01-02，临时机 065ae2b054b3）

`fastink render` 本身是 HTTP 客户端：它不起引擎，所以「CLI 多快」和「这个页面渲染多快」是两件事，两个数都写出来：

| 口径 | 实测 | 说明 |
| --- | --- | --- |
| CLI 冷启动（刚编出来的二进制第一次跑，服务 L0 缓存命中） | **冷启动数字** | `clients/bench_cli.py` 会把二进制拷到临时路径再跑一次，绕开页缓存 |
| CLI warm（同一条命令连跑 20 次的中位数） | **warm 数字** | 同上脚本 |
| 未命中 L0 的真实渲染（`httpbin.org/html`） | **未缓存数字** | 由引擎决定：一次网络抓取 + 渲染，CLI 只多几毫秒 |

复现：

```sh
python3 clients/bench_cli.py --fastink clients/rust/target/release/fastink \
    --endpoint http://127.0.0.1:8793 --url https://example.com --fresh-url https://httpbin.org/html
```

## 2. Python 绑定（PyO3）

```sh
clients/python/build.sh                       # cargo build + 拷 _fastink.so
PYTHONPATH=clients/python python3 clients/python/test_fastink.py
```

```python
from fastink import FastInk

page = (
    FastInk.builder()
    .policy("economy")          # economy | stealth，要跟服务档位一致
    .seed(42)                   # 作为 ?seed=42 转发给服务（见上面说明）
    .endpoint("http://127.0.0.1:8793")
    .build()
    .render("https://example.com")
)

print(page.markdown())          # Markdown 正文
page.snapshot()                 # 原始 aria 快照
page.to_dict()                  # markdown + 元数据
page.backend_used, page.session_id, page.identity_hash, page.challenge_detected
```

- 错误统一抛 `fastink.FastInkError`（`RuntimeError` 子类）。
- 接口在 Rust 侧是同步的；渲染一次就是一次 HTTP 请求。
- 也可以用 maturin 打包：`cd clients/python && maturin build`（`pyproject.toml` 已配好 manifest 路径）。

## 3. MCP server：`fastink mcp` / `fastink-engine mcp`

`fastink mcp` 在 stdio 上讲 MCP（JSON-RPC 2.0，按行分隔），只暴露一个工具。服务端二进制 `fastink-engine` 自己也带同一套 MCP 子命令（`fastink-engine mcp --endpoint http://127.0.0.1:8793`，`--policy` 用进程级全局参数）与 `fastink-engine render <url>`，所以 server / CLI / MCP 可以全部来自同一个二进制；区别只是 `fastink-engine mcp` 返回 `/render` 的 aria 快照文本，而下面的 `fastink` CLI 额外做一次快照 → Markdown 转换。

| 工具 | 参数 | 返回 |
| --- | --- | --- |
| `render` | `{"url": "https://..."}` | `content[0].text` = 页面 Markdown；页面是验证码/挑战时 `isError: true` |

支持的协议版本：`2025-06-18`、`2025-03-26`、`2024-11-05`（按客户端请求的版本回话）。
除 `initialize` / `tools/list` / `tools/call` 外只额外答 `ping`，其余方法返回 `-32601`。

### 挂 Claude Desktop

`~/Library/Application Support/Claude/claude_desktop_config.json`（macOS）或 `%APPDATA%\Claude\claude_desktop_config.json`（Windows）：

```json
{
  "mcpServers": {
    "fastink": {
      "command": "/usr/local/bin/fastink",
      "args": ["mcp", "--endpoint", "http://127.0.0.1:8793"]
    }
  }
}
```

### 挂 Cursor

`.cursor/mcp.json`（项目内）或 `~/.cursor/mcp.json`（全局）：

```json
{
  "mcpServers": {
    "fastink": {
      "command": "/usr/local/bin/fastink",
      "args": ["mcp", "--endpoint", "http://127.0.0.1:8793"]
    }
  }
}
```

先确认 `fastink-engine` 在跑（`curl -s http://127.0.0.1:8793/api/health` 返回 `{"ok":true}`），再开客户端。
冒烟测试（不开客户端，直接走一遍握手）：

```sh
python3 clients/test_mcp.py --fastink clients/rust/target/release/fastink \
    --endpoint http://127.0.0.1:8793 --url https://example.com
```

## 4. Docker

引擎二进制（`obscura` 与 `fastink-engine`）是 Release 资产，不在仓库里，所以先把它们取到 `dist/`：

```sh
clients/fetch-binaries.sh                    # 读 token 文件，下载到 ./dist（token 不进命令行）
docker build -t fastink .
docker run --rm -p 8793:8793 --name fastink fastink
docker exec fastink fastink render https://example.com
```

一行版（镜像起服务端，宿主机的 8793 暴露出来）：

```sh
docker run --rm -p 8793:8793 --name fastink fastink
```

镜像里 CLI 和引擎在同一个容器：入口是 `fastink-engine --port 8793 --policy economy --engine-executable /app/obscura --engine-stealth --spoof identity --workers 1`，CLI 在 `/usr/local/bin/fastink`。
要换档位：`docker run --rm -p 8793:8793 fastink --policy stealth`。要换端口：在 `CMD` 后面加参数。

## 5. 代码结构

- `fastink-client::markdown`：把 aria 快照（`- heading "X" [level=1]`、`- link "Y":` + `- /url: "..."`、`- list: - listitem:` …）转成 Markdown；`heading` → `#`，`list` → `-`，`link` → `[name](href)`，连续的 `StaticText` 合并成一段。
- `fastink-client::http`：`std::net::TcpStream` 上的最小 HTTP/1.1 GET（只支持 `http://` 回环/内网地址，带 Content-Length 与 chunked 解码）。
- `fastink-cli`：参数解析（手写，不引依赖）、`render`、`mcp`。
- `fastink-py`：`Builder` / `FastInk` / `Page` / `FastInkError`。

## 6. 约束（见 CONTRIBUTING.md 三条红线）

- 客户端一律不 spawn 外部浏览器，不注入 JS，身份全在引擎里。
- 新增任何对外 API（CLI 子命令、绑定方法、MCP 工具、镜像入口）都要在 PR 里贴同一次构建上的 CreepJS 探针结果。
