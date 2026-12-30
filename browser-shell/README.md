# FastInk 浏览器外壳（Rust）

让 FastInk 作为 Windows 的默认浏览器打开 `http` / `https` 链接的薄壳，纯 Rust、零第三方依赖（只用 winhttp.dll / advapi32 / kernel32 系统库）。

## 为什么是 Rust 版

- 无解释器、无运行时，单个静态小二进制：`fastink-browser.exe` 约 **415 KB**。
- 常驻快照服务实测 **~7 MB 工作集 / ~2 MB 私有内存**（原 Python 版需要整套 CPython + 脚本）。
- 1.2 MB 级页面解析耗时约 1 秒内（主要是网络；同 URL 120 秒内直接命中内存 L0 缓存，刷新为毫秒级）。

## 两种窗口

- **默认：原生 Win32 窗口（`src/window.rs`）** — 进程里直接用 GDI 排版绘制快照，不启动 Chromium。实测工作集约 23 MB / 私有内存约 9 MB；顶栏有「首页 / 刷新 / 原始页面」，页面内链接可点、滚轮/PageUp/PageDown/Home/End 滚动、F5 刷新、Backspace 返回。
- `--chromium <url>`：走 Chromium `--app` 窗口加载本地 `127.0.0.1:8795` 的 HTML 壳（含标签页版本 `src/shell.rs`）。

## 工作方式

1. Windows 用 `"%exe%" "%1"` 把链接交给 `fastink-browser.exe`，它直接用原生窗口打开该链接。
2. 抓取用 WinHTTP（自动走系统代理、支持 HTTPS），把 HTML 转成可读快照：
   - 顶栏显示原地址、「首页 / 刷新 / 原始页面」；
   - 页面内链接全部改写成 `/open?url=...`，点击继续留在 FastInk 壳里；
   - 右上角「原始页面」直接用 Chromium 原生加载（跳过快照），正文为纯脚本渲染的 SPA 也走这条路；
   - 也认 FastInk `/render/{fixture}` 快照：地址是 `http://127.0.0.1:<端口>/render/<name>`，或直接开 `http://127.0.0.1:8795/open?fixture=static&port=8793`。

Chromium 使用独立 profile `%LOCALAPPDATA%\FastInkBrowser\profile`（约 7 MB，带 `--disk-cache-size=1MB`、`--disable-sync`、`--disable-component-update` 等轻量参数）。

## 文件

| 文件 | 作用 |
| --- | --- |
| `fastink-browser.exe` | 编译产物（`target/release/` 的副本） |
| `src/` + `Cargo.toml` | Rust 源码，无三方 crate（`window.rs` 原生窗口，`shell.rs` Chromium 标签页壳） |
| `set-default-browser.cmd` | 一键注册为 http/https 默认（等价 `--install`） |
| `restore-chromium.cmd` / `restore-egolite.cmd` | 一键恢复成 Chromium / Ego lite |

## 命令

```powershell
# 打开链接（默认浏览器会这么调）
fastink-browser.exe https://example.com

# 用 Chromium 壳(HTML 快照)打开
fastink-browser.exe --chromium https://example.com

# 只跑本地快照服务 / API (127.0.0.1:8795，端口可用 FASTINK_BROWSER_PORT 改)
fastink-browser.exe --serve

# 注册为 http/https 默认浏览器（改注册表前自动备份到 %LOCALAPPDATA%\FastInkBrowser\backups\<时间戳>\）
fastink-browser.exe --install

# 恢复
fastink-browser.exe --restore chromium
fastink-browser.exe --restore egolite
fastink-browser.exe --restore backup            # 最近一次备份；也可指定目录
```

## 回退清单

- 恢复 Chromium：`restore-chromium.cmd`（或 `fastink-browser.exe --restore chromium`），会把 `HKCU\Software\Classes\http` 与 `https` 的 `open` 命令改回
  `"C:\Users\ink\AppData\Local\ms-playwright\chromium-1255\chrome-win64\chrome.exe" "%1"`，并删掉 `UserChoice`。
- 恢复 Ego lite：`restore-egolite.cmd`，指向 `D:\egolite\Application\Current\ego.exe`。
- 按备份恢复：`fastink-browser.exe --restore backup [目录]`，把备份目录里的 `.reg` 全部 `reg import` 回去再删 `UserChoice`。
- 每次 `--install` 都把 `HKCU/HKLM` 的 `http`、`https`、`FastInkHTML`、`FastInkBrowser`、`RegisteredApplications`、`UrlAssociations` 导出到 `%LOCALAPPDATA%\FastInkBrowser\backups\<unix时间戳>\`。

## 关于 UserChoice

`--install` 会删掉 `http`/`https` 的 `UserChoice`，所以第一次点链接会弹一次「打开方式」：选 **FastInk Browser** 并勾「始终使用」，或在「设置 → 应用 → 默认应用 → 按协议选择默认应用」里把 HTTP、HTTPS 选成 FastInk Browser。之后不再弹。

## 已知边界

- 快照层是 HTTP 抓取（相当于 FastInk 的 L1）+ 结构化成文本，不执行页面脚本；重脚本 SPA 需要点「原始页面」。
- 链接安全性：只处理 http/https；`mailto:`、`javascript:` 等链接不重写。

## 浏览器式界面（v0.2）

`/open` 现在返回一个浏览器式单页壳，不再是单页静态快照：

- 标签栏：＋ 新标签（Ctrl+T）、× 关闭（Ctrl+W）、点击切换，同一窗口会话内自动恢复；
- 工具栏：后退/前进（Alt+←/→）、刷新（F5）、首页、地址栏（网址或搜索词回车打开）、状态标签（FastInk 快照 · HTTP 200 · 耗时）、「原始页面」（用 Chromium 原生渲染打开当前页）；
- 快照内容由 `/api/snapshot?url=`（JSON 块数据）渲染，点击链接留在壳内并进入该标签历史；`/api/status` 列本机 FastInk 服务状态；
- 预热：`--install` 写入 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\FastInkPrewarm` = `"<exe>" --prewarm`。登录时 `--prewarm` 会起服务并让 Chromium 以 `--no-startup-window --keep-alive-for-test` 常驻，双击桌面快捷方式或链接时新窗口约 0.3 秒出现（冷启动约 3.4 秒）。`--restore` 会删掉这个自启项。
