"""Red-item extraction for the detection station matrix.

Every parser takes the plain-text page snapshot that `/render?url=...` returns
(an accessibility-tree dump, one line per node) and returns
`{"verdict", "red_items", "metrics", "notes"}` in the shape of
`bench/detection/schema/detection-result.schema.json`.

The rules are deliberately conservative: a page that never produced its own
verdict (still "Computing…", "Collecting Data…", "Analyzing") is `error`, not
`pass`; anything the page itself marks as failed / spoofed / deducted becomes a
red item, so a station can only be `pass` when the page says so.
"""

from __future__ import annotations

import re

_SNAPSHOT_STRING = re.compile(r'- (?:StaticText|LabelText|text) "((?:[^"\\]|\\.)*)"')


def _static_strings(chunk: str) -> list[str]:
    return [m.group(1) for m in _SNAPSHOT_STRING.finditer(chunk)]


def _after(chunk: str, needle: str) -> list[str]:
    pos = chunk.find(needle)
    if pos < 0:
        return []
    return _static_strings(chunk[pos + len(needle):])


def _first_line_after(chunk: str, needle: str) -> str | None:
    values = _after(chunk, needle)
    return values[0] if values else None


def _red(item_id: str, label: str, severity: str, detail: str | None = None) -> dict:
    return {"id": item_id, "label": label, "severity": severity, "detail": detail}


def _verdict(red_items: list[dict]) -> str:
    return "fail" if red_items else "pass"


# --------------------------------------------------------------------------- creepjs


def extract_creepjs(text: str) -> dict:
    chromium = re.search(r"chromium:\s*(true|false)", text or "", re.I)
    pcts = {}
    for key, pattern in (
        ("like_headless", r"(\d+)% like headless"),
        ("headless", r"(\d+)% headless"),
        ("stealth", r"(\d+)% stealth"),
    ):
        found = re.search(pattern, text or "", re.I)
        pcts[key] = int(found.group(1)) if found else None
    lies = re.search(r"(\d+)\s+lies?\b", text or "", re.I)
    finished = chromium is not None or any(v is not None for v in pcts.values())
    if not finished:
        still_computing = "Computing" in (text or "") or "FP ID" in (text or "")
        return {
            "verdict": "error",
            "red_items": [],
            "metrics": {"lies": None},
            "notes": (
                "CreepJS 还在 Computing…，页面没给出结论"
                if still_computing
                else "快照里没有 CreepJS 的结论段"
            ),
        }
    lie_count = int(lies.group(1)) if lies else (0 if finished else None)
    fp_id = None
    pos = (text or "").find("FP ID:")
    if pos >= 0:
        chars = []
        for value in _static_strings(text[pos:]):
            if len(value) == 1 and re.fullmatch(r"[0-9a-fA-F]", value):
                chars.append(value)
            elif chars:
                break
        if len(chars) >= 8:
            fp_id = "".join(chars)

    red = []
    if chromium and chromium.group(1).lower() == "true":
        red.append(_red("creepjs.headless.chromium", "chromium: true", "high",
                        "CreepJS 判成 Chromium 自动化环境"))
    for key, label in (
        ("like_headless", "like headless"),
        ("headless", "headless"),
        ("stealth", "stealth"),
    ):
        if pcts[key]:
            red.append(_red(f"creepjs.headless.{key}", f"{label} {pcts[key]}%", "high",
                            f"CreepJS 给出 {pcts[key]}% {label}"))
    if lie_count is not None and lie_count >= 5:
        red.append(_red("creepjs.lies", f"lies {lie_count}", "high",
                        f"lies={lie_count}，超过验收线 <5"))
    elif lie_count:
        red.append(_red("creepjs.lies", f"lies {lie_count}", "medium",
                        f"lies={lie_count}（验收线 <5，但非 0）"))
    return {
        "verdict": _verdict(red),
        "red_items": red,
        "metrics": {"lies": lie_count, "fingerprint_hash": fp_id},
        "notes": "" if fp_id else "没抓到 FP ID",
    }


def extract_creepjs_worker(text: str) -> dict:
    pos = (text or "").find("DedicatedWorkerGlobalScope")
    if pos < 0:
        return {
            "verdict": "error",
            "red_items": [],
            "metrics": {},
            "notes": "快照里没有 CreepJS 的 Worker 段（DedicatedWorkerGlobalScope）",
        }
    section = text[pos:]
    # Stop at the next fingerprint section (WebGL) so the page-level fields are
    # not mixed into the worker block.
    for marker in ("\n- StaticText \"WebGL\"", "WebGL\n- StaticText"):
        cut = section.find(marker)
        if cut > 0:
            section = section[:cut]
            break

    lang_tz = _after(section, "lang/timezone:")
    lang_tz = lang_tz[:2]
    confidence = _first_line_after(section, "confidence:")
    worker_ua = None
    for value in _after(section, "userAgent:"):
        if value.startswith("Mozilla/"):
            worker_ua = value
            break
    gpu = [v for v in _after(section, "gpu:")[:2]]
    main_ua_match = re.search(r"Mozilla/5\.0[^\n\"]+", text[:pos] or text)

    red = []
    if confidence != "high":
        red.append(_red("creepjs_worker.confidence", f"confidence: {confidence}", "medium",
                        "Worker 段的置信度不是 high"))
    if worker_ua and main_ua_match and worker_ua != main_ua_match.group(0).strip():
        red.append(_red("creepjs_worker.ua_mismatch", "worker UA 与页面 UA 不一致", "high",
                        f"worker={worker_ua[:80]}"))
    if not worker_ua:
        red.append(_red("creepjs_worker.ua_missing", "Worker 没报 userAgent", "high"))
    if not lang_tz:
        red.append(_red("creepjs_worker.lang_missing", "Worker 没报 lang/timezone", "medium"))
    return {
        "verdict": _verdict(red),
        "red_items": red,
        "metrics": {},
        "notes": f"worker lang/timezone={lang_tz}, confidence={confidence}, gpu={gpu}",
    }


# --------------------------------------------------------------------------- browserscan


def extract_browserscan(text: str) -> dict:
    pct = None
    m = re.search(r'Browser fingerprint authenticity:?"\s*\n\s*- StaticText "(\d+)%"', text or "")
    if m:
        pct = int(m.group(1))
    else:
        m = re.search(r"Browser fingerprint authenticity:\s*(\d+)\s*%", text or "")
        if m:
            pct = int(m.group(1))
    deductions = re.findall(r"listitem: ([^\n]*?(-?\d+)%[^\n]*)", text or "")
    red = []
    if pct is None:
        return {
            "verdict": "error",
            "red_items": [],
            "metrics": {"anomalies": None, "unique": None},
            "notes": "页面没给出 Browser fingerprint authenticity 分值",
        }
    if pct < 100:
        red.append(_red("browserscan.authenticity", f"authenticity {pct}%", "high",
                        "BrowserScan 的指纹真实性不足 100%"))
    for line, delta in deductions:
        name = line.split("-")[0].strip().lower().replace(" ", "_") or "item"
        red.append(_red(f"browserscan.deduction.{name}", line.split("%")[0].strip(), "medium",
                        line[:200]))
    return {
        "verdict": _verdict(red),
        "red_items": red,
        "metrics": {"anomalies": len(red), "unique": pct == 100},
        "notes": f"authenticity={pct}%",
    }


# --------------------------------------------------------------------------- fingerprintjs


def extract_fingerprintjs(text: str) -> dict:
    m = re.search(r"Visitor identifier:\s*([0-9a-f]{32})", text or "")
    if not m:
        m = re.search(r"\b([0-9a-f]{32})\b", text or "")
    if not m:
        return {
            "verdict": "error",
            "red_items": [],
            "metrics": {"fingerprint_hash": None},
            "notes": "FingerprintJS 没算出 visitor id",
        }
    return {
        "verdict": "pass",
        "red_items": [],
        "metrics": {"fingerprint_hash": m.group(1)},
        "notes": "",
    }


# --------------------------------------------------------------------------- sannysoft


def extract_sannysoft(text: str) -> dict:
    rows: list[tuple[str, str]] = []
    lines = (text or "").splitlines()
    i = 0
    while i < len(lines):
        m = re.match(r'\s*- row "(.*?)":\s*$', lines[i])
        if m:
            name = m.group(1)
            cells: list[str] = []
            j = i + 1
            while j < len(lines) and re.match(r"\s+- cell", lines[j]):
                cm = re.match(r'\s+- cell(?::| "(.*?)")?\s*$', lines[j])
                cells.append(cm.group(1) if cm and cm.group(1) else "")
                j += 1
            result = " ".join(c for c in cells[1:] if c).strip()
            if len(cells) >= 2:
                rows.append((cells[0], result))
            i = j
            continue
        i += 1
    if not rows:
        return {
            "verdict": "error",
            "red_items": [],
            "metrics": {"failed_rows": None, "warn_rows": None},
            "notes": "sannysoft 结果表没解析到行",
        }
    failed, warned, image_only = [], [], []
    for name, result in rows:
        low = result.lower()
        if not result:
            image_only.append(name)
            continue
        if "failed" in low or low.startswith("fail"):
            failed.append((name, result))
        elif "warn" in low:
            warned.append((name, result))
    red = []
    for name, result in failed:
        slug = re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")
        red.append(_red(f"sannysoft.table.{slug}", f"{name}: {result}", "high"))
    for name, result in warned:
        slug = re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")
        red.append(_red(f"sannysoft.table.{slug}", f"{name}: {result}", "medium"))
    return {
        "verdict": _verdict(red),
        "red_items": red,
        "metrics": {"failed_rows": len(failed), "warn_rows": len(warned)},
        "notes": f"rows={len(rows)}, 无文本结论（图片/空）的 {len(image_only)} 行: {image_only[:6]}",
    }


# --------------------------------------------------------------------------- amiunique


def extract_amiunique(text: str) -> dict:
    attrs = re.findall(r'\s*- row "\d+ - [^"]*":', text or "")
    nan = "NaN %" in (text or "")
    if len(attrs) < 10:
        return {
            "verdict": "error",
            "red_items": [],
            "metrics": {"unique": None},
            "notes": f"AmIUnique 指纹属性表只有 {len(attrs)} 行，页面没算完",
        }
    return {
        "verdict": "pass",
        "red_items": [],
        "metrics": {"unique": None},
        "notes": f"指纹属性 {len(attrs)} 条" + ("；唯一性比例为 NaN %（对方统计接口没回数据）" if nan else ""),
    }


# --------------------------------------------------------------------------- pixelscan


def extract_pixelscan(text: str) -> dict:
    t = text or ""
    if "Collecting Data" in t or "scanning" in t.lower():
        return {
            "verdict": "error",
            "red_items": [],
            "metrics": {"anomalies": None},
            "notes": "Pixelscan 停在 Collecting Data…，扫描没完成，拿不到结论",
        }
    red = []
    for line in re.findall(r"listitem: ([^\n]+)", t):
        if re.search(r"inconsistent|mismatch|masked|bot|robot|fake", line, re.I):
            red.append(_red("pixelscan.verdict." + re.sub(r"[^a-z0-9]+", "_", line.lower())[:40],
                            line[:120], "high"))
    return {
        "verdict": _verdict(red),
        "red_items": red,
        "metrics": {"anomalies": len(red)},
        "notes": "",
    }


# --------------------------------------------------------------------------- deviceinfo


def _useful_after(chunk: str, needle: str) -> str | None:
    for value in _after(chunk, needle):
        if value.strip() and value.strip() != "i":
            return value
    return None


def extract_deviceinfo(text: str) -> dict:
    t = text or ""
    if "User Agent:" not in t:
        return {
            "verdict": "error",
            "red_items": [],
            "metrics": {},
            "notes": "DeviceInfo 页面没渲染出字段",
        }
    red = []
    fields = {}
    for label in ("Fingerprinting Resistance:", "Canvas Fingerprinting:",
                  "AudioContext Fingerprinting:", "Graphics Card Name / Driver:",
                  "HTTP Version:", "Operating System:"):
        value = _useful_after(t, label)
        if value:
            fields[label.rstrip(":")] = value
            if "Spoofed" in value:
                slug = re.sub(r"[^a-z0-9]+", "_", label.rstrip(":").lower()).strip("_")
                red.append(_red(f"deviceinfo.field.{slug}", f"{label} {value}", "medium"))
    webgl_disabled = "WebGL:" in t and "Enabled" not in t.split("WebGL:")[1][:160]
    return {
        "verdict": _verdict(red),
        "red_items": red,
        "metrics": {},
        "notes": "；".join(f"{k}={v}" for k, v in fields.items()) + ("；WebGL 没启用" if webgl_disabled else ""),
    }


# --------------------------------------------------------------------------- iphey


def extract_iphey(text: str) -> dict:
    t = text or ""
    if "Analyzing" in t and "MX Score" in t:
        return {
            "verdict": "error",
            "red_items": [],
            "metrics": {"trust_score": None},
            "notes": "iphey 一直停在 Analyzing / MX Score 0，测试没跑完",
        }
    m = re.search(r'(\d+)\s*\n?\s*- heading "MX Score"', t)
    if not m:
        m = re.search(r"(\d+)\s+MX Score", t)
    if not m:
        return {"verdict": "error", "red_items": [], "metrics": {"trust_score": None},
                "notes": "iphey 没给出 MX Score"}
    score = int(m.group(1))
    red = [] if score > 0 else [_red("iphey.score", "MX Score 0", "high", "iphey 可信度评分 0")]
    return {"verdict": _verdict(red), "red_items": red, "metrics": {"trust_score": score},
            "notes": f"MX Score={score}"}


# --------------------------------------------------------------------------- ipleak


def extract_ipleak(text: str) -> dict:
    t = text or ""
    has_ip_table = "IP Address details" in t and re.search(r"row \"IP: [0-9.]+", t) is not None
    if not has_ip_table:
        return {"verdict": "error", "red_items": [], "metrics": {},
                "notes": "ipleak 没渲染出 IP 详情表"}
    red = []
    if "leaking WebRTC" in t and "Local address hidden" not in t:
        red.append(_red("ipleak.webrtc.local_ip", "WebRTC 暴露本地 IP", "high"))
    dns = re.search(r"DNS Address - (\d+) servers detected, (\d+) tests, (\d+) errors\.", t)
    servers = int(dns.group(1)) if dns else None
    errors = int(dns.group(3)) if dns else None
    if dns and servers > 0:
        red.append(_red("ipleak.dns.servers", f"DNS 检到 {servers} 个服务器", "high"))
    ip_row = re.search(r'row "IP: ([0-9.]+)"', t)
    return {
        "verdict": _verdict(red),
        "red_items": red,
        "metrics": {},
        "notes": (
            f"IP={ip_row.group(1) if ip_row else '?'}；DNS servers={servers}, tests/errors={errors}"
            "；WebRTC 本地地址 mDNS 隐藏" if "Local address hidden" in t else f"IP={ip_row.group(1) if ip_row else '?'}"
        ),
    }


EXTRACTORS = {
    "creepjs": extract_creepjs,
    "creepjs_worker": extract_creepjs_worker,
    "browserscan": extract_browserscan,
    "fingerprintjs": extract_fingerprintjs,
    "sannysoft": extract_sannysoft,
    "amiunique": extract_amiunique,
    "pixelscan": extract_pixelscan,
    "deviceinfo": extract_deviceinfo,
    "iphey": extract_iphey,
    "ipleak": extract_ipleak,
}


def extract(site_id: str, text: str) -> dict:
    extractor = EXTRACTORS.get(site_id)
    if extractor is None:
        raise KeyError(f"no extractor for station {site_id!r}")
    return extractor(text or "")
