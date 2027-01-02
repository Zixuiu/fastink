# 反回退门（anti-regression gates）

fastink 现在是单二进制单引擎：一个可执行文件 `fastink-engine`、一个引擎（Obscura 内核）。
这页记的是把这条线焊死的 CI 硬检查——三条门任意一条红就不准合，外加一条包名检查。

本轮交付不再以 Camoufox 进程存在为前提，Camoufox 只贡献 profile 分布数据（BrowserForge/fpgen 分布、seed 确定性、WebGL 采样表、MaskConfig 字段映射）。历史文档里「Camoufox 是历史对照臂」的说法保留，只作对照，不是交付物。

## 四条检查

| # | 检查 | 判定 | 谁跑 |
| --- | --- | --- | --- |
| 1 | 进程里不许有 camoufox / firefox | `ps -eo comm,args \| grep -Ei 'camoufox\|firefox' \| grep -v grep` 有输出即红 | CI `binary-guard`（构建后）、本地随时 |
| 2 | 二进制不许链接 Gecko 运行时 | `ldd <binary> \| grep -Ei 'mozjs\|libxul\|camou'` 有输出即红 | CI `binary-guard`（构建后）、本地随时 |
| 3 | Rust 源码不许拉外部浏览器 / 直接 exec | `grep -rnE 'Command::new\([^)]*(camoufox\|chromium\|google-chrome\|chrome\|firefox\|playwright)\|execve\|playwright' rust/src rust/device-profile` 命中即红 | CI `source-guard`、本地随时 |
| 4 | Cargo 包名 / bin 名不许含 camoufox | `Cargo.toml` 的 `name = "…camoufox…"` 命中即红 | CI `source-guard`、本地随时 |

四条都写在 `scripts/anti-regression.sh` 里，CI 只调用这个脚本，所以本地复跑和 CI 走的是同一份代码。

## CI 触发条件

workflow：`.github/workflows/anti-regression.yml`（`name: anti-regression`），触发于：

- `push` 到 `main`
- `pull_request` 目标分支为 `main`
- `workflow_dispatch`（手动点）

作业：

- **`source-guard`**（ubuntu-latest，约 10 秒）：checkout 后直接跑检查 3 和检查 4，不编译。
- **`binary-guard`**（ubuntu-latest，约 5–10 分钟）：`cargo build --release --locked`（在 `rust/` 下，带 rust-cache），然后用 `scripts/anti-regression.sh find-binary` 找到刚编出来的二进制（优先 `rust/target/release/fastink-engine`），再在 runner 上跑检查 2（`ldd`）和检查 1（`ps`）。

任意一条红 = 这个 PR 不许合。合进 `main` 的提交也跑同一套检查。

> 注：仓库目前没开 GitHub 分支保护（crew 线程直接推 `main`）。这三条门靠 CI 红灯 + 合入前先看 CI 执行；如果要 GitHub 层强制拦，需要给 `main` 开 required status checks（会同时拦住直接推 main，得先改流程）。

## 本地复跑命令

在仓库根目录（永久机不许编译，本地复跑用临时机上已经编好的二进制）：

```sh
# 检查 3：源码（不用编译，任何机器都能跑）
bash scripts/anti-regression.sh source

# 检查 4：Cargo 包名 / bin 名
bash scripts/anti-regression.sh package-name

# 检查 1：进程
bash scripts/anti-regression.sh ps

# 检查 2：二进制依赖（先找二进制，再 ldd）
bash scripts/anti-regression.sh ldd "$(bash scripts/anti-regression.sh find-binary)"

# 四条一起跑（二进制自动找；找不到就跳过 ldd 并提示）
bash scripts/anti-regression.sh all

# 也可以直接照原样手敲三条
ps -eo comm,args | grep -Ei 'camoufox|firefox' | grep -v grep && exit 1
ldd rust/target/release/fastink-engine | grep -Ei 'mozjs|libxul|camou' && exit 1
grep -rnE 'Command::new\([^)]*(camoufox|chromium|google-chrome|chrome|firefox|playwright)|execve|playwright' rust/src rust/device-profile && exit 1
```

> 2027-01-02 起检查 3 的正则从只认 `camoufox` / `execve` / `playwright` 放宽为同时拦面向 `Command::new(...)` 的 `chromium` / `google-chrome` / `chrome` / `firefox` / `playwright`，避免 Rust 源码里 `Command::new("chromium")` 这类拉起外部浏览器的写法绕过门。当前 main 上 `rust/src` 的 `Command::new` 只有 python、`/bin/true`、引擎自身（`worker/engine.rs`）、`current_exe()`（`browser.rs`）与可选 cfsolve（`l2_cfsolve.rs`），命中数为 0。

## 包名现状（CAPY-324）

CAPY-324 把 Cargo 包名与 bin 名从 `camoufox-replay` 改成 `fastink-engine`（提交 `08aac67`，合入 main `7c61146`）。

- 2027-01-02 起 `rust/Cargo.toml` 的 `[package] name` 是 `fastink-engine`，`rust/Cargo.lock` 已同步。
- 检查 4（`package-name`）已转绿：commit `7c61146` 的 CI run `53225168174` 里 `source-guard` 与 `binary-guard` 两个 job 都是 success（Captain artifacts `reports/CAPY-347.md`）。
- 另一个仓库内的包名：`browser-shell/Cargo.toml` 是 `fastink-browser`，`rust/device-profile/Cargo.toml` 是 `device-profile`，都不含 camoufox。
- `rust/device-profile/Cargo.toml` 的 `description` 里出现 Camoufox 字样是允许的：它只说明数据来源（BrowserForge/Camoufox 指纹网络），检查 4 只看 `name`。

## bench/detection 与本页的关系

`bench/detection/` 存五个检测页（CreepJS / BrowserScan / FingerprintJS / bot.sannysoft / AmIUnique）的**结构化红项 JSON**，按 seed × site × verdict 落在 `bench/detection/results/`。那是「测得怎么样」的口径；本页只负责「不许回退成 camoufox 进程」的硬门。两者一起看：门是绿的，bench 里红项也要逐项收敛。
