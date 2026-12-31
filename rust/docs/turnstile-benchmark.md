# Cloudflare Turnstile 公开演示页通过率榜单（2026-12-30）

把指标从 CreepJS 分数换成真实站点结果：在 5 个公开的 Cloudflare Turnstile 演示 / 测试页上，用 Obscura（裸跑与 `--stealth`）各跑 5 轮，统计拿到 `cf-turnstile-response` token 的比例、拿到 token 的耗时和进程树内存峰值。

- 脚本：`rust/bench_turnstile.py`（仅 Python 3 标准库 + `tools/fingerprint-baseline/wsclient.py`）
- 原始结果：`tools/turnstile-benchmark/results/turnstile-20261230.json`
- 复跑说明：`tools/turnstile-benchmark/README.md`

## 测试口径

| 项目 | 设置 |
| --- | --- |
| 引擎 | `/root/obscura-base`，`obscura 0.1.0-dev+d7f03a4` |
| 机器 | Linux x86_64（`Linux-6.12.122+deb13-amd64-x86_64-with-glibc2.41`，Python 3.13.5） |
| 模式 | 裸跑（仅 `obscura serve`）与 `--stealth`（默认平台 windows） |
| 轮数 | 每个页面 × 每种模式 5 轮，每轮新起一个 Obscura 进程 |
| 通过判定 | 导航后页面内 `input/textarea[name="cf-turnstile-response"]` 的 value 非空 |
| 单轮超时 | 20 秒；超时记失败 |
| 耗时 | 从 `Page.navigate` 发出到首次读到非空 token 的毫秒数，表中为中位（最小–最大） |
| 内存 | `/proc/<pid>/status` 进程树 RSS 峰值（每 0.1 秒采样），表中为中位 / 最大（MiB） |

2026-12-30 的基线脚本不点击、只观察页面自己能不能拿到 token；2026-12-31 起脚本默认会在 challenge iframe 出现后自动点击复选框（`--no-click` 可恢复旧口径），新增实测见下一节。

## 测试页面

| 页面 | URL | 类型 |
| --- | --- | --- |
| Turnstile Dummy Login Demo（Cloudflare 官方测试站） | https://demo.turnstile.workers.dev/ | 测试 sitekey `1x...AA`，必过 |
| Captcha Test（Turnstile 标签页） | https://captcha-test.pages.dev/?type=turnstile | 测试 sitekey `1x...AA`，必过 |
| Turnstile Demo with Test Keys | https://projects.halit.org/nest-cloudflare-turnstile/demo/ | 公开测试 key 演示，默认 `1x...AA` |
| bypass.so Turnstile Demo | https://bypass.so/demo/cloudflare-turnstile | 测试 sitekey `1x...AA`，必过 |
| SolveGate Live Widget | https://solvegate.io/demo | 真实 sitekey 的托管质询，服务端 siteverify |

## 通过率榜

| 页面 | 模式 | 通过 / 总 | 通过率 | 拿 token 耗时中位 ms（最小–最大） | RSS 峰值中位 / 最大 MiB |
| --- | --- | --- | --- | --- | --- |
| Turnstile Dummy Login Demo（Cloudflare 官方测试站） | 裸跑 | 5/5 | 100.0% | 2531（2123–3011） | 91.4 / 91.6 |
| Turnstile Dummy Login Demo（Cloudflare 官方测试站） | `--stealth` | 5/5 | 100.0% | 2490（2143–3092） | 100.1 / 103.9 |
| Captcha Test（Turnstile 标签页） | 裸跑 | 5/5 | 100.0% | 2532（2420–3125） | 88.8 / 91.1 |
| Captcha Test（Turnstile 标签页） | `--stealth` | 5/5 | 100.0% | 2242（2159–2552） | 93.8 / 95.7 |
| Turnstile Demo with Test Keys | 裸跑 | 5/5 | 100.0% | 5947（4531–7031） | 120.6 / 121.9 |
| Turnstile Demo with Test Keys | `--stealth` | 5/5 | 100.0% | 4157（3253–4444） | 122.1 / 124.6 |
| bypass.so Turnstile Demo | 裸跑 | 5/5 | 100.0% | 2411（2352–2722） | 92.9 / 94.7 |
| bypass.so Turnstile Demo | `--stealth` | 5/5 | 100.0% | 2590（2301–2847） | 98.6 / 102.1 |
| SolveGate Live Widget | 裸跑 | 0/5 | 0.0% | — | 192.8 / 207.7 |
| SolveGate Live Widget | `--stealth` | 0/5 | 0.0% | — | 191.3 / 215.1 |

## 结论

- **测试 key 页面：4 个必过页面在裸跑和 `--stealth` 下全部 100% 通过（各 5/5）。** 拿 token 中位耗时裸跑 2531, 2532, 5947, 2411 ms、`--stealth` 2490, 2242, 4157, 2590 ms；这 4 个页面的 RSS 峰值中位裸跑 91.4 / 88.8 / 120.6 / 92.9 MiB、`--stealth` 100.1 / 93.8 / 122.1 / 98.6 MiB。`--stealth` 在这类测试 key 页面上没有改变通过率，代价是略高的内存（约 +2–9 MiB）。
- **真实 sitekey 页面（SolveGate）：裸跑 0.0%、`--stealth` 0.0%**（各 0/5，20 秒内没有自动拿到 token；进程树 RSS 峰值中位约 192 / 191 MiB，明显高于测试 key 页面）。组件不是必过测试 key，Obscura 只加载页面、不做点击，因此按失败计；要提升真实站点通过率，下一步是给托管质询组件补交互（点击 / 等待）。
- 通过率口径只反映「页面内是否出现 token」，没有把 token 交给站点服务端做 siteverify；测试 key 产生的是 `XXXX.DUMMY.TOKEN.XXXX` 占位 token，真实站点校验以 SolveGate 那类页面为准。

## 2026-12-31：补自动点击后的真实 sitekey 实测

- 引擎：`/opt/obscura/obscura`，`obscura 0.3.0`
- 交互：每次新起 Obscura，等 challenge iframe 出现后滚动到组件、用 CDP `Input.dispatchMouseEvent` 移动鼠标并点击复选框，最多点击 2 次；不注入 token、不伪造 token。
- 口径：SolveGate × 裸跑 / `--stealth` 各 5 轮，单轮超时 8 秒；其余同上。
- 原始结果：`tools/turnstile-benchmark/results/turnstile-20261231-click.json`

| 页面 | 模式 | 通过 / 总 | 通过率 | 点击次数（每轮） | RSS 峰值中位 / 最大 MiB |
| --- | --- | --- | --- | --- | --- |
| SolveGate Live Widget | 裸跑 | 0/5 | 0.0% | 2 | 194.6 / 206.5 |
| SolveGate Live Widget | `--stealth` | 0/5 | 0.0% | 2 | 175.5 / 199.1 |

测试 key 页 `demo_turnstile_workers` 用新脚本做了一次冒烟：`--stealth` 1/1 通过，`token_ms=2418`，RSS 峰值 83.4 MiB，说明自动点击没有破坏必过页面。

### 真实质询卡点清单（实测，不要伪造 token）

1. **不是网络层被拦**：challenge iframe 返回 200，加载了约 826 KB 的 Cloudflare 挑战页，标题 `Checking your Browser…`，`window._cf_chl_opt` 正常存在，类型为 `managed`。
2. **卡在组件根本没渲染**：challenge iframe 内 `document.body.children.length = 0`、`innerText` 长度为 0，主页面只有一个空的 `.cf-turnstile` 容器。点击坐标（如 `(182, 359.5)`）发送了 2 次也没有任何响应，所以不是“只差点击”。
3. **WebGL 缺失（可能原因之一，但不是唯一）**：页面内 `canvas.getContext('webgl')` / `getContext('webgl2')` 均为 `false`。仅为定位问题注入过一个假 WebGL 对象做对照，组件仍未渲染，也没有产生 token（该注入未进入基准脚本）。
4. **缺少 API 迹象**：`window.trustedTypes` 为 `undefined`；用最小 Trusted Types 桩做对照也没有让组件渲染，继续保留为待查项。
5. **没有 JS 报错、没有后续请求**：challenge iframe 的 `error` / `unhandledrejection` 都为空，也没观察到后续 XHR/fetch；像挑战脚本在 iframe 里提前停住。后续需结合真实 WebGL 构建（CAPY-178）复测，或排查 Obscura 对跨域 iframe / Cloudflare 挑战脚本的兼容性。

## 复跑

```sh
python3 rust/bench_turnstile.py --binary /root/obscura-base --runs 5 --mode both \
  --timeout 20 --out tools/turnstile-benchmark/results/turnstile-20261230.json
```

单轮实测结果（含每次的 token 毫秒数、RSS 峰值、页面标题与是否渲染组件）保存在上面的 JSON 里。
