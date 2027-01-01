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
- ~~非导航子资源（XHR/fetch/图片）的默认头模板里会带上导航用的 `upgrade-insecure-requests` / `sec-fetch-user`~~
  已在第二轮修掉，见下文。
- HTTP 直取快速 HTTP 路径（不经过浏览器）仍用 reqwest/rustls，不在本次浏览器伪装范围内。
- ~~HTTP/1.1 头顺序未采样~~ 第二轮已按 Firefox/Camoufox 实测对齐（见下）。
- 页面内其余 Chrome 风格痕迹（WebGL 字符串、插件表等）属其他线程范围。
- 云电脑 `/opt/obscura/obscura` 在 01:00 被其他线程更新过，本轮没有覆盖部署；需要用本补丁重编后按部署流程上线。


## 第二轮（2027-01-01，CAPY-269）：HTTP/1.1 线路头与子资源语义

第一轮只对齐了 HTTPS/HTTP2 的导航请求。用本地回显站（`tools/fingerprint-baseline/probe_headers.py`，
纯标准库，记录请求行、**头顺序**、大小写、全部头值）实测发现 HTTP/1.1 及子资源仍有泄漏，
第二轮逐项修掉：

| 项 | Firefox 159（Camoufox 参照） | Obscura 改前 | Obscura 改后 |
| --- | --- | --- | --- |
| 导航头顺序 | `Host, User-Agent, Accept, Accept-Language, Accept-Encoding, Connection, Upgrade-Insecure-Requests, Sec-Fetch-Dest, Sec-Fetch-Mode, Sec-Fetch-Site, Sec-Fetch-User, Priority` | `user-agent, accept, …, priority, te, host`（小写、Host 在最后、`te` 出现在 1.1） | 与参照逐项一致 |
| 头名大小写 | `Host` / `User-Agent` 等 Title-Case | 全部小写 | 与参照一致 |
| `Connection` | `keep-alive` | 缺失 | `keep-alive`（仅 http/1.1） |
| `te` | 只在 HTTP/2 发 `te: trailers` | HTTP/1.1 也发 | 仅 HTTPS（h2）发 |
| `<script src>` 子资源 | Firefox UA + Firefox 头序 | **走了普通 HTTP 客户端：Chrome/143 UA + `sec-ch-ua`** | 走 stealth 客户端，与参照一致 |
| `fetch()` / XHR 头 | `Accept: */*`、`Sec-Fetch-Dest: empty`、`Sec-Fetch-Mode: cors`、`Sec-Fetch-Site: same-origin`、带 `Referer`、无 `sec-fetch-user`/`upgrade-insecure-requests`、`Priority: u=4` | 导航头（`text/html` + `navigate` + `?1`），`Referer` 只有 origin，另有两个空值占位头 | 与参照逐项一致（含完整文档 URL 的 Referer） |
| fetch 头顺序 | `… Accept-Encoding, Referer, Connection, Sec-Fetch-*…, Priority`（注意 Referer 在 Connection 前） | 小写、Host 在最后 | 与参照一致 |
| 图片子资源 | `Accept: image/webp,image/apng,image/svg+xml,…` + `Sec-Fetch-Dest: image` | 同样缺 Firefox 顺序 | 与参照一致 |

### 改了什么（`rust/obscura-kernel/kernel_patch.py`，幂等）

| 文件 / 位置 | 改动 |
| --- | --- |
| `vendor/wreq-util/src/emulate/profile/firefox/header.rs` | Firefox profile 默认头模板只留 UA / Accept / Accept-Language / Accept-Encoding；导航专用头（`upgrade-insecure-requests`、`sec-fetch-user`、`priority`、`te`）不再进默认模板 |
| `crates/obscura-net/src/wreq_client.rs` | 新增 `firefox_orig_header_order(scripted)` + `with_firefox_wire_headers()`：用 wreq 的 `OrigHeaderMap` 还原 Firefox 的 Title-Case 与顺序（Host 首位），http 加 `Connection: keep-alive` + 显式 `Host`，https 加 `te: trailers`；导航补 `priority: u=0, i`，fetch/XHR 在 http 下补 `priority: u=4`；排序时脚本化请求 `Referer` 在 `Connection` 前；空值占位头（`sec-fetch-user: ''`）不再上线 |
| `crates/obscura-js/src/ops.rs` | fetch/XHR 也传文档 URL，同源 Referer 变成完整文档地址（跨源仍只带 origin） |
| `crates/obscura-browser/src/page.rs` | 解析器取的 `<script src>` 改走 stealth 客户端（与样式表一致），不再漏 Chrome UA |
| `crates/obscura-cdp/src/dispatch.rs` | `Debugger.enable` 仍接受，其它有状态的 Debugger 方法改为显式报错（见下） |

### 这一层还剩的限制

- 发头时还不知道协议，按 scheme 近似：`http://` 视为 HTTP/1.1（`Connection` + 显式 `Host`），`https://` 视为 HTTP/2（`te: trailers`）。
  HTTPS 站点若降级到 HTTP/1.1（不支持 ALPN h2），会缺 `Connection`、`Host` 落到末尾，`te` 也多发了。

### 实测（临时机 ae685b55b550，`--stealth` 默认 Windows 身份，release-dist）

- `tls.peet.ws/api/all`（HTTPS，HTTP/2）：JA3 `9d42e90b0225e779f03141ddcd699df2`，JA4 `t13d1517h2_8daaf6152771_3cbfd9057e0d`，
  SETTINGS `HEADER_TABLE_SIZE=65536, ENABLE_PUSH=0, INITIAL_WINDOW_SIZE=131072, MAX_FRAME_SIZE=16384`，
  WINDOW_UPDATE `12517377`，首帧 HEADERS `:method :path :authority :scheme > user-agent > accept > accept-language >
  accept-encoding > upgrade-insecure-requests > sec-fetch-dest/mode/site/user > priority: u=0, i > te: trailers` —— 与 Camoufox 逐项一致。
- `probe_headers.py`（本地回显，HTTP/1.1）：导航 / 脚本 / 图片 / fetch / XHR 五类请求的头顺序、大小写、关键头值与
  Firefox 参照一致，`header checks: PASS`。

### Debugger 域：为什么没有真断点

`Debugger.enable` 能连上，但 `Debugger.paused` 从不发出，条件断点拿不到。原因是 Obscura 的 JS 运行在
deno_core/V8 上，却没创建 V8 inspector 会话：没有 paused 状态、没有 call frame、也没有 scriptId 注册表，
CDP 的 `Debugger` 域此前整块是「接受但空操作」。补上需要给每个连接线程挂 `v8::inspector::V8Inspector`
并把暂停时的消息循环接到该连接的 LocalSet 上（当前每条 CDP 连接独占一个单线程 LocalSet，暂停会自锁），
属于单独一轮的工程。这一轮只把静默成功改成显式失败（`Debugger.pause` / `setBreakpoint*` 等返回
`not supported: ... no V8 inspector session`），调用方（`rust/obscura-kernel/cdp_breakpoints.py`）据此走
`capture_all` 回退，不再误以为断点已装上。
