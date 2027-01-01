# 反检测效果独立验证（通过率对照）

> **口径说明**：本文是历史记录，写于单二进制单引擎合入之前。文中的「Camoufox」/「Obscura」是当时并排跑的对照臂（用来量差距和抄算法与分布数据），不是现在的交付物。现在的 fastink 只有一个可执行文件 `fastink-engine`、一个引擎；`policy=economy|stealth` 是同一引擎的两档 profile 难度（`economy` 普通消费者设备 / `stealth` 企业无 GPU、软件渲染的高匿名设备），不是两个后端。

同一批公开检测页 / Turnstile 页面，分别用三条路径各跑 N 轮，比较「能不能过」与「过了什么分」。

| 路径 | 实现 | 说明 |
| --- | --- | --- |
| Obscura 路径 | `browser_runtime.launch("fast", executable=…)`，身份来自 `fingerprint.py` | FastInk Obscura：`policy=economy` 的后端，Obscura `--stealth` 内核伪装 + 每 context 的 `fingerprint` 身份（与 `camoufox-replay --policy economy --obscura-stealth --spoof camoufox` 的 Obscura worker 同一条路径） |
| Camoufox 路径 | `browser_runtime.launch("stealth", executable=…)` | 历史口径：当时 `policy=stealth` 挂在 Camoufox（camoucat 二进制）上；现在 `policy=stealth` 是同一引擎的 profile 难度档。当时配置为+ `AsyncNewBrowser(headless=True, geoip=False, exclude_addons=[UBO])`，身份由 `device_profile.py` 注入 |
| Camoufox 单独 | `camoufox.async_api.AsyncNewBrowser(driver, headless=True, geoip=True)` + `browser.new_context()` | Camoufox 单独跑（默认配置） |

脚本：

- `bench.py`：单次运行（一条路径 × 一次轮次），10 个页面，输出 `results/run-<arm>-<n>.json`；三档臂名以 `bench.py` 里 `--arm` 的 choices 为准（Obscura 路径 / Camoufox 路径 / Camoufox 单独）
- `creepjs_probe.py`：creepjs 单页、110 秒等待预算（高负载主机救急）
- `slow_pages.py`：browserleaks canvas/webgl + bot.sannysoft，90 秒等待预算
- `identity_probe.py`：采样同一路径连开 5 个 context 的身份（UA/时区/语言/屏幕/核心数）
- `canvas_probe.py`：browserleaks canvas 单页、90 秒等待、签名不区分大小写
- `control_probe.py`：对照臂，原装 Playwright Chromium（无 stealth/spoof）
- `summarize.py`：汇总 `results/run-*.json` 成通过率表
- `results/raw/`：本轮原始数据

结论与局限见 [rust/docs/anti-detect-validation.md](../../rust/docs/anti-detect-validation.md)。

## 复跑

```sh
# 依赖：playwright、psutil、camoufox（及 camoucat 浏览器二进制、geoip extra）
export CAMOUCAT_BIN=/root/.cache/camoucat/browsers/official/159.0-beta.54-120c0be0/camoucat-bin
export OBSCURA_WEBGL_ENABLE=1
export OBSCURA_WEBGL_HELPER=/path/to/bin/obscura-webgl-helper
export OBSCURA_WEBGL_RUNTIME_DIR=/path/to/obscura-webgl/runtime
# 三档臂名照 bench.py 的 --arm choices 填：Obscura 路径 / Camoufox 路径 / Camoufox 单独
for arm in "$ARM_OBSCURA" "$ARM_CAMOUFOX_PATH" "$ARM_CAMOUFOX_STANDALONE"; do
  for i in 1 2 3 4 5; do
    python3 bench.py --arm "$arm" --run "$i" --out "results/run-${arm}-${i}.json"
  done
done
python3 summarize.py results
```
