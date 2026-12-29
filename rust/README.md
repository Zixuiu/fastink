# Linux Rust 分层抓取

服务绑定到 `127.0.0.1`，保留 `GET /render/{fixture}`、`GET /stats` 和 `{"snapshot": "...", "refs": {...}}`。用 `--targets /path/to/targets.json` 注册授权页面。配置格式和 `record --target` 见[录制说明](docs/recording.md)。

## 运行

在 `rust/` 目录运行。需要稳定版 Rust、C 工具链、Python 3.11+、Playwright 和 Chromium。

```sh
python3 -m pip install -r ../requirements.txt
python3 -m playwright install chromium
cargo build --locked --release
./target/release/camoufox-replay --port 8792
```

用 `--port 0` 让系统分配空闲端口。Camoufox 模式需要已安装的 Camoufox 可执行文件。

## 请求层与统计

- L0 缓存内置公开静态样本，TTL 默认 30 秒。过期时并发请求共用一次 ETag 或 Last-Modified 验证。
- L1 使用标准 HTTP(S)，响应体上限 1 MiB。状态为 200、内容类型为 HTML 且字节摘要匹配时，复用已批准的快照。短响应计入 `thin_http_responses`。
- L1.5 可调用目标配置中的 JavaScript 转换函数。返回有效快照时计入 `l1_5_js`。
- HTTP 拒绝、挑战识别和限流返回 422，L2 留空。
- L3 在 Chromium 中渲染授权目标。L3 的信号量上限取 CPU 核数和 4 中较小者。配置 Camoufox 后，L3 的 502 或 504 会进入 L4。L4 有独立信号量，上限取 CPU 核数和 2 中较小者，现有 Gecko 兼容适配器串行打开 context。
- 内置样本保持原引擎选择。Chromium 样本回退计入 `legacy_chromium_requests`，Camoufox 样本回退计入 `l4_camoufox`。授权页面可在 `l3_engine`、`l4_camoufox` 和 `l4_ratio` 查看实际层级调用。
- 浏览器按需启动，每次渲染使用独立 context。默认空闲 120 秒或进程树 RSS 达到 256 MiB 时，在活动任务完成后回收。统计采样约每 250 ms 一次，以 MiB 记录服务及子进程 RSS。

## Camoufox 硬内存上限

```sh
./target/release/camoufox-replay --port 8792 \
  --engine camoufox --camoufox-executable /path/to/camoufox \
  --l4-cgroup-root /sys/fs/cgroup/path-to-delegated-parent
```

委派父级需要是可写的 cgroup v2，`cgroup.subtree_control` 中须启用 `memory`。将服务放在该父级下的独立叶子组，并授予服务账号向同级组迁移进程的权限。启用后服务在启动时验证配置，为每个 L4 worker 单独建组，写入 `memory.max=268435456` 和 `memory.oom.group=1`，在 worker 执行前将它加入组。L3 不加入该组。通过 `--l4-memory-mib` 调整硬上限，通过 `--rss-mib` 调整软回收阈值。OOM 后本次请求失败，下次 L4 请求会创建新 worker，累计值见 `browser.cgroup_oom_kills`。

部署前用目标引擎测量冷启动。原 Camoufox 本地回放进程树 RSS 峰值约 802 MiB，较低的 cgroup 硬上限可能在冷启动阶段触发 OOM。未配置委派父级时使用 RSS 回收。

## 验收

```sh
cargo test --locked
cargo build --locked
python3 -B test_integration.py ./target/debug/camoufox-replay
python3 -B test_integration.py ./target/debug/camoufox-replay \
  --camoufox-executable /path/to/camoufox
./target/debug/camoufox-replay record
```

集成测试使用本地授权站点，覆盖缓存再验证、浏览器回收、授权目标录制及层级统计。线上命中率和回退比例需要在部署后读取 `/stats`。
