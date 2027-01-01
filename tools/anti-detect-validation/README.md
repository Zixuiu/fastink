# 反检测效果独立验证（通过率对照）

同一批公开检测页 / Turnstile 页面，分别用三条路径各跑 N 轮，比较「能不能过」与「过了什么分」。

| 路径 | 实现 | 说明 |
| --- | --- | --- |
| `l3` | `browser_runtime.launch(obscura_executable=…, obscura_stealth=True, spoof="camoufox")` | FastInk Obscura：Obscura `--stealth` 内核伪装 + 每 context 的 `camoufox_spoof` 身份（与 `camoufox-replay --obscura-stealth --spoof camoufox` 的 Obscura worker 同一条路径） |
| `l4` | `browser_runtime.launch(camoufox_executable=…)` | FastInk Camoufox：Camoufox（camoucat 二进制）+ `AsyncNewBrowser(os="linux", geoip=False, exclude_addons=[UBO])` + `AsyncNewContext(os="linux")`，即 `--enable-l4` 时服务的路径 |
| `camoufox` | `camoufox.async_api.AsyncNewBrowser(driver, headless=True, geoip=True)` + `browser.new_context()` | Camoufox 单独跑（默认配置） |

脚本：

- `bench.py`：单次运行（一条路径 × 一次轮次），10 个页面，输出 `results/run-<arm>-<n>.json`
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
for arm in l3 l4 camoufox; do
  for i in 1 2 3 4 5; do
    python3 bench.py --arm "$arm" --run "$i" --out "results/run-${arm}-${i}.json"
  done
done
python3 summarize.py results
```
