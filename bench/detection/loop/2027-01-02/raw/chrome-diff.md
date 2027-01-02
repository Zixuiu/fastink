# Chrome 159→161 跟版清单

- 对比：`159.0.8154.112` (stable) → `161.0.8219.4` (Beta)
- V8：`15.9` → `16.1`
- 生成时间：2027-01-02T06:39:43Z

## 要改什么

- **[fail] chrome.version** — Chrome 159.0.8154.112 → 161.0.8219.4（major 159 → 161）
  - 动作：更新 Chrome 身份 fixture 的 version / major / UA / sec-ch-ua*，然后重跑 Chrome identity 探针确认实测 JA4。
  - 相关：bench/detection/fixtures/chrome-stable.json, tools/ai-loop/chrome_fixture.py, rust/src/platform (headers)
- **[warn] chrome.ua-client-hints** — UA / Client Hints 模板或 brand 列表源码有改动
  - 动作：对照改动行更新 User-Agent、sec-ch-ua、sec-ch-ua-full-version-list 与导航请求头顺序；跑一次真实 Chrome identity 探针核对。
  - 相关：tools/ai-loop/chrome_fixture.py, bench/detection/fixtures/chrome-stable.json, rust/src/
- **[fail] chrome.v8** — V8 15.9 → 16.1
  - 动作：跑 tools/v8_behavior_probe.py 对齐 50 项；把新版本真值同步到探针的 expect。
  - 相关：tools/v8_behavior_probe.py, rust/
- **[warn] chrome.blink-features** — Blink runtime features：新增 142 个、状态变化 20 个（其中 stable 新增 104、升为 stable 12）
  - 动作：重点看升为 stable 的开关是否影响 navigator/screen/canvas/WebGL 行为；逐项在真 Chrome 和引擎上对比。
  - 相关：third_party/blink/renderer/platform/runtime_enabled_features.json5
- **[warn] chrome.tls** — TLS / HTTP2 指纹要按新大版本重测（源码看不出 ClientHello 字节）
  - 动作：在能下载 Chrome for Testing 的机器上跑 tools/ai-loop/chrome_identity_probe.py --download，把实测 JA4/CH 写回 fixture。
  - 相关：bench/detection/fixtures/chrome-stable.json, tools/ai-loop/chrome_identity_probe.py

## 源码变化

- `chrome/VERSION`：改动（6 行）
- `components/embedder_support/user_agent_utils.cc`：改动（5 行）
- `components/embedder_support/user_agent_utils.h`：无变化
- `content/browser/client_hints/client_hints.cc`：改动（9 行）
- `third_party/blink/public/common/user_agent/user_agent_metadata.cc`：无变化
- `third_party/blink/renderer/core/frame/navigator.idl`：无变化
- `third_party/blink/renderer/core/frame/navigator_concurrent_hardware.idl`：无变化
- `third_party/blink/renderer/core/frame/navigator_language.idl`：无变化
- `third_party/blink/renderer/core/frame/screen.idl`：无变化

## Blink runtime features

- 新增 142，移除 48，状态变化 20
  - AnnotationSpaceForMultiCol: experimental → stable
  - AudioWorkletSharedPort: experimental → stable
  - CSSCornersShorthand: experimental → stable
  - CSSIdentFunction: test → experimental
  - CSSParserIgnoreCharsetForURLs: default → stable
  - CSSPseudoElementSelectorText: experimental → stable
  - CapabilityElementIconOnlyMode: default → stable
  - DragThresholdRequiresMouseMovement: test → stable
  - FedCmActiveModeMultipleIdentityProviders: experimental → test
  - FencedFrames: stable → default
  - FencedFramesAPIChanges: enabled → disabled
  - FindInPageAsymmetricDiacriticSearch: test → stable
  - GeometryUtils: experimental → stable
  - GlobalPrivacyControlApi: experimental → stable
  - InlineContainingBlockSkipOpaque: stable → test
  - OmitSubframeDetachmentEventsOnRemoval: default → test
  - RangeGroup: default → experimental
  - SpecCompliantXmlMimeTypes: experimental → stable
  - WebTransportStats: experimental → stable
  - WindowOpenAlwaysOnTop: test → default
