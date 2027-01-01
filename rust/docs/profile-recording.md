# cfsolve profile 录制、轮换与重录 SOP

cfsolve 用 `challenge` 二进制以子进程方式解 Cloudflare challenge 页（换取 `cf_clearance`）和 Turnstile（换取一次性 token）。它只覆盖 Cloudflare；DataDome、Kasada、PerimeterX、Incapsula 等仍直接落到 Obscura。

cfsolve 的 profile 是**消耗品**：Cloudflare 会逐步淘汰旧指纹，且 `cf_clearance` 与录制时的出口 IP、User-Agent 绑定。因此 profile 需要按下面的流程定期重录。

## 1. 构建 solver 与采集代理

```sh
sudo apt install -y cmake libclang-dev build-essential git
git clone https://github.com/chris124567/cfsolve
cd cfsolve
cargo build --release --bin challenge --bin capture-proxy
```

产物：`target/release/challenge` 与 `target/release/capture-proxy`。只需要把 `challenge` 部署到服务机；`capture-proxy` 仅在录制时使用。

建议目录：

```text
/var/lib/fastink/cfsolve/
  profiles/
    safari-26-ios.json          # 指纹定义（transport.headers 等）
    safari-26-ios/              # 同名的答案目录，必须与 json 放在一起
      answers.json
      challenge-page-answers.json
    chrome-140-linux.json
    chrome-140-linux/
```

cfsolve 只支持 Safari 与 Chromium/Chrome 类型的 profile，**不支持 Firefox**。

## 2. 录制 profile

录制必须满足三个「同」：**同一出口 IP**、**同一浏览器/UA**、**录制后用于同域回放**。

1. 在目标出口 IP 所在机器上启动采集代理：

   ```sh
   ./target/release/capture-proxy --listen 127.0.0.1:8899 --output ./capture
   ```

2. 用真实 Safari（或 Chromium）把代理设为 `127.0.0.1:8899`，访问目标域上会出现 Cloudflare challenge 的页面，并人工完成一次挑战（Turnstile 或 challenge page）。
3. 保存本次抓到的 `{UA, answers, transport.headers}`：
   - 把 `transport.headers.User-Agent` 与请求头顺序写入 `profiles/<name>.json`；
   - 把解码后的答案写入同名目录 `profiles/<name>/answers.json`（challenge 页另存 `challenge-page-answers.json`）。
4. 用 cfsolve 自检一次（**同一出口 IP**）：

   ```sh
   ./target/release/challenge --page 'https://target.example/path' /tmp/cfsolve-check \
     --solve --fingerprint profiles/safari-26-ios.json
   ```

   成功时 stdout 会输出 `cf_clearance=...`（challenge 页）或 Turnstile token。目录参数必须不存在或为空，重跑前先清理 `/tmp/cfsolve-check`。
5. 同一出口 IP 建议至少录制 2 份不同 profile，服务会按轮询顺序使用。

## 3. 启动 cfsolve 解题

```sh
./target/release/fastink-engine --port 8792 \
  --cfsolve-bin /path/to/challenge \
  --cfsolve-profiles /var/lib/fastink/cfsolve/profiles \
  --cfsolve-timeout-seconds 45 \
  --cfsolve-unsolved-limit 3 \
  --cfsolve-clearance-ttl-seconds 1200
```

工作方式：

- HTTP 直取返回 Cloudflare 挑战页时调用 `challenge`，超时 45 秒；子进程退出后内存立即释放。
- 成功清除后同时拿回 cookie 与 profile 的 `User-Agent`，用同一出口 IP 重试一次 HTTP 直取。
- `cf_clearance` 按 `(host, 出口 IP)` 缓存（默认 1200 秒），下一次请求直接带上。出口 IP 通过 UDP 路由探测本机源地址得到。
- Turnstile token 不缓存，只在当次重试时以 `cf-turnstile-response` 请求头携带。
- `solver` 并发默认 2，可调；profile 目录里所有有效 `.json` 轮询使用。

## 4. 轮换

- 一个 profile 只在录制它的出口 IP 上使用；换出口 IP 必须重录，不能复用。
- 多份 profile 放在同一目录即可自动轮换（按文件名排序后轮询）。某份 profile 连续失败达到 `--cfsolve-unsolved-limit` 会被标记停用，不再参与轮询；其余仍可正常使用。
- 如果所有 profile 都被停用，cfsolve 直接返回未解决并交给当前会话的渲染器，不阻塞请求。

## 5. 何时重录

查看 `/stats` 的 `l2.solver.profiles`：

```json
{
  "attempts": 12,
  "solved": 9,
  "unsolved": 3,
  "timeouts": 0,
  "cached_clearances": 1,
  "egress": "203.0.113.10",
  "profiles": [
    {"name": "safari-26-ios", "attempts": 8, "solved": 5,
     "consecutive_unsolved": 3, "needs_recording": true}
  ]
}
```

出现以下任一情况就重录：

- 某个 profile 的 `needs_recording` 变为 `true`，或服务日志出现
  `cfsolve profile ... reached N consecutive unsolved challenges; re-record it`。
- 整体 `unsolved / attempts` 明显上升（例如从 <10% 涨到 >30%），或 `timeouts` 持续增加（通常是被挑战页风控或网络问题）。
- 目标站更新了挑战脚本、更换了出口 IP 或 UA 轮换策略。

重录步骤：

1. 按第 2 节重新录制到新的目录名（如 `safari-26-ios-2026-12`），保留旧文件以便回滚。
2. 用 `challenge --solve` 在同一出口 IP 自检通过。
3. 替换服务使用的 profile 文件；重启服务（或等待当前进程重新读取）。旧 profile 标记的状态会随重启清零。
4. 观察 `/stats` 中 `l2_cfsolve` 增长、`unsolved` 不再上升。

## 6. 清理与边界

- 每次 challenge 调用使用独立临时目录 `/tmp/fastink-cfsolve-<pid>-<seq>`，结束（包含超时、失败）后立即删除，运行时不保留下载目录。
- `challenge` 以 `kill_on_drop` 方式启动，超时后子进程被杀掉，内核回收其内存。
- cfsolve 不处理需要登录、需要 JavaScript 渲染或非 Cloudflare 的防护；这些情况直接交给引擎渲染；`policy` 只决定 profile 难度档（`economy` 普通消费者设备 / `stealth` 企业无 GPU 软件渲染设备），服务内部不换引擎。
