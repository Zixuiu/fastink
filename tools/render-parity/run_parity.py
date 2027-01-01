#!/usr/bin/env python3
"""Paired render comparison: Obscura vs Chromium on the same pages.

For every page the harness captures a viewport screenshot (same width, height,
device scale, light colour scheme, en-US/UTC) and the rendered DOM text from
both engines, then reports pixel difference, structural diagnostics and text
similarity. Outputs land in an output directory as

    <slug>.obscura.png  <slug>.chrome.png  results.json  report.md

The local fixture corpus lives in `fixtures/` (deterministic CSS layout repros
plus a few extra pages covering fonts, forms, SVG and media). Public pages come
from `sites.txt`. `check.py` consumes `<slug>.obscura.png` / `<slug>.chrome.png`
and runs the deterministic geometry assertions from `checks.json`.
"""

import argparse
import concurrent.futures
import difflib
import functools
import http.server
import json
import os
import re
import subprocess
import sys
import threading
import time
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from check import pair_metrics  # noqa: E402

CANONICAL_USER_AGENT = (
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) "
    "AppleWebKit/537.36 (KHTML, like Gecko) "
    "Chrome/143.0.0.0 Safari/537.36"
)

TEXT_JS = (
    "JSON.stringify({text:document.body?document.body.innerText:'',"
    "title:document.title})"
)


def slug_for(name):
    slug = re.sub(r"[^A-Za-z0-9._-]+", "-", name).strip("-")
    return slug or "page"


def normalize_text(text):
    return " ".join((text or "").split())


def text_similarity(left, right):
    left, right = normalize_text(left), normalize_text(right)
    if left == right:
        return 1.0
    if not left or not right:
        return 0.0
    return difflib.SequenceMatcher(None, left, right).ratio()


def serve_directory(directory):
    handler = functools.partial(
        http.server.SimpleHTTPRequestHandler, directory=str(directory)
    )

    class QuietHandler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=str(directory), **kwargs)

        def log_message(self, *args):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), QuietHandler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    return server, server.server_address[1]


def obscura_environment(width, height):
    env = dict(
        os.environ,
        OBSCURA_SHOT_W=str(width),
        OBSCURA_SHOT_H=str(height),
        OBSCURA_ALLOW_PRIVATE_NETWORK="1",
        OBSCURA_STRICT_SETTLE="1",
        OBSCURA_NAV_TIMEOUT_MS="45000",
        OBSCURA_PROFILE="0",
        OBSCURA_SHOT_EVAL_AT_CAPTURE="1",
    )
    return env


def capture_obscura(binary, url, screenshot, width, height, settle_s):
    command = [
        binary,
        "fetch",
        url,
        "--user-agent",
        CANONICAL_USER_AGENT,
        "--screenshot",
        str(screenshot),
        "--timeout",
        "45",
        "--wait",
        str(settle_s),
        "--allow-private-network",
        "--eval",
        TEXT_JS,
    ]
    started = time.time()
    try:
        result = subprocess.run(
            command,
            capture_output=True,
            text=True,
            timeout=90,
            env=obscura_environment(width, height),
        )
    except subprocess.TimeoutExpired:
        return {"ok": False, "error": "timeout", "elapsed_s": round(time.time() - started, 3)}
    elapsed = round(time.time() - started, 3)
    if result.returncode != 0 or not screenshot.is_file():
        return {
            "ok": False,
            "error": (result.stderr or result.stdout or "").strip()[-400:],
            "elapsed_s": elapsed,
        }
    text, title = "", ""
    for line in reversed(result.stdout.splitlines()):
        line = line.strip()
        if not line.startswith("{"):
            continue
        try:
            payload = json.loads(line)
        except json.JSONDecodeError:
            continue
        evaluation = payload.get("evaluation")
        if isinstance(evaluation, str):
            try:
                evaluation = json.loads(evaluation)
            except json.JSONDecodeError:
                evaluation = None
        if isinstance(evaluation, dict):
            text = evaluation.get("text", "")
            title = evaluation.get("title", "")
            break
    return {"ok": True, "elapsed_s": elapsed, "text": text, "title": title}


def capture_chromium(browser, url, screenshot, width, height, settle_ms, color_scheme="light"):
    started = time.time()
    context = browser.new_context(
        viewport={"width": width, "height": height},
        device_scale_factor=1,
        locale="en-US",
        timezone_id="UTC",
        color_scheme=color_scheme,
        user_agent=CANONICAL_USER_AGENT,
    )
    try:
        page = context.new_page()
        page.goto(url, wait_until="load", timeout=45_000)
        page.wait_for_timeout(settle_ms)
        page.screenshot(path=str(screenshot), animations="disabled")
        text = page.evaluate("document.body ? document.body.innerText : ''")
        title = page.title()
        return {
            "ok": True,
            "elapsed_s": round(time.time() - started, 3),
            "text": text or "",
            "title": title or "",
        }
    except Exception as error:  # noqa: BLE001 - recorded per page
        return {
            "ok": False,
            "error": f"{type(error).__name__}: {error}"[:400],
            "elapsed_s": round(time.time() - started, 3),
        }
    finally:
        context.close()


def blurred_diff_ratio(ours, chrome):
    """Diff ratio after a 1 px blur: glyph antialiasing/shift disappears, layout moves stay."""
    from scipy.ndimage import gaussian_filter

    left = gaussian_filter(ours.astype(np.float32), sigma=(1.0, 1.0, 0))
    right = gaussian_filter(chrome.astype(np.float32), sigma=(1.0, 1.0, 0))
    return float((np.abs(left - right).max(axis=2) > 16).mean())


def compare(obscura_png, chromium_png, obscura_text, chromium_text):
    ours = np.asarray(Image.open(obscura_png).convert("RGB"))
    chrome = np.asarray(Image.open(chromium_png).convert("RGB"))
    entry = {"obscura_size": list(ours.shape[1::-1]), "chromium_size": list(chrome.shape[1::-1])}
    if ours.shape != chrome.shape:
        entry["size_mismatch"] = True
        entry["metrics"] = pair_metrics(ours, chrome)
        entry["visible_diff_ratio"] = 1.0
        entry["text_similarity"] = round(text_similarity(obscura_text, chromium_text), 4)
        entry["text_exact"] = normalize_text(obscura_text) == normalize_text(chromium_text)
        return entry
    metrics = pair_metrics(ours, chrome)
    delta = np.abs(ours.astype(np.int16) - chrome.astype(np.int16))
    max_channel = delta.max(axis=2)
    entry["metrics"] = metrics
    entry["visible_diff_ratio"] = round(float((max_channel > 16).mean()), 6)
    entry["blurred_diff_ratio"] = round(blurred_diff_ratio(ours, chrome), 6)
    entry["text_similarity"] = round(text_similarity(obscura_text, chromium_text), 4)
    entry["text_exact"] = normalize_text(obscura_text) == normalize_text(chromium_text)
    return entry


def verdict(entry, pixel_threshold):
    if not entry.get("captured"):
        return "capture-failed"
    if entry.get("size_mismatch"):
        return "size-mismatch"
    pixel_ok = entry["visible_diff_ratio"] <= pixel_threshold
    text_ok = entry["text_similarity"] >= 0.98
    if pixel_ok and text_ok:
        return "match"
    if pixel_ok:
        return "pixel-match-text-differs"
    if text_ok:
        return "text-match-pixels-differ"
    return "mismatch"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--obscura-bin", default="/opt/obscura/obscura")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--corpus", choices=("local", "public", "all"), default="all")
    parser.add_argument("--fixtures-dir", type=Path, default=HERE / "fixtures")
    parser.add_argument("--sites-file", type=Path, default=HERE / "sites.txt")
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=800)
    parser.add_argument("--settle-ms", type=int, default=1000)
    parser.add_argument("--pixel-threshold", type=float, default=0.01)
    parser.add_argument("--only", default="")
    parser.add_argument(
        "--chromium-color-scheme",
        choices=("light", "dark"),
        default="light",
        help="Chromium prefers-color-scheme; Obscura currently defaults to dark",
    )
    parser.add_argument("--skip-chromium", action="store_true", help="reuse existing chromium screenshots")
    args = parser.parse_args()

    if args.corpus in ("local", "all") and (args.width, args.height) != (900, 1000):
        print(
            "note: checks.json geometry assertions assume a 900x1000 viewport; "
            "pass --width 900 --height 1000 for check.py to be meaningful",
            file=sys.stderr,
        )
    args.out.mkdir(parents=True, exist_ok=True)
    settle_s = max(1, round(args.settle_ms / 1000))

    targets = []
    if args.corpus in ("local", "all"):
        server, port = serve_directory(args.fixtures_dir)
        for path in sorted(args.fixtures_dir.glob("*.html")):
            name = path.stem
            if args.only and args.only not in name:
                continue
            targets.append(("local", name, f"http://127.0.0.1:{port}/{path.name}"))
    else:
        server = None

    if args.corpus in ("public", "all") and args.sites_file.is_file():
        for line in args.sites_file.read_text().splitlines():
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            if args.only and args.only not in line:
                continue
            host = re.sub(r"^https?://", "", line).split("/")[0]
            targets.append(("public", f"site-{host}", line))

    from playwright.sync_api import sync_playwright

    results = {}
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chromium", headless=True)
        chromium_version = browser.version
        for kind, name, url in targets:
            slug = slug_for(name)
            obscura_png = args.out / f"{slug}.obscura.png"
            chromium_png = args.out / f"{slug}.chrome.png"
            obscura = capture_obscura(
                args.obscura_bin, url, obscura_png, args.width, args.height, settle_s
            )
            if args.skip_chromium and chromium_png.is_file():
                chromium = {"ok": True, "text": "", "title": ""}
            else:
                chromium = capture_chromium(
                    browser,
                    url,
                    chromium_png,
                    args.width,
                    args.height,
                    args.settle_ms,
                    color_scheme=args.chromium_color_scheme,
                )
            entry = {
                "kind": kind,
                "url": url,
                "obscura": {k: v for k, v in obscura.items() if k != "text"},
                "chromium": {k: v for k, v in chromium.items() if k != "text"},
                "captured": bool(obscura.get("ok") and chromium.get("ok")),
            }
            if entry["captured"]:
                entry.update(
                    compare(
                        obscura_png,
                        chromium_png,
                        obscura.get("text", ""),
                        chromium.get("text", ""),
                    )
                )
                if args.skip_chromium and not chromium.get("text"):
                    entry["text_similarity"] = None
                    entry["text_exact"] = None
            entry["verdict"] = verdict(entry, args.pixel_threshold)
            results[slug] = entry
            line = f"{slug:44} {entry['verdict']:24}"
            if entry["captured"]:
                line += f" diff={entry['visible_diff_ratio']:.4f} mae={entry['metrics']['rgb_mae']:.4f} text={entry['text_similarity']}"
            print(line, flush=True)
        browser.close()
    if server is not None:
        server.shutdown()

    payload = {
        "obscura_bin": args.obscura_bin,
        "obscura_version": subprocess.run(
            [args.obscura_bin, "--version"], capture_output=True, text=True
        ).stdout.strip(),
        "chromium_version": chromium_version,
        "viewport": [args.width, args.height],
        "settle_ms": args.settle_ms,
        "pixel_threshold": args.pixel_threshold,
        "results": results,
    }
    (args.out / "results.json").write_text(json.dumps(payload, indent=2) + "\n")

    def summary(kind):
        rows = [e for e in results.values() if e["kind"] == kind]
        captured = [e for e in rows if e["captured"]]
        matches = [e for e in captured if e["verdict"] == "match"]
        pixel = [e for e in captured if e["visible_diff_ratio"] <= args.pixel_threshold]
        text = [e for e in captured if e["text_similarity"] >= 0.98]
        return {
            "pages": len(rows),
            "captured": len(captured),
            "match": len(matches),
            "pixel_match": len(pixel),
            "text_match": len(text),
        }

    counts = {k: summary(k) for k in ("local", "public")}
    lines = [
        "| 站点 | 类型 | 像素差>16 比例 | RGB MAE | DOM 文本相似度 | 判定 |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for slug, entry in results.items():
        if entry["captured"]:
            lines.append(
                f"| {slug} | {entry['kind']} | {entry['visible_diff_ratio']:.4f} | "
                f"{entry['metrics'].get('rgb_mae', '-')} | {entry['text_similarity']} | {entry['verdict']} |"
            )
        else:
            lines.append(f"| {slug} | {entry['kind']} | - | - | - | {entry['verdict']} |")
    (args.out / "report.md").write_text(
        f"# 渲染对拍结果\n\nObscura: {payload['obscura_version']}  Chromium: {chromium_version}\n"
        f"viewport {args.width}x{args.height}, settle {args.settle_ms} ms, "
        f"pixel threshold {args.pixel_threshold}\n\n"
        + json.dumps(counts, ensure_ascii=False, indent=2)
        + "\n\n"
        + "\n".join(lines)
        + "\n"
    )
    print(json.dumps(counts, ensure_ascii=False))


if __name__ == "__main__":
    main()
