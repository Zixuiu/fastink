#!/usr/bin/env python3
"""Chrome 跟版：对比 Chromium 源码里 UA / Client Hints / Blink 行为的变化，产出一份
「Chrome N→N+1 要改什么」清单。

数据源是 chromium.googlesource.com 上两个 release tag 的源码（GCSE base64），
不猜、不抓博客：
  chrome/VERSION                                 版本号
  components/embedder_support/user_agent_utils.cc  UA / Client Hints 模板与 brand 列表
  content/browser/client_hints/client_hints.cc    Client Hints 发送逻辑
  third_party/blink/renderer/core/frame/*.idl     navigator / screen 等 DOM 面
  third_party/blink/renderer/platform/runtime_enabled_features.json5  Blink 新开关
  DEPS + v8/include/v8-version.h                  V8 版本

用法：
    python3 tools/ai-loop/chrome_diff.py \\
        --from 159.0.8154.112 --to next \\
        --out bench/detection/loop/2027-01-02/raw/chrome-diff.json \\
        --markdown bench/detection/loop/2027-01-02/raw/chrome-diff.md

`--from` 默认读 `bench/detection/fixtures/chrome-stable.json` 的 version；
`--to next` 取比 from 新的下一个渠道（Stable 如果已经更新就用 Stable，否则用 Beta / Dev）。
只用标准库。
"""

from __future__ import annotations

import argparse
import base64
import difflib
import json
import re
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
DEFAULT_FIXTURE = REPO / "bench" / "detection" / "fixtures" / "chrome-stable.json"
CFT_URL = "https://googlechromelabs.github.io/chrome-for-testing/last-known-good-versions.json"
GCSE = "https://chromium.googlesource.com/chromium/src/+/{ref}/{path}?format=TEXT"
V8_FILE = "https://chromium.googlesource.com/v8/v8/+/{rev}/include/v8-version.h?format=TEXT"

SOURCE_FILES = [
    "chrome/VERSION",
    "components/embedder_support/user_agent_utils.cc",
    "components/embedder_support/user_agent_utils.h",
    "content/browser/client_hints/client_hints.cc",
    "third_party/blink/public/common/user_agent/user_agent_metadata.cc",
    "third_party/blink/renderer/core/frame/navigator.idl",
    "third_party/blink/renderer/core/frame/navigator_concurrent_hardware.idl",
    "third_party/blink/renderer/core/frame/navigator_language.idl",
    "third_party/blink/renderer/core/frame/screen.idl",
]
FEATURES_FILE = "third_party/blink/renderer/platform/runtime_enabled_features.json5"
KEY_TOKENS = (
    "useragent", "user_agent", "sec-ch", "brand", "chromium", "google chrome",
    "platform", "getHighEntropyValues", "uaFullVersion", "fullVersionList",
    "navigator", "screen", "hardwareConcurrency", "deviceMemory", "language",
)


def fetch(url: str, timeout: float = 30.0) -> str | None:
    request = urllib.request.Request(url, headers={"User-Agent": "fastink-ai-detect-loop"})
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return response.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return None
        raise
    except Exception:
        return None


def fetch_source(version: str, path: str, timeout: float = 30.0) -> str | None:
    encoded = fetch(GCSE.format(ref=f"refs/tags/{version}", path=path), timeout)
    if encoded is None:
        return None
    try:
        return base64.b64decode(encoded).decode("utf-8", "replace")
    except Exception:
        return None


def channels(timeout: float = 20.0) -> dict[str, str]:
    raw = fetch(CFT_URL, timeout)
    if not raw:
        return {}
    try:
        doc = json.loads(raw)
    except ValueError:
        return {}
    return {name: entry["version"] for name, entry in (doc.get("channels") or {}).items() if entry.get("version")}


def next_version(from_version: str, timeout: float = 20.0) -> tuple[str, str]:
    found = channels(timeout)
    if not found:
        raise RuntimeError("无法获取 chrome-for-testing 渠道版本")
    from_major = int(from_version.split(".")[0])
    candidates = [(name, ver) for name, ver in found.items() if int(ver.split(".")[0]) > from_major]
    order = {"Stable": 0, "Beta": 1, "Dev": 2, "Canary": 3}
    candidates.sort(key=lambda pair: (int(pair[1].split(".")[0]), order.get(pair[0], 9)))
    if candidates:
        return candidates[0][1], candidates[0][0]
    for name in ("Stable", "Beta", "Dev", "Canary"):
        if name in found and found[name] != from_version:
            return found[name], name
    raise RuntimeError(f"找不到比 {from_version} 更新的 Chrome 渠道")


def parse_v8(version: str) -> dict:
    deps = fetch_source(version, "DEPS") or ""
    match = re.search(r"'v8_revision':\s*'([0-9a-f]{40})'", deps)
    rev = match.group(1) if match else None
    if not rev:
        return {"revision": None, "version": None}
    encoded = fetch(V8_FILE.format(rev=rev))
    text = base64.b64decode(encoded).decode("utf-8", "replace") if encoded else ""
    parts = {}
    for key in ("MAJOR", "MINOR", "BUILD", "PATCH"):
        m = re.search(rf"#define\s+V8_{key}_VERSION\s+(\d+)", text)
        parts[key] = int(m.group(1)) if m else None
    version_text = ".".join(str(parts[k]) for k in ("MAJOR", "MINOR", "BUILD", "PATCH") if parts.get(k) is not None)
    return {"revision": rev, "version": version_text or None, **parts}


def parse_features(text: str | None) -> dict[str, str]:
    if not text:
        return {}
    features: dict[str, str] = {}
    pattern = re.compile(r'\{\s*(?://[^\n]*\n\s*)*name:\s*"([^"]+)"(.*?)\n\s*\}', re.S)
    for match in pattern.finditer(text):
        name = match.group(1)
        body = match.group(2)
        status = re.search(r'status:\s*"([^"]+)"', body)
        features[name] = status.group(1) if status else "default"
    return features


def relevant_changed_lines(before: str, after: str, max_lines: int = 40) -> list[str]:
    diff = list(difflib.unified_diff(before.splitlines(), after.splitlines(), lineterm="", n=1))
    changed = [line for line in diff if line.startswith(("+", "-")) and not line.startswith(("---", "+++"))]
    picked = [
        line[:240] for line in changed
        if any(token.lower() in line.lower() for token in KEY_TOKENS)
    ][:max_lines]
    if not picked:
        picked = [line[:240] for line in changed[:12]]
    return picked


def build_checklist(from_info: dict, to_info: dict, changed: list[dict], features: dict, v8: dict) -> list[dict]:
    items: list[dict] = []
    from_major = from_info["major"]
    to_major = to_info["major"]
    if to_major != from_major or to_info["version"] != from_info["version"]:
        items.append({
            "id": "chrome.version",
            "severity": "fail",
            "what": f"Chrome {from_info['version']} → {to_info['version']}（major {from_major} → {to_major}）",
            "action": "更新 Chrome 身份 fixture 的 version / major / UA / sec-ch-ua*，然后重跑 Chrome identity 探针确认实测 JA4。",
            "files": [
                "bench/detection/fixtures/chrome-stable.json",
                "tools/ai-loop/chrome_fixture.py",
                "rust/src/platform (headers)",
            ],
        })
    ua_files = [f for f in changed if f["path"] in (
        "components/embedder_support/user_agent_utils.cc",
        "components/embedder_support/user_agent_utils.h",
        "third_party/blink/public/common/user_agent/user_agent_metadata.cc",
        "content/browser/client_hints/client_hints.cc",
    ) and f["changed"]]
    if ua_files:
        items.append({
            "id": "chrome.ua-client-hints",
            "severity": "warn",
            "what": "UA / Client Hints 模板或 brand 列表源码有改动",
            "action": "对照改动行更新 User-Agent、sec-ch-ua、sec-ch-ua-full-version-list 与导航请求头顺序；跑一次真实 Chrome identity 探针核对。",
            "files": ["tools/ai-loop/chrome_fixture.py", "bench/detection/fixtures/chrome-stable.json", "rust/src/"],
            "evidence": {f["path"]: f.get("lines", [])[:12] for f in ua_files},
        })
    dom_files = [f for f in changed if f["path"].endswith(".idl") and f["changed"]]
    if dom_files:
        items.append({
            "id": "chrome.blink-dom",
            "severity": "warn",
            "what": "Blink navigator / screen 等 DOM 接口定义有改动",
            "action": "检查新/改的接口是否要在 Rust 原生 getter 里补齐（不要用 JS 注入伪装）。",
            "files": ["rust/src/"],
            "evidence": {f["path"]: f.get("lines", [])[:12] for f in dom_files},
        })
    if v8.get("changed"):
        items.append({
            "id": "chrome.v8",
            "severity": "fail",
            "what": f"V8 {v8.get('from')} → {v8.get('to')}",
            "action": "跑 tools/v8_behavior_probe.py 对齐 50 项；把新版本真值同步到探针的 expect。",
            "files": ["tools/v8_behavior_probe.py", "rust/"],
        })
    added = features.get("added") or []
    status_changed = features.get("status_changed") or []
    stable_added = [f for f in added if f.get("status") == "stable"]
    stable_promoted = [f for f in status_changed if f.get("to") == "stable"]
    if added or status_changed:
        items.append({
            "id": "chrome.blink-features",
            "severity": "warn" if (stable_added or stable_promoted) else "low",
            "what": (
                f"Blink runtime features：新增 {len(added)} 个、状态变化 {len(status_changed)} 个"
                f"（其中 stable 新增 {len(stable_added)}、升为 stable {len(stable_promoted)}）"
            ),
            "action": "重点看升为 stable 的开关是否影响 navigator/screen/canvas/WebGL 行为；逐项在真 Chrome 和引擎上对比。",
            "files": ["third_party/blink/renderer/platform/runtime_enabled_features.json5"],
            "evidence": {
                "added": [f["name"] for f in added[:60]],
                "stable_added": [f["name"] for f in stable_added[:60]],
                "status_changed": status_changed[:60],
            },
        })
    items.append({
        "id": "chrome.tls",
        "severity": "warn",
        "what": "TLS / HTTP2 指纹要按新大版本重测（源码看不出 ClientHello 字节）",
        "action": "在能下载 Chrome for Testing 的机器上跑 tools/ai-loop/chrome_identity_probe.py --download，把实测 JA4/CH 写回 fixture。",
        "files": ["bench/detection/fixtures/chrome-stable.json", "tools/ai-loop/chrome_identity_probe.py"],
    })
    return items


def compare_features(before: dict[str, str], after: dict[str, str]) -> dict:
    added = [{"name": name, "status": after[name]} for name in sorted(set(after) - set(before))]
    removed = [{"name": name, "status": before[name]} for name in sorted(set(before) - set(after))]
    status_changed = [
        {"name": name, "from": before[name], "to": after[name]}
        for name in sorted(set(before) & set(after))
        if before[name] != after[name]
    ]
    return {"added": added, "removed": removed, "status_changed": status_changed}


def render_markdown(doc: dict) -> str:
    lines = [
        f"# Chrome {doc['from']['major']}→{doc['to']['major']} 跟版清单",
        "",
        f"- 对比：`{doc['from']['version']}` ({doc['from']['channel']}) → `{doc['to']['version']}` ({doc['to']['channel']})",
        f"- V8：`{doc['v8'].get('from')}` → `{doc['v8'].get('to')}`",
        f"- 生成时间：{doc['generated_at']}",
        "",
        "## 要改什么",
        "",
    ]
    for item in doc["checklist"]:
        lines.append(f"- **[{item['severity']}] {item['id']}** — {item['what']}")
        lines.append(f"  - 动作：{item['action']}")
        if item.get("files"):
            lines.append(f"  - 相关：{', '.join(item['files'])}")
    lines += ["", "## 源码变化", ""]
    for entry in doc["changed_files"]:
        state = "改动" if entry["changed"] else "无变化"
        lines.append(f"- `{entry['path']}`：{state}" + (f"（{entry['changed_lines']} 行）" if entry["changed"] else ""))
    feats = doc.get("blink_features") or {}
    if feats:
        lines += ["", "## Blink runtime features", ""]
        lines.append(f"- 新增 {len(feats.get('added') or [])}，移除 {len(feats.get('removed') or [])}，状态变化 {len(feats.get('status_changed') or [])}")
        for item in (feats.get("status_changed") or [])[:30]:
            lines.append(f"  - {item['name']}: {item['from']} → {item['to']}")
    return "\n".join(lines) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Chrome N→N+1 跟版 diff")
    parser.add_argument("--from", dest="from_version", default="")
    parser.add_argument("--to", dest="to_version", default="next")
    parser.add_argument("--fixture", default=str(DEFAULT_FIXTURE))
    parser.add_argument("--out", default="")
    parser.add_argument("--markdown", default="")
    args = parser.parse_args(argv)

    fixture = {}
    fixture_path = Path(args.fixture)
    if fixture_path.is_file():
        fixture = json.loads(fixture_path.read_text(encoding="utf-8"))

    from_version = args.from_version or fixture.get("version")
    if not from_version:
        found = channels()
        if not found:
            print("chrome-diff: 取不到 Chrome 版本", file=sys.stderr)
            return 3
        from_version = found.get("Stable") or sorted(found.values())[-1]
    if args.to_version == "next":
        to_version, to_channel = next_version(from_version)
    else:
        to_version, to_channel = args.to_version, "explicit"

    from_channel = "stable" if fixture.get("version") == from_version else "pinned"
    from_info = {"version": from_version, "major": int(from_version.split(".")[0]), "channel": from_channel}
    to_info = {"version": to_version, "major": int(to_version.split(".")[0]), "channel": to_channel}

    changed_files: list[dict] = []
    source: dict[str, tuple[str | None, str | None]] = {}
    for path in SOURCE_FILES:
        before = fetch_source(from_version, path)
        after = fetch_source(to_version, path)
        source[path] = (before, after)
        lines = relevant_changed_lines(before or "", after or "") if before != after else []
        changed_files.append({
            "path": path,
            "changed": before != after,
            "changed_lines": len(lines),
            "lines": lines,
        })

    features_before = parse_features(fetch_source(from_version, FEATURES_FILE))
    features_after = parse_features(fetch_source(to_version, FEATURES_FILE))
    features = compare_features(features_before, features_after) if features_before or features_after else {}

    v8_from = parse_v8(from_version)
    v8_to = parse_v8(to_version)
    v8 = {
        "from": v8_from.get("version"),
        "to": v8_to.get("version"),
        "changed": v8_from.get("version") != v8_to.get("version"),
        "from_revision": v8_from.get("revision"),
        "to_revision": v8_to.get("revision"),
    }

    checklist = build_checklist(from_info, to_info, changed_files, features, v8)
    doc = {
        "schema_version": 1,
        "kind": "chrome-version-diff",
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "from": from_info,
        "to": to_info,
        "v8": v8,
        "changed_files": changed_files,
        "blink_features": features,
        "checklist": checklist,
    }

    print(f"Chrome {from_version} -> {to_version}  V8 {v8.get('from')} -> {v8.get('to')}  改动文件 {sum(1 for f in changed_files if f['changed'])}/{len(changed_files)}")
    for item in checklist:
        print(f"  [{item['severity']}] {item['id']}: {item['what']}")

    if args.out:
        out = Path(args.out)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    if args.markdown:
        md = Path(args.markdown)
        md.parent.mkdir(parents=True, exist_ok=True)
        md.write_text(render_markdown(doc), encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
