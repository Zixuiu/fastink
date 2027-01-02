# FastInk 威胁模型（THREAT_MODEL）

这份文档说清楚三件事：FastInk **做什么**、**明确不做什么**、以及做的时候**把谁当对手**。所有对外说法以这份文件为准；跟它冲突的宣传、文档或 benchmark 口径都算写错了。

## 定位与三句话边界

**不收费、MIT 开源**：项目代码按 [MIT 许可证](LICENSE) 发布，没有付费版本；clone 下来跑 `scripts/reproduce.sh` 就能重跑 README 里所有通过率数字并写回 `bench/detection/results/**/*.json`。对外引用数字只引用 `results/` 下真实 JSON 里有的值，没有 JSON 出处的实测只放在过程文档里、不写成验收数字。

1. **不破解验证码。** 不内置打码、不调用打码平台、不做交互挑战的自解（Turnstile 轻量自解是唯一的例外，见下面「明确不做」）。识别到没把握过的挑战，就返回干净的 `409 CHALLENGE_DETECTED`。
2. **只是让合法爬虫看起来像真浏览器。** 目标是让**已经有权访问**的自动化流量（自家站点、书面授权的目标、公开数据）不再因为「环境自相矛盾」被误判成机器人——UA 说 Chrome 147 但 TLS 说 131、headless 标记没清掉、屏幕 0×0 这类低级破绽。它不是拿来躲风控、绕访问控制的。
3. **Kasada / DataDome 明确不支持。** 这两家现在是公认的开放缺口，我们过不去，也不打算靠真人、打码平台或外部浏览器去「过」。文档、benchmark 和接口返回都必须如实写「不过」、写 0%，不许写成「接近通过」，不许把那行从表里删掉。

## 设计目标（威胁模型里我们对付的是什么）

FastInk 要解决的是**指纹不一致导致的误杀**，不是**对抗风控判定**：

- 一个会话里的身份自洽：UA、Client Hints、时区、语言、屏幕、字体、Canvas / WebGL / 音频、TLS（JA3/JA4）与 HTTP/2 帧序，出自同一份 profile、同一个 seed。
- 渲染路径和真浏览器一致：真的有 JS 引擎、真有 layout 与绘制，不靠返回假 HTML 或假快照骗过去。
- 检测到进不去的挑战就**停下来并如实上报**，不伪装成功：`challenge_detected=true`、HTTP 409、不缓存、不换引擎。

## 明确不做（Out of scope）

- **不破解验证码**：不内置 OCR / 模型打码 / 第三方打码服务，不做人机验证的交互通过（点选、拖拽、滑块）。
- **不模拟真人**：不做鼠标轨迹生成、不养号、不做批量注册 / 发帖 / 刷量。唯一的交互派发是 Cloudflare Turnstile 在 `policy=stealth` 下的轻量自解（真实指针事件序列 + 等 `cf_clearance` 后同身份重跑），失败照样返回 409；`policy=economy` 不自解，检测到就 409。
- **不绕过访问控制**：不绕付费墙、不绕登录/权限、不撞库、不采集个人隐私。
- **不追 Kasada / DataDome / Shape / PerimeterX**：检测到就返回 409；这几个缺口单独建了 `known-gap` issue 跟踪（见 README「已知缺口」）。
- **只做 Chrome 身份档**：身份池（UA / Client Hints / TLS / HTTP/2 / profile 分布）只覆盖 Chrome 143–147，没有 Firefox / Safari 档（[#94](https://github.com/Zixuiu/fastink/issues/94)）。
- **布局不是 Chrome 替代品**：排版对齐是元素级（2px 内）：94 站基线 33.2%（50 计分页、PASS 0）；34 站子集 44.9%（28 计分页、PASS 1）；元素级、两批站点集与参数不同不可互比（[#95](https://github.com/Zixuiu/fastink/issues/95)，原始结果 `bench/layout-results/golden-2027-01-02-expanded.json`、`golden-2027-01-02-fg-r6.json`）。
- **不做 Chromium 的替代品**：长尾 CSS、部分 Web API、媒体播放、字体光栅化与 Chrome 有差异。WPT 目标只定 60%，且当前还没实测，不对外宣称「和 Chrome 一样」。
- **不换引擎兜底**：只有一个可执行文件 `fastink-engine`、一个引擎；不拉起 Camoufox / Firefox / Chromium / Playwright；被挑战拦住不换后端、不回退、不重试换身份。

## 信任边界与资产

| 组件 | 信任级别 | 说明 |
| --- | --- | --- |
| 调用方（`/render` 的客户端） | 半信任 | 只能指定 URL 与 `policy`；`policy` 必须和启动档一致，不一致 400。 |
| 目标站点 | 不可信 | 返回的 HTML / 脚本在隔离的会话与 V8 isolate 里跑；下载内容只做提取，不再联网。 |
| 出口代理 | 不可信 | 代理看到的明文流量视为已暴露；凭据从环境变量注入，不写进 targets JSON。 |
| 引擎进程 | 半信任 | 每个槽位一个进程、一个 V8 isolate、一套身份；不跨会话共享身份或缓存。 |
| 服务进程配置 / token | 高信任 | 只在环境变量里，不出现在日志、`/stats` 或响应里。 |
| L0 响应缓存 | 半信任 | 缓存键 = URL + Accept + Accept-Language + 出口 IP；409 / 挑战页不入缓存。 |

## 对手模型

1. **站点风控（检测方）**：会看指纹一致性、TLS 与 HTTP/2 指纹、行为节奏、是否 headless、是否来源集中。我们的应对是「身份自洽 + 如实上报」，不是「伪装成人」。检测方得出的结论如果是「这是自动化流量」，在没有取得合法授权时，这个结论就是对的，我们不提供绕过它的能力。
2. **误用者**：拿这套服务去刷未授权站点、批量注册、养号、绕付费墙。应对方式：`RESPONSIBLE_USE.md` 写明禁止用途、README 顶部写死边界、按 `LICENSE`（MIT）不附带任何担保、发现问题时由部署方负责。仓库层面不内置任何面向上述场景的开关（不做打码、不做账号批量、不做交互挑战自解）。
3. **攻击者（针对部署方）**：目标页面里的恶意脚本、伪造的挑战页、通过 URL 参数做的注入。应对：目标只在配置白名单或显式 URL 里，渲染在隔离槽位；挑战页不缓存、不当作内容返回；服务默认只绑 `127.0.0.1`，对外必须自己加认证反向代理（见 `SECURITY.md`）。

## 误用与漏洞怎么报

- 漏洞（越权、凭据泄漏、缓存串页、cgroup 逃逸等）：按 [SECURITY.md](SECURITY.md) 走私密通告，不要开公开 issue。
- 发现误用或希望补充禁止场景：同样通过 [SECURITY.md](SECURITY.md) 联系维护者；使用边界以 [RESPONSIBLE_USE.md](RESPONSIBLE_USE.md) 为准。

## 和对外说法对齐

- README 顶部的三行红线（不过 Kasada / DataDome、不是 Chromium 替代品、WebGL 默认软件渲染）就是这份威胁模型的摘要。
- 对比表、benchmark、验收线里所有「过 / 不过」都按本文件口径：没过就写「不过」，没实测就写「未实测」，不美化、不删行。
