# Linux Rust 本地分层抓取

服务绑定到 `127.0.0.1`，保留原型的 `GET /render/{fixture}`、`GET /stats` 和 `{"snapshot": "...", "refs": {...}}`。服务只接受内置样本名。生产请求契约和真实流量需要接入正式仓库后验收。

## 运行

在仓库或解包后的 `rust` 目录运行。需要稳定版 Rust、Python 3.11+ 及父目录 `requirements.txt` 中的依赖。Chromium 模式使用 Playwright 安装的浏览器。Camoufox 模式使用已安装的浏览器可执行文件。

```sh
python3 -m pip install -r ../requirements.txt
python3 -m playwright install chromium
cargo build --locked --release
./target/release/camoufox-replay --port 8792
```

启用 Camoufox 回退。

```sh
./target/release/camoufox-replay --port 8792 \
  --engine camoufox --camoufox-executable /path/to/camoufox
```

也可以使用压缩包内的 Linux x86_64 可执行文件 `./camoufox-replay`。请把它留在 `browser_worker.py` 旁。若 8792 已占用，传入空闲端口或用 `--port 0` 由系统分配。若要切回 Python 原型，从父目录运行 `python3 mvp.py --port 8792`。

```sh
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8792/api/health
curl -fsS http://127.0.0.1:8792/render/static
curl -fsS http://127.0.0.1:8792/stats
```

## 行为与指标

- L0 只缓存已批准的公开静态样本，默认 TTL 为 30 秒。并发访问共用一次过期验证。新鲜命中直接返回，过期后通过 ETag 或 Last-Modified 重新验证。
- L1 限制响应体为 1 MiB，并且仅在状态、内容类型和原始 HTML 摘要与基线一致时复用快照。`--thin-bytes` 默认为 200 字节，用于统计短响应。已核准的 153 字节静态样本仍可走 L1。内容变化和脚本渲染样本进入浏览器，拒绝访问、挑战页和限流返回 422。
- 浏览器按需启动。Rust 通过私有管道调用 Playwright 工作进程，每次渲染建立独立 context。并发上限取 CPU 核数和引擎限制中的较小值，Camoufox 兼容模式一次运行一个 context。导航等待 DOMContentLoaded。context 关闭后才释放浏览器资源。默认空闲 120 秒或浏览器进程树 RSS 达到 256 MiB 时，在活动任务完成后回收。该 RSS 水位是回收阈值。
- `l4_camoufox` 和 `l4_ratio` 只计 Camoufox 模式的实际回退。Chromium 兼容模式的请求计入 `legacy_chromium_requests`。当前阶段启用 L0、L1 和配置的浏览器回退。其余层的计数保留为零。
- `avg_rss_mb` 和 `peak_rss_mb` 以 MiB 计，约每 250 ms 采样一次，包含 Rust 和所有浏览器子进程。各进程 RSS 相加，可能重复计算共享内存页。统计从服务启动后累积。

## 验收

```sh
python3 -B test_integration.py ./target/release/camoufox-replay
python3 -B test_integration.py ./target/release/camoufox-replay \
  --camoufox-executable /path/to/camoufox
./target/release/camoufox-replay record
```

真实 Camoufox 的本地回放样本中，静态阶段 RSS 约 4.2 MiB。两次回退共用一次浏览器启动，样本的 L4 占比为 25%，混合阶段峰值约 802 MiB。正式流量的内存和回退比例待测。基线录制与差异字段见 [回放说明](docs/recording.md)。
