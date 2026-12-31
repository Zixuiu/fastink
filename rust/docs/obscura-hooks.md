# Obscura 引擎调试钩子（kernel_patch.py 内置）

排查 `free.pirten.com` 的 `/pat/` 401 时，页面级注入探针每次都要重写一遍，而且拿不到原始响应字节、4xx 短体和跨入口的 `postMessage`。现在这些能力内置到引擎 bootstrap 里，由 `kernel_patch.py` 的 `apply_engine_hooks` 打补丁，零改页面即可用。

## 开关

- `OBSCURA_HOOK_MODE=off`（默认）：钩子不记录，只有下面第 10 条的头语义改动生效。
- `OBSCURA_HOOK_MODE=lite`：只记长度/前缀/调用栈/状态与分类；4xx 且正文 <= 64 字节时额外落原始字节（短错误体成本低，专门覆盖 `/pat/` 那种 1 字符 `J`）。
- `OBSCURA_HOOK_MODE=full`：额外记录原始响应字节 base64、gzip 压缩后的原始字节 base64、解码文本（上限 256 KiB）和解码失败原因。

页面里通过不可枚举全局 `__obscuraHook` 读取：

```js
__obscuraHook.mode()                 // 'off' | 'lite' | 'full'
__obscuraHook.enable('full')         // 运行期切换（仅本页面）
__obscuraHook.dump()                 // 记录数组
__obscuraHook.dumpJson()             // JSON 字符串，适合 CDP / --eval 取回
__obscuraHook.stats()                // 按 kind / channel 计数
__obscuraHook.clear()
__obscuraHook.headers(channel, url, userHeaders, contentType, method)
```

## 记录内容

每条记录都有 `seq / ts / mode / kind / channel / stack`。`stack` 是过滤掉钩子自身的 6 帧摘要与数组。

### 网络（`kind: "net"`）

覆盖 `fetch`、`XHR`、`sendBeacon`、`EventSource`、`WebSocket` 构造（握手头语义）。字段：

- `url / method / status / resourceType`
- `request.headers`：脚本显式传的头；`request.headersSemantics`：按通道补全后的默认头
- `response`：`length / prefix / contentType / class / isJson / isText / decodeError / shortChar / recorded / rawBase64 / rawGzipBase64 / text / rawGzipError`

`class` 取值：`empty`、`one-char`、`json`、`text`、`binary`。解码失败（非法 UTF-8）时 `decodeError` 写明原因，正文仍可读。`recorded` 标明本轮是否落全量：`meta`（轻量）、`4xx-short`（轻量模式下 4xx 短体）、`full`（全量）。

### postMessage（`kind: "message"`）

统一包装 `Worker.prototype.postMessage`、`MessagePort.prototype.postMessage`、`BroadcastChannel.prototype.postMessage`：

- `channel`: `worker` / `messageport` / `broadcastchannel`
- `target`: Worker URL 或 BroadcastChannel 名称
- `message`: `type / length / byteLength / prefix`
- `stack`: 调用栈摘要

## 头语义（清单第 10 条）

按通道补全 Firefox 默认头，`__obscuraHook.headers(...)` 可单独查询，记录里写在 `request.headersSemantics`：

| 通道 | 默认头 |
| --- | --- |
| fetch / xhr | `Accept: */*`、`Sec-Fetch-Dest: empty`、`Sec-Fetch-Mode: cors`、`Sec-Fetch-Site`、`Referer`，跨域带 `Origin` |
| beacon | 同上但 `Sec-Fetch-Mode: no-cors`，带 `Origin`；确实发出 POST（不再只返回 `true`） |
| eventsource | `Accept: text/event-stream`、`Cache-Control: no-cache`、`Sec-Fetch-*`、`Referer`；真实发 GET 并解析 SSE |
| websocket | 握手计划头：`Upgrade: websocket`、`Connection: Upgrade`、`Sec-WebSocket-Version: 13`、随机 `Sec-WebSocket-Key`、`Origin`、`Sec-Fetch-Dest: websocket`、`Sec-Fetch-Mode: websocket`、`Sec-Fetch-Site`、`Referer`（构造时记一条 `event: "handshake"`，挂在 `ws.__obscuraHandshakeHeaders`） |

当前引擎的 WebSocket 仍是本地 shim（没有真实 TCP 升级通道），所以 WebSocket 只补到"头语义 + 记录"；fetch/XHR/beacon/EventSource 走真实网络。

## 实测

```sh
python3 rust/obscura-kernel/hook_probe.py --binary /root/obscura/target/release-dist/obscura
```

脚本起本地页面，分别以 lite/full 跑 `fetch`（200 JSON、401 单字符 `J`、非法 UTF-8）、`XHR`、`sendBeacon`、`EventSource`、`WebSocket`、`MessagePort`、`BroadcastChannel`、`Worker`，并校验 gzip 原始字节可解回正文、beacon 服务端收到的请求头、SSE 消息投递。
