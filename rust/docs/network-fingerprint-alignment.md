# Obscura 网络层指纹对齐 Firefox（TLS / HTTP·2 / 请求头 / Client Hints）

日期：2026-12-31。目标：Cloudflare 等检测方同时看浏览器内部指纹和网络层指纹，把 Obscura `--stealth` 在网络上发出的特征
对齐到 Camoufox 的 Firefox 159 参照，与页面内宣称的 Firefox 身份保持一致。

## 采样方法

用 [tls.peet.ws/api/all](https://tls.peet.ws/api/all) 读取一次顶层导航的完整网络层特征；`tools/fingerprint-baseline/probe_net.py`
封装了两个引擎的采样（Obscura 走 CDP，Camoufox 走 Playwright/camoufox）：

```sh
python3 tools/fingerprint-baseline/probe_net.py --engine firefox \
  --binary /root/.cache/camoucat/browsers/official/159.0-beta.48-712e6b1c/camoucat --out camoufox.json
python3 tools/fingerprint-baseline/probe_net.py --engine obscura \
  --binary /opt/obscura/obscura --stealth --platform linux --out obscura-after.json
```

参照样本与改后样本在同一台临时机上采集；改前样本是部署版 `obscura 0.3.0`（`--stealth`，默认 Windows 平台）。

## 对比表

| 项 | Firefox 159（Camoufox 参照） | Obscura 改前 | Obscura 改后（`--platform linux`） |
| --- | --- | --- | --- |
| User-Agent | `Mozilla/5.0 (X11; Ubuntu; Linux x86_64; rv:159.0) Gecko/20100101 Firefox/159.0` | Chrome/145 Windows | 与参照完全一致 |
| JA3 hash | `9d42e90b0225e779f03141ddcd699df2` | `194c0d9f03d800f6c29c8b58ae0ad83c` | `9d42e90b0225e779f03141ddcd699df2` |
| JA4 | `t13d1517h2_8daaf6152771_3cbfd9057e0d` | `t13d1516h2_8daaf6152771_d8a2da3f94cd` | `t13d1517h2_8daaf6152771_3cbfd9057e0d` |
| peetprint hash | `a4bbbc7e3adf3db97d276fd0adb1efc4` | `1d4ffe9b0e34acac0bd883fa7f79d7b5` | `a4bbbc7e3adf3db97d276fd0adb1efc4` |
| TLS cipher 列表 | 15 项（TLS1.3 3 项 + ECDHE 8 项 + RSA 4 项，无 GREASE） | 16 项（Chrome 顺序，带 GREASE） | 与参照逐项一致 |
| TLS 扩展顺序 | 17 项：`server_name, extended_master_secret, renegotiation_info, supported_groups, ec_point_formats, session_ticket, ALPN, status_request, delegated_credentials, signed_certificate_timestamp, key_share, supported_versions, signature_algorithms, psk_key_exchange_modes, record_size_limit, compress_certificate, ECH` | 18 项 Chrome 顺序（带 GREASE，`application_settings`，无 `delegated_credentials`/`record_size_limit`） | 与参照逐项一致 |
| supported_groups | X25519MLKEM768, X25519, P-256, P-384, P-521（无 ffdhe） | 含 Chrome 曲线列表 | 与参照一致（去掉了 ffdhe2048/3072） |
| HTTP/2 SETTINGS | `HEADER_TABLE_SIZE=65536, ENABLE_PUSH=0, INITIAL_WINDOW_SIZE=131072, MAX_FRAME_SIZE=16384` | `HEADER_TABLE_SIZE=65536, ENABLE_PUSH=0, INITIAL_WINDOW_SIZE=6291456, MAX_HEADER_LIST_SIZE=262144` | 与参照一致 |
| WINDOW_UPDATE | `12517377` | `15663105` | `12517377` |
| HTTP/2 Akamai 指纹 | `1:65536;2:0;4:131072;5:16384\|12517377\|0\|m,p,a,s`（hash `6ea73faa8fc5aac76bded7bd238f6433`） | `1:65536;2:0;4:6291456;6:262144\|15663105\|0\|m,a,s,p`（hash `52d84b11737d980aef856699f885ca86`） | 与参照一致 |
| 帧顺序 | SETTINGS → WINDOW_UPDATE → HEADERS | 同左（m,a,s,p） | SETTINGS → WINDOW_UPDATE → HEADERS（m,p,a,s） |
| 请求头顺序 | `:method,:path,:authority,:scheme, user-agent, accept, accept-language, accept-encoding, upgrade-insecure-requests, sec-fetch-dest, sec-fetch-mode, sec-fetch-site, sec-fetch-user, priority, te: trailers` | `:method,:authority,:scheme,:path, sec-ch-ua*, user-agent, sec-fetch-*, accept, accept-encoding, accept-language, priority, upgrade-insecure-requests, sec-fetch-user` | 与参照逐项一致 |
| Accept | `text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8` | Chrome 的 `image/avif,image/webp,...` | 与参照一致 |
| Accept-Language | `en-US,en;q=0.9` | `en-US,en;q=0.9` | 与参照一致 |
| Accept-Encoding | `gzip, deflate, br, zstd` | 同左 | 与参照一致 |
| Client Hints（`sec-ch-ua*`） | 不发送（Firefox 没有 UA-CH） | 发送 3 个头 | 不发送 |
| `navigator.userAgentData` | `undefined` | 对象（Chrome 品牌） | `undefined`（Firefox 身份下） |
| `navigator.vendor` / `productSub` | `""` / `20100101` | `Google Inc.` / `20030107` | `""` / `20100101` |
| CreepJS（headless / like headless / stealth） | 0% / 6%（或 19%）/ 0% | 0% / 6% / 20% | 0% / 0% / 0% |
| FingerprintJS confidence | 0.7 | 0.6 | 0.6 |

残余差异：`HEADERS` 帧的优先级权重（priority weight）参照为 `42`，改后为 `22`；wreq 的 Firefox 仿真没有暴露该权重，
不影响 JA3/JA4/peetprint 和 Akamai 指纹哈希，属最低风险差异。

## 改了什么（均在 `rust/obscura-kernel/kernel_patch.py`，幂等）

`python3 rust/obscura-kernel/kernel_patch.py <obscura-source-root>` 会额外应用网络层补丁：

| 文件 | 改动 |
| --- | --- |
| `crates/obscura-net/src/wreq_client.rs` | `Profile::Chrome145` → `Profile::Firefox151`；只有 Chrome UA 才生成 `sec-ch-ua*` 头；显式用 `StealthPlatform` UA 覆盖 wire UA，保证 UA 与页面内一致 |
| `crates/obscura-net/src/stealth_platform.rs` | 各平台 UA 从 Chrome/145 改为 Firefox/159（`StealthPlatform::user_agent()` 同时驱动 HTTP 头和 `navigator.userAgent`）；Linux 用 `X11; Ubuntu; Linux x86_64` 与 Camoufox 参照对齐 |
| `crates/obscura-net/src/client.rs` | 非 stealth reqwest 路径的默认 UA、Document `Accept` 改为 Firefox 值；`sec-ch-ua*` 仅对 Chrome UA 发送 |
| `vendor/wreq-util/src/emulate/profile/firefox/tls.rs` | 按 Firefox 159 实测去掉两个 ECDHE_ECDSA CBC cipher，supported_groups 去掉 ffdhe2048/ffdhe3072（保留 X25519MLKEM768/X25519/P-256/P-384/P-521） |
| `vendor/wreq-util/src/emulate/profile/firefox/header.rs` | Firefox 默认请求头按参照顺序插入：user-agent → accept → accept-language → accept-encoding → upgrade-insecure-requests → sec-fetch-* → priority → te: trailers |
| `vendor/wreq-util/src/emulate/macros.rs` | Firefox Accept-Language 默认 `q=0.9`（参照值）；忽略不再使用的 macro rule 的 deny |
| `crates/obscura-js/js/bootstrap.js` | Firefox 身份下懒判断：`navigator.userAgentData` 返回 `undefined`、`vendor` 返回 `""`、`productSub` 返回 `20100101`；Chrome 身份保持原值（`__obscura_ua` 在 bootstrap 之后才赋值，不能用启动时一次性判断） |

## CreepJS 回归

改前（部署版 `/opt/obscura/obscura`）：`headless 0% / like headless 6% / stealth 20%`，FingerprintJS confidence 0.6，
BrowserLeaks Canvas 26498 字节。
改后（临时机新构建，`--stealth` 默认 Windows 身份，含页面侧 Firefox 身份修正）：
`headless 0% / like headless 0% / stealth 0%`，FingerprintJS confidence 0.6，BrowserLeaks Canvas 26498 字节。
回归不劣于改前（like headless 6%→0%，stealth 20%→0%）；页面内 Firefox 身份生效
（`navigator.userAgent` 为 Firefox/159，`vendor=""`，`productSub="20100101"`，`userAgentData=undefined`）。

## 已知限制 / 未覆盖

- wreq-util 内置最高 Firefox 仿真到 151，UA 已按参照写 159；我们已经把 cipher 列表与 supported_groups 按 Firefox 159
  校准到 JA3/JA4/peetprint 哈希完全一致，但无法保证 Firefox 159 与 151 在 unhashed 的内部 ClientHello 细节上零差异。
- HEADERS 优先级权重 42 vs 22（见上）。
- 非导航子资源（XHR/fetch/图片）的默认头模板里会带上导航用的 `upgrade-insecure-requests` / `sec-fetch-user`（为顶层顺序
  而放进 wreq 默认头）；顶层文档导航完全对齐，子资源未逐项采样。
- L1 快速 HTTP 路径（不经过浏览器）仍用 reqwest/rustls，不在本次浏览器伪装范围内。
- HTTP/1.1 头顺序未采样；页面内其余 Chrome 风格痕迹（WebGL 字符串、插件表等）属其他线程范围。
- 云电脑 `/opt/obscura/obscura` 在 01:00 被其他线程更新过，本轮没有覆盖部署；需要用本补丁重编后按部署流程上线。
