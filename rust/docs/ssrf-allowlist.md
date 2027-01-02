# SSRF 私网白名单 `OBSCURA_SSRF_ALLOWLIST`

对应问题：`obscura fetch http://<本机/内网地址>` 默认被 SSRF 守卫拦下，只能整进程加
`--allow-private-network`（或 `OBSCURA_ALLOW_PRIVATE_NETWORK=1`）才能放行——等于对整个过程
关掉守卫。现在多了一个**只放行指定目标**的配置项，默认行为不变。

## 配置项

环境变量 `OBSCURA_SSRF_ALLOWLIST`，逗号分隔，每一项可以是：

| 写法 | 例子 | 含义 |
| --- | --- | --- |
| 单个 IP | `127.0.0.1`、`::1` | 只放行这一个地址 |
| CIDR 网段 | `10.0.0.0/8`、`192.168.0.0/16`、`fd00::/8` | 放行该网段（v4 / v6 均可） |
| 主机名 | `localhost`、`proxy.internal` | 放行该域名本身，以及它解析出来的地址 |

用法：

```bash
# 只放行本机渲染服务
OBSCURA_SSRF_ALLOWLIST=127.0.0.1 obscura fetch http://127.0.0.1:8793/health

# 放行云电脑代理所在网段 + 一个内网主机名
export OBSCURA_SSRF_ALLOWLIST=10.66.0.0/16,proxy.internal
obscura fetch http://proxy.internal:8080/
```

## 默认安全性

- 变量不设或为空：SSRF 拒绝集**完全不变**——回环、RFC1918 私网、链路本地
  （含 `169.254.169.254` 云元数据）、CGNAT、组播、文档网段、IPv6 ULA 等照旧全部拦下。
- 设了白名单只对**列出的目标**生效：没列出的私网地址、云元数据地址照旧被拦。
- `--allow-private-network` / `OBSCURA_ALLOW_PRIVATE_NETWORK=1` 仍然是整进程开关，没有变成默认值；
  白名单不是它的替代品被默认打开，而是同一条守卫链上的细粒度豁免。
- 守卫对所有出口一致：reqwest 传输、`--stealth` 的 wreq 传输、渲染器图片/字体同步加载、
  JS `fetch` / XHR、重定向每一跳，都走同一个 `is_forbidden_ip`（`obscura-ssrf` crate）。
  主机名形式的 URL 检查（`localhost` 等）也接受白名单里列出的主机名。
- 主机名条目会被解析成地址再比对（结果缓存，最多 64 条），解析不到的条目视为不匹配。
- 云元数据 / 链路本地地址**永不放行**：`169.254.0.0/16`（含 AWS/GCP/Azure IMDS
  `169.254.169.254`、ECS `169.254.170.2`）、阿里云 `100.100.100.200`、`192.0.0.192`、
  Azure WireServer `168.63.129.16`、IPv6 IMDS `fd00:ec2::254` 与 IPv6 链路本地地址在
  引擎侧 `is_forbidden_ip` 中**先于白名单**判定，即使写进 `OBSCURA_SSRF_ALLOWLIST`
  （含 `169.254.0.0/16`、`0.0.0.0/0` 这类网段）也照样拦下；IPv4-mapped 形式
  （`::ffff:169.254.169.254`）同样拦。

## 服务侧策略（`rust/src/ssrf.rs`）

fastink-engine 服务进程自己还有一份同语义的策略 `rust/src/ssrf.rs`（`Policy`），与引擎侧共用同一个
`OBSCURA_SSRF_ALLOWLIST` 环境变量（同样支持单个 IP、CIDR 与主机名，主机名条目解析后比对）：

- 默认拒绝回环、RFC1918 私网、链路本地、CGNAT、组播、文档网段、IPv6 ULA 等；只有列进白名单的目标放行。
- 云元数据地址（5 个 v4，含 Azure WireServer `168.63.129.16`，+ 1 个 v6）**永不因白名单放行**：
  `check_ip` 先判元数据再判白名单；拒绝集另含 `192.88.99.0/24`。
- 作用于服务侧出口：`/render`（`service.rs` 渲染入口）、`/dom/query`（static 与 live 两种后端，
  含 MCP `dom_query` 入口）、`/page/navigate`（`service.rs` 页面控制导航）与 L1 HTTP 客户端
  （`l1_http.rs` 每一跳）；命中即返 403 `BlockedBySSRF`，请求不会进 worker。
- DNS 解析失败 **fail-closed**：域名解析报错或返回空地址一律视为被拦，错误信息写明
  `DNS resolution failed for <host>`；`localhost.` 这类带尾点主机名按本地主机名处理。
- `/render` 拒绝带 `userinfo`（`user:pass@`）的 URL，日志只记录
  `scheme://host:port/path`，query 统一打码为 `?<redacted>`。
- `OBSCURA_ALLOW_PRIVATE_NETWORK` 仍是整进程开关，默认关；它不等于白名单，默认行为不变。

## 实现位置

`rust/obscura-kernel/kernel_patch.py` 的 `apply_ssrf_allowlist()`（幂等），对上游客服源码做 5 处改动：

1. `crates/obscura-ssrf/src/lib.rs`：新增 `OBSCURA_SSRF_ALLOWLIST` 解析与
   `ssrf_allowlist_allows_ip` / `ssrf_allowlist_allows_host`；`is_forbidden_ip` 先判
   `ssrf_always_forbidden_ip`（云元数据、链路本地、Azure WireServer），命中直接拦，
   再看白名单，最后走原拒绝集 `is_forbidden_ip_denied`（IPv4-mapped / NAT64 / 6to4 /
   Teredo 里的内嵌 v4 照样受白名单约束；白名单网段匹配前先解包 IPv4-mapped）。
2. `crates/obscura-net/src/client.rs`：导出 `ssrf_allowlist_allows_host`；`validate_url` 的
   `localhost` 域名检查接受白名单里列出的主机名。
3. `crates/obscura-net/src/lib.rs`：重导出该函数供 `obscura-js` 使用。
4. `crates/obscura-js/src/ops.rs`：`validate_fetch_url` 的域名检查同样接受白名单主机名。

## 单测

测试在 `crates/obscura-ssrf/src/lib.rs` 末尾的 `mod ssrf_allowlist_tests`（随补丁注入上游源码），
覆盖四类情形：

| 用例 | 断言 |
| --- | --- |
| `default_without_allowlist_keeps_private_networks_blocked` | 不配白名单时 `127.0.0.1` / `10.1.2.3` / `localhost` 都不放行 |
| `allowlist_matching_entry_lets_the_destination_through` | 命中 IP、CIDR、IPv6、主机名（大小写、尾部点不敏感）时放行 |
| `allowlist_does_not_widen_to_unlisted_addresses` | 白名单 `10.99.0.0/16` 不会放行 `10.98.0.1`、`127.0.0.1`、`169.254.169.254`、其他域名 |
| `hostname_entry_covers_what_it_resolves_to` | `localhost` 条目覆盖 `127.0.0.1`，但不覆盖 `10.0.0.1` |
| `env_allowlist_lifts_the_guard_only_for_listed_destinations` | 设环境变量后只放行列出的地址（含 `::ffff:` 映射形式），相邻私网与云元数据仍被拦；白名单写 `169.254.169.254` / `169.254.0.0/16` / `0.0.0.0/0` / `168.63.129.16` 时元数据与 WireServer 仍被拦；变量清空后恢复默认拦截 |
| `metadata_and_link_local_stay_blocked_even_when_allowlisted` | 白名单显式列出元数据 / 链路本地 / Azure WireServer / 阿里云元数据 / `::ffff:169.254.169.254`，`ssrf_allowlist_allows_ip_in` 与 `ssrf_always_forbidden_ip` 都拒 |
| `ipv6_metadata_and_link_local_stay_blocked_even_when_allowlisted` | 白名单写 `fd00:ec2::254` / `fe80::/10` / `::/0` 时 IPv6 元数据与链路本地仍拒，公网 IPv6 不受影响 |

实测（补丁后的上游源码，`cargo test -p obscura-ssrf`，`-j2` 并排队在 `/tmp/cargo-build.lock`，2027-01-02 复核）：

```
running 7 tests
test ssrf_allowlist_tests::allowlist_does_not_widen_to_unlisted_addresses ... ok
test ssrf_allowlist_tests::allowlist_matching_entry_lets_the_destination_through ... ok
test ssrf_allowlist_tests::default_without_allowlist_keeps_private_networks_blocked ... ok
test ssrf_allowlist_tests::env_allowlist_lifts_the_guard_only_for_listed_destinations ... ok
test ssrf_allowlist_tests::hostname_entry_covers_what_it_resolves_to ... ok
test ssrf_allowlist_tests::ipv6_metadata_and_link_local_stay_blocked_even_when_allowlisted ... ok
test ssrf_allowlist_tests::metadata_and_link_local_stay_blocked_even_when_allowlisted ... ok
test result: ok. 7 passed; 0 failed
```

注意 `0.0.0.0/0` 是通配网段：它放行普通地址（如 `127.0.0.1`），只有永远禁止的云元数据 / 链路本地地址仍被拦。
