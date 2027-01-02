# Obscura-Forged 网络层指纹对齐 Chrome（TLS / JA3·JA4 / Client Hints / HTTP·2）

日期：2027-01-01（CAPY-304）。目标：economy 引擎（Obscura-Forged）对外声称桌面 Chrome，
`profile.ua` 是 `Chrome/{143..146}.0.0.0`，`device_profile.py` 同时给出一整套自洽的
`sec-ch-ua*`。检测方同时看页面内指纹和网络层指纹，所以 TLS ClientHello、Client Hints
和 HTTP/2 帧都必须跟「UA 说自己是哪一版 Chrome」逐字节对得上。

## 采样方法

三套互相独立的采样，互相校验：

1. **本地 ClientHello 抓包算 JA3/JA4**：`tools/fingerprint-baseline/probe_tls_local.py`
   在 127.0.0.1 起一个只读 ClientHello 的 TCP 监听，浏览器访问
   `https://localhost:<port>/` 时记录原始 ClientHello，纯标准库解析出 cipher /
   extension / supported_groups / signature_algorithms / ALPN，现场算 JA3 和 JA4
   （JA4 按 FoxIO 规范：extension 去 GREASE、SNI(0x0000)、ALPN(0x0010) 后排序，
   跟原顺序的 sigalgs 用 `_` 连接取 sha256 前 12 位）。算出的 Chrome 145 JA4 与
   tls.peet.ws 的结果逐字符一致。
2. **tls.peet.ws/api/all**：完整网络层（JA3/JA4/peetprint、HTTP/2 SETTINGS 帧序、
   首帧 HEADERS 的头顺序），用 `tools/fingerprint-baseline/probe_net.py` 驱动 Obscura。
3. **本地 HTTP/1.1 回显**：`tools/fingerprint-baseline/probe_headers.py` 记录请求行、
   头顺序和大小写。

参照物是 **Chrome for Testing**（googlechromelabs 官方 Linux 包，真 Chrome 二进制）：
143.0.7499.192、144.0.7559.133、145.0.7632.117、146.0.7680.165，外加本机
Playwright Chromium 151 作对照。

## 真 Chrome 的基准（143 / 144 / 145 / 146）

| 项 | 真 Chrome 143 | 真 Chrome 144 | 真 Chrome 145 | 真 Chrome 146 |
| --- | --- | --- | --- | --- |
| JA4（带 SNI，HTTP/2） | `t13d1516h2_8daaf6152771_d8a2da3f94cd` | 同左 | 同左 | 同左 |
| JA3 hash | 每次连接都变（见下） | 同左 | 同左 | 同左 |
| peetprint（tls.peet.ws） | — | — | `1d4ffe9b0e34acac0bd883fa7f79d7b5` | — |

> Chrome 143–146 的 TLS 指纹完全相同，所以「UA 说 Chrome/145 → JA4 就是真 Chrome 145 的」
> 这一条对这四版是同一把尺子。Chrome 151 换过签名算法，JA4 的 c 段会变成
> `806a8c22fdea`（不在我们声称的版本区间内，记录备查）。

Chrome 145 的完整 ClientHello / HTTP/2 / 请求头基准：

| 项 | Chrome 145 实测 |
| --- | --- |
| cipher（15 个，去 GREASE） | 4865-4866-4867-49195-49199-49196-49200-52393-52392-49171-49172-156-157-47-53 |
| extension 集合（16 个，去 GREASE） | 0,5,10,11,13,16,18,23,27,35,43,45,51,17613,65037,65281（**每次连接乱序**，JA3 因此不稳定） |
| supported_groups | 4588 (X25519MLKEM768), 29 (X25519), 23 (P-256), 24 (P-384) |
| HTTP/2 SETTINGS | `HEADER_TABLE_SIZE=65536, ENABLE_PUSH=0, INITIAL_WINDOW_SIZE=6291456, MAX_HEADER_LIST_SIZE=262144` |
| WINDOW_UPDATE | `15663105` |
| 伪头顺序 | `m,a,s,p`（:method,:authority,:scheme,:path） |
| Akamai h2 指纹 | `1:65536;2:0;4:6291456;6:262144\|15663105\|0\|m,a,s,p`（hash `52d84b11737d980aef856699f885ca86`） |
| HEADERS 优先级 | weight 256 / exclusive 1 / depends_on 0 |
| HTTP/2 导航头顺序 | `sec-ch-ua, sec-ch-ua-mobile, sec-ch-ua-platform, upgrade-insecure-requests, user-agent, accept, sec-fetch-site, sec-fetch-mode, sec-fetch-user, sec-fetch-dest, accept-encoding, accept-language, priority` |
| HTTP/1.1 导航头顺序 | `Host, Connection, sec-ch-ua, sec-ch-ua-mobile, sec-ch-ua-platform, Upgrade-Insecure-Requests, User-Agent, Accept, Sec-Fetch-Site, Sec-Fetch-Mode, Sec-Fetch-User, Sec-Fetch-Dest, Accept-Encoding, Accept-Language` |
| HTTP/1.1 子资源头顺序 | `Host, Connection, sec-ch-ua-platform, User-Agent, sec-ch-ua, sec-ch-ua-mobile, Accept, Sec-Fetch-Site, Sec-Fetch-Mode, Sec-Fetch-Dest, Referer, Accept-Encoding, Accept-Language` |
| Accept（document） | `text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7` |
| Accept-Encoding | `gzip, deflate, br, zstd` |
| Sec-CH-UA（145，桌面 Google Chrome） | `"Not:A-Brand";v="99", "Google Chrome";v="145", "Chromium";v="145"` |

> 真 Chrome 每次握手会重新排列 TLS extension（Chrome 2023 起故意为之），所以
> **JA3 哈希在同一台真 Chrome 上连 4 次会得到 4 个不同的值**（实测：`e50069f4…`、
> `b060b71f…`、`dd92ad89…`、`9cb0b292…`），而 JA4 / peetprint 是稳定的。对齐 JA3 的
> 正确口径是「cipher 列表、extension 集合、groups 列表逐项一致 + 同样做 extension
> 乱序」，而不是强求固定哈希。

## 改前 / 改后对照

改前是 main 上一轮的 Firefox 159 转换（`Profile::Firefox151`，Firefox UA，不发
`sec-ch-ua`，Firefox 头序）。新规格改回 Chrome，本轮按 Chrome 143–146 重新对齐并实测：

| 项 | 真 Chrome 145 | Obscura 改前（Firefox 159 身份） | Obscura 改后（Chrome 身份） |
| --- | --- | --- | --- |
| User-Agent | `…Chrome/145.0.0.0 Safari/537.36` | Firefox/159.0 | `…Chrome/145.0.0.0 Safari/537.36`（跟 profile.ua 一致） |
| JA4 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` | `t13d1517h2_8daaf6152771_3cbfd9057e0d` | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| peetprint | `1d4ffe9b0e34acac0bd883fa7f79d7b5` | `a4bbbc7e3adf3db97d276fd0adb1efc4` | `1d4ffe9b0e34acac0bd883fa7f79d7b5` |
| JA3（单次） | 每次乱序 | — | 每次乱序，cipher/extension/groups 集合逐项一致 |
| cipher 列表 | 15 项 | 15 项 Firefox | 与真 Chrome 逐项一致 |
| supported_groups | 4588, 29, 23, 24 | Firefox 组 | 4588, 29, 23, 24 |
| SETTINGS | `1:65536;2:0;4:6291456;6:262144` | `1:65536;2:0;4:131072;5:16384` | `1:65536;2:0;4:6291456;6:262144` |
| WINDOW_UPDATE | 15663105 | 12517377 | 15663105 |
| Akamai h2 指纹 | `…\|0\|m,a,s,p`（hash `52d84b11…`） | Firefox 那组 | 与真 Chrome 一致（hash `52d84b11…`） |
| HEADERS 优先级 | weight 256 / exclusive 1 | — | weight 256 / exclusive 1 |
| HTTP/2 导航头顺序 | 见上表 | Firefox 顺序 | 逐项一致 |
| HTTP/1.1 导航头顺序 | 见上表 | Firefox 顺序（Title-Case） | 逐项一致（含 Host/Connection 与大小写） |
| Client Hints | `sec-ch-ua*` 三件套 | 不发 | `sec-ch-ua` / `sec-ch-ua-mobile` / `sec-ch-ua-platform` 由 UA 推出，跟 `device_profile.py` 的 `ua_client_hints` 同一张表 |
| UA 覆盖 | — | — | 读 `FASTINK_DEVICE_PROFILE.userAgent`，按 UA 的 Chrome 大版本选 wreq profile（143→Chrome143 … 146→Chrome146） |

## 改了什么（均在 `rust/obscura-kernel/kernel_patch.py`，幂等）

替换掉上一轮 `NET_PATCHES` 的 Firefox 转换，改成 Chrome 版：

| 文件 | 改动 |
| --- | --- |
| `crates/obscura-net/src/wreq_client.rs` | ① `StealthHttpClient` 新增 `proxy_url` / `chrome_major`，`build_client` 按 Chrome 大版本选 `wreq_util::Profile::Chrome132..148`（`chrome_emulation_profile`），未识别版本回落 Chrome145；② `with_user_agent` 从 UA 覆盖（或 `FASTINK_DEVICE_PROFILE.userAgent`）里取大版本并重建 wreq client，`sec-ch-ua*` 只在 UA 是 Chrome 时按 UA 推出（`chrome_client_hints`）；③ 新增 `chrome_document_header_order` / `chrome_subresource_header_order` + `with_chrome_wire_headers`：用 `OrigHeaderMap` 还原 Chrome 的 Title-Case 与头顺序，HTTP/1.1 补 `Host` 和 `Connection: keep-alive`，HTTP/2 不加；document 与子资源走两套顺序 |
| `vendor/wreq-util/src/emulate/profile/chrome/http2.rs` | `headers_stream_dependency` 的权重 219→255（线上 weight 256），对齐真 Chrome HEADERS 帧 |

vendor 的 Chrome 132+ profile 本身就是 Chrome 143–146 的 ClientHello / SETTINGS / 伪头顺序，
无需再改（上一轮给 Firefox 加的 tls.rs / header.rs / macros.rs 补丁本轮不再应用）。
`NET_REPLACE_ALL`（Firefox `Accept-Language` q 值）也已一并去掉。

## 实测（临时机 cd11，2027-01-01，`release-dist` 构建）

- `probe_tls_local.py`（本地 ClientHello）：Obscura `--stealth` JA4 =
  `t13d1516h2_8daaf6152771_d8a2da3f94cd`，与真 Chrome 143/144/145/146 **逐字符一致**；
  JA3 哈希每次连接都变（跟真 Chrome 一样是 extension 乱序），但 cipher 列表
  （15 项）、extension 集合（16 项）、supported_groups（4588-29-23-24）逐项一致。
- UA 覆盖成 Chrome/143、144、145、146 四档分别采样，四档 JA4 都是
  `t13d1516h2_8daaf6152771_d8a2da3f94cd`，与各自版本的真 Chrome 一致。
- `tls.peet.ws/api/all`（HTTPS，HTTP/2）：JA4 / peetprint / Akamai 指纹 / SETTINGS /
  WINDOW_UPDATE / HEADERS priority weight(256) / 首帧头顺序全部与真 Chrome 145 一致。
- `probe_headers.py`（本地 HTTP/1.1 回显）：导航请求头顺序与大小写与真 Chrome 逐项一致；
  fetch / XHR / 子资源的头顺序也按 Chrome 的子资源顺序输出（`sec-ch-ua-platform` 在前），
  不再带空值占位头。
- `sec-ch-ua` 由 UA 推出：Chrome/145 + Windows → `"Not:A-Brand";v="99", "Google Chrome";v="145", "Chromium";v="145"`，
  与 `device_profile.py` 的 `_brand_entries` 用同一套 GREASE 表和品牌轮换表；
  上下文里显式带了 `ua_client_hints`（Playwright extra headers）时以显式值为准，不重复覆盖。

### 仍然存在的差异 / 限制

- HEADERS 帧的 priority 在真 Chrome 上是按请求有变化的（导航 weight 256，子资源不同）；
  我们统一用 Chrome 导航值，属于低风险差异。
- 真 Chrome 的 `Accept-Language` 跟着系统语言跑（我们跟 `device_profile` 的 locale，
  这是设计如此）；`Accept-Encoding` 已经含 `zstd`。
- 非 Chrome UA（例如有调用方自己把 UA 覆盖成 Firefox）时不会再发 `sec-ch-ua*`，但
  TLS 仍是 Chrome 指纹 —— 引擎只应该用来声称 Chrome，这条只是防御性行为。
- wreq 内置 Chrome profile 最高到 148；profile.ua 一旦超出 132–148 区间会回落到
  Chrome145 的 TLS 预设（`CHROME_VERSIONS` 覆盖 143–147）。

## 回归测试（字节级锁定，CAPY-328）

真 Chrome 每次握手都会随机化一部分字节，所以「对齐」的硬口径是：把这些随机部分
掩掉后逐字节相同，JA4 字符串完全相等。真 Chrome 145 / 146 / 147 的 ClientHello
除随机部分外逐字段一致（JA4 都是 `t13d1516h2_8daaf6152771_d8a2da3f94cd`）。

- **fixtures**：`fixtures/tls/chrome-{145,146,147}.bin` 是 Chrome for Testing
  （145.0.7632.117 / 146.0.7680.165 / 147.0.7727.117）的原始 ClientHello 记录，
  每个带 `.json` 元数据（版本、JA4、sha256、cipher / extension 列表）。
  抓包脚本 `tools/tls_fixtures/capture_chrome_clienthello.py`（Playwright 起
  Chrome for Testing → 本地 TCP 监听，抓第一条 TLS 记录），重生成用
  `tools/tls_fixtures/regenerate.sh`，细节见 `fixtures/tls/README.md`。
- **逐字节 diff**：`tools/tls_fixture_diff.py`。用 `obscura-net` 的
  `clienthello_dump` 示例（`crates/obscura-net/examples/clienthello_dump.rs`，
  由 `kernel_patch.py` 安装）起一次真实握手，本地监听抓到 ClientHello 后与
  fixture 逐字节比。**只掩掉 Chrome 每次连接本来就随机的字节**：
  `ClientHello.random`、session id、所有 GREASE 值、`key_share` 公钥、
  ECH GREASE（0xfe0d）载荷（长度也随机）、以及 TLS extension 顺序；其余全部
  逐字节比：cipher 顺序、compression、supported_groups 顺序、signature
  algorithms、ALPN、supported_versions、key_share 组顺序、extension 集合与每个
  extension 的载荷、extension 个数。JA4 必须完全相等。
- **一次生成**：`profile_gen.chrome_wire_identity(profile)` 一个函数给出 UA、
  Client Hints（低熵/高熵）、TLS JA4 目标与 HTTP/2 profile；Rust 侧
  `ChromeWireIdentity::from_user_agent` 同样一次性产出 wreq emulation profile、
  sec-ch-ua / -mobile / -platform 与 JA4，`build_client` 只吃它给的 profile，
  `with_user_agent` 只存它算的 hints，不再各读各的。
- **验收矩阵**：`tools/tls_acceptance.py`，10 个 profile seed × Chrome
  145/146/147（`profile_gen.reclaim_chrome_major` 重生成 UA + Client Hints），
  每个组合都做「JA4 相等 + 逐字节相等 + UA 解析与 Sec-CH-UA* 自洽」。
- **HTTP/2 wire**：`tools/http2_wire_probe.py` 用本地 TLS+HTTP/2 监听抓
  SETTINGS 帧序、WINDOW_UPDATE、伪头顺序与 sec-ch-ua* 头，验收
  `1:65536;2:0;4:6291456;6:262144 | 15663105 | m,a,s,p` 与头顺序。
- Chrome 147 已加入 `CHROME_VERSIONS`（`profile_gen.py`、
  `rust/device-profile/src/lib.rs`、`rust/src/session.rs`）。

## 真 Chrome 159 实测（2027-01-01，Chrome for Testing 159.0.8154.112）

Chrome Stable 已经走到 159.0.8154.112，用同一套抓包方法（`probe_tls_local.py` 的
`CaptureServer` 抓 24 次握手算 JA3/JA4，`--dump-dom` 驱动 Chrome for Testing linux64，
再对 `https://tls.peet.ws/api/all` 对照）重新测了一遍，数据落在
`bench/detection/fixtures/chrome-stable.json`（ai-detect-loop 用的身份 fixture）：

| 项 | 真 Chrome 143–147 | 真 Chrome 159 | 是否变化 |
| --- | --- | --- | --- |
| JA4（带 SNI，HTTP/2） | `t13d1516h2_8daaf6152771_d8a2da3f94cd` | `t13d1518h2_8daaf6152771_4980c97edce0` | **变了**（non-GREASE 扩展数 16→18） |
| tls.peet.ws 复算 JA4 | 同上 | 同上（24 次本地抓包 + peet 全一致） | — |
| peetprint | `1d4ffe9b0e34acac0bd883fa7f79d7b5`（145） | `493a80d6a4267c7820685d29d92aa946` | 变了 |
| cipher（去 GREASE，15 个） | 4865…53 | 4865…53（逐项一致） | 没变 |
| extension 集合（去 GREASE） | 0,5,10,11,13,16,18,23,27,35,43,45,51,17613,65037,65281（16 个） | 在上面基础上多 `12e0`(4832, server_padding) 和 `ca34`(51764, trust_anchors) | 多了 2 个（`12e0` 只在 field trial 开启时发，见下） |
| supported_groups | 4588,29,23,24 | 4588,29,23,24 | 没变 |
| sigalgs（去 GREASE） | 0403,0804,0401,0503,0805,0501,0806,0601（8 个） | 2308,2309,2310,1027,2052,1025,1283,2053,1281,2054,1537（11 个） | **变了**（新增 ML-DSA 的 0904/0905/0906，且 159 把 GREASE 排到了第 1 位） |
| HTTP/2 SETTINGS / WINDOW_UPDATE / Akamai 指纹 | `1:65536;2:0;4:6291456;6:262144 \| 15663105 \| 0 \| m,a,s,p`（`52d84b11…`） | 同左 | 没变 |
| 导航头顺序 | `sec-ch-ua, sec-ch-ua-mobile, …` | 同左 | 没变 |
| Accept（document） | `…image/avif,image/webp,image/apng,*/*;q=0.8,…` | `…image/jxl,image/avif,image/webp,…` | 多了 `image/jxl` |

headless 跑出来的 UA 带 `HeadlessChrome/`，`sec-ch-ua` 也只剩 `"Chromium";v="159", "Not/A)Brand";v="8"`
（headless 不发 Google Chrome 品牌）；桌面稳定版的 reduced UA 仍是
`…Chrome/159.0.0.0 Safari/537.36`，fixture 里按 `chrome_fixture.py` 的模板记桌面值，
headless 实测到的头原样记在 `measured.real_sec_ch_ua_headers` 里备查。

### 结论：159 不新增 wreq 档位，UA 加权表就近沿用 143–147

- wreq-util 内置 profile 最高到 `Chrome148`，而且 `v132`–`v148` 全部复用同一份
  `v132::build_emulation`（`vendor/wreq-util/src/emulate/profile/chrome.rs`），发出的
  ClientHello 都是 143–147 那套（16 个扩展，不含 `12e0` / `ca34`），没有任何一档能对上
  159 的 `t13d1518h2_…_4980c97edce0`。
- 所以在 `CHROME_VERSIONS`（`device-profile`、`profile_gen.py`、`session.rs`）里加 159
  只会让 UA 说自己是 159、TLS 还是 143–147 的 ClientHello，反而造出一个新的不一致；
  本轮选择「就近沿用」：UA 加权表继续 143–147（映射出的 JA4 与真 Chrome 143–147 逐字符一致）。
- 等 wreq-util 升到带 159 ClientHello 的版本，再给 `chrome_emulation_profile` 加
  `159 => Profile::ChromeXXX` 并把 159 写进加权表；届时 `bench/detection/fixtures/chrome-stable.json`
  里已经存好 159 的 JA4 / peetprint / 扩展集，可直接当回归对照。

## 159 字节级差距实测与「不能对齐」的边界（CAPY-375，2027-01-02）

本轮在临时机 e043b9d7c006 用 `kernel_patch.py` 打过补丁的 Obscura 源码重新编了
`clienthello_dump`（`cargo build --profile release-dist -p obscura-net --features stealth
--example clienthello_dump -j4`），把当前指纹同时对着 145–147 的原始 `.bin` 和 159 的
档案（`bench/detection/fixtures/chrome-stable.json`）量了一遍。命令：

```sh
python3 tools/tls_fixture_diff.py --all-fixtures \
    --obscura-dump /root/obscura/target/release-dist/examples/clienthello_dump
python3 tools/tls_profile_diff.py \
    --profile bench/detection/fixtures/chrome-stable.json \
    --obscura-dump /root/obscura/target/release-dist/examples/clienthello_dump \
    --ua "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/159.0.0.0 Safari/537.36"
python3 tools/tls_acceptance.py \
    --obscura-dump /root/obscura/target/release-dist/examples/clienthello_dump \
    --profiles 10 --versions 145,146,147
```

### 145–147：仍然逐字节相等

- `tls_fixture_diff.py --all-fixtures`：**3/3 PASS**，145/146/147 三份 fixture 的
  canonical wire image 完全相同（`1b1879b8…`），`field_diffs` 为 **0 项**，
  JA4 都是 `t13d1516h2_8daaf6152771_d8a2da3f94cd`；extension order 每次都不同是预期
  （双方都洗牌），canonical 比较已把顺序当作集合处理。
- `tls_acceptance.py --profiles 10 --versions 145,146,147`：**30/30 PASS**
  （JA4 相等 + 字节级相等 + UA/Sec-CH-UA* 自洽），阶段 3 的「字节级 30/30」门线保持达标。

### 159：当前 ClientHello 与档案的逐项差异

`tls_profile_diff.py` 的实测输出（当前 ClientHello 16 个非 GREASE 扩展、8 个 sigalgs）：

| 项 | 159 档案（`chrome-stable.json`） | 当前 Obscura | 差异 |
| --- | --- | --- | --- |
| JA4 | `t13d1518h2_8daaf6152771_4980c97edce0` | `t13d1516h2_8daaf6152771_d8a2da3f94cd` | 不同（扩展数 18 vs 16，且 sigalgs 不同） |
| cipher（去 GREASE，15 个） | 4865…53 | 4865…53 | 相同 |
| supported_groups | 4588,29,23,24 | 4588,29,23,24 | 相同（GREASE 位置都是首位） |
| ALPN | `h2`, `http/1.1` | `h2`, `http/1.1` | 相同 |
| supported_versions | `GREASE,0304,0303` | `GREASE,0304,0303` | 相同（GREASE 值随机，比较时掩掉） |
| sigalgs（去 GREASE） | 2308,2309,2310,1027,2052,1025,1283,2053,1281,2054,1537 | 1027,2052,1025,1283,2053,1281,2054,1537 | **缺 3 个 ML-DSA：0x0904/0x0905/0x0906**；159 还在 sigalgs 首位放 GREASE，当前没有 |
| extension 集合 | 18 个（多 `12e0`、`ca34`） | 16 个（0,5,10,11,13,16,18,23,27,35,43,45,51,44cd,fe0d,ff01） | **缺 `0x12e0`(server_padding) 和 `0xca34`(trust_anchors)** |
| extension 顺序 | 每次乱序，GREASE 首尾 | 每次乱序，GREASE 首尾 | 形式相同；集合不同所以无意义 |
| JA3 | 每次握手都变（extension 乱序 + GREASE） | 每次握手都变 | 哈希都不可锁；159 的扩展集合比当前大 2 个，集合层面已不同 |
| ClientHello 长度 | CFT 159.0.8154.112 实测（带 ECH GREASE 随机长度）约 1.9–2.0 KB | 1783 B（本机抓包） | 篇幅差主要是 `ca34`(186 B 载荷) + `12e0`(2 B) + 3 个 sigalg(6 B) |
| HTTP/2 帧序 | SETTINGS `1:65536;2:0;4:6291456;6:262144`、WINDOW_UPDATE `15663105`、伪头 `m,a,s,p`、Akamai `52d84b11…` | 同左 | 相同（159 没改 HTTP/2 指纹） |
| Client Hints | 低熵 `sec-ch-ua`/`-mobile`/`-platform` 与 145–147 同一套结构，只有 major 变成 159 | 当前只生成 143–147 档；按 159 生成时结构和 UA 自洽 | 结构相同，但本轮不把 159 加入 UA 档（见下） |

> 补充：159 的实测本身有两个变体——`chrome-stable.json` 是 Chrome for Testing
> headless（没加 `--disable-field-trial-config`）抓的 18 扩展变体 JA4
> `t13d1518h2_…_4980c97edce0`；真实 Stable 159 在默认关闭 `AddTLSServerHandshakePadding`
> field trial 时只发 17 个非 GREASE 扩展（少 `12e0`），JA4 是
> `t13d1517h2_8daaf6152771_cb7bf5808d99`（用同一套 159 元数据去掉 `12e0` 可复算出来，
> 与外部 ClearCote 对 159.0.8154.33 的实测一致）。所以「159 目标」不是一个单一指纹。

### 为什么不能通过配置/补丁把 ClientHello 调到 159

1. **wreq/btls 没有暴露注入扩展的能力。** wreq 6.0.0-rc.29 的 `TlsOptions` 只有
   `extension_permutation`（只改顺序）、`curves_list`、`sigalgs_list`、`cipher_list`、
   `alps_use_new_codepoint` 等字段，没有自定义扩展入口；btls 0.5.6 的 Rust API 也没有
   `requested_trust_anchors` 绑定。`0x12e0` 在 btls-sys 0.5.6 自带的 BoringSSL
   （`tls1.h` / `ssl/`）里甚至没有常量；`0xca34` 只在 C 层有
   `SSL_CTX_set1_requested_trust_anchors`，Rust 侧调不到。
2. **`0xca34` 的载荷是 Chrome Root Store 的构建数据。** 159 实测载荷 186 B，且随 Chrome
   大版本/发布批次变化（公开实测 152 是 206 B、153 起 28 个 ID、159 是 186 B），不是
   一个可以写死的常量；`0x12e0` 又受 field trial 控制。即使硬塞进 BoringSSL，也只能对上
   某一台机器的某一次发布，不能作为稳定回归基线。
3. **ML-DSA 签名算法**（`0x0904/0x0905/0x0906`）可以通过 `sigalgs_list` 加，但只加它、
   不加 `ca34` 会把 JA4 变成一个新的、既不是 145–147 也不是 159 的字符串
   （`t13d1516h2_8daaf6152771_<其他>`），反而造出更可疑的不一致。
4. 所以本轮**不新增 159 档**：消费者侧 `CHROME_VERSIONS`（`profile_gen.py`、
   `rust/device-profile/src/lib.rs`、`rust/src/session.rs`）保持 143–147，
   `kernel_patch.py` 的 `chrome_emulation_profile` 保持 132–148 可用（159 的 UA 若被
   传进来会按 `chrome_major_of` 回落 Chrome145 预设），`CHROME_WIRE_JA4` 继续是
   145–147 的 `t13d1516h2_…_d8a2da3f94cd`。这也是「就近沿用旧档」：宁可 UA 说 147/145
   且 TLS 与真 Chrome 145–147 逐字节一致，也不要 UA 说 159 而 TLS 露馅。
5. 升级路径：等 wreq/btls 升到带 trust_anchors 发送能力 + ML-DSA sigalgs 的 BoringSSL，
   先补一份真实 159 的 `fixtures/tls/chrome-159.bin`（注意同时录 17/18 扩展两态），
   再给 `chrome_emulation_profile` 加 `159 => Profile::Chrome159` 并把 159 写进
   `CHROME_VERSIONS`。`tools/tls_profile_diff.py` 已经可以先对元数据档案做结构核对，
   抓到 `.bin` 后直接用 `tls_fixture_diff.py` 锁字节。

### 本轮前后数字

| 门线 | 改动前 | 改动后 |
| --- | --- | --- |
| `tls_fixture_diff.py --all-fixtures`（145/146/147） | 3/3 PASS，field_diffs 0，canonical 相等 | 3/3 PASS，field_diffs 0，canonical 相等（TLS 路径未改） |
| `tls_acceptance.py --profiles 10 --versions 145,146,147` | 30/30 PASS | 30/30 PASS |
| `tls_profile_diff.py` vs 159 档案 | 4 个结构差异（JA4 / sigalgs / extension_set / extension_count） | 同样 4 个差异（受上述限制，未强行改） |

新增工具 `tools/tls_profile_diff.py`：把「只有元数据、没有 `.bin`」的 Stable 档案也纳入
可复跑的对比，输出逐字段 diff；有 `.bin` 时仍以 `tls_fixture_diff.py` 的字节级门线为准。

## 收尾：Client Hints 单一事实源、Chrome 120–148 fixture、HTTP/2 帧序（CAPY-381，2027-01-02）

### 1. UA 与 Client Hints 单一事实源

- **Python**：`profile_gen.wire_claim(spec, os, major, build, patch, platform_version, arch, bitness)`
  现在是唯一生成器，一次产出 User-Agent + 全部 `Sec-CH-UA-*` + 4 个
  `Sec-CH-Prefers-*`（`Sec-CH-Prefers-Color-Scheme: "dark"`、
  `-Reduced-Motion` / `-Reduced-Data` / `-Reduced-Transparency: "no-preference"`）。
  `generate_profile` 与 `reclaim_chrome_major` 只调它；`validate_profile` 校验
  Prefers-* 与 UA / brands / OS 一致。
- **Rust**：`device_profile::WireClaim::generate(...)` 同样一次产出 UA 与全部 hints，
  `DeviceProfile` 带上四个 `sec_ch_prefers_*` 字段并参与校验；
  `device-profile --seed N --wire-claim` 输出 `{chrome_major, user_agent, hints}` 供跨语言互校；
  `to_compat_json` 的 `ua_client_hints` 带全 hint。
- **会话与引擎**：`session::Identity` 新增 `ua_client_hints`（来自
  `device_profile::wire_claim`），写进 `FASTINK_DEVICE_PROFILE.uaClientHints`；
  引擎 `ua_data()`（`NavigatorUAData`）与 obscura-net 的 `chrome_client_hints` 都先读这份
  map，只有引擎脱离设备档案单独运行时才回落 UA 推导。`getHighEntropyValues` 也返回
  prefers 四项。
- **端到端实测**：起 `fastink-engine --port 8901 --policy economy --engine-executable <patched obscura>` 渲染
  本地页面，页面里 `navigator.userAgentData.getHighEntropyValues([...])` 返回
  `uaFullVersion 145.0.7331.120`、`platformVersion 15.0.0`、`architecture x86`、`bitness 64`、
  `formFactors ["Desktop"]`、`prefersColorScheme "dark"`、`prefersReducedMotion/Data/Transparency "no-preference"`，
  与 UA 的 Chrome/145、brands 顺序及 `FASTINK_DEVICE_PROFILE.uaClientHints` 完全一致。
- **跨语言互校**：`tools/wire_claim_crosscheck.py --device-profile-bin rust/target/release/device-profile --seeds 10 --versions 143,144,145,146,147,148`
  实测结果：****70/70 通过**（Python 10 seed × 6 版本 = 60 条 + Rust 10 条）**（Python 10 seed × 6 版本 = 60 条 + Rust 10 条，每条检查 UA
  大版本、brands、platform、full version、prefers 与 UA/CH 是否自洽）。
- `CHROME_VERSIONS`（`profile_gen.py`、`rust/device-profile/src/lib.rs`、`rust/src/session.rs`）
  扩到 143–148。

### 2. TLS ClientHello fixture：Chrome 120 → 148（29 个）

- `fixtures/tls/chrome-<major>.bin` 从 3 个扩到 **29 个**（Chrome for Testing 120–148 每个大版本一个），
  每个带 `.json`（版本、JA4、sha256、cipher/extension/groups/sigalgs、JA4 变体）。
  抓取用 `tools/tls_fixtures/capture_chrome_clienthello.py`；Chrome < 135 的握手会同时出现两种
  JA4，用 `--allow-unstable` 取多数值并在 sidecar 里记下全部变体。
- **JA4 分界**：Chrome 143–148 都是 `t13d1516h2_8daaf6152771_d8a2da3f94cd`（与当前 wreq
  ClientHello 逐字节一致）；135–142 是同一 ClientHello 但 SHA 段不同；
  120–134 的扩展/sigalgs 与 135+ 不同（`…_02713d6af862` 等），只作历史基线，
  不纳入当前对齐口径。
- `tools/tls_fixture_diff.py --all-fixtures`（obscura-net 实际握手 vs 29 个 fixture）：**14/29 PASS**（Chrome 135–148 共 14 个大版本逐字节相等，canonical `1b1879b829b20820`；120–134 共 15 个是历史基线，结构不同、按设计不通过）
- `tools/tls_acceptance.py --profiles 10 --versions 143,144,145,146,147,148`
  （10 seed × 6 版本 = 60 组合，JA4 相等 + 字节级相等 + UA/Sec-CH-UA*/Prefers 自洽）：
  ****60/60 PASS****
- 结论不变：对外仍声称 Chrome 143–148；159 见上一节（`wreq/btls` 无 `0x12e0`/`0xca34`/ML-DSA）。

### 3. HTTP/2 帧序对齐

`tools/http2_wire_probe.py` 新增逐帧检查：Chrome 143–148 首波帧 =
`SETTINGS(1:65536;2:0;4:6291456;6:262144)` → 连接级 `WINDOW_UPDATE 15663105` →
`HEADERS`（flags `0x25`：`END_STREAM|END_HEADERS|PRIORITY`，**无 padding**，
priority `exclusive=true / depends_on=0 / weight=256`），没有独立 `PRIORITY` 帧、
没有流级 `WINDOW_UPDATE`，伪头顺序 `m,a,s,p`。实测：**PASS**（ALPN h2、SETTINGS `1:65536;2:0;4:6291456;6:262144`、WINDOW_UPDATE 15663105、伪头 masp、首波帧 `SETTINGS→WINDOW_UPDATE→HEADERS`、HEADERS flags `0x25` 无 padding、priority exclusive/weight 256、无 PRIORITY 帧；头序与 sec-ch-ua 148 品牌表逐项一致）

### 4. HTTP/3 仍默认关闭

引擎不发 `Alt-Svc`、不主动协商 h3；HTTP/3 的 QUIC ClientHello / transport parameters
与 `wreq` 的 HTTP/2 对齐是两套独立面，且当前 `wreq` 构建不含可用的 h3 emulation。
强行 advertise h3 会出现「UA 说是 Chrome、路径却是未对齐的 QUIC 指纹」的不一致，
因此按原设计保持关闭。

### 5. 本轮前 / 后数字

| 门线 | 改动前（main） | 改动后 |
| --- | --- | --- |
| TLS fixtures | 3 个（145–147） | **29 个（120–148）** |
| `tls_fixture_diff --all-fixtures` | 3/3 PASS | 14/29 PASS（135–148 全过，120–134 为历史基线） |
| `tls_acceptance`（10 seed × 声称版本） | 30/30（145–147） | 60/60 PASS（10 seed × 143–148） |
| UA/CH 单一事实源 | Python `_wire_claim` + Rust 分散推导，无 Prefers-*，无跨语言互校 | `wire_claim`/`WireClaim` 唯一生成器 + `uaClientHints` 贯通会话/引擎/HTTP 客户端 + `wire_claim_crosscheck.py` 70/70 |
| HTTP/2 帧序探针 | 只查 SETTINGS/WINDOW_UPDATE/伪头顺序/低熵 CH | 加查首波帧序、HEADERS flags/priority/无 padding、无 PRIORITY 帧 |
| 引擎回归 | — | `cargo test --locked` 80 项全过（fastink-engine 63 + device-profile 4 + profile 集成 13）；v8 行为探针 **67/67 pass**（`tools/v8_behavior_probe.py --base-url … --policy economy`，探针已扩到 67 项）；CreepJS **chromium false / 0% headless / 0% stealth / lies 0**（economy 与 stealth 两档均如此；like headless 6% 来自软件渲染身份，与 CAPY-382 基线一致） |
