# 公开检测 / 验证站点通过率榜单（2026-12-31）

把口径从 CreepJS 分数换到「真实检测站点能不能过」：在 6 个公开的浏览器检测、指纹采集和 Cloudflare 质询页面上，用 Obscura 0.3.0（裸跑 / `--stealth`）各跑 3 轮，记录通过 / 部分通过 / 失败以及具体原因。

- 脚本：`rust/bench_detect_sites.py`（复用 `rust/bench_turnstile.py` 的最小 CDP 客户端和 `tools/fingerprint-baseline/wsclient.py`）
- 原始结果：`tools/site-pass-rate/results/site-pass-rate-20261231.json`
- 复跑命令见文末

## 测试口径

| 项目 | 设置 |
| --- | --- |
| 引擎 | `/opt/obscura/obscura`，Obscura 0.3.0（与云电脑部署版同二进制） |
| 机器 | 临时机 `b2a22e93acbd`（go-hnd7px，Linux x86_64，160 核 / 1 TiB） |
| 模式 | 裸跑（`obscura serve`）与 `--stealth`（默认 windows 平台） |
| 轮数 | 每个页面 × 每种模式 3 轮，每轮新起一个 Obscura 进程和新 context |
| 判定 | 页面自己的结果：检测表是否出现失败项、画布指纹是否出签名、Turnstile token 是否非空、Cloudflare 页面标题是否离开 `Just a moment...`、Pixelscan 扫描是否出结果 |
| 交互 | 不做点击，不填表，不人工解题 |

## 站点与结果

| 站点 | 类型 | 裸跑（通过/部分/失败） | `--stealth`（通过/部分/失败） | 结论 |
| --- | --- | --- | --- | --- |
| https://bot.sannysoft.com | 机器人检测表 | 0 / 3 / 0 | 0 / 3 / 0 | 部分通过 |
| https://browserleaks.com/canvas | 画布指纹 | 3 / 0 / 0 | 3 / 0 / 0 | 通过 |
| https://nopecha.com/demo/turnstile | Turnstile 组件演示 | 0 / 0 / 3 | 0 / 0 / 3 | 失败 |
| https://nopecha.com/demo/cloudflare | Cloudflare 整页质询 | 0 / 0 / 3 | 0 / 0 / 3 | 失败 |
| https://www.scrapingcourse.com/cloudflare-challenge | Cloudflare 整页质询 | 0 / 0 / 3 | 0 / 0 / 3 | 失败 |
| https://pixelscan.net/fingerprint-check | 指纹扫描 | 0 / 3 / 0 | 0 / 3 / 0 | 部分通过 |

（每格为该模式下 3 轮的「通过 / 部分通过 / 失败」轮数；`--stealth` 与裸跑结果一致，没有改变任何站点的通过情况。）

## 逐站说明与阻塞项

### bot.sannysoft.com — 部分通过（0/3 通过，3/3 部分）

- WebDriver（新旧）、Chrome 对象、Permissions、Plugins 5 个 PDF 插件、Languages、PHANTOM_* / HEADCHR_* 系列、透明像素、电池、Canvas 哈希等常规项均通过。
- **阻塞 1：WebGL 不可用**。页面显示 `WebGL Vendor / Renderer = Canvas has no webgl context`。
  这是 Obscura 标准构建没有 `native-webgl` 特性 / WebGL 运行时未接入；需要 Linux WebGL 预览构建 + `webgl_runtime.sh` 提供的 ANGLE/SwiftShader 运行时（`rust/obscura-kernel/webgl_runtime.sh`，内核补丁里已有 GPU 字符串伪装），不是页面级注入脚本能补的，归 CAPY-178 继续跟进。
- **阻塞 2：视频编码 WARN**。`VIDEO_CODECS = WARN { "h264": "" }`，H.264 编解码支持缺失（仅告警，不影响其余项）。

### browserleaks.com/canvas — 通过（3/3）

- 正常输出 32 位十六进制签名，唯一性 100%；裸跑和 `--stealth` 都通过，签名每轮不同（种子化噪声生效）。

### nopecha.com/demo/turnstile — 失败（0/3）

- Turnstile 脚本加载正常，`window.turnstile` 存在，页面上有 `cf-turnstile-response` 隐藏域，但 14 秒内 token 始终为空。
- **阻塞**：组件渲染在封闭的 iframe / shadow 树里，`document.querySelectorAll('iframe')` 找不到，CDP 也没法直接点击复选框；本质是 Turnstile 客户端校验在 Obscura 里给不出 token，和此前 `cloudflare-challenge-status.md` 记录的整页质询结论一致。

### nopecha.com/demo/cloudflare、scrapingcourse.com/cloudflare-challenge — 失败（0/3 ×2）

- 两个页面都停在 `Just a moment...` / `Performing security verification`，15 秒后依旧没有 `cf_clearance`。
- **阻塞**：Cloudflare 交互质询执行链路在 Obscura 中走不到 token 一步（详细链路见 `rust/docs/cloudflare-challenge-status.md`）。这是引擎层面的缺口，当前没有可用的绕过开关。

### pixelscan.net/fingerprint-check — 部分通过（0/3 通过，3/3 部分）

- 直接访问扫描页会开始扫描，但 22 秒内一直停在 `Collecting Data…`，没有给出结论。
- 探针显示页面用到的部分能力缺失：`caches`、`trustedTypes` 等为 `undefined`；`indexedDB`、`ServiceWorker`、`WebGL2` 等对象存在。扫描卡住的直接原因未进一步定位，可能是某一步采集脚本异常。

## 结论

- 6 个站点里只有画布指纹站稳定通过（3/3）；bot.sannysoft 和 pixelscan 是部分通过；两个 Cloudflare 整页质询页和 nopecha Turnstile 演示页全部失败。
- 本轮没有发现可以靠页面注入脚本修掉的项：WebGL 缺失需要 WebGL 运行时构建，Cloudflare / Turnstile 需要引擎级的质询执行支持。
- `--stealth` 没有带来任何通过率提升，也没有带来改走。

## 复跑

```sh
python3 rust/bench_detect_sites.py --binary /opt/obscura/obscura --runs 3 --mode both \
  --out tools/site-pass-rate/results/site-pass-rate-20261231.json
```
