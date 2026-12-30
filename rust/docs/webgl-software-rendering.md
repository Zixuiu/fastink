# Obscura WebGL：SwiftShader 软件渲染与伪装层补齐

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
   - 如果原生取到的是已丢失的 WebGL 上下文（例如 helper 启动失败），回退到假上下文。
5. 若这个 Obscura 实例是 `native-webgl` 构建且 helper 起不来，`getContext` 不会被半坏的原生上下文占住。

## 真实 SwiftShader 渲染实测（临时机 8GB，AMD EPYC 4564P，Debian 13，无 /dev/dri，`unshare -U` 返回 EPERM）

运行：

```sh
rust/obscura-kernel/webgl_runtime.sh /root/.capy/work/obscura-webgl
export OBSCURA_WEBGL_ENABLE=1
export OBSCURA_WEBGL_HELPER=/root/.capy/work/obscura-webgl/obscura-webgl-helper
export OBSCURA_WEBGL_RUNTIME_DIR=/root/.capy/work/obscura-webgl/runtime
export OBSCURA_WEBGL_UNSANDBOXED=1

obscura fetch --stealth --eval "(() => { const gl=document.querySelector('canvas').getContext('webgl'); return gl ? gl.getParameter(gl.VENDOR) : 'null'; })()" \
  'data:text/html,<canvas width=16 height=16></canvas>'
```

结果：

| 项目 | 结果 |
| --- | --- |
| `getContext('webgl')` / `webgl2` | 都成功（`gl2: true`），`isContextLost() === false` |
| `VENDOR` / `RENDERER`（stealth） | `WebKit` / `WebKit WebGL` |
| `UNMASKED_*`（stealth） | 按身份种子：`Google Inc. (NVIDIA)` / `ANGLE (NVIDIA, NVIDIA GeForce RTX 4070 Direct3D11 ...)` |
| `VERSION` / `SHADING_LANGUAGE_VERSION` | `WebGL 1.0 (OpenGL ES 2.0 Chromium)` / `WebGL GLSL ES 1.0 (... Chromium)` |
| shader `compileShader` | 成功（`COMPILE_STATUS === true`） |
| `gl.clearColor` + `gl.clear` + `gl.finish` | 成功，上下文不丢 |
| `gl.drawArrays` 或 `gl.readPixels` / WebGL 画布 `toDataURL` | **helper SIGSEGV**（`libvk_swiftshader.so` 内部），随后上下文丢失 `0x9242`（`CONTEXT_LOST_WEBGL`） |

崩溃定位：`gdb` 得到的栈在 `libvk_swiftshader.so` 的 worker 线程（Subzero JIT），带上/不带 seccomp、单核限频、`--self-test` 都能复现；换 Chrome-for-Testing 131（独立 `libEGL.so`/`libGLESv2.so` + 新 SwiftShader）、Chrome 159 的 SwiftShader、Capy 自带 SwiftShader 全部同样 SIGSEGV；把 SwiftShader 换成系统 Mesa lavapipe 则 ANGLE 初始化阶段就崩。结论是这台 AMD EPYC 宿主机上的 SwiftShader 光栅化/回读不可用（社区也记录 SwiftShader Vulkan 在新机器上崩溃率很高，推荐 lavapipe），不是我们补丁或沙箱的问题。

因此当前定位：

- **默认仍走伪装层假 WebGL**（`--spoof camoufox`），有真实 GPU 字符串、扩展/方法面、`WebKit` 外观和按 seed 的像素噪声；上下文类探针都能过，但没有任何真实绘制/回读。
- **需要真实 WebGL 绘制时**再启用 `native-webgl` + SwiftShader 运行时；只在验证过 SwiftShader 不崩的机器（有用户命名空间、能跑 `bwrap --die-with-parent -- /bin/true`，且实测 `drawArrays`/`readPixels` 不崩）上打开；开启后 stealth 的 GPU 身份仍由内核种子决定，不需要页面级注入。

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
