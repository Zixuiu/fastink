# Obscura WebGL：SwiftShader 软件渲染与伪装层补齐

## §1.5 WebGL 身份（单二进制单引擎 · 最终版）

**默认身份：软件渲染 / 无独立 GPU。** 服务器、虚拟机本来就是这样一大类设备。

- 默认构建（`render,stealth,native-webgl`，未加 `webgl-swiftshader`）里 `getContext('webgl')` / `getContext('webgl2')` 一定返回真对象（`[object WebGLRenderingContext]` / `[object WebGL2RenderingContext]`），不起 helper 子进程；`WEBGL_debug_renderer_info` 正常暴露：
  - `UNMASKED_VENDOR_WEBGL` = `Google Inc. (Google)`
  - `UNMASKED_RENDERER_WEBGL` = `ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)`
  - `VENDOR` / `RENDERER` 仍是 Chrome 的 `WebKit` / `WebKit WebGL`；`VERSION` / `SHADING_LANGUAGE_VERSION` 是 Chrome 的 `WebGL 1.0 (OpenGL ES 2.0 Chromium)` 与 `WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)`。
- 参数表与软件渲染档一致（Chrome 156 + SwiftShader 实测，Linux）：

  | 参数 | 值 |
  | --- | --- |
  | `MAX_TEXTURE_SIZE` | 8192 |
  | `MAX_CUBE_MAP_TEXTURE_SIZE` | 16384 |
  | `MAX_RENDERBUFFER_SIZE` | 8192 |
  | `MAX_VIEWPORT_DIMS` | `[8192, 8192]` |
  | `MAX_TEXTURE_IMAGE_UNITS` / `MAX_VERTEX_TEXTURE_IMAGE_UNITS` | 32 / 32 |
  | `MAX_COMBINED_TEXTURE_IMAGE_UNITS` | 64 |
  | `MAX_VERTEX_ATTRIBS` | 16 |
  | `MAX_VERTEX_UNIFORM_VECTORS` / `MAX_FRAGMENT_UNIFORM_VECTORS` | 4096 / 4096 |
  | `MAX_VARYING_VECTORS` | 31 |
  | `ALIASED_POINT_SIZE_RANGE` / `ALIASED_LINE_WIDTH_RANGE` | `[1, 1023]` / `[1, 1]` |
  | WebGL2：`MAX_SAMPLES` / `MAX_COLOR_ATTACHMENTS` / `MAX_3D_TEXTURE_SIZE` | 4 / 8 / 2048 |

  扩展列表也是实测的 Chrome 156 列表（WebGL1 36 个、WebGL2 30 个，顺序一致），
  存在 `profile_gen.py` 的 `WEBGL_EXTENSIONS` / `WEBGL2_EXTENSIONS` 与 `WEBGL_SOFTWARE_PARAMS`。

复现（Chromium 156）：

```sh
chromium --headless=new --no-sandbox --use-angle=swiftshader --enable-unsafe-swiftshader \
  --virtual-time-budget=3000 --dump-dom file:///path/to/swprobe.html
```

**可选 feature `webgl-swiftshader`（默认关）**：`cargo build --features ...,webgl-swiftshader`
才会真跑 SwiftShader helper（`OBSCURA_WEBGL_ENABLE=1` + `OBSCURA_WEBGL_SWIFTSHADER=1`），
此时 `UNMASKED_*` 写 profile 里给的低端集显身份（`LOW_POWER_GPUS`，如 `Google Inc. (Intel)` /
`ANGLE (Intel, Intel(R) UHD Graphics 630 Direct3D11 vs_5_0 ps_5_0, D3D11)`），
**不会**声称高端独显；
profile 的 `webgl.mode=swiftshader` 会被 `validate_profile` 拒绝除低端集显以外的 GPU。

**profile 的 `webgl` 字段**（`profile_gen.py`）：

```json
"webgl": {
  "mode": "software",
  "vendor": "Google Inc. (Google)",
  "renderer": "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)",
  "version": "WebGL 1.0 (OpenGL ES 2.0 Chromium)",
  "version2": "WebGL 2.0 (OpenGL ES 3.0 Chromium)",
  "shading_language_version": "WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)",
  "shading_language_version2": "WebGL GLSL ES 3.00 (OpenGL ES GLSL ES 3.0 Chromium)",
  "extensions": ["..."],
  "extensions2": ["..."],
  "params": {"MAX_TEXTURE_SIZE": 8192, "...": "..."}
}
```

`profile_to_identity()` 的 `webgl` 直接用这份字段；引擎侧（`webgl.js`）读
`OBSCURA_WEBGL_IDENTITY`，读不到时退回内置的同款 SwiftShader 默认值。

探针与实测：`python3 rust/obscura-kernel/webgl_identity_probe.py <obscura 二进制>`，
默认跑一遍（after）和一遍 `OBSCURA_WEBGL_DISABLED=1`（before）。2027-01-01 在
obscura `release-dist`（Linux，`--features render,stealth,native-webgl`）实测：

| 项 | before（`OBSCURA_WEBGL_DISABLED=1`） | after（默认） |
| --- | --- | --- |
| `getContext('webgl')` | null | 对象（`[object WebGLRenderingContext]`，`isContextLost() === false`） |
| `getContext('webgl2')` | null | 对象（`[object WebGL2RenderingContext]`） |
| `VENDOR` / `RENDERER` | — | `WebKit` / `WebKit WebGL` |
| `VERSION` / `SHADING_LANGUAGE_VERSION` | — | `WebGL 1.0 (OpenGL ES 2.0 Chromium)` / `WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)` |
| `UNMASKED_VENDOR_WEBGL` | — | `Google Inc. (Google)` |
| `UNMASKED_RENDERER_WEBGL` | — | `ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)` |
| 扩展数（WebGL1 / WebGL2） | — | 36 / 30 |
| `MAX_TEXTURE_SIZE` / `MAX_CUBE_MAP_TEXTURE_SIZE` / `MAX_RENDERBUFFER_SIZE` | — | 8192 / 16384 / 8192 |
| `MAX_TEXTURE_IMAGE_UNITS` / `MAX_VERTEX_UNIFORM_VECTORS` / `MAX_FRAGMENT_UNIFORM_VECTORS` | — | 32 / 4096 / 4096 |
| `MAX_VIEWPORT_DIMS` | — | `[8192, 8192]` |
| `readPixels` 2×2（seed 固定） | — | `[0,0,123,255, 102,244,38,255, 39,64,228,255, 65,180,185,255]`（同 seed 重跑一致） |

与真 Chromium 156 + SwiftShader 逐项比对（CreepJS 采集的全部 `gl.getParameter` 名字，WebGL1 + WebGL2）：
**0 处差异**，`UNMASKED_*` 完全相同。CreepJS 的静态 `webglCapabilities` / `webglBrandCapabilities`
表不含 Chrome 156 SwiftShader 这一组（真 Chromium 156 也得出同一组哈希 `-1073562396` / `8e1e1b3d`），
属于 CreepJS 表没收录的新版 SwiftShader，不是引擎偏差。完整的 CreepJS 页面在本机 Obscura 构建里
（WebGL 开/关都一样）跑不完、结果区不渲染，所以没有 CreepJS 整页数字。

Node 侧另有一组针对 `webgl.js` 的直接断言（36 项，覆盖 webgl1/webgl2 参数、扩展、精度、readPixels、
context attributes、`OBSCURA_WEBGL_DISABLED`、`OBSCURA_WEBGL_IDENTITY` 覆盖），全部通过。

评估并落地 Obscura 的 WebGL 两条路线：真实软件渲染（ANGLE + SwiftShader）和伪装层的更完整假上下文。

## 现状（改之前）

- 标准 Obscura 发布包：`getContext('webgl')` 返回 `null`（WebGL 只在 Linux `native-webgl` 预览构建里）。
- `rust/obscura-kernel/` 的 stealth 构建已编入 `native-webgl` 的 GPU 字符串覆盖，但 helper 需要 `bubblewrap` + 非特权 user namespace；很多容器（本临时机、云电脑容器）`unshare -U` 直接 `EPERM`，所以 `getContext('webgl')` 一直是 `null`。
- `--spoof camoufox` 的 `camoufox_spoof.py` 只有在引擎真的返回一个 WebGL 上下文时才生效；标准构建返回 `null`，假上下文根本建不起来。少数能建起来的场景里，`getParameter(gl.VENDOR)` 返回的是 `Google Inc. (...)`（真实 Chrome 是 `WebKit`），`readPixels` 全 0，`getBufferParameter` 等很多方法返回 `null`，`Object.prototype.toString` 是 `[object Object]`。

## 这次改了什么

1. `rust/obscura-kernel/kernel_patch.py`
   - 新增 `process.rs` 补丁：当软件后端且设置 `OBSCURA_WEBGL_UNSANDBOXED=1` 时，跳过 `bwrap`，直接拉起 helper（仍然 `env_clear()` + helper 自带的 seccomp 限制）。
   - `webgl.js` 的 stealth 覆盖改成和 Chrome 一致：`VENDOR=WebKit`、`RENDERER=WebKit WebGL`，只有 `UNMASKED_VENDOR_WEBGL`(0x9245)/`UNMASKED_RENDERER_WEBGL`(0x9246) 返回按身份种子抽的 GPU 字符串。
2. `rust/obscura-kernel/build.sh`：打补丁时一并处理 `crates/obscura-webgl/src/process.rs`。
3. `rust/obscura-kernel/webgl_runtime.sh`：从官方 `obscura-x86_64-linux-webgl-preview` 发布包下载 5 个 ANGLE/SwiftShader 运行时文件 + 匹配的 `obscura-webgl-helper`，并打印需要导出的环境变量。
4. `camoufox_spoof.py` 假 WebGL 补齐：
   - `getParameter`：`VENDOR`/`RENDERER` 返回 `WebKit` / `WebKit WebGL`，`WEBGL_debug_renderer_info` 的 UNMASKED_* 才返回身份 GPU 字符串（这一项之前是反的，属于明显破绽）。
   - 扩展对象带方法/常量：`ANGLE_instanced_arrays`、`OES_vertex_array_object`、`WEBGL_multi_draw`、`WEBGL_draw_buffers`、`WEBGL_lose_context`、`EXT_texture_filter_anisotropic`、`KHR_parallel_shader_compile` 等。
   - 假上下文改成把覆盖方法装到实例自身（不再受原生 stub 方法干扰），补 `Symbol.toStringTag`（`[object WebGLRenderingContext]` / `[object WebGL2RenderingContext]`）、`getBufferParameter`/`getVertexAttrib`/`getTexParameter`/`getRenderbufferParameter`/`getFramebufferAttachmentParameter`/`getQuery`/`getActiveUniform` 等常见方法，和一批常用常量（`ARRAY_BUFFER`、`BUFFER_SIZE`、`COLOR_BUFFER_BIT` 等）。
   - `readPixels` 从全 0 改为按 `canvas_seed` 的确定性噪声（同 seed 稳定、跨 seed 不同，不再是所有部署共用一串 0）。
   - 如果原生取到的是已丢失的 WebGL 上下文（例如 helper 启动失败），改走到假上下文。
5. 若这个 Obscura 实例是 `native-webgl` 构建且 helper 起不来，`getContext` 不会被半坏的原生上下文占住。

## SwiftShader 崩溃根因与修复（云电脑 4GB / AMD EPYC 9655P / 无 GPU）

上一版结论（「这台宿主机 SwiftShader 不能绘制」）是误判。`--self-test` 在 `glDrawArrays` 处 SIGSEGV，但 gdb 栈只是 Subzero JIT 生成的代码在写内存时崩：

- 崩溃指令前的 `call malloc@plt` 返回 NULL（`rax=0`），JIT 代码没有判空就写了 `mov %rcx,(%r15,%r12,1)`。
- `strace -f` 显示大量 `mmap(NULL, 134217728/67108864, PROT_NONE) = -1 ENOMEM`，全局内存其实充足。
- 根因是 `crates/obscura-webgl/src/limits.rs` 里 helper 启动时给自己设了 **`RLIMIT_AS = 1 GiB`**：ANGLE + Vulkan loader + SwiftShader（每个 worker 线程约 192 MiB 地址空间预留）在 64 核机器上起 18 个线程就超过 1 GiB，`mmap` 失败 → SwiftShader 分配器拿到 NULL → 段错误。换 CPU/换 SwiftShader 版本都躲不开，所以才被误判成“宿主机不支持”。

修复（`kernel_patch.py` 现在会一起打）：

- `limits.rs`：`RLIMIT_AS` 默认 6144 MiB、`RLIMIT_CPU` 默认 120 秒，都可用 `OBSCURA_WEBGL_AS_MIB` / `OBSCURA_WEBGL_CPU_SECONDS` 覆盖（旧值 1 GiB / 5 秒连 `--self-test` 都在 OOM 边缘、真实页面更不够）。上游已有的「软件 session 只绑 1 个 CPU」逻辑保留，SwiftShader 线程数随之降到 1 个 CPU 规模。
- `process.rs`：`env_clear()` 之后把 `OBSCURA_WEBGL_AS_MIB`、`OBSCURA_WEBGL_CPU_SECONDS` 透传给 helper（之前的补丁会把 helper 环境清空，无法调参）。
- `OBSCURA_WEBGL_UNSANDBOXED=1` 的免 bwrap 路径沿用上一版补丁（本容器 `unshare -U` 仍为 EPERM）。

## 真实 SwiftShader 渲染实测

运行：

```sh
rust/obscura-kernel/webgl_runtime.sh /root/.capy/work/obscura-webgl
export OBSCURA_WEBGL_ENABLE=1
export OBSCURA_WEBGL_HELPER=/root/.capy/work/obscura-webgl/obscura-webgl-helper
export OBSCURA_WEBGL_RUNTIME_DIR=/root/.capy/work/obscura-webgl/runtime
export OBSCURA_WEBGL_UNSANDBOXED=1
export OBSCURA_WEBGL_AS_MIB=4096
export OBSCURA_WEBGL_CPU_SECONDS=120
```

结果见下节「复测记录」。

### 设计约束与内存

- **按需初始化**：helper 只在页面真的调用 `canvas.getContext('webgl')` 时才启动；不开 WebGL 的页面 0 个 helper 进程。
- **单进程与上限**：上游每个 WebGL context 起一个 helper（同一 document 最 4 个），尚未做多 context 共进程；可通过 `OBSCURA_WEBGL_AS_MIB`、`OBSCURA_WEBGL_CPU_SECONDS` 设每个 helper 的上限，helper 自身还有 seccomp 和每 context 资源预算。

## 复测记录（云电脑 4GB / AMD EPYC 9655P / 无 GPU，release 构建）

| 项目 | 结果 |
| --- | --- |
| `getContext('webgl')` / `webgl2` | 都成功，`isContextLost() === false` |
| SwiftShader 绘制 | 画红三角：`readPixels` 两次读哈希一致 `7437bbc5`，中心像素 `[255,0,0,255]`，`glError=0` |
| `VENDOR` / `RENDERER`（stealth） | 按身份种子：`Google Inc. (NVIDIA)` / `ANGLE (NVIDIA, ... Direct3D11 ...)`（Chrome 的 `WebKit` / `WebKit WebGL` 语义还没改，延后） |
| `VERSION` / `SHADING_LANGUAGE_VERSION` | `WebGL 1.0 (OpenGL ES 2.0 Chromium)` / `WebGL GLSL ES 1.0 (... Chromium)` |
| 扩展 | `WEBGL_debug_renderer_info`, `WEBGL_lose_context`（2 个） |
| 参数 | `MAX_TEXTURE_SIZE=4096`、`highFloatPrecision=127/127/23` |
| 指纹探针 | `webgl.available=true`；同 context 刷新后整体 ID 不变；种子 123/456 画布签名不同 |
| 内存（`obscura fetch` 进程树采样） | 普通无 WebGL 页峰值 42.5 MiB（单进程）；带 WebGL 页峰值 80.8 MiB（父 51.4 + helper 18.0 + 其它 11.4） |
| CreepJS（160 核临时机，`--stealth` 带 WebGL） | `FP ID: f847e896...`、`headless 0%`、`like headless 6%`、`stealth 0%`（改前 `headless 0% / like headless 6% / stealth 20%`，不变差）；云电脑 1.25 核上 CreepJS 大脚本会撞 Obscura 内置 5 秒脚本超时（带/不带 WebGL 一样，都是 96 字节），属环境限制 |

## 复测命令

```sh
# 编译（含 native-webgl 与 stealth 补丁）
rust/obscura-kernel/build.sh --patch

# 静态探针（不需要浏览器）
python3 -m py_compile camoufox_spoof.py
node --check <(python3 -c 'import camoufox_spoof as s; print(s.init_script(s.generate_identity()))') 2>/dev/null || true

# 有 SwiftShader 运行时时的渲染探针
obscura fetch --stealth --wait 1 \
  'data:text/html,<canvas id=c width=64 height=64></canvas>' \
  --eval "(() => { const gl=document.getElementById('c').getContext('webgl'); const px=new Uint8Array(4); gl.clearColor(1,0,0,1); gl.clear(gl.COLOR_BUFFER_BIT); gl.readPixels(0,0,1,1,gl.RGBA,gl.UNSIGNED_BYTE,px); return JSON.stringify({px:Array.from(px), lost:gl.isContextLost()}); })()"
```

## 第二轮：Chrome 的 VENDOR/RENDERER 语义、完整扩展表与共享 helper（2026-12-31）

### 真实 Chrome 基准（Chrome for Testing 151.0.7922.34，headless + SwiftShader）

用本机 Chromium 实测（`--headless=new --enable-unsafe-swiftshader`）拿到 Chrome 的 WebGL 输出，作为对齐依据：

| 项 | WebGL1 | WebGL2 |
| --- | --- | --- |
| `VENDOR` / `RENDERER` | `WebKit` / `WebKit WebGL` | 同左 |
| `SHADING_LANGUAGE_VERSION` | `WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)` | `WebGL GLSL ES 3.00 (OpenGL ES GLSL ES 3.0 Chromium)` |
| `getParameter(EXTENSIONS)`(0x1F03) | `null`（INVALID_ENUM） | `null` |
| `getSupportedExtensions()` | 35 个 | 29 个 |
| `getExtension('WEBGL_debug_renderer_info')` | `UNMASKED_*`(0x9245/0x9246) 返回 GPU 串 | 同左 |
| 扩展对象 | 每个扩展带 `Symbol.toStringTag`（如 `[object EXTTextureFilterAnisotropic]`）、常量与方法；`Object.keys(ext).length === 0`，方法 `toString` 为 `function name() { [native code] }` | 同左 |

### 改了什么

- `webgl.js`（stealth 分支）：
  - `VENDOR`(0x1F00) → `WebKit`，`RENDERER`(0x1F01) → `WebKit WebGL`；只有 `UNMASKED_VENDOR_WEBGL`(0x9245) / `UNMASKED_RENDERER_WEBGL`(0x9246) 返回按身份种子抽的 GPU 字符串（之前两组参数混在一起，VENDOR/RENDERER 直接暴露了 GPU 串）。
  - GLSL 版本字符串对齐 Chrome（`WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)`）。
  - `getParameter(0x1F03)` 改为上报 INVALID_ENUM 并返回 `null`（之前返回 `''`）。
  - `getSupportedExtensions()` 返回与 Chrome 实测完全一致的列表（WebGL1 35 个、WebGL2 29 个，顺序相同）；`getExtension()` 对表里每个扩展返回带同名常量、可调用方法和 `Symbol.toStringTag` 的桩对象（不区分大小写、同一 context 缓存复用、`WEBGL_lose_context` 仍是真实可用对象），表外名称仍返回 `null`。
- 共享 WebGL helper（实验性，`OBSCURA_WEBGL_SHARED=1` 才开启；默认仍是每 context 一个 helper）：
  - helper 新增 `--serve --runtime-dir D --socket NAME`：监听抽象 Unix socket，每个连接一个线程跑原来的 session 协议；新增 `--relay`：透明转发 stdin/stdout 到抽象 socket，host 侧 `Session` 协议不变。
  - `process.rs` 新增进程级共享池：首个 WebGL context 启动共享 helper，之后每个 context 走 `--relay`。
  - 为了第二个 context 能在同一个 helper 进程里创建，`sandbox.rs` 的 seccomp 白名单补了 `sendto/recvfrom/shutdown/accept/accept4/prlimit64/newfstatat/readlinkat/readlink/statx`，`native.rs` 去掉「一个 helper 只能有一个 context」的检查，relay 的标准输出改为逐块 flush。
  - **已知限制**：同一 helper 进程里第二个 WebGL context 仍创建失败 —— 第一个 context 建好后 seccomp 过滤器以 `TSYNC` 作用于整个进程，第二个 ANGLE context 还要打开运行时文件/库，被沙箱拒绝（`Operation not permitted`）。要彻底支持需要把 ANGLE 库预加载/共享到沙箱生效之前，或放宽文件访问限制（会削弱沙箱），本轮未做。单 context 下 `OBSCURA_WEBGL_SHARED=1` 可用（共享 helper + 轻量 relay）。

### 复测记录（临时机 160 核 Debian 13 / 无 GPU，release-dist 构建）

| 项目 | 结果 |
| --- | --- |
| `VENDOR` / `RENDERER` | `WebKit` / `WebKit WebGL`（WebGL1、WebGL2 均一致） |
| `UNMASKED_VENDOR_WEBGL` / `UNMASKED_RENDERER_WEBGL` | 仍按身份种子返回 GPU 串 |
| `SHADING_LANGUAGE_VERSION` | Chrome 字符串逐字一致 |
| 扩展列表 | WebGL1 35 个 / WebGL2 29 个，与 Chrome 实测逐项相同；每个扩展的常量/方法数量与 Chrome 一致 |
| `getExtension('NOT_AN_EXTENSION')` | `null` |
| `getParameter(0x1F03)` | `null` |
| WebGL2 + WebGL1 同一页面 | 都能取到上下文（默认每 context 一个 helper） |

### OffscreenCanvas 也走软件 WebGL（CAPY-345）

`kernel_patch.py` 的 `apply_webgl_identity` 之前只改了 `HTMLCanvasElement.prototype.getContext`，引擎自带的 JS `OffscreenCanvas` 只实现了 `2d`，所以 `new OffscreenCanvas(256,256).getContext('webgl')` 返回 `null`。CreepJS 在 `'OffscreenCanvas' in window` 时**优先用 OffscreenCanvas 取 WebGL**，于是整段 WebGL 判成 `blocked`（`fp.canvasWebgl` 为空）。

补丁把 `OffscreenCanvas.getContext` 的 `webgl` / `experimental-webgl` / `webgl2` 也接到 `__obscuraCreateWebGL`（与 `HTMLCanvasElement` 同一个软件 WebGL 层、同一套身份和扩展表），并以 `__obscuraCreateWebGL(this, options, kind === 'webgl2')` 作幂等标记。

复测（干净上游 `d7f03a4` + 最新 kernel_patch 新编，`FASTINK_DEVICE_PROFILE` 走 20270101 linux 身份）：

| 场景 | 结果 |
| --- | --- |
| 主框架 `HTMLCanvasElement` | 对象，`[object WebGLRenderingContext]`，36 扩展，SwiftShader 身份 |
| 主框架 `OffscreenCanvas` | 同上（修复前 `null`） |
| iframe 内 `HTMLCanvasElement` / `OffscreenCanvas` | 同上 |
| CreepJS WebGL 段 | 修复前 `images/pixels/params(0)/exts(0)/gpu: blocked`；修复后 `images d7c5d5a9 / pixels 91afe69e / params (78) 57a605ae / exts (66) 1de0171c`，gpu 显示 SwiftShader 串 |
