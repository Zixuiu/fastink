# FastInk

FastInk 是一个基于 Camoufox 修改的开源浏览器项目。

Rust 服务支持配置授权页面、录制正文差异，并可为 Camoufox 设置 cgroup v2 内存上限。L1.5 的 JavaScript 转换使用 rquickjs（QuickJS），不是 veri。构建、配置和验收见 [rust/README.md](rust/README.md)。

## 本地浏览器回放原型

下文的 Python 原型接受内置样本名，服务和样本站均绑定 `127.0.0.1`。原型返回示例格式 `{"snapshot": "...", "refs": {...}}`。

## 运行

使用 Python 3.11 或更新版本。在已安装 Playwright 及其 Chromium 的环境中，直接运行以下命令。

```sh
python3 mvp.py
```

缺少依赖时，执行 `python3 -m pip install -r requirements.txt` 和 `python3 -m playwright install chromium`。已安装 Camoufox 时，也可以用现有可执行文件运行。

```sh
python3 mvp.py --engine camoufox --camoufox-executable /path/to/camoufox
```

## 验收

| 请求 | 预期结果 |
| --- | --- |
| `GET /render/static` | 快照包含 `Version 1`，有 `e1` 引用。首次单独请求后，`/stats` 的 `browser.launches` 仍为 0。 |
| `GET /render/changed` | 静态样本内容变更，浏览器生成包含 `Version 2` 的新快照。 |
| `GET /render/dynamic` | 运行页面脚本，快照包含 `Rendered by JavaScript`。 |
| `GET /render/denied`、`/render/challenge`、`/render/busy` | 全部返回 422，累计计入 `blocked`，浏览器请求数不增加。 |
| `GET /stats` | 查看 HTTP 命中、浏览器调用和成功数、浏览器调用占比、RSS 和回收次数。 |

默认本地端口为 8792。可用 `--port` 更改。HTTP 仅使用标准请求。通过状态及拒绝页检查后，批准的静态样本只有在内容类型和响应字节摘要都匹配录制时才复用快照。动态页面和内容变化进入浏览器。可追加 `--capture` 重新录制静态样本并退出。

浏览器按需启动。并发请求共享浏览器进程，各用一个 context。Camoufox 兼容模式依次运行各 context。浏览器只访问本地样本站，拦截图片、媒体、字体和站外请求。默认空闲 120 秒或进程树 RSS 达到 256 MiB 时，在活动 context 收尾后关闭，下一次需要浏览器时再启动。RSS 为浏览器子进程的 RSS 总和，可能重复计入共享内存页。可用 `--idle` 和 `--rss-mib` 调整阈值。

运行整套回归测试。

```sh
python3 -m unittest -v test_mvp
REPLAY_CAMOUFOX_EXECUTABLE=/path/to/camoufox python3 -m unittest -v test_mvp
```

测试使用本地固定样本。其命中率取决于样本比例，真实流量命中率需要接入原服务后测量。

本机 Camoufox 在默认配置下成功渲染动态样本，进程树 RSS 峰值约 712 MiB，随后触发水位回收。低于单次渲染峰值的阈值会增加冷启动次数。复用测试使用了较高水位，以独立验证并发请求共用一个浏览器。
