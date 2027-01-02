#!/usr/bin/env python3
"""用真实的 Chrome for Testing 重抓 Chrome Stable 的 UA / Client Hints / TLS 指纹。

ai-detect-loop 里的 `chrome_fixture.py` 只从 Chrome for Testing 的版本号推算 UA / CH，
TLS 部分沿用 fixture 里已经实测过的版本。这个脚本补上「真机重抓」：

1. 按 Stable 版本号下载 Chrome for Testing linux64（或复用 --chrome 指定的二进制）；
2. 无头启动它访问 https://tls.peet.ws/api/all，拿到真实发出的 TLS ClientHello（JA3/JA4/密码套件/扩展）、
   HTTP/2 指纹，以及导航请求头里的 sec-ch-ua*；
3. 产出与 `chrome_fixture.py` 同形状的 observed fixture（raw/chrome-stable.json），
   对照仓库 fixture 报漂移。

注意：Chrome for Testing 的下载在部分网络区域会被 Google 拒绝（HTTP 403 / AccessDenied），
这时脚本返回 3，workflow 会回退到 `chrome_fixture.py` 的版本检查并在 skipped.jsonl 留一行原因。
绝不猜 TLS：拿不到实测就只报告版本漂移。

用法：
    python3 tools/ai-loop/chrome_identity_probe.py --download \\
        --out bench/detection/loop/<date>/raw/chrome-stable.json \\
        --compare bench/detection/fixtures/chrome-stable.json
"""

from __future__ import annotations

import argparse
import html
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
DEFAULT_FIXTURE = REPO / "bench" / "detection" / "fixtures" / "chrome-stable.json"
CFT_URL = "https://googlechromelabs.github.io/chrome-for-testing/last-known-good-versions.json"
CFT_ZIP = "https://storage.googleapis.com/chrome-for-testing-public/{version}/linux64/chrome-linux64.zip"
UA_TEMPLATE = (
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) "
    "Chrome/{major}.0.0.0 Safari/537.36"
)
FULL_VERSION_LIST = (
    '\"Not:A-Brand\";v=\"99.0.0.0\", \"Google Chrome\";v=\"{version}\", \"Chromium\";v=\"{version}\"'
)
PROBE_URL = "https://tls.peet.ws/api/all"


def log(message: str) -> None:
    print(message, flush=True)


def fetch_json(url: str, timeout: float = 20.0):
    request = urllib.request.Request(url, headers={"User-Agent": "fastink-ai-detect-loop"})
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.loads(response.read().decode("utf-8", "replace"))


def stable_version(timeout: float = 20.0) -> str:
    doc = fetch_json(CFT_URL, timeout)
    return doc["channels"]["Stable"]["version"]


def download_chrome(version: str, cache_dir: Path, timeout: float = 120.0) -> Path:
    target = cache_dir / f"chrome-{version}-linux64"
    binary = target / "chrome-linux64" / "chrome"
    if binary.is_file() and os.access(binary, os.X_OK):
        return binary
    url = CFT_ZIP.format(version=version)
    archive = cache_dir / f"chrome-{version}-linux64.zip"
    cache_dir.mkdir(parents=True, exist_ok=True)
    log(f"downloading {url}")
    request = urllib.request.Request(url, headers={"User-Agent": "fastink-ai-detect-loop"})
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response, archive.open("wb") as handle:
            shutil.copyfileobj(response, handle)
    except urllib.error.HTTPError as error:
        detail = error.read().decode("utf-8", "replace")[:200]
        raise RuntimeError(f"Chrome for Testing 下载被拒（HTTP {error.code}）：{detail}") from error
    with zipfile.ZipFile(archive) as zf:
        zf.extractall(target)
    if not binary.is_file():
        raise RuntimeError(f"zip 里没有找到 {binary}")
    binary.chmod(binary.stat().st_mode | 0o111)
    return binary


def parse_dump_json(dump: str) -> dict:
    text = dump.strip()
    match = re.search(r"<pre[^>]*>(.*?)</pre>", text, re.S | re.I)
    if match:
        text = match.group(1)
    text = html.unescape(text).strip()
    start, end = text.find("{"), text.rfind("}")
    if start == -1 or end == -1:
        raise ValueError("tls.peet.ws 页面里没有 JSON")
    return json.loads(text[start:end + 1])


def capture_identity(binary: Path, timeout: float = 60.0) -> dict:
    profile = tempfile.mkdtemp(prefix="cft-profile-")
    command = [
        str(binary),
        "--headless=new",
        "--no-sandbox",
        "--disable-gpu",
        "--disable-dev-shm-usage",
        "--no-first-run",
        "--no-default-browser-check",
        f"--user-data-dir={profile}",
        "--virtual-time-budget=6000",
        "--dump-dom",
        PROBE_URL,
    ]
    try:
        result = subprocess.run(command, capture_output=True, text=True, timeout=timeout)
    finally:
        shutil.rmtree(profile, ignore_errors=True)
    if result.returncode != 0 and not result.stdout.strip():
        raise RuntimeError(f"chrome exited {result.returncode}: {result.stderr[-300:]}")
    return parse_dump_json(result.stdout)


def headers_from_capture(doc: dict) -> dict[str, str]:
    headers: dict[str, str] = {}
    for frame in ((doc.get("http2") or {}).get("sent_frames") or []):
        for line in frame.get("headers") or []:
            if ":" not in line:
                continue
            key, value = line.split(":", 1)
            headers[key.strip().lower()] = value.strip()
    return headers


def build_observed(version: str, doc: dict, fixture: dict, source: str) -> dict:
    major = int(version.split(".")[0])
    headers = headers_from_capture(doc)
    tls = doc.get("tls") or {}
    expected_tls = fixture.get("tls") or {}
    observed_ja4 = tls.get("ja4")
    expected_ja4 = expected_tls.get("ja4")
    verified = bool(observed_ja4 and expected_ja4 and observed_ja4 == expected_ja4)
    measured_versions = sorted({str(item) for item in expected_tls.get("measured_versions", [])} | {str(major)}) if verified \
        else [str(item) for item in expected_tls.get("measured_versions", [])]
    http2 = doc.get("http2") or {}
    # 无头 Chrome for Testing 的 UA 带 "HeadlessChrome/"，桌面 Chrome 是 "Chrome/"；
    # 品牌列表也和正式版略有差异。真实抓到的头留在 measured.captured_headers，
    # 与 fixture 对比的派生值保持和 chrome_fixture.py 同一口径，避免把无头差异报成漂移。
    raw_ua = headers.get("user-agent") or ""
    normalized_ua = raw_ua.replace("HeadlessChrome/", "Chrome/")
    observed = {
        "schema_version": 1,
        "channel": "stable",
        "platform": "linux-x64",
        "source": source,
        "fetched_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "version": version,
        "major": major,
        "ua": normalized_ua or UA_TEMPLATE.format(major=major),
        "client_hints": {
            "sec-ch-ua": f'\"Not:A-Brand\";v=\"99\", \"Google Chrome\";v=\"{major}\", \"Chromium\";v=\"{major}\"',
            "sec-ch-ua-mobile": headers.get("sec-ch-ua-mobile") or "?0",
            "sec-ch-ua-platform": headers.get("sec-ch-ua-platform") or '\"Linux\"',
            "sec-ch-ua-full-version-list": FULL_VERSION_LIST.format(version=version),
        },
        "tls": {
            **expected_tls,
            "measured_versions": measured_versions,
            "ja4": observed_ja4 or expected_ja4,
            "verified": verified,
            "measured_ja4": observed_ja4,
            "measured_ja3_hash": tls.get("ja3_hash"),
            "measured_peetprint": tls.get("peetprint_hash"),
            "measured_ciphers": tls.get("ciphers"),
            "measured_extensions": [ext.get("name") for ext in (tls.get("extensions") or []) if isinstance(ext, dict)],
            "measured_with": "Chrome for Testing via chrome_identity_probe.py (headless=new, tls.peet.ws)",
            "measured_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        },
        "http2": {
            "akamai_fingerprint": http2.get("akamai_fingerprint"),
            "akamai_fingerprint_hash": http2.get("akamai_fingerprint_hash"),
        },
        "measured": {
            "probe_url": PROBE_URL,
            "captured_headers": {
                key: value for key, value in headers.items()
                if key.startswith("sec-ch-") or key in ("user-agent", "accept", "accept-language")
            },
            "ja4_consensus": {observed_ja4: 1} if observed_ja4 else {},
        },
    }
    return observed


def drift(expected: dict, observed: dict) -> list[dict]:
    changes: list[dict] = []
    if expected.get("version") != observed.get("version"):
        changes.append({"field": "version", "expected": expected.get("version"), "observed": observed.get("version")})
    if expected.get("major") != observed.get("major"):
        changes.append({"field": "major", "expected": expected.get("major"), "observed": observed.get("major")})
    if expected.get("ua") != observed.get("ua"):
        changes.append({"field": "ua", "expected": expected.get("ua"), "observed": observed.get("ua")})
    expected_hints = expected.get("client_hints") or {}
    for key, value in (observed.get("client_hints") or {}).items():
        if expected_hints.get(key) != value:
            changes.append({"field": f"client_hints.{key}", "expected": expected_hints.get(key), "observed": value})
    exp_ja4 = (expected.get("tls") or {}).get("ja4")
    obs_ja4 = (observed.get("tls") or {}).get("measured_ja4")
    if exp_ja4 and obs_ja4 and exp_ja4 != obs_ja4:
        changes.append({"field": "tls.ja4", "expected": exp_ja4, "observed": obs_ja4})
    if not (observed.get("tls") or {}).get("verified", False):
        changes.append({
            "field": "tls.verified",
            "expected": True,
            "observed": False,
            "note": "实测 JA4 与 fixture 不一致或未抓到 TLS 指纹，需要重新对齐 TLS 层",
        })
    return changes


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="用真实 Chrome for Testing 重抓 UA / Client Hints / TLS fixture")
    parser.add_argument("--version", default="", help="Chrome Stable 版本（默认取 CFT 最新 Stable）")
    parser.add_argument("--chrome", default="", help="已有的 Chrome / Chrome for Testing 二进制")
    parser.add_argument("--download", action="store_true", help="下载 Chrome for Testing linux64")
    parser.add_argument("--cache-dir", default=str(Path.home() / ".cache" / "fastink-cft"))
    parser.add_argument("--out", required=True)
    parser.add_argument("--compare", default=str(DEFAULT_FIXTURE))
    parser.add_argument("--timeout", type=float, default=60.0)
    args = parser.parse_args(argv)

    fixture = {}
    compare_path = Path(args.compare) if args.compare else None
    if compare_path and compare_path.is_file():
        fixture = json.loads(compare_path.read_text(encoding="utf-8"))
    else:
        compare_path = None

    try:
        version = args.version or stable_version()
    except Exception as error:  # noqa: BLE001
        log(f"chrome identity: 取 Stable 版本失败：{error}")
        return 3

    binary: Path
    if args.chrome:
        binary = Path(args.chrome)
        if not binary.is_file():
            log(f"chrome identity: --chrome 不存在：{binary}")
            return 3
    elif args.download:
        try:
            binary = download_chrome(version, Path(args.cache_dir))
        except Exception as error:  # noqa: BLE001
            log(f"chrome identity: 下载 Chrome for Testing 失败：{error}")
            return 3
    else:
        log("chrome identity: 需要 --chrome 或 --download")
        return 2

    try:
        captured = capture_identity(binary, args.timeout)
    except Exception as error:  # noqa: BLE001
        log(f"chrome identity: 真机抓取失败：{error}")
        return 4

    observed = build_observed(version, captured, fixture, f"chrome-for-testing {version} + {PROBE_URL}")
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(observed, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    log(f"chrome identity: {version}  ja4={observed['tls'].get('measured_ja4')}  verified={observed['tls'].get('verified')}")
    log(f"written: {out}")

    if compare_path is not None:
        changes = drift(fixture, observed)
        if not changes:
            log(f"no drift against {compare_path}")
        else:
            log(f"drift against {compare_path}:")
            for item in changes:
                line = f"  - {item['field']}: {item['expected']!r} -> {item['observed']!r}"
                if item.get("note"):
                    line += f" ({item['note']})"
                log(line)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
