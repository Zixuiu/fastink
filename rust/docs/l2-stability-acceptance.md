# L2 稳定性与性能验收

`rust/src/control/acceptance.rs` 是真引擎验收套件：启动一个真实的 `obscura` 引擎二进制和本地 fixture（不做任何返回值 mock），把 L2 的八个动作、错误路径、隔离、回收、内存与并发逐项跑一遍，并把实测数字打到 stdout。

## 运行

```sh
cd rust
OBSCURA_ALLOW_PRIVATE_NETWORK=1 \
FASTINK_OBSCURA_BIN=/root/work/rel/obscura \
cargo test --locked --bin fastink-engine control::acceptance -- --ignored --nocapture --test-threads=1
```

没装 `smem` 时，PSS 取 `/proc/<pid>/smaps_rollup` 的 `Pss`（`smem` 与 `rust/memory_pss.py` 的同一来源），在引擎进程树上求和。

## 覆盖项

| 项目 | 断言 |
| --- | --- |
| 八个动作（control + agent 层） | navigate / snapshot / click / fill / type_text / press_key / scroll / screenshot 各自真正落到页面，点击计数、输入值、滚动位置、PNG 头都核对 |
| 八个动作（`page_ops` / BrowserPage 同一实现） | 同一批动作走 `worker::page_ops` + `control::Locator`，并核对 ref 定位的 click 与 stale ref |
| 页面操作超时 | 导航 300 ms 超时返回 `TimeoutError`，实际耗时 ≤ 2 s；`wait_for_selector` 250 ms 返回 `WaitError::Timeout` |
| 元素不存在 | click `#does-not-exist` 在 300 ms 内返回 `FailureKind::Missing`，消息含 `not found` |
| 元素移除后失效引用 | 快照给元素打 `data-fastink-ref` 标记，移除元素后旧 ref 返回 `FailureKind::Stale` 且不会点到别的元素；`page_ops` 返回 `ref ... is stale` |
| 多页面互不串数据 | 同一 context 两页各自 title、JS 全局变量、输入值、滚动位置互不影响 |
| Session 隔离 | 两个 BrowserContext 之间 cookie、localStorage 互不可见 |
| 页面关闭与回收 | 关闭 context 后 target 数收敛；打开/关闭 3 轮后 PSS 回到基线附近（±15 MiB 以内断言见代码） |
| 连续操作不持续增长 | 30 轮 × 8 动作全部成功；按现有门线判：稳态 p95 ≤ 110 MiB、峰值 ≤ 110 MiB；后 1/3 与前 1/3 p95 差 ≤ 10 MiB |
| 并发不跨页面误操作 | 两页各 8 轮 fill+click 并行跑，两页 `window.__log` 顺序和前缀完全对应各自页面 |

## 最近一次实测（临时机 e09483，2027-01-02，debug 构建 + `/root/work/rel/obscura`）

- 八动作耗时：navigate 1078 ms，snapshot 144 ms，click 230 ms，fill 99 ms，type_text 80 ms，press_key 39 ms，scroll 81 ms，screenshot 21 ms（页内操作 20–230 ms；导航含本地 fixture 首字节）。
- `page_ops` 八动作（同一实现）：总 4161 ms，navigate 585 / snapshot 87 / click 809 / fill 922 / type_text 302 / press_key 111 / scroll 1112 / screenshot 108 ms。
- 超时 / 缺元素 / stale：导航超时 306 ms 返回 `TimeoutError`；缺元素 321 ms 返回 `Missing`；移除元素后旧 ref 27 ms 返回 `Stale`。
- 会话隔离：A 的 cookie=fastink_session=A、localStorage=A；B 的 cookie 为空、localStorage 为 null。
- 页面关闭回收：关 context 后 page target 剩 3（主 context 的 3 页）；3 轮开/关后 PSS 64.4 → 64.2 → 64.2 MiB，前后差 -7.1 MiB。
- 连续 30 轮 × 8 动作：0 失败；PSS 稳态中位 58.9 MiB、稳态 p95 75.4 MiB、峰值 80.9 MiB；前 1/3 p95 80.9 → 后 1/3 p95 65.3（增长 -15.6 MiB）。对比门线（稳态 ≤110 / 峰值 ≤110）通过。
- 并发两页各 8 轮：A 得到 `A-0..A-7`，B 得到 `B-0..B-7`，无串页。

## 本轮顺手修掉的缺陷

1. **失效引用**：旧 ref 只是 `querySelectorAll(...)[index]`，元素被移除后会悄悄指向下一个同类元素；现在快照把 `eN` 打到元素的 `data-fastink-ref` 上，`agent::locator` 与 `worker::page_ops` 都按标记解析，快照后元素消失统一报 `Stale`（没快照过的旧式调用保留 index 回退，不破坏老调用）。
2. **导航超时分类**：`Page::goto` 把 CDP call 超时也压成 `Failure("Error")`，现在区分成 `TimeoutError`。
3. **孤儿引擎**：启动方被强杀（如测试被取消）后 `obscura` 会留在后台占内存、还继承了锁；`launch_obscura`/`launch_chromium` 在 Linux 上加 `PR_SET_PDEATHSIG=SIGTERM`，父进程退出即回收。
