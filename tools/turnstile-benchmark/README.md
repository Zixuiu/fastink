# Cloudflare Turnstile 公开演示页基准（可复跑）

用公开的 Turnstile 演示 / 测试页给 Obscura 打真实站点通过率：每次新起一个 Obscura 进程，导航到页面后等待 `cf-turnstile-response` token，统计通过率、获取 token 耗时和进程树 RSS 峰值。

仅用 Python 3 标准库和 `tools/fingerprint-baseline/wsclient.py`（最小 CDP WebSocket 客户端）。

## 跑

```sh
python3 rust/bench_turnstile.py --binary /root/obscura-base --runs 5 --mode both \
  --out tools/turnstile-benchmark/results/turnstile-20261230.json

# 只测部分页面 / 单模式
python3 rust/bench_turnstile.py --binary /root/obscura-base --runs 5 --mode stealth \
  --pages demo_turnstile_workers,solvegate --timeout 20
```

`--mode` 可选 `bare`、`stealth`、`both`。`--platform` 透传 Obscura 的 `--stealth --platform`（默认 windows）。`--timeout` 是单轮等待 token 的秒数。

## 页面与判定

| key | 页面 | 说明 |
| --- | --- | --- |
| `demo_turnstile_workers` | https://demo.turnstile.workers.dev/ | Cloudflare 官方测试站点，测试 key `1x...AA` 必过 |
| `captcha_test_turnstile` | https://captcha-test.pages.dev/?type=turnstile | 通用验证码测试页，测试 key `1x...AA` 必过 |
| `halit_test_keys` | https://projects.halit.org/nest-cloudflare-turnstile/demo/ | 公开测试 key 演示 |
| `bypass_so` | https://bypass.so/demo/cloudflare-turnstile | 测试 key 演示 |
| `solvegate` | https://solvegate.io/demo | 真实 sitekey 的托管质询组件 |

通过条件是页面内 `input/textarea[name="cf-turnstile-response"]` 的 value 非空。脚本不做点击，所以需要人工交互的组件按失败计。

公开页面的实测榜单见 `rust/docs/turnstile-benchmark.md`。
