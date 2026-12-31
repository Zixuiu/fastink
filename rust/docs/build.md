# 编译 Obscura 与 FastInk

## 机器与限制

- 编译一律放在临时机（Altare Go，Debian 13）上跑：cgroup 只给 4 vCPU / 8 GB。
- 永久云电脑只有约 1.25 核 / 4 GB，只做改代码、读文件这类轻活，不要在上面编译。
- 同一台临时机同一时间只跑一个 cargo 编译，等它结束再起下一个。
- 并发只开 `-j 4`（`build.sh` 默认 `JOBS=4`）；不要用 `-j 16` / `-j 32`。2026-12-31 五条线程同时在 67db 上 `-j 16` 编译，把机器压到 Capy 掉线。
- 编译前先 `cat /proc/loadavg` 看负载；负载高就先等一等。
- 临时机 12 小时到期会被清空，每完成一步就把改动 `git push` 到 GitHub 分支，不要只留在临时机上。

## Obscura 内核

```sh
cd /root/obscura
bash /path/to/fastink/rust/obscura-kernel/build.sh --patch
```

`--patch` 会先跑 `kernel_patch.py` 和 `font_patch.py`，再编译。等价的两条命令是：

```sh
cargo build --profile release-dist -p obscura-cli --bins --features render,stealth,native-webgl -j 4
cargo build --profile release-dist -p obscura-webgl --bin obscura-webgl-helper -j 4
```

产物在 `/root/obscura/target/release-dist/obscura`。

## FastInk Rust 服务

```sh
cd /path/to/fastink/rust
cargo build --locked --release
cargo test --locked
```

产物在 `rust/target/release/camoufox-replay`。
