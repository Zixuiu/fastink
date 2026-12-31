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

脚本不做点击或人工解题，只观察页面自己能不能拿到 token。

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

## 复跑

```sh
python3 rust/bench_turnstile.py --binary /root/obscura-base --runs 5 --mode both \
  --timeout 20 --out tools/turnstile-benchmark/results/turnstile-20261230.json
```

单轮实测结果（含每次的 token 毫秒数、RSS 峰值、页面标题与是否渲染组件）保存在上面的 JSON 里。
