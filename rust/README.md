# Linux Rust 分层抓取

服务绑定到 `127.0.0.1`，保留 `GET /render/{fixture}`、`GET /stats` 和 `{"snapshot": "...", "refs": {...}}`。用 `--targets /path/to/targets.json` 注册授权页面。配置格式和 `record --target` 见[录制说明](docs/recording.md)。

## 运行

在 `rust/` 目录运行。需要稳定版 Rust、C 工具链、Python 3.11+、Playwright。安装 Obscura 0.3.0 后，L3 默认通过 CDP 使用它，路径可用 `--obscura-executable` 指定。服务找不到 Obscura 时使用 Chromium。Chromium 也用于录制参考。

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
- L1.5 运行已配置的 JavaScript 转换。当前正文摘要和已审核摘要一致，且快照与引用逐字段相等时，才返回转换结果并计入 `l1_5_js`。其他情况交给浏览器渲染。
- HTTP 拒绝、挑战识别和限流返回 422。配置 `--cfsolve-bin` 与 `--cfsolve-profiles` 后，Cloudflare 挑战页先由 L2 调用 cfsolve 子进程换取 `cf_clearance` 并重试一次 L1，clearance 按 host 与出口 IP 缓存，profile 轮换与重录见 [docs/profile-recording.md](docs/profile-recording.md)。
- L3 复用一个 Obscura 进程并为每个任务建立独立 context。服务在回环地址启动 CDP，通过同源 HTTP 客户端检查和回填响应。L3 的信号量上限取 CPU 核数和 4 中较小者。配置 Camoufox 后，授权目标遇到 L3 的 502 或 504 时进入 L4。L4 有独立信号量，上限取 CPU 核数和 2 中较小者，Gecko 兼容适配器串行打开 context。
- Obscura 样本回退计入 `l3_engine`，显式 Chromium 回放的样本回退计入 `legacy_chromium_requests`。显式 `--engine camoufox` 的样本回放计入 `l4_camoufox`。`/stats` 的 `browser.engine` 和 `l3_browser.engine` 显示实际引擎。
- 浏览器按需启动，每次渲染使用独立 context。导航等到 `DOMContentLoaded`，上限 15 秒。worker 默认空闲 120 秒，或浏览器进程树 RSS 达到本层回收阈值时，在活动任务完成后回收。普通 worker 的 `--rss-mib` 默认 256 MiB，L4 的 `--l4-memory-mib` 默认 1536 MiB。
- L4 的 Camoufox 父进程存在 Juggler 内存不回收问题，除水位回收外还会按 `--l4-restart-contexts`（默认 50 个已关闭 context）或 `--l4-restart-seconds`（默认 600 秒）在无活动任务时强制重启，累计次数见 `l4_browser.restart_closures`。Camoufox 启动时写入一组压缩内存的 `user.js` prefs（`dom.ipc.processCount=1`、禁用磁盘/内存缓存、关闭合成动画等）。
- `/stats` 约每 250 ms 采样一次。`avg_rss_mb` 和 `peak_rss_mb` 统计服务和 L0–L3 的 RSS，`peak_rss_with_l4_mb` 统计服务及全部子进程在同一次采样的总峰值，`l4_peak_rss_mb` 统计 L4 worker 子树的独立峰值。三个峰值均以 MiB 计。

## Camoufox 硬内存上限

```sh
./target/release/camoufox-replay --port 8792 \
  --camoufox-executable /path/to/camoufox \
  --l4-cgroup-root /sys/fs/cgroup/path-to-delegated-parent
```

委派父级需要是可写的 cgroup v2，`cgroup.subtree_control` 中须启用 `memory`。将服务放在该父级下的独立叶子组，并授予服务账号向同级组迁移进程的权限。传入 `--main-cgroup /sys/fs/cgroup/path-to-main-leaf` 后，服务确认该叶子只包含自身，按 `--rss-mib` 设置 `memory.max`（默认 256 MiB）。L0–L3 继承此限制。

配置 Camoufox 时，`--main-cgroup` 的父级会自动用于 L4，也可显式传入同一个 `--l4-cgroup-root`。服务为每个 L4 worker 单独建组，默认写入 `memory.max=1610612736` 和 `memory.oom.group=1`，在 worker 执行前将其移入组。`--l4-memory-mib` 同时调整 L4 硬上限和软回收阈值。L4 OOM 后本次请求失败，下次 L4 请求会创建新 worker，累计值见 `l4_browser.cgroup_oom_kills`。

给服务叶子组设置 256 MiB 硬上限前，先实测目标 L3 引擎。当前 Chromium 在本地样本的进程树峰值可超过 256 MiB。未配置委派父级时，L4 使用独立的 RSS 回收阈值。

## 验收

```sh
cargo test --locked
cargo build --locked
python3 -B test_integration.py ./target/debug/camoufox-replay
python3 -B test_integration.py ./target/debug/camoufox-replay \
  --obscura-executable /path/to/obscura
python3 -B test_integration.py ./target/debug/camoufox-replay \
  --camoufox-executable /path/to/camoufox
./target/debug/camoufox-replay record
```

集成测试使用本地授权站点，覆盖缓存再验证、浏览器回收、授权目标录制及层级统计。线上命中率和回退比例需要在部署后读取 `/stats`。

## Windows

Windows 原生构建运行 `camoufox-replay.exe`。L0–L3 行为与 Linux 相同；L4 的每 worker cgroup v2 在 Windows 上替换为 Job Object（`memory.max` 对应 `--l4-memory-mib`），`--main-cgroup` 与 `--l4-cgroup-root` 在 Windows 上会直接报错。worker 进程使用 `python` 启动。使用 Camoucat/Camoufox 内核时需要 Playwright 1.49.x（新版 Juggler 协议不兼容），可在独立目录安装后用 `PYTHONPATH` 指定。

```sh
cargo build --locked --release
./target/release/camoufox-replay.exe --port 8792 --engine camoufox --camoufox-executable C:/path/to/camoucat.exe
```
