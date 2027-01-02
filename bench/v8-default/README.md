# 默认 JS 引擎切到 V8（W3）

`v1.json` 是 `engine-js-v8`（deno_core / V8 14.5）成为 `rust/Cargo.toml` 默认 feature 之后，
默认 release 构建与回归探针的实测记录。

## 前后对照

| 项 | 基线（默认 QuickJS / rquickjs） | 现在（默认 V8 / deno_core） |
| --- | --- | --- |
| 默认 release 二进制 | 19,550,320 字节 | **85,516,704 字节**（×4.37，+65,966,384） |
| `cargo test --release --locked` | 63 项通过 | **96 项通过 / 0 失败**（含 7 项 transform 沙箱测试） |
| V8 行为探针 | 67/67 | **67/67** |
| 身份面探针 | 47/47 | **47/47** |
| CreepJS | chromium false / 0% / lies 0 | **chromium false / like headless 0% / headless 0% / stealth 0% / lies 0** |

## 复现

```sh
cd rust
flock /tmp/cargo-build.lock -c 'cargo build --release --locked -j2'
flock /tmp/cargo-build.lock -c 'cargo test --release --locked -j2'

target/release/fastink-engine --port 18851 --policy stealth \
  --engine-executable /root/obscura/target/release-dist/obscura \
  --engine-stealth --spoof identity --workers 1 --idle-seconds 900 \
  --cache-ttl-seconds 0 --no-prewarm

python3 tools/v8_behavior_probe.py --base-url http://127.0.0.1:18851 --policy stealth
python3 tools/device_profile_surface_probe.py \
  --binary /root/obscura/target/release-dist/obscura \
  --profile tools/device-profile-surface-sample.json --stealth
python3 bench/detection/run_matrix.py --service stealth=http://127.0.0.1:18851 --only creepjs
```

## 说明

- 体积从 19.5 MB 涨到 85.5 MB，是同一份 V8 静态库进了第二个二进制，属预期；构建耗时从分钟级
  涨到冷编约 21 分钟（`-j2`，含 deno_core / V8 / boringssl）。
- 探针数字是浏览器引擎侧回归，不因 transform 沙箱换引擎而变；本轮同时确认 V8 路径下的
  `extract.rs` 单元测试（形状校验、HTML 透传、看门狗终止、输出上限）全绿。
- 临时机 e8b8efc63863 容器限 4 核，构建套 `flock` 与 `-j2`；同机还有另一条 obscura 编译，
  墙钟时间含等锁。
