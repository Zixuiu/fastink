# 引擎升级与回滚 Runbook（永久机）

## 过渡版：v5-legacy-obscura — obscura + fastink-engine 到 obscura-20270102-4e7efec-legacy（main 4e7efec）

> **这是过渡版，不是「最新」正式版。** 它仍是旧架构：服务端 `fastink-engine` 走外置 `obscura` 进程，引擎由上游 obscura 干净树 + `rust/obscura-kernel/*.py` 的 Python 补丁（kernel / font / layout / memory / perf）编出。W1（CAPY-396 身份原生）合入后要按最新 main 重编再挂正式版；本节二进制留作过渡期部署/回滚用，生产基线仍是已部署的 v4。

这一节把**引擎和服务端两个二进制一起换**（`/opt/obscura/obscura` 与 `/root/.capy/work/fastink-bin/fastink-engine`），基线 main 提交 `4e7efec`。永久机只下载、替换、重启，**不编译**。

- Release（prerelease）：<https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-4e7efec-legacy>
- `obscura-linux-x64-6ae1f695`：88,177,744 字节，sha256 `6ae1f69532c8d2a21a311c79e08399b81eb25cc4824558f7d4cd928b2d94d521`
- `fastink-engine-linux-x64-5303ef53`：19,786,392 字节，sha256 `5303ef5391f18d4515d415466cbb225f56b3b2afe14ea856a0ec16ebcd6302a6`
- 说明文件：`obscura-20270102-4e7efec-notes.md`（同一 Release）
- 本版内含：CAPY-389（页面级 getter 消费 device-profile 新字段）、CAPY-382（三张分布表 + coherence 闸门 + 会话不变量）、CAPY-372（字体度量快速路径）、CAPY-368（Kasada 拒绝页解压 + 干净 409）、CAPY-386（AI 闭环 / 数据集 / Chrome 跟版）、CAPY-383（benchmark 矩阵 + README 表 + reproduce.sh）、CAPY-379（V8 67 项探针 + 原生 NetworkInformation + 品牌校验）、#91（CLI / MCP / Python 绑定）。
- 验收（临时机 e043b9d7c006，2027-01-02，同一轮）：`cargo test --locked -j4` **63 passed / 0 failed**；V8 行为探针（stealth 实例 `/render`）**67/67**；`tools/device_profile_surface_probe.py --stealth` 样例 profile **47/47**；CreepJS stealth 实例 `chromium: false`、`0% like headless`、`0% headless`、`0% stealth`，lies **0**；`rust/memory_pss.py`（stealth，10 profile 轮转 example.com/example.org）稳态 p95 **50.3 MiB**、峰值 p95 **75.9 MiB**；Release 资产回取 sha256 一致。
- 未过的一项：browserleaks fonts 本轮渲染时字体扫描没在 15 秒窗口内回填指纹格（Font Metrics / Unicode Glyphs 两格为空）。同机同条件换上一版 v4 二进制（e00706ae）复现同样现象，不是本版回归；引擎字体快速路径实测有效（同页 200 次 font-family 探测 98 ms，约 0.49 ms/次，旧路径 2–10 ms/次）。疑与当时临时机宿主 load 60–110 有关，下一版低负载时复测。

### 1. 下载到临时目录

私有仓库的 Release 资产要带 token（从 `/root/.config/ck-git/github.com.token` 读，经 0600 的 curl 配置传，不进命令行、不打印）：

```sh
umask 077
CFG=/tmp/gh-curl.cfg
printf 'header = "Authorization: Bearer %s"\n' "$(cat /root/.config/ck-git/github.com.token)" > "$CFG"
TMP=$(mktemp -d /tmp/fastink-dl.XXXXXX)
curl -sSL -K "$CFG" -o "$TMP/obscura-linux-x64-6ae1f695" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-4e7efec-legacy/obscura-linux-x64-6ae1f695
curl -sSL -K "$CFG" -o "$TMP/fastink-engine-linux-x64-5303ef53" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-4e7efec-legacy/fastink-engine-linux-x64-5303ef53
rm -f "$CFG"
ls -l "$TMP"   # 88177744 + 19786392 字节
```

### 2. 校验 sha256

```sh
printf '%s  %s\n' \
  6ae1f69532c8d2a21a311c79e08399b81eb25cc4824558f7d4cd928b2d94d521 "$TMP/obscura-linux-x64-6ae1f695" \
  5303ef5391f18d4515d415466cbb225f56b3b2afe14ea856a0ec16ebcd6302a6 "$TMP/fastink-engine-linux-x64-5303ef53" | sha256sum -c -
```

两行都是 `OK` 才继续；不匹配就删掉临时目录，别动线上二进制。

### 3. 备份旧二进制并替换两个

```sh
cp -p /opt/obscura/obscura /opt/obscura/obscura.bak-$(date +%m%d-%H%M)
install -m 0755 "$TMP/obscura-linux-x64-6ae1f695" /opt/obscura/obscura.new
sync
mv -f /opt/obscura/obscura.new /opt/obscura/obscura
sha256sum /opt/obscura/obscura    # 6ae1f695...

cp -p /root/.capy/work/fastink-bin/fastink-engine /root/.capy/work/fastink-bin/fastink-engine.bak-$(date +%m%d-%H%M)
install -m 0755 "$TMP/fastink-engine-linux-x64-5303ef53" /root/.capy/work/fastink-bin/fastink-engine.new
sync
mv -f /root/.capy/work/fastink-bin/fastink-engine.new /root/.capy/work/fastink-bin/fastink-engine
sha256sum /root/.capy/work/fastink-bin/fastink-engine   # 5303ef53...
rm -rf "$TMP"
```

### 4. 重启 8793 并自检

```sh
pkill -f '/root/.capy/work/fastink-bin/fastink-engine --port 8793' || true
sleep 2
bash /root/oc/restart-fastink.sh
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8793/api/health   # 200
curl -s http://127.0.0.1:8793/stats | python3 -m json.tool | head -30    # engine=obscura, running=true
ps -eo args | grep 'fastink-engine --port 8793'
```

启动参数与下一节相同（`--port 8793 --policy economy --engine-executable /opt/obscura/obscura --engine-stealth --spoof identity --workers 1 --idle-seconds 900 --targets /root/.capy/work/fastink-bin/targets.json`）。10 秒内 `/api/health` 不回 200，就把两个 `.bak-*` 换回去再重启，别留在半升级状态。


## 当前生产基线：上线包 v4 — obscura + fastink-engine 一起换到 obscura-20270102-e9d52df（CAPY-374 阶段1 清理）

这一节把**引擎和服务端两个二进制一起换**（`/opt/obscura/obscura` 与 `/root/.capy/work/fastink-bin/fastink-engine`），基线 main 提交 `e9d52df`。永久机只下载、替换、重启，**不编译**。

- Release：<https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-e9d52df>
- `obscura-linux-x64-e00706ae`：87,768,144 字节，sha256 `e00706ae1811208d3948830b4f2a55b123e4228c733dc5401fa8fd728592fb74`
- `fastink-engine-linux-x64-2daa492c`：19,459,600 字节，sha256 `2daa492c6f0d761da74253b53970d89f224eedc10847d45ab46aeffa20d33820`
- 说明文件：`obscura-20270102-e9d52df-notes.md`（同一 Release）
- 本版内含：CAPY-374 阶段 1 清理 `51b21c9`（删页面侧 `spoof_identity.js` 与 `spoof.rs`，`kernel_patch.py` 去掉 Firefox WebGL JS 伪装整块）、`9155fe6` 的 `/render` `settle_ms` 与 V8 探针 locale 口径修复。
- 引擎是**上游 obscura 干净树** `d7f03a4` 重新跑 `build.sh --patch` 整编的产物（旧脏树会被幂等补丁跳过、残留 Firefox JS 伪装）；已确认补丁后 `bootstrap.js` 里 `_obscuraWebGLFFParams` / `_obscuraWebGLExtensions2FF` 计数为 0。
- 验收（临时机 065ae2b054b3，2027-01-02）：V8 探针（固定 en-US 身份）**50/50**；CreepJS stealth 实例 `chromium: false`、like headless / headless / stealth 全 **0%**、lies **0**；browserleaks fonts 出表（Unicode Glyphs `273c4817`、U+20B9 `891,2100`，无退化）；`rust/memory_pss.py`（stealth，10 profile × 5 页）稳态 p95 **66.5 MiB**、峰值 p95 **102.6 MiB**；Release 资产回取 sha256 一致。

### 1. 下载到临时目录

私有仓库的 Release 资产要带 token（从 `/root/.config/ck-git/github.com.token` 读，经 0600 的 curl 配置传，不进命令行、不打印）：

```sh
umask 077
CFG=/tmp/gh-curl.cfg
printf 'header = "Authorization: Bearer %s"\n' "$(cat /root/.config/ck-git/github.com.token)" > "$CFG"
TMP=$(mktemp -d /tmp/fastink-dl.XXXXXX)
curl -sSL -K "$CFG" -o "$TMP/obscura-linux-x64-e00706ae" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-e9d52df/obscura-linux-x64-e00706ae
curl -sSL -K "$CFG" -o "$TMP/fastink-engine-linux-x64-2daa492c" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-e9d52df/fastink-engine-linux-x64-2daa492c
rm -f "$CFG"
ls -l "$TMP"   # 87768144 + 19459600 字节
```

### 2. 校验 sha256

```sh
printf '%s  %s\n' \
  e00706ae1811208d3948830b4f2a55b123e4228c733dc5401fa8fd728592fb74 "$TMP/obscura-linux-x64-e00706ae" \
  2daa492c6f0d761da74253b53970d89f224eedc10847d45ab46aeffa20d33820 "$TMP/fastink-engine-linux-x64-2daa492c" | sha256sum -c -
```

两行都是 `OK` 才继续；不匹配就删掉临时目录，别动线上二进制。

### 3. 备份旧二进制并替换两个

```sh
cp -p /opt/obscura/obscura /opt/obscura/obscura.bak-$(date +%m%d-%H%M)
install -m 0755 "$TMP/obscura-linux-x64-e00706ae" /opt/obscura/obscura.new
sync
mv -f /opt/obscura/obscura.new /opt/obscura/obscura
sha256sum /opt/obscura/obscura    # e00706ae...

cp -p /root/.capy/work/fastink-bin/fastink-engine /root/.capy/work/fastink-bin/fastink-engine.bak-$(date +%m%d-%H%M)
install -m 0755 "$TMP/fastink-engine-linux-x64-2daa492c" /root/.capy/work/fastink-bin/fastink-engine.new
sync
mv -f /root/.capy/work/fastink-bin/fastink-engine.new /root/.capy/work/fastink-bin/fastink-engine
sha256sum /root/.capy/work/fastink-bin/fastink-engine   # 2daa492c...
rm -rf "$TMP"
```

### 4. 重启 8793 并自检

```sh
pkill -f '/root/.capy/work/fastink-bin/fastink-engine --port 8793' || true
sleep 2
bash /root/oc/restart-fastink.sh
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8793/api/health   # 200
curl -s http://127.0.0.1:8793/stats | python3 -m json.tool | head -30    # engine=obscura, running=true
ps -eo args | grep 'fastink-engine --port 8793'
```

启动参数与下一节相同（`--port 8793 --policy economy --engine-executable /opt/obscura/obscura --engine-stealth --spoof identity --workers 1 --idle-seconds 900 --targets /root/.capy/work/fastink-bin/targets.json`）。10 秒内 `/api/health` 不回 200，就把两个 `.bak-*` 换回去再重启，别留在半升级状态。

## 上一版：上线包 v3 — obscura + fastink-engine 一起换到 obscura-20270102-818c048（CAPY-364 峰值内存 + 21d19cb spoof 早退）

这一节把**引擎和服务端两个二进制一起换**（`/opt/obscura/obscura` 与 `/root/.capy/work/fastink-bin/fastink-engine`），基线 main 提交 `818c048`。永久机只下载、替换、重启，**不编译**。

- Release：<https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-818c048>
- `obscura-linux-x64-0f19517e`：87,800,912 字节，sha256 `0f19517e03a21fd6be14b7ce10632c5305ae3011526dc1ad1ff6132270e2d539`
- `fastink-engine-linux-x64-c8661aa1`：19,550,320 字节，sha256 `c8661aa145c168228ec1c44dd4f41a62a9cd36038b3ff49fc207fcba197f9f3c`
- 说明文件：`obscura-20270102-818c048-notes.md`（同一 Release）
- 本版内含：CAPY-364 `098c7d3`（代码页回收 + 收紧 V8 堆增长，峰值 PSS 压进 110 MB 以内）、CAPY-365 `21d19cb`（引擎已有原生 profile 时跳过页面侧身份脚本）、CAPY-366/367/368/370 的文档与 Kasada 拒绝页解压 / 干净 409 修复。
- 验收（临时机 e043b9d7c006，2027-01-02，同一轮）：`cargo test -j4` **61 passed / 0 failed**；V8 探针（固定 en-US 身份）**50/50**；CreepJS stealth 实例 `chromium: false`、like headless / headless / stealth 全 **0%**、lies **0**；browserleaks fonts Unicode Glyphs `273c4817`、Font Metrics `U+20B9 891,2100`；`rust/memory_pss.py`（stealth，10 profile × 5 页）稳态 p95 **68.7 MiB**、峰值 p95 **98.9 MiB**；Release 资产回取 sha256 一致。

### 1. 下载到临时目录

私有仓库的 Release 资产要带 token（从 `/root/.config/ck-git/github.com.token` 读，经 0600 的 curl 配置传，不进命令行、不打印）：

```sh
umask 077
CFG=/tmp/gh-curl.cfg
printf 'header = "Authorization: Bearer %s"\n' "$(cat /root/.config/ck-git/github.com.token)" > "$CFG"
TMP=$(mktemp -d /tmp/fastink-dl.XXXXXX)
curl -sSL -K "$CFG" -o "$TMP/obscura-linux-x64-0f19517e" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-818c048/obscura-linux-x64-0f19517e
curl -sSL -K "$CFG" -o "$TMP/fastink-engine-linux-x64-c8661aa1" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-818c048/fastink-engine-linux-x64-c8661aa1
rm -f "$CFG"
ls -l "$TMP"   # 87800912 + 19550320 字节
```

### 2. 校验 sha256

```sh
printf '%s  %s\n' \
  0f19517e03a21fd6be14b7ce10632c5305ae3011526dc1ad1ff6132270e2d539 "$TMP/obscura-linux-x64-0f19517e" \
  c8661aa145c168228ec1c44dd4f41a62a9cd36038b3ff49fc207fcba197f9f3c "$TMP/fastink-engine-linux-x64-c8661aa1" | sha256sum -c -
```

两行都是 `OK` 才继续；不匹配就删掉临时目录，别动线上二进制。

### 3. 备份旧二进制并替换两个

```sh
cp -p /opt/obscura/obscura /opt/obscura/obscura.bak-$(date +%m%d-%H%M)
install -m 0755 "$TMP/obscura-linux-x64-0f19517e" /opt/obscura/obscura.new
sync
mv -f /opt/obscura/obscura.new /opt/obscura/obscura
sha256sum /opt/obscura/obscura    # 0f19517e...

cp -p /root/.capy/work/fastink-bin/fastink-engine /root/.capy/work/fastink-bin/fastink-engine.bak-$(date +%m%d-%H%M)
install -m 0755 "$TMP/fastink-engine-linux-x64-c8661aa1" /root/.capy/work/fastink-bin/fastink-engine.new
sync
mv -f /root/.capy/work/fastink-bin/fastink-engine.new /root/.capy/work/fastink-bin/fastink-engine
sha256sum /root/.capy/work/fastink-bin/fastink-engine   # c8661aa1...
rm -rf "$TMP"
```

### 4. 重启 8793 并自检

```sh
pkill -f '/root/.capy/work/fastink-bin/fastink-engine --port 8793' || true
sleep 2
bash /root/oc/restart-fastink.sh
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8793/api/health   # 200
curl -s http://127.0.0.1:8793/stats | python3 -m json.tool | head -30    # engine=obscura, running=true
ps -eo args | grep 'fastink-engine --port 8793'
```

启动参数与上一节相同（`--port 8793 --policy economy --engine-executable /opt/obscura/obscura --engine-stealth --spoof identity --workers 1 --idle-seconds 900 --targets /root/.capy/work/fastink-bin/targets.json`）。10 秒内 `/api/health` 不回 200，就把两个 `.bak-*` 换回去再重启，别留在半升级状态。

永久机 77bafd8cc1db 上的 FastInk 8793 用的是 `/opt/obscura/obscura` 这个 Obscura 引擎二进制。
升级以前是手工下载 Release 资产、备份、替换、重启、看 `/stats`；现在固定成 `scripts/deploy-engine.sh`。
本文写清什么时候换、怎么换、怎么确认新引擎生效、以及怎么回滚。

## 上一版：只换服务端 fastink-engine 到 fastink-engine-20270102-73f6205（Kasada 403 解压 + 判 409）

**只换服务端**：只替换 `/root/.capy/work/fastink-bin/fastink-engine`，**引擎 `/opt/obscura/obscura` 不动**（继续沿用 `obscura-20270102-7c8b0a3` 里的 `obscura-linux-x64-ff931224`，sha256 `ff9312240bd186c815d2b4bf060f131ff53e4193861070ec129a456a5044be58`）。永久机只下载、替换、重启，**不编译**。

- Release：<https://github.com/Zixuiu/fastink/releases/tag/fastink-engine-20270102-73f6205>
- 资产：`fastink-engine-linux-x64-5e801d24`（19,550,288 字节，fastink main `73f6205`，对应提交 `73f6205930c6a9db0d9c384a63d395d9b76a617d`）
- sha256：`5e801d24cbfa8a14e3672c5d4e3571fc93b28e3c76ad4fe07c042cfb52ae9639`
- 说明文件：`fastink-engine-20270102-73f6205-notes.md`（同一 Release 里）
- 本版内含：CAPY-367 —— 解压被压缩的拒绝响应体，把 Kasada / Vercel 的挑战页判成干净的 409（不再当 200 假页面、不再等到超时）。
- 验收（临时机 e043b9d7c006，2027-01-02）：`cargo build --release --locked -j4` 通过；`cargo test -j4` **61 passed / 0 failed**；Release 资产回取 sha256 一致。

### 1. 下载到临时目录

```sh
umask 077
CFG=/tmp/gh-curl.cfg
printf 'header = "Authorization: Bearer %s"\n' "$(cat /root/.config/ck-git/github.com.token)" > "$CFG"
TMP=$(mktemp -d /tmp/fastink-dl.XXXXXX)
curl -sSL -K "$CFG" -o "$TMP/fastink-engine-linux-x64-5e801d24" \
  https://github.com/Zixuiu/fastink/releases/download/fastink-engine-20270102-73f6205/fastink-engine-linux-x64-5e801d24
rm -f "$CFG"
ls -l "$TMP/fastink-engine-linux-x64-5e801d24"   # 应为 19550288 字节
```

### 2. 校验 sha256

```sh
echo "5e801d24cbfa8a14e3672c5d4e3571fc93b28e3c76ad4fe07c042cfb52ae9639  $TMP/fastink-engine-linux-x64-5e801d24" | sha256sum -c -
```

输出 `OK` 才继续；不匹配就删掉临时目录，别动 `/root/.capy/work/fastink-bin/`。

### 3. 备份旧二进制并替换（服务端一个）

```sh
cp -p /root/.capy/work/fastink-bin/fastink-engine /root/.capy/work/fastink-bin/fastink-engine.bak-$(date +%m%d-%H%M)
install -m 0755 "$TMP/fastink-engine-linux-x64-5e801d24" /root/.capy/work/fastink-bin/fastink-engine.new
sync
mv -f /root/.capy/work/fastink-bin/fastink-engine.new /root/.capy/work/fastink-bin/fastink-engine
sha256sum /root/.capy/work/fastink-bin/fastink-engine   # 应等于 5e801d24...
rm -rf "$TMP"
```

`/opt/obscura/obscura` 保持不动，部署前后 `sha256sum /opt/obscura/obscura` 都应是 `ff931224...`。

### 4. 重启 8793 并自检

先停掉 8793 的进程组，再按原参数重启：

```sh
PID=$(ss -ltnp | awk '$4 ~ /:8793$/ {print $0}' | grep -o 'pid=[0-9]*' | cut -d= -f2)
PGID=$(ps -o pgid= -p "$PID" | tr -d ' ')
kill -TERM -- "-$PGID"
GITHUB_USER= GITHUB_PASS= GITHUB_CODE= bash /root/oc/restart-fastink.sh
sleep 3
curl -s -o /dev/null -w '%{http_code}\n' -m 5 http://127.0.0.1:8793/stats    # 期望 200
curl -s http://127.0.0.1:8793/stats | python3 -m json.tool | head -30
ps -eo args | grep 'fastink-engine --port 8793'
```

- `/stats` 返回 200，`browser.engine` 是 `obscura`；
- `browser.launches`、`requests` 归零（确认是新进程）；
- worker 参数里仍带 `--engine-executable /opt/obscura/obscura`。

10 秒内 `/stats` 不回 200，把 `fastink-engine.bak-<月日-时分>` 换回 `/root/.capy/work/fastink-bin/fastink-engine` 再重启。启动参数见下面 `fastink-engine-20270102-34aea42` 那节的第 4 步。

## 引擎 + 服务一起换到 obscura-20270102-7c8b0a3（stealth 验收版）

这一节**两个二进制一起换**（`/opt/obscura/obscura` 与服务端 `/root/.capy/work/fastink-bin/fastink-engine`），避免线上出现「CreepJS lies 0 但 V8 48/50」这类错配。永久机只下载、替换、重启，**不编译**。

- Release：<https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-7c8b0a3>
- `obscura-linux-x64-ff931224`：87,796,816 字节，sha256 `ff9312240bd186c815d2b4bf060f131ff53e4193861070ec129a456a5044be58`
- `fastink-engine-linux-x64-ed07665b`：19,513,936 字节，sha256 `ed07665b8ce47920edf4de139b0e4a384b0edf2984266608e0d950dbab665ee4`
- 说明文件：`notes.md`（同一 Release）
- 对应 main 提交 `7c8b0a3`：含 CAPY-359 Navigator lies 清零（`6283962`）、CAPY-356 V8 50/50（`726d0db`）、CAPY-361 canvas 噪点种子回落 profile seed + 企业档 GPU 池去掉 SwiftShader（`7c8b0a3`）。
- stealth 档验收（临时机 e043b9d7c006）：CreepJS `chromium false` / like headless 0% / headless 0% / stealth 0% / **lies 0**，WebGL params 78 `cfe1995e`、exts 66 `1de0171c`、GPU llvmpipe；browserleaks fonts 正常（U+20B9 891/2100）；V8 探针 **50/50**；FingerprintJS 10 个身份种子 10/10 不同、同 seed 稳定；Cloudflare Turnstile demo **20/20**；`cargo test --release` 57 passed。详见 `rust/docs/acceptance.md`「policy=stealth 档实测」。

### 1. 下载到临时目录

```sh
umask 077
CFG=/tmp/gh-curl.cfg
printf 'header = "Authorization: Bearer %s"\n' "$(cat /root/.config/ck-git/github.com.token)" > "$CFG"
TMP=$(mktemp -d /tmp/fastink-dl.XXXXXX)
curl -sSL -K "$CFG" -o "$TMP/obscura-linux-x64-ff931224" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-7c8b0a3/obscura-linux-x64-ff931224
curl -sSL -K "$CFG" -o "$TMP/fastink-engine-linux-x64-ed07665b" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-7c8b0a3/fastink-engine-linux-x64-ed07665b
rm -f "$CFG"
ls -l "$TMP"   # 87796816 + 19513936 字节
```

### 2. 校验 sha256

```sh
printf '%s  %s\n' \
  ff9312240bd186c815d2b4bf060f131ff53e4193861070ec129a456a5044be58 "$TMP/obscura-linux-x64-ff931224" \
  ed07665b8ce47920edf4de139b0e4a384b0edf2984266608e0d950dbab665ee4 "$TMP/fastink-engine-linux-x64-ed07665b" | sha256sum -c -
```

两行都是 `OK` 才继续。

### 3. 备份旧二进制并替换两个

```sh
cp -p /opt/obscura/obscura /opt/obscura/obscura.bak-$(date +%m%d-%H%M)
install -m 0755 "$TMP/obscura-linux-x64-ff931224" /opt/obscura/obscura.new
mv -f /opt/obscura/obscura.new /opt/obscura/obscura
sha256sum /opt/obscura/obscura    # ff931224...

cp -p /root/.capy/work/fastink-bin/fastink-engine /root/.capy/work/fastink-bin/fastink-engine.bak-$(date +%m%d-%H%M)
install -m 0755 "$TMP/fastink-engine-linux-x64-ed07665b" /root/.capy/work/fastink-bin/fastink-engine.new
mv -f /root/.capy/work/fastink-bin/fastink-engine.new /root/.capy/work/fastink-bin/fastink-engine
sha256sum /root/.capy/work/fastink-bin/fastink-engine   # ed07665b...
rm -rf "$TMP"
```

### 4. 重启 8793 并自检

```sh
pkill -f '/root/.capy/work/fastink-bin/fastink-engine --port 8793' || true
sleep 2
bash /root/oc/restart-fastink.sh
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8793/api/health   # 200
curl -s 'http://127.0.0.1:8793/render?url=racknerd-home' | head -c 200
curl -s http://127.0.0.1:8793/stats   # engine=obscura, running=true
```

启动参数见上一节（`--port 8793 --policy economy --engine-executable /opt/obscura/obscura --engine-stealth --spoof identity --workers 1 --idle-seconds 900 …`）。回滚：把两个 `.bak-*` 换回去再重启。

## 服务端 fastink-engine 部署到永久机（fastink-engine-20270102-34aea42）

这一节换的是 **8793 上跑的服务二进制** `fastink-engine`（永久机 `/root/.capy/work/fastink-bin/` 下那份），不是 `/opt/obscura/obscura`。引擎二进制本次不变，不用动 `/opt/obscura`；永久机只下载、替换、重启，**不编译**。

- Release：<https://github.com/Zixuiu/fastink/releases/tag/fastink-engine-20270102-34aea42>
- 资产：`fastink-engine-linux-x64-9c5c6538`（19,519,256 字节，fastink main `34aea42`）
- sha256：`9c5c653811d103bf4e78aed76634d4c2e4186920e3928fa92631d44b2d1e90ab`
- 说明文件：`fastink-engine-20270102-34aea42-notes.md`（同一 Release 里）
- 本版内含：CAPY-355 内存优化（`/render` 后 `malloc_trim(0)`；worker 起引擎时带 `MALLOC_TRIM_THRESHOLD_=65536`、`MALLOC_MMAP_THRESHOLD_=131072`、`OBSCURA_COMPACT_CDP=1`；稳态 PSS 95 分位 122.7 → 107.2–107.9 MiB）。

### 1. 下载到临时目录

私有仓库的 Release 资产要带 token（从 `/root/.config/ck-git/github.com.token` 读，经 0600 的 curl 配置传，不进命令行、不打印）：

```sh
umask 077
CFG=/tmp/gh-curl.cfg
printf 'header = "Authorization: Bearer %s"\n' "$(cat /root/.config/ck-git/github.com.token)" > "$CFG"
TMP=$(mktemp -d /tmp/fastink-dl.XXXXXX)
curl -sSL -K "$CFG" -o "$TMP/fastink-engine-linux-x64-9c5c6538" \
  https://github.com/Zixuiu/fastink/releases/download/fastink-engine-20270102-34aea42/fastink-engine-linux-x64-9c5c6538
rm -f "$CFG"
ls -l "$TMP/fastink-engine-linux-x64-9c5c6538"   # 应为 19519256 字节
```

### 2. 校验 sha256

```sh
echo "9c5c653811d103bf4e78aed76634d4c2e4186920e3928fa92631d44b2d1e90ab  $TMP/fastink-engine-linux-x64-9c5c6538" | sha256sum -c -
```

输出 `OK` 才继续；不匹配就删掉临时目录，别动 `/root/.capy/work/fastink-bin/`。

### 3. 备份旧二进制并替换

```sh
ls -l /root/.capy/work/fastink-bin/
cp -p /root/.capy/work/fastink-bin/camoufox-replay /root/.capy/work/fastink-bin/camoufox-replay.bak-$(date +%m%d-%H%M)
sha256sum /root/.capy/work/fastink-bin/camoufox-replay.bak-*
install -m 0755 "$TMP/fastink-engine-linux-x64-9c5c6538" /root/.capy/work/fastink-bin/fastink-engine.new
sync
mv -f /root/.capy/work/fastink-bin/fastink-engine.new /root/.capy/work/fastink-bin/fastink-engine
sha256sum /root/.capy/work/fastink-bin/fastink-engine   # 应等于上面的 9c5c6538...
rm -rf "$TMP"
```

二进制名随单引擎重构从 `camoufox-replay` 改成了 `fastink-engine`。若 `/root/oc/restart-fastink.sh` 里还写死旧文件名，把脚本里的可执行路径一起改成 `/root/.capy/work/fastink-bin/fastink-engine`。

### 4. 启动命令行（按 main 上真实的参数名）

```sh
/root/.capy/work/fastink-bin/fastink-engine \
  --port 8793 \
  --policy economy \
  --engine-executable /opt/obscura/obscura \
  --engine-stealth \
  --spoof identity \
  --workers 1 \
  --idle-seconds 900 \
  --targets /root/.capy/work/fastink-bin/targets.json \
  --cfsolve-bin <永久机现有的 cfsolve 可执行路径> \
  --cfsolve-profiles <永久机现有的 cfsolve profiles 路径>
```

`--targets`、`--cfsolve-bin`、`--cfsolve-profiles` 三个路径沿用永久机现有启动脚本里的值（`ps -eo args | grep 'fastink-engine --port 8793'` 或 `/root/oc/restart-fastink.sh` 里就能看到），只有参数名和上面这行对齐。`--idle-seconds 900` 沿用线上原来的空闲回收时间。

旧参数名 → main 上的现状（逐个用 `fastink-engine --help` 对齐过）：

| 旧脚本里的写法 | 现在怎么写 |
| --- | --- |
| `--obscura-executable /opt/obscura/obscura` | `--engine-executable /opt/obscura/obscura`（旧名仍作别名接受） |
| `--obscura-stealth` | `--engine-stealth`（旧名仍作别名接受） |
| `--spoof camoufox` | `--spoof identity`（`--spoof` 现在只接受 `none` 或 `identity`，`camoufox` 已删除） |
| `--worker rust` | 已删除，不再需要（单二进制单运行时，worker 子命令由服务自己拉起） |
| `--camoufox-executable …` | 已删除（Camoufox 路径随单引擎重构移除） |
| `--workers=N`（更早叫 `--obscura-workers`） | `--workers N`（默认 4，启动时按 cgroup 内存上限裁） |

### 5. 重启 8793

先停掉 8793 的进程组（`restart-fastink.sh` 见到端口还在监听会直接退出）：

```sh
PID=$(ss -ltnp | awk '$4 ~ /:8793$/ {print $0}' | grep -o 'pid=[0-9]*' | cut -d= -f2)
PGID=$(ps -o pgid= -p "$PID" | tr -d ' ')
kill -TERM -- "-$PGID"
GITHUB_USER= GITHUB_PASS= GITHUB_CODE= bash /root/oc/restart-fastink.sh
```

### 6. 部署后自检

```sh
sleep 3
curl -s -o /dev/null -w '%{http_code}\n' -m 5 http://127.0.0.1:8793/stats    # 期望 200
curl -s http://127.0.0.1:8793/stats | python3 -m json.tool | head -30
ps -eo args | grep 'fastink-engine --port 8793'
```

- `/stats` 返回 200，`browser.engine` 是 `obscura`；
- `browser.launches`、`requests` 归零（确认是新进程）；
- 进程参数是 `--engine-executable /opt/obscura/obscura`、`--engine-stealth`、`--spoof identity`，不再是旧参数名。

10 秒内 `/stats` 不回 200，就把备份 `camoufox-replay.bak-<月日-时分>` 换回去、改回旧脚本的参数，再重启。

## 什么时候该换

要换引擎只在下面几种情况，其它时候保持现状：

- 有一个新的 GitHub Release tag，资产里有对应的 `obscura-linux-x64-<sha 前 8 位>`，且 Release 说明写明了内核改动。
- 当前引擎出现回归（`/stats` 里 `browser.engine` 不是 `obscura`、`blocked` 暴涨、`failed` 持续增长），需要用旧版本或新版本替换。
- 用户明确要求换成某个 tag 的引擎。

不要换的情况：没有新 tag、只改了脚本或文档、Release 资产和当前引擎 sha256 一样（等于没升级）。

## 前置条件

- 机器：永久机 77bafd8cc1db，**只做下载、替换、重启，不做编译**。编译一律在临时机。
- 服务：FastInk 8793（`/root/oc/restart-fastink.sh`）；`/opt/obscura/obscura` 是 8793 与 8794 共用引擎，脚本只停 8793 的进程组。
- 凭据：脚本默认用 `/root/.config/ck-git/github.com.token` 走 Release/API（经 0600 的 curl 配置传，不进命令行、不打印）。
- 磁盘余量：资产约 85 MB，下载临时目录 `/tmp/deploy-engine.*` 退出时自动清理。

## 怎么换

### 1. 先 dry-run（必做）

```sh
cd /root/.capy/worktrees/<工作区>/repo   # 或者任意一份 fastink 仓库
scripts/deploy-engine.sh --release-tag v0.1.0 --asset obscura-linux-x64-c2d4454c --dry-run
```

dry-run 只做这几件事，绝不会动 `/opt/obscura`，也不会重启服务：

1. 下载资产到 `/tmp/deploy-engine.*`；
2. 算 sha256 并对照 Release 的 `SHA256SUMS`（有该资产的行就按行比）、Release 资产的 GitHub digest、以及资产名里自带的 sha256 前缀；
3. 检查是不是 ELF 可执行文件；
4. 打印正式执行时的四步计划（备份路径、替换命令、重启命令、轮询与回滚参数）。

dry-run 通过（退出码 0，输出 `sha256 OK` 和 `ELF header OK`）才继续。校验失败会直接报 `ERROR` 并退出 1。

### 2. 正式执行

```sh
scripts/deploy-engine.sh --release-tag v0.1.0 --asset obscura-linux-x64-c2d4454c
```

也可以直接给 URL（`--url https://github.com/Zixuiu/fastink/releases/download/v0.1.0/obscura-linux-x64-c2d4454c`），
或额外用 `--sha256 <64 位 hex>` 把期望哈希钉死，不走网络校验。

脚本按顺序做：

| 步骤 | 动作 |
| --- | --- |
| 1 | 下载资产到 `/tmp/deploy-engine.*/`，校验 sha256 与 ELF |
| 2 | `cp -p /opt/obscura/obscura /opt/obscura/obscura.bak-<月日-时分>`，并核对备份哈希 |
| 3 | `install -m 0755 <下载文件> /opt/obscura/obscura.new`，`sync` 后 `mv -f` 原子替换 |
| 4 | 停掉 8793 的进程组（按端口找监听进程再杀整组），再 `GITHUB_USER= GITHUB_PASS= GITHUB_CODE= bash /root/oc/restart-fastink.sh` |
| 5 | 每 2 秒轮询 `http://127.0.0.1:8793/stats`，直到 HTTP 200；默认超时 90 秒（`--timeout` 可调） |

`restart-fastink.sh` 开头有「8793 已在监听就直接退出」的保护，所以脚本必须先停掉 8793 的进程组，
不然重启会静默跳过、跑的还是老引擎。

### 3. 确认新引擎生效

升级成功的输出里应该同时看到：

```
[deploy] stats 200 at http://127.0.0.1:8793/stats (browser.engine obscura requests=0 launches=0)
[deploy] deployed engine sha256: <新 sha256> (matches downloaded asset)
[deploy] DONE: engine upgraded; rollback copy at /opt/obscura/obscura.bak-<月日-时分>
```

再人工核对一遍：

```sh
sha256sum /opt/obscura/obscura              # 应等于 Release 资产 sha256（即资产名里那 8 位前缀开头的完整哈希）
curl -s http://127.0.0.1:8793/stats | python3 -m json.tool | head -40
ps -eo pid,args | grep 'fastink-engine worker' | grep -- '--obscura-executable'
```

看 `/stats` 这几处：

- `browser.engine` 必须是 `obscura`（不是 `camoufox`）。
- `browser.launches`、`requests` 归零（说明服务真的重启了，计数器是新进程的）。
- 请求一次真实 URL 后，`l3_engine` 上涨、`blocked`/`failed` 不异常。
- `l3_browser.engine` 也应是 `obscura`，`l4_camoufox` 在没走 L4 时保持 0 增长。
- 进程参数里 worker 带 `--obscura-executable /opt/obscura/obscura`，说明换的就是这个文件。

## 从 Release 取二进制手工部署（obscura-20270102-6283962，最新）

这一版基于 main `6283962`，在 `0ea0945` 之上加了 CAPY-359 —— CreepJS 最后那条 **Navigator lie 清零**：service worker 脚本不再污染主页面 `window.__lieProps`（SW sandbox 补 `WorkerGlobalScope`/`ServiceWorkerGlobalScope`/`globalThis`，`window=undefined`），`navigator.plugins`/`navigator.mimeTypes` 按 Chrome 的 WebIDL 布局（字段改原型 accessor、数组补非枚举命名属性）。**本次只换引擎，服务端沿用 `obscura-20270102-0ea0945` 的 `fastink-engine-linux-x64-61887b82`，不用重下。**

- Release：<https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-6283962>
- 资产（引擎 → `/opt/obscura/obscura`）：`obscura-linux-x64-712c3d29`（87,780,432 字节，fastink main `6283962`），sha256 `712c3d294e95a2614db7bddaae90d4f7a99a5a4075b7be5e081a8ba5723b6c1e`
- 服务端（不变，沿用 Release `obscura-20270102-0ea0945`）：`fastink-engine-linux-x64-61887b82`（19,518,296 字节），sha256 `61887b826fc7100cbc5bfb0e70176cfd14690973fa7d368e4c61658a9985db9d`
- 说明文件：`obscura-20270102-6283962-notes.md`（同一 Release 里）
- 验收数字（本版二进制）：CreepJS 连跑两次红项 0、lies 0、headless 0%、like headless 0%、stealth 0%、`chromium: false`；browserleaks fonts 正常；V8 探针 48/50（既有两项）

引擎资产可以直接走脚本：`scripts/deploy-engine.sh --release-tag obscura-20270102-6283962 --asset obscura-linux-x64-712c3d29 --dry-run`，通过后去掉 `--dry-run`；服务端二进制保持 `0ea0945` 那次的 `61887b82` 不动。永久机只下载、替换、重启，**不编译**。

### 1. 下载到临时目录

私有仓库的 Release 资产要带 token（从 `/root/.config/ck-git/github.com.token` 读，经 0600 的 curl 配置传，不进命令行、不打印）：

```sh
umask 077
CFG=/tmp/gh-curl.cfg
printf 'header = "Authorization: Bearer %s"\n' "$(cat /root/.config/ck-git/github.com.token)" > "$CFG"
TMP=$(mktemp -d /tmp/obscura-dl.XXXXXX)
curl -sSL -K "$CFG" -o "$TMP/obscura-linux-x64-712c3d29" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-6283962/obscura-linux-x64-712c3d29
rm -f "$CFG"
ls -l "$TMP/obscura-linux-x64-712c3d29"   # 87780432 字节
```

### 2. 校验 sha256

```sh
echo "712c3d294e95a2614db7bddaae90d4f7a99a5a4075b7be5e081a8ba5723b6c1e  $TMP/obscura-linux-x64-712c3d29" | sha256sum -c -
```

输出 `OK` 才继续；不匹配就删掉临时目录，别动 `/opt/obscura`。

### 3. 备份旧二进制并替换

```sh
cp -p /opt/obscura/obscura /opt/obscura/obscura.bak-$(date +%m%d-%H%M)
sha256sum /opt/obscura/obscura.bak-*   # 回滚时对照
install -m 0755 "$TMP/obscura-linux-x64-712c3d29" /opt/obscura/obscura.new
sync
mv -f /opt/obscura/obscura.new /opt/obscura/obscura
sha256sum /opt/obscura/obscura   # 应等于上面的 712c3d29...
rm -rf "$TMP"
```

服务端 `/root/.capy/work/fastink-bin/fastink-engine` 不动（沿用 `0ea0945` 的 `61887b82`）；若线上还是更早的二进制，按下一节把它换成 `61887b82`。

### 4. 重启 FastInk 8793

先停掉 8793 的进程组（`restart-fastink.sh` 见到端口还在监听会直接退出，不停就一直跑老进程）：

```sh
PID=$(ss -ltnp | awk '$4 ~ /:8793$/ {print $0}' | grep -o 'pid=[0-9]*' | cut -d= -f2)
PGID=$(ps -o pgid= -p "$PID" | tr -d ' ')
kill -TERM -- "-$PGID"
GITHUB_USER= GITHUB_PASS= GITHUB_CODE= bash /root/oc/restart-fastink.sh
```

### 5. 部署后自检

```sh
sleep 3
curl -s -o /dev/null -w '%{http_code}\n' -m 5 http://127.0.0.1:8793/stats    # 期望 200
curl -s http://127.0.0.1:8793/stats | python3 -m json.tool | head -40
ps -eo pid,args | grep -E 'fastink-engine --port 8793|fastink-engine worker' | grep -v grep
```

- `/stats` 返回 200，`browser.engine` 是 `obscura`；
- `browser.launches`、`requests` 归零（确认是新进程）；
- worker 用 `/opt/obscura/obscura`，`sha256sum /opt/obscura/obscura` 是 `712c3d29...`。

10 秒内 `/stats` 不回 200，或 `browser.engine` 不对，把 `/opt/obscura/obscura.bak-<月日-时分>` 换回去、再按第 4 步重启。

## 从 Release 取二进制手工部署（obscura-20270102-0ea0945，上一版）

这一版基于 main `0ea0945`（含 `726d0db`），在 `57a5c3d` 之上修掉 CAPY-356 的两项 V8 行为差距：`Navigator.prototype` 补齐到 Chrome 的 81 项原生成员、`Date#toString` 判定按会话真实时区；V8 行为探针 48/50 → **50/50**。CreepJS 与 browserleaks fonts 与上一版一致（无退化）。**引擎和服务端两个二进制一起换。**

- Release：<https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-0ea0945>
- 资产 1（引擎 → `/opt/obscura/obscura`）：`obscura-linux-x64-0f53e393`（87,780,432 字节，fastink main `0ea0945`），sha256 `0f53e3934d7e71658ae8109e05bdaae1ac6fd585a289f3b0fa2a143772639c47`
- 资产 2（服务端 → `/root/.capy/work/fastink-bin/fastink-engine`）：`fastink-engine-linux-x64-61887b82`（19,518,296 字节），sha256 `61887b826fc7100cbc5bfb0e70176cfd14690973fa7d368e4c61658a9985db9d`
- 说明文件：`obscura-20270102-0ea0945-notes.md`（同一 Release 里）
- 验收数字（本版二进制）：V8 探针 50/50；CreepJS `chromium: false`、like headless 0%、headless 0%、stealth 0%；browserleaks fonts Font Metrics `4cc91b2b8115b8dca6518f140d92d65d`、Unicode Glyphs `273c4817`

引擎那一个资产也可以走脚本：`scripts/deploy-engine.sh --release-tag obscura-20270102-0ea0945 --asset obscura-linux-x64-0f53e393 --dry-run`，通过后再去掉 `--dry-run`。服务端二进制按下面第 1–3 步手工换。永久机只下载、替换、重启，**不编译**。

### 1. 下载到临时目录

私有仓库的 Release 资产要带 token（从 `/root/.config/ck-git/github.com.token` 读，经 0600 的 curl 配置传，不进命令行、不打印）：

```sh
umask 077
CFG=/tmp/gh-curl.cfg
printf 'header = "Authorization: Bearer %s"\n' "$(cat /root/.config/ck-git/github.com.token)" > "$CFG"
TMP=$(mktemp -d /tmp/obscura-dl.XXXXXX)
for f in obscura-linux-x64-0f53e393 fastink-engine-linux-x64-61887b82; do
  curl -sSL -K "$CFG" -o "$TMP/$f" \
    "https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-0ea0945/$f"
done
rm -f "$CFG"
ls -l "$TMP"   # 87780432 / 19518296 字节
```

### 2. 校验 sha256

```sh
echo "0f53e3934d7e71658ae8109e05bdaae1ac6fd585a289f3b0fa2a143772639c47  $TMP/obscura-linux-x64-0f53e393" | sha256sum -c -
echo "61887b826fc7100cbc5bfb0e70176cfd14690973fa7d368e4c61658a9985db9d  $TMP/fastink-engine-linux-x64-61887b82" | sha256sum -c -
```

两行都输出 `OK` 才继续；不匹配就删掉临时目录，别动 `/opt/obscura` 和 `/root/.capy/work/fastink-bin/`。

### 3. 备份旧二进制并替换

```sh
cp -p /opt/obscura/obscura /opt/obscura/obscura.bak-$(date +%m%d-%H%M)
cp -p /root/.capy/work/fastink-bin/fastink-engine /root/.capy/work/fastink-bin/fastink-engine.bak-$(date +%m%d-%H%M)
sha256sum /opt/obscura/obscura.bak-* /root/.capy/work/fastink-bin/fastink-engine.bak-*   # 回滚时对照
install -m 0755 "$TMP/obscura-linux-x64-0f53e393" /opt/obscura/obscura.new
install -m 0755 "$TMP/fastink-engine-linux-x64-61887b82" /root/.capy/work/fastink-bin/fastink-engine.new
sync
mv -f /opt/obscura/obscura.new /opt/obscura/obscura
mv -f /root/.capy/work/fastink-bin/fastink-engine.new /root/.capy/work/fastink-bin/fastink-engine
sha256sum /opt/obscura/obscura /root/.capy/work/fastink-bin/fastink-engine   # 应等于上面的 0f53e393... / 61887b82...
rm -rf "$TMP"
```

### 4. 重启 FastInk 8793

先停掉 8793 的进程组（`restart-fastink.sh` 见到端口还在监听会直接退出，不停就一直跑老进程）：

```sh
PID=$(ss -ltnp | awk '$4 ~ /:8793$/ {print $0}' | grep -o 'pid=[0-9]*' | cut -d= -f2)
PGID=$(ps -o pgid= -p "$PID" | tr -d ' ')
kill -TERM -- "-$PGID"
GITHUB_USER= GITHUB_PASS= GITHUB_CODE= bash /root/oc/restart-fastink.sh
```

环境变量传空串，是为了不让旧密码/验证码在无人值守时卡住重启。

### 5. 部署后自检

```sh
sleep 3
curl -s -o /dev/null -w '%{http_code}\n' -m 5 http://127.0.0.1:8793/stats    # 期望 200
curl -s http://127.0.0.1:8793/stats | python3 -m json.tool | head -40
ps -eo pid,args | grep -E 'fastink-engine --port 8793|fastink-engine worker' | grep -v grep
```

- `/stats` 返回 200，`browser.engine` 是 `obscura`；
- `browser.launches`、`requests` 归零（确认是新进程）；
- 服务端进程是刚换上的 `fastink-engine`，worker 用 `/opt/obscura/obscura`。

10 秒内 `/stats` 不回 200，或 `browser.engine` 不对，把 `obscura.bak-<月日-时分>` 与 `fastink-engine.bak-<月日-时分>` 都换回去、再按第 4 步重启。

## 从 Release 取二进制手工部署（obscura-20270102-57a5c3d，上一版）

这一版基于 main `57a5c3d`（合并 `dac08a9`），在 `6e81ea6` 之上修掉 CAPY-358 身份一致性：页面里的 screen / availHeight / dpr / hardwareConcurrency / deviceMemory / WebGL GPU 都改读 `FASTINK_DEVICE_PROFILE`，和 `identity_hash` 对齐；CreepJS like headless 从 13% 降到 0%。

- Release：<https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-57a5c3d>
- 资产 1（引擎）：`obscura-linux-x64-e43e6e1b`（87,776,336 字节），sha256 `e43e6e1b05e61beaef0617de49eef0b49c9d2248fd9f727e916cd00addf13189`
- 资产 2（fastink-engine）：`fastink-engine-linux-x64-efe32fd4`（19,513,600 字节），sha256 `efe32fd4326bfc83e791c89c363949b05482b974f4f0b97dad69c675a175e24f`（`device_profile_json` 与 `worker_override` 带上了 `webglVendor`/`webglRenderer`/`screen_avail_height`，要和引擎一起换上）
- 下载/校验/替换步骤与下面一节完全相同，把 Release tag 和资产名换成本节的即可；`scripts/deploy-engine.sh --release-tag obscura-20270102-57a5c3d --asset obscura-linux-x64-e43e6e1b --dry-run` 也可以直接用。

## 从 Release 取二进制手工部署（obscura-20270102-6e81ea6，上一版）

临时机编好、还没走 `deploy-engine.sh` 时，可以按这一节手工把二进制放到 `/opt/obscura/obscura`。这一版基于 main `6e81ea6`，在上一版之上加了 CAPY-352（WebIDL `Illegal invocation`、JS 版 Canvas/FontFace 方法的原生 `toString`、`navigator.connection` 移到原型）。

- Release：<https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-6e81ea6>
- 资产：`obscura-linux-x64-cae6f9f0`（87,776,336 字节，fastink main `6e81ea6`）
- sha256：`cae6f9f0bdcd249c5110308166a6a562ad405a5850f020f1d9d076beff090cf6`
- 说明文件：`obscura-20270102-6e81ea6-notes.md`（同一 Release 里）
- 本版内含：上一版全部修复（字体/音频真身、Turnstile 三层处理、skia canvas 补丁、幂等 kernel_patch）+ CAPY-352 原型探测器修复。

这个 Release 也可以直接走脚本：`scripts/deploy-engine.sh --release-tag obscura-20270102-6e81ea6 --asset obscura-linux-x64-cae6f9f0 --dry-run`，通过后再去掉 `--dry-run`。

### 1. 下载到临时目录

私有仓库的 Release 资产要带 token（从 `/root/.config/ck-git/github.com.token` 读，经 0600 的 curl 配置传，不进命令行、不打印）：

```sh
umask 077
CFG=/tmp/gh-curl.cfg
printf 'header = "Authorization: Bearer %s"\n' "$(cat /root/.config/ck-git/github.com.token)" > "$CFG"
TMP=$(mktemp -d /tmp/obscura-dl.XXXXXX)
curl -sSL -K "$CFG" -o "$TMP/obscura-linux-x64-cae6f9f0" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-6e81ea6/obscura-linux-x64-cae6f9f0
rm -f "$CFG"
ls -l "$TMP/obscura-linux-x64-cae6f9f0"   # 应为 87776336 字节
```

### 2. 校验 sha256

```sh
echo "cae6f9f0bdcd249c5110308166a6a562ad405a5850f020f1d9d076beff090cf6  $TMP/obscura-linux-x64-cae6f9f0" | sha256sum -c -
```

输出 `OK` 才继续；不匹配就删掉临时目录、不要动 `/opt/obscura`。

### 3. 备份旧二进制并替换

```sh
cp -p /opt/obscura/obscura /opt/obscura/obscura.bak-$(date +%m%d-%H%M)
sha256sum /opt/obscura/obscura.bak-*        # 留个底，回滚时对照
install -m 0755 "$TMP/obscura-linux-x64-cae6f9f0" /opt/obscura/obscura.new
sync
mv -f /opt/obscura/obscura.new /opt/obscura/obscura
sha256sum /opt/obscura/obscura              # 应等于上面的 cae6f9f0...
```

### 4. 重启 FastInk 8793

先停掉 8793 的进程组（`restart-fastink.sh` 见到端口还在监听会直接退出，不停就一直跑老引擎）：

```sh
PID=$(ss -ltnp | awk '$4 ~ /:8793$/ {print $0}' | grep -o 'pid=[0-9]*' | cut -d= -f2)
PGID=$(ps -o pgid= -p "$PID" | tr -d ' ')
kill -TERM -- "-$PGID"
GITHUB_USER= GITHUB_PASS= GITHUB_CODE= bash /root/oc/restart-fastink.sh
```

环境变量传空串，是为了不让旧密码/验证码在无人值守时卡住重启。

### 5. 部署后自检

```sh
sleep 3
curl -s -o /dev/null -w '%{http_code}\n' -m 5 http://127.0.0.1:8793/stats    # 期望 200
curl -s http://127.0.0.1:8793/stats | python3 -m json.tool | head -40
ps -eo pid,args | grep 'fastink-engine worker' | grep -- '--obscura-executable'
```

- `/stats` 返回 200，`browser.engine` 是 `obscura`；
- `browser.launches`、`requests` 归零（确认是新进程）；
- worker 参数里带 `--obscura-executable /opt/obscura/obscura`。

10 秒内 `/stats` 不回 200，或 `browser.engine` 不对，按「怎么回滚」一节手工换回 `obscura.bak-<日期>` 再重启。

## 从 Release 取二进制手工部署（上一版 obscura-20270102-b764282，回滚/对照用）

临时机编好、还没走 `deploy-engine.sh` 时，可以按这一节手工把二进制放到 `/opt/obscura/obscura`。

- Release：<https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-b764282>
- 资产：`obscura-linux-x64-d7912811`（87,768,144 字节，fastink main `b764282`）
- sha256：`d7912811802d545d1e63890e59b575dfb6f50dbd89970289faf080f01f67bbe9`
- 说明文件：`obscura-20270102-b764282-notes.md`（同一 Release 里）
- 本版内含：字体/音频真身、Turnstile 三层处理、skia canvas 补丁、幂等 kernel_patch。

这个 Release 也可以直接走脚本：`scripts/deploy-engine.sh --release-tag obscura-20270102-b764282 --asset obscura-linux-x64-d7912811 --dry-run`，通过后再去掉 `--dry-run`。

### 1. 下载到临时目录

私有仓库的 Release 资产要带 token（从 `/root/.config/ck-git/github.com.token` 读，经 0600 的 curl 配置传，不进命令行、不打印）：

```sh
umask 077
CFG=/tmp/gh-curl.cfg
printf 'header = "Authorization: Bearer %s"\n' "$(cat /root/.config/ck-git/github.com.token)" > "$CFG"
TMP=$(mktemp -d /tmp/obscura-dl.XXXXXX)
curl -sSL -K "$CFG" -o "$TMP/obscura-linux-x64-d7912811" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-b764282/obscura-linux-x64-d7912811
rm -f "$CFG"
ls -l "$TMP/obscura-linux-x64-d7912811"   # 应为 87768144 字节
```

### 2. 校验 sha256

```sh
echo "d7912811802d545d1e63890e59b575dfb6f50dbd89970289faf080f01f67bbe9  $TMP/obscura-linux-x64-d7912811" | sha256sum -c -
```

输出 `OK` 才继续；不匹配就删掉临时目录、不要动 `/opt/obscura`。

### 3. 备份旧二进制并替换

```sh
cp -p /opt/obscura/obscura /opt/obscura/obscura.bak-$(date +%m%d-%H%M)
sha256sum /opt/obscura/obscura.bak-*        # 留个底，回滚时对照
install -m 0755 "$TMP/obscura-linux-x64-d7912811" /opt/obscura/obscura.new
sync
mv -f /opt/obscura/obscura.new /opt/obscura/obscura
sha256sum /opt/obscura/obscura              # 应等于上面的 d7912811...
```

### 4. 重启 FastInk 8793

先停掉 8793 的进程组（`restart-fastink.sh` 见到端口还在监听会直接退出，不停就一直跑老引擎）：

```sh
PID=$(ss -ltnp | awk '$4 ~ /:8793$/ {print $0}' | grep -o 'pid=[0-9]*' | cut -d= -f2)
PGID=$(ps -o pgid= -p "$PID" | tr -d ' ')
kill -TERM -- "-$PGID"
GITHUB_USER= GITHUB_PASS= GITHUB_CODE= bash /root/oc/restart-fastink.sh
```

环境变量传空串，是为了不让旧密码/验证码在无人值守时卡住重启。

### 5. 部署后自检

```sh
sleep 3
curl -s -o /dev/null -w '%{http_code}\n' -m 5 http://127.0.0.1:8793/stats    # 期望 200
curl -s http://127.0.0.1:8793/stats | python3 -m json.tool | head -40
ps -eo pid,args | grep 'fastink-engine worker' | grep -- '--obscura-executable'
```

- `/stats` 返回 200，`browser.engine` 是 `obscura`；
- `browser.launches`、`requests` 归零（确认是新进程）；
- worker 参数里带 `--obscura-executable /opt/obscura/obscura`。

10 秒内 `/stats` 不回 200，或 `browser.engine` 不对，按「怎么回滚」一节手工换回 `obscura.bak-<日期>` 再重启。

## 从 Release 取二进制手工部署（更早版本 obscura-20270102-30e8f1e，回滚/对照用）

- Release：<https://github.com/Zixuiu/fastink/releases/tag/obscura-20270102-30e8f1e>
- 资产：`obscura-linux-x64-c9dab98d`（87,751,760 字节，fastink main `30e8f1e`）
- sha256：`c9dab98d09147a598371551e69e34bb1693ad8a52b870836e1a118ce2d3cff0f`
- 说明文件：`obscura-20270102-30e8f1e-notes.md`（同一 Release 里）

在这个 Release 上也可以直接走脚本：`scripts/deploy-engine.sh --release-tag obscura-20270102-30e8f1e --asset obscura-linux-x64-c9dab98d --dry-run`，通过后再去掉 `--dry-run`。

### 1. 下载到临时目录

私有仓库的 Release 资产要带 token（从 `/root/.config/ck-git/github.com.token` 读，经 0600 的 curl 配置传，不进命令行、不打印）：

```sh
umask 077
CFG=/tmp/gh-curl.cfg
printf 'header = "Authorization: Bearer %s"\n' "$(cat /root/.config/ck-git/github.com.token)" > "$CFG"
TMP=$(mktemp -d /tmp/obscura-dl.XXXXXX)
curl -sSL -K "$CFG" -o "$TMP/obscura-linux-x64-c9dab98d" \
  https://github.com/Zixuiu/fastink/releases/download/obscura-20270102-30e8f1e/obscura-linux-x64-c9dab98d
rm -f "$CFG"
ls -l "$TMP/obscura-linux-x64-c9dab98d"   # 应为 87751760 字节
```

### 2. 校验 sha256

```sh
echo "c9dab98d09147a598371551e69e34bb1693ad8a52b870836e1a118ce2d3cff0f  $TMP/obscura-linux-x64-c9dab98d" | sha256sum -c -
```

输出 `OK` 才继续；不匹配就删掉临时目录、不要动 `/opt/obscura`。

### 3. 备份旧二进制并替换

```sh
cp -p /opt/obscura/obscura /opt/obscura/obscura.bak-$(date +%m%d-%H%M)
sha256sum /opt/obscura/obscura.bak-*        # 留个底，回滚时对照
install -m 0755 "$TMP/obscura-linux-x64-c9dab98d" /opt/obscura/obscura.new
sync
mv -f /opt/obscura/obscura.new /opt/obscura/obscura
sha256sum /opt/obscura/obscura              # 应等于上面的 c9dab98d...
```

### 4. 重启 FastInk 8793

先停掉 8793 的进程组（`restart-fastink.sh` 见到端口还在监听会直接退出，不停就一直跑老引擎）：

```sh
PID=$(ss -ltnp | awk '$4 ~ /:8793$/ {print $0}' | grep -o 'pid=[0-9]*' | cut -d= -f2)
PGID=$(ps -o pgid= -p "$PID" | tr -d ' ')
kill -TERM -- "-$PGID"
GITHUB_USER= GITHUB_PASS= GITHUB_CODE= bash /root/oc/restart-fastink.sh
```

环境变量传空串，是为了不让旧密码/验证码在无人值守时卡住重启。

### 5. 部署后自检

```sh
sleep 3
curl -s -o /dev/null -w '%{http_code}\n' -m 5 http://127.0.0.1:8793/stats    # 期望 200
curl -s http://127.0.0.1:8793/stats | python3 -m json.tool | head -40
ps -eo pid,args | grep 'fastink-engine worker' | grep -- '--obscura-executable'
```

- `/stats` 返回 200，`browser.engine` 是 `obscura`；
- `browser.launches`、`requests` 归零（确认是新进程）；
- worker 参数里带 `--obscura-executable /opt/obscura/obscura`。

10 秒内 `/stats` 不回 200，或 `browser.engine` 不对，按上一节「怎么回滚」手工换回 `obscura.bak-<日期>` 再重启。

## 怎么回滚

### 自动回滚

第 5 步轮询超时（90 秒内 `/stats` 不返回 200），脚本会自己回滚，退出码不为 0：

1. 把 `/opt/obscura/obscura.bak-<日期>` 经 `.rollback` 临时文件原子换回 `/opt/obscura/obscura`；
2. 再停 8793 进程组并用同样的方式重启；
3. 打印 `ROLLBACK OK`（退出码 2）或 `ROLLBACK FAILED`（退出码 3，需要人工介入）。

退出码含义：`0` 升级成功，`1` 下载/校验/参数等前置失败（没动线上），`2` 已回滚且服务恢复，`3` 回滚后仍不健康。

### 手工回滚

脚本不在或想换回任意旧备份时：

```sh
ls -l /opt/obscura/obscura.bak-*
install -m 0755 /opt/obscura/obscura.bak-<日期> /opt/obscura/obscura.rollback
mv -f /opt/obscura/obscura.rollback /opt/obscura/obscura
sha256sum /opt/obscura/obscura
pkill -TERM -f 'fastink-engine --port 8793' || true
GITHUB_USER= GITHUB_PASS= GITHUB_CODE= bash /root/oc/restart-fastink.sh
curl -s -o /dev/null -w '%{http_code}\n' -m 5 http://127.0.0.1:8793/stats
```

更保险，用进程组整组停（8793 的 runuser / 主进程 / worker 同组，8794 是另一组）：

```sh
PID=$(ss -ltnp | awk '$4 ~ /:8793$/ {print $0}' | grep -o 'pid=[0-9]*' | cut -d= -f2)
PGID=$(ps -o pgid= -p "$PID" | tr -d ' ')
kill -TERM -- "-$PGID"
```

回滚后同样按上一节的 `/stats` 检查项确认服务恢复，并核对 `sha256sum` 等于备份文件。

## 注意

- 不要跳过 dry-run 直接替换；不要用 `curl | bash` 之类的在线执行方式。
- 不要动 `/opt/obscura` 下的其它文件（`obscura-worker`、历史 `.bak-*`），脚本只写 `obscura`、`obscura.new`、`obscura.rollback` 和新的 `obscura.bak-<日期>`。
- 脚本用 `/tmp/deploy-engine.lock` 加锁，同一时间只允许一个部署在跑。
- `SHA256SUMS` 里列的是包内路径（如 `bin/obscura`），v0.1.0 的 loose 资产 `obscura-linux-x64-*` 不在其中，所以脚本同时用 Release 资产 digest 与文件名自带的 sha256 前缀做交叉校验；用 `fastink-linux-x64.tar.gz` 装机时则直接按 `SHA256SUMS` 校验。
- 升级完成后，如果服务异常但没有触发超时（例如 `browser.engine` 不对），直接手工回滚。
