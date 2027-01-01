# Third-Party Notices

FastInk 自身代码按根目录 [LICENSE](LICENSE)（MIT）发布。但仓库里有一部分**出自第三方项目的分布数据、参数表和补丁上下文**，它们仍归各自上游项目的许可证管辖；本文件逐项说明来源、许可证、用到的部分，以及我们不分发其二进制。

完整许可证原文见 [licenses/Apache-2.0.txt](licenses/Apache-2.0.txt) 与 [licenses/MPL-2.0.txt](licenses/MPL-2.0.txt)。

| 上游项目 | 许可证 | 我们用到的部分 | 分发二进制？ |
| --- | --- | --- | --- |
| [daijro/browserforge](https://github.com/daijro/browserforge)（BrowserForge 2.0.1） | Apache License 2.0 | 指纹分布贝叶斯网络（`fingerprint.json.gz`，格式 `browserforge-network/1`）裁剪后的子集，即 `rust/device-profile/data/browserforge.json.gz`；`profile_gen.py` 里的分布配比参照其真实比例 | 否 |
| [daijro/camoufox](https://github.com/daijro/camoufox)（现名 Camoucat） | Mozilla Public License 2.0 | 按 GPU 条目内嵌的 WebGL 参数采样表（随上面的分布数据一起引入）；指纹分布 / 伪装思路与字段映射作为算法参照 | 否 |
| [h4ckf0r0day/obscura](https://github.com/h4ckf0r0day/obscura) | Apache License 2.0 | `rust/obscura-kernel/patches/*.patch` 是针对上游源文件的补丁（含上游上下文行）；`kernel_patch.py` / `font_patch.py` 在构建时修改 Obscura 源码；发布版 `obscura-*` 引擎二进制是修改后的 Obscura 构建 | 仓库内不放其源码/二进制；发布产物是修改后的构建 |

## 1. BrowserForge 2.0.1 — Apache-2.0

- 来源：<https://github.com/daijro/browserforge>，版本 2.0.1，数据文件 `browserforge/data/fingerprint.json.gz`（模型标识 `browserforge-network/1`）。该模型本身可追溯到 [Apify fingerprint-suite](https://github.com/apify/fingerprint-suite)（Apache-2.0）的公开贝叶斯分布。
- 我们用到的部分：
  - `rust/device-profile/data/browserforge.json.gz`：由 `rust/device-profile/tools/convert_browserforge.py` 从 `fingerprint.json.gz` 裁剪得到，只保留 `DeviceProfile` 消费的节点及其父节点闭包，并把 `webgl` 节点压缩为 `vendor` / `renderer` / `version` / `extensions` / `params`。按 Apache-2.0 第 4(b) 条，这是一份**已修改**的作品，修改内容就是上述裁剪与字段压缩。
  - `profile_gen.py` 中的 OS / GPU / 分辨率 / locale / 字体分布配比，参照 BrowserForge 的真实世界比例（数据表为本仓库自行整理的数值，不含 BrowserForge 代码）。
- 不分发二进制：仓库与发布包都不包含 BrowserForge 的 Python 包、Node 包或其任何产物，只分发裁剪后的静态分布数据。
- 许可证全文：`licenses/Apache-2.0.txt`（上游 LICENSE 原文）。

## 2. Camoufox / Camoucat — MPL-2.0

- 来源：<https://github.com/daijro/camoufox>（仓库现已更名 Camoucat），MPL-2.0。
- 我们用到的部分：
  - WebGL 参数采样表：每个 GPU 条目的 WebGL 参数取值表（见 `rust/device-profile/data/browserforge.json.gz` 中 `webgl` 节点的 `params`），Camoufox 使用同一份指纹分布网络与采样表。
  - 伪装思路与分布映射：`profile_gen.py` / `rust/src/worker/spoof_identity.js` 中的 OS、GPU、字体、Speech voices、媒体设备等分布表，以及 `rust/obscura-kernel/kernel_patch.py` 的 Canvas / 音频噪点、时区、字体等补丁算法，是与 Camoufox / Camoucat 的行为对齐后自行实现的（详述见 `rust/docs/spoof-camoufox.md`）。
- 不分发二进制：仓库里没有 Camoufox / Camoucat / Firefox 的任何可执行文件、`.so` 或安装包，运行时也不启动它们；`ps` 里不会出现 `camoufox` / `firefox` 进程（见 CONTRIBUTING 的硬性条款与 README 验收线）。
- 许可证全文：`licenses/MPL-2.0.txt`（上游 LICENSE 原文）。MPL-2.0 是文件级 copyleft：我们只使用了数据和算法思路，仓库内没有 Camoufox 源文件，故不会把本仓库的 MIT 文件传染成 MPL。

## 3. Obscura — Apache-2.0

- 来源：<https://github.com/h4ckf0r0day/obscura>，Apache-2.0。
- 我们用到的部分：
  - 仓库**不内嵌** Obscura 源码；`rust/obscura-kernel/build.sh` 指向外部检出目录（默认 `/root/obscura`）。
  - 但 `rust/obscura-kernel/patches/debugger-domain.patch`、`debugger-pause-step.patch` 是相对上游文件（`crates/obscura-cdp/src/dispatch.rs`、`crates/obscura-js/src/debugger.rs`）的统一 diff，包含上游代码的上下文行；`kernel_patch.py`、`font_patch.py` 同样在构建时向内嵌上游文件注入补丁。
  - GitHub Release 里的 `obscura-*` 引擎二进制是**修改后的 Obscura 构建**。按 Apache-2.0 第 4(b) 条，这里说明改动内容：全部改动也就是 `rust/obscura-kernel/kernel_patch.py`、`font_patch.py` 与 `patches/*.patch` 所应用的内容（种子化 Canvas/音频噪声、WebGL 软件渲染身份、时区与 locale、speech voices、字体度量、Debugger 域支持等）。
- 分发形式：只通过 Release 分发编译产物，本仓库不分发未修改的上游包。
- 许可证全文：`licenses/Apache-2.0.txt`（与 BrowserForge 同一份 Apache-2.0 文本）。

## 4. 构建期第三方依赖（未内嵌）

- Rust crate（`rust/Cargo.lock`、`rust/device-profile/Cargo.lock`、`browser-shell/Cargo.lock`）与 Python 包（`requirements.txt`，如 Playwright、psutil）在构建/安装时从 crates.io、PyPI 获取，不随本仓库分发；它们各自按自己的许可证授权。
- 检测站与基准脚本只访问公开网页，不内嵌这些站点的代码或数据。

## 维护约定

- 凡新增/更新第三方数据、参数表或补丁，同一次提交里必须同步更新本文件：来源项目、许可证、用到的部分、是否分发二进制。
- 不要删除或改写上游许可证文本；`licenses/` 下的原文只允许替换为上游发的新版全文。
