# 反检测效果独立验证（通过率对照）

> **口径说明**：本文是历史记录，写于单二进制单引擎合入之前。文中的「Camoufox」/「Obscura」是当时并排跑的对照臂（用来量差距和抄算法与分布数据），不是现在的交付物。现在的 fastink 只有一个可执行文件 `fastink-engine`、一个引擎；`policy=economy|stealth` 是同一引擎的两档 profile 难度（`economy` 普通消费者设备 / `stealth` 企业无 GPU、软件渲染的高匿名设备），不是两个后端。

同一批公开检测页 / Turnstile 页面，分别用三条路径各跑 N 轮，比较「能不能过」与「过了什么分」。

| 路径 | 实现 | 说明 |
| --- | --- | --- |
| Obscura 路径 | `browser_runtime.launch("fast", executable=…)`，身份来自 `fingerprint.py` | FastInk Obscura：`policy=economy` 的后端，Obscura `--stealth` 内核伪装 + 每 context 的 `fingerprint` 身份（对应当前 `fastink-engine --policy economy --engine-executable …/obscura --engine-stealth` 的 Obscura worker 路径） |
| Camoufox 路径 | `browser_runtime.launch("stealth", executable=…)` | 历史口径：当时 `policy=stealth` 挂在 Camoufox（camoucat 二进制）上；现在 `policy=stealth` 是同一引擎的 profile 难度档。当时配置为+ `AsyncNewBrowser(headless=True, geoip=False, exclude_addons=[UBO])`，身份由 `device_profile.py` 注入 |
| Camoufox 单独 | `camoufox.async_api.AsyncNewBrowser(driver, headless=True, geoip=True)` + `browser.new_context()` | Camoufox 单独跑（默认配置） |

脚本（单引擎之后只剩一个入口）：

- `bench.py`：`--arm economy|stealth`（同一引擎的两档 profile），跑 CreepJS / BrowserScan / bot.sannysoft / FingerprintJS demo 以及 Turnstile / Cloudflare demo 页，输出 `results/run-<arm>-<n>.json`，并打印一张 `页面 | ok/runs | 是否被质询 | 中位耗时` 的汇总表；仓库根目录的 `bench.py` 是同一个脚本的转发入口。
- `run_all.sh`：按 `N`（默认 5 轮）连续跑完 `economy`、`stealth` 两档。

两档臂都走同一个 fastink-engine 的 `/render`，`--arm` 换成 `policy`。

## 复跑

```sh
# 依赖：只用 Python 3 标准库，直接调 fastink-engine 的 /render HTTP 接口
# 两档臂名：economy / stealth（同一个 fastink-engine，不同 profile 难度）
for arm in economy stealth; do
  for i in 1 2 3 4 5; do
    python3 bench.py --arm "$arm" --base-url http://127.0.0.1:8792 --run "$i" --out "results/run-${arm}-${i}.json"
  done
done
```
