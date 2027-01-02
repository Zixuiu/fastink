#!/usr/bin/env python3
"""Layout / DOM geometry diff harness for Obscura-Forged parity (§2.8).

Loads the same URL list in two backends — a real Chromium and the Obscura /
FastInk engine — runs one identical collection script in each page, and diffs
per-element geometry and computed styles. Anything above 2 px is a failure.

Usage:
    python3 tools/layout_diff.py --obscura-cdp http://127.0.0.1:9222
    python3 tools/layout_diff.py --obscura-bin /opt/obscura/obscura --out out/
    python3 tools/layout_diff.py --chromium-cdp http://127.0.0.1:9333 \
        --obscura-cdp ws://127.0.0.1:9222/devtools/browser/<id> --urls sites.txt

Exit code is 0 when every page is within tolerance, 1 otherwise, 2 on harness
errors (missing backends, missing playwright).
"""

from __future__ import annotations

import argparse
import asyncio
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

FIXTURE_DIR = Path(__file__).resolve().parent / "layout-diff" / "fixtures"
PIXEL_TOLERANCE = 2.0
MAX_ELEMENTS = 4000

# Both backends present the exact same user agent: sites sniff it and serve
# different markup to an engine that sends no UA, which turned the comparison
# into "two different pages" instead of "same page, two renderers".
DEFAULT_USER_AGENT = (
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) "
    "Chrome/140.0.0.0 Safari/537.36"
)

STYLE_PROPS = [
    "display",
    "position",
    "float",
    "clear",
    "box-sizing",
    "overflow-x",
    "overflow-y",
    "visibility",
    "opacity",
    "z-index",
    "font-family",
    "font-size",
    "font-weight",
    "line-height",
    "letter-spacing",
    "word-spacing",
    "text-align",
    "white-space",
    "text-transform",
    "vertical-align",
    "color",
    "background-color",
    "border-top-width",
    "border-right-width",
    "border-bottom-width",
    "border-left-width",
    "border-top-color",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
    "width",
    "height",
    "min-width",
    "min-height",
    "max-width",
    "max-height",
    "top",
    "right",
    "bottom",
    "left",
    "flex-direction",
    "flex-wrap",
    "justify-content",
    "align-items",
    "gap",
    "grid-template-columns",
    "transform",
]

COLLECT_JS = r"""
(styleProps) => {
  var MAX = %d;
  function pathFor(el) {
    var parts = [];
    var cur = el;
    while (cur && cur !== document.documentElement) {
      var parent = cur.parentNode;
      if (!parent || !parent.children) break;
      var index = 0;
      var sib = cur.previousElementSibling;
      while (sib) { index++; sib = sib.previousElementSibling; }
      parts.unshift(cur.tagName.toLowerCase() + ':' + index);
      cur = parent;
    }
    return parts.join('/');
  }
  var skip = {SCRIPT: 1, STYLE: 1, TEMPLATE: 1, NOSCRIPT: 1, HEAD: 1, META: 1, LINK: 1, TITLE: 1};
  var nodes = [];
  if (document.body) {
    nodes.push(document.body);
    var all = document.body.querySelectorAll('*');
    for (var i = 0; i < all.length && nodes.length < MAX; i++) {
      if (!skip[all[i].tagName]) nodes.push(all[i]);
    }
  }
  var elements = [];
  for (var j = 0; j < nodes.length; j++) {
    var el = nodes[j];
    var rect = el.getBoundingClientRect();
    var cs = window.getComputedStyle(el);
    var style = {};
    for (var k = 0; k < styleProps.length; k++) {
      style[styleProps[k]] = cs.getPropertyValue(styleProps[k]);
    }
    var cls = '';
    if (el.className && typeof el.className === 'string') cls = el.className;
    elements.push({
      key: pathFor(el),
      tag: el.tagName.toLowerCase(),
      id: el.id || '',
      cls: cls,
      rect: {x: rect.x, y: rect.y, width: rect.width, height: rect.height},
      offsetWidth: el.offsetWidth || 0,
      offsetHeight: el.offsetHeight || 0,
      clientWidth: el.clientWidth || 0,
      clientHeight: el.clientHeight || 0,
      scrollWidth: el.scrollWidth || 0,
      scrollHeight: el.scrollHeight || 0,
      style: style
    });
  }
  var de = document.documentElement;
  return {
    url: location.href,
    title: document.title,
    viewport: {
      innerWidth: window.innerWidth,
      innerHeight: window.innerHeight,
      devicePixelRatio: window.devicePixelRatio
    },
    document: {
      scrollWidth: de.scrollWidth,
      scrollHeight: de.scrollHeight,
      clientWidth: de.clientWidth,
      clientHeight: de.clientHeight
    },
    elements: elements
  };
}
""" % MAX_ELEMENTS

CATEGORY_ORDER = ["table", "flex", "grid", "float", "font", "svg", "text-flow"]
SVG_TAGS = {
    "svg", "path", "g", "circle", "rect", "line", "polyline", "polygon", "ellipse",
    "use", "defs", "symbol", "clippath", "mask", "marker", "lineargradient",
    "radialgradient", "stop", "text", "tspan", "foreignobject", "image", "pattern",
    "filter",
}
TABLE_TAGS = {
    "table", "thead", "tbody", "tfoot", "tr", "td", "th", "caption", "colgroup", "col",
}
FONT_DIFF_PROPS = {
    "style.font-family", "style.font-size", "style.font-weight", "style.line-height",
    "style.letter-spacing", "style.word-spacing", "style.text-align",
    "style.white-space", "style.text-transform", "style.vertical-align",
}


def classify_element(key, elems, diff_props):
    """Assign one primary layout feature bucket to a compared element.

    Priority: SVG subtree, table subtree, flex container subtree, grid
    container subtree, float subtree, font/text-style diff, plain text flow.
    """
    el = elems.get(key)
    if el is None:
        return "text-flow"
    parts = key.split("/")
    chain = []
    cur = ""
    for part in parts:
        cur = part if not cur else f"{cur}/{part}"
        chain.append(cur)
    tags = []
    styles = []
    for k in chain:
        e = elems.get(k)
        if e:
            tags.append(e.get("tag", ""))
            styles.append(e.get("style", {}))
    if el.get("tag") in SVG_TAGS or "svg" in tags:
        return "svg"
    if any(t in TABLE_TAGS for t in tags):
        return "table"
    for st in styles:
        if st.get("display", "") in ("flex", "inline-flex"):
            return "flex"
    for st in styles:
        if st.get("display", "") in ("grid", "inline-grid"):
            return "grid"
    for st in styles:
        if st.get("float", "none") not in ("", "none"):
            return "float"
    if diff_props & FONT_DIFF_PROPS:
        return "font"
    return "text-flow"


PIXEL_FIELDS = [
    ("rect", "x"),
    ("rect", "y"),
    ("rect", "width"),
    ("rect", "height"),
    ("offsetWidth", None),
    ("offsetHeight", None),
    ("clientWidth", None),
    ("clientHeight", None),
    ("scrollWidth", None),
    ("scrollHeight", None),
]


def px_number(value):
    """Return float value for a computed-style px length, else None."""
    if isinstance(value, (int, float)):
        return float(value)
    if not isinstance(value, str):
        return None
    text = value.strip()
    if text.endswith("px"):
        try:
            return float(text[:-2])
        except ValueError:
            return None
    return None


def diff_page(backend_a, backend_b):
    """Compare two collected snapshots of the same URL."""
    elems_a = {e["key"]: e for e in backend_a["elements"]}
    elems_b = {e["key"]: e for e in backend_b["elements"]}

    missing_in_a = [k for k in elems_b if k not in elems_a]
    missing_in_b = [k for k in elems_a if k not in elems_b]
    common = [e["key"] for e in backend_a["elements"] if e["key"] in elems_b]

    per_prop_max = {}
    over_threshold = []
    categorical = []
    worst_px = 0.0
    categories = {
        c: {"elements_compared": 0, "elements_within": 0, "over_threshold": 0}
        for c in CATEGORY_ORDER
    }

    for key in common:
        a = elems_a[key]
        b = elems_b[key]
        element_diffs = []
        element_worst = 0.0
        for scope, field in PIXEL_FIELDS:
            av = a[scope][field] if field else a[scope]
            bv = b[scope][field] if field else b[scope]
            name = f"{scope}.{field}" if field else scope
            # SVG elements have no offsetWidth/offsetHeight in Chromium; the
            # collection script coerces those undefined reads to 0, and this
            # keeps a stray null from crashing the whole run.
            delta = abs(float(av or 0) - float(bv or 0))
            per_prop_max[name] = max(per_prop_max.get(name, 0.0), delta)
            if delta > element_worst:
                element_worst = delta
            if delta > PIXEL_TOLERANCE:
                element_diffs.append({"prop": name, "a": av, "b": bv, "delta": round(delta, 2)})
        for prop in STYLE_PROPS:
            av = a["style"].get(prop, "")
            bv = b["style"].get(prop, "")
            if av == bv:
                continue
            an, bn = px_number(av), px_number(bv)
            if an is not None and bn is not None:
                delta = abs(an - bn)
                per_prop_max[f"style.{prop}"] = max(per_prop_max.get(f"style.{prop}", 0.0), delta)
                if delta > element_worst:
                    element_worst = delta
                if delta > PIXEL_TOLERANCE:
                    element_diffs.append(
                        {"prop": f"style.{prop}", "a": av, "b": bv, "delta": round(delta, 2)}
                    )
            else:
                categorical.append(
                    {"key": key, "tag": a["tag"], "prop": f"style.{prop}", "a": av, "b": bv}
                )
        if element_worst > worst_px:
            worst_px = element_worst
        if element_diffs:
            over_threshold.append(
                {
                    "key": key,
                    "tag": a["tag"],
                    "id": a["id"],
                    "cls": a["cls"],
                    "max_px": round(element_worst, 2),
                    "diffs": element_diffs,
                }
            )
        cat = classify_element(key, elems_a, {d["prop"] for d in element_diffs})
        if cat not in categories:
            categories[cat] = {"elements_compared": 0, "elements_within": 0, "over_threshold": 0}
        categories[cat]["elements_compared"] += 1
        if element_diffs:
            categories[cat]["over_threshold"] += 1
        else:
            categories[cat]["elements_within"] += 1

    over_threshold.sort(key=lambda item: item["max_px"], reverse=True)
    # __OBSCURA_LAYOUT_PARITY__ A DOM that differs (a different nav, a
    # different baked-in banner) is not a layout difference: the two pages
    # are not comparable element by element. Those pages are reported as
    # STRUCT and kept out of the pass rate instead of being scored against
    # every element of the other document.
    structural = bool(missing_in_a) or bool(missing_in_b)
    failed = bool(over_threshold) or structural
    return {
        "max_px": round(worst_px, 2),
        "per_prop_max": {k: round(v, 2) for k, v in sorted(per_prop_max.items()) if v > 0},
        "elements_compared": len(common),
        "elements_within": len(common) - len(over_threshold),
        "elements_a": len(elems_a),
        "elements_b": len(elems_b),
        "missing_in_a": missing_in_a[:50],
        "missing_in_b": missing_in_b[:50],
        "over_threshold": over_threshold,
        "categorical": categorical[:200],
        "categorical_count": len(categorical),
        "categories": categories,
        "structural": structural,
        "kind": "STRUCT" if structural else ("FAIL" if over_threshold else "PASS"),
        "failed": failed,
    }


async def connect_browser(playwright, backend, endpoint, args):
    if backend == "chromium":
        if endpoint:
            return await playwright.chromium.connect_over_cdp(endpoint)
        # Playwright's headless default args carry `--hide-scrollbars`, which
        # makes Chromium reserve no gutter while the engine keeps its classic
        # scrollbar slot. That 15-16px shifts every block on the page, so drop
        # the flag and compare scrollbar behaviour like a real browser window.
        launch = {"headless": True, "ignore_default_args": ["--hide-scrollbars"]}
        chromium_bin = getattr(args, "chromium_bin", None)
        if chromium_bin:
            launch["executable_path"] = chromium_bin
        return await playwright.chromium.launch(**launch)
    if backend == "obscura":
        if endpoint:
            return await playwright.chromium.connect_over_cdp(endpoint)
        raise RuntimeError("obscura backend needs --obscura-cdp or --obscura-bin")
    raise ValueError(backend)


async def launch_obscura(args):
    """Spawn `obscura serve` and return (process, cdp_endpoint, cleanup_dir)."""
    tmp = tempfile.TemporaryDirectory(prefix="layout-diff-obscura-")
    ready = Path(tmp.name) / "ready.json"
    cmd = [
        args.obscura_bin,
        "serve",
        "--host",
        "127.0.0.1",
        "--port",
        "0",
        "--ready-file",
        str(ready),
        "--storage-dir",
        str(Path(tmp.name) / "storage"),
        "--quiet",
        "--allow-file-access",
    ]
    if args.obscura_stealth:
        cmd.append("--stealth")
    proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    for _ in range(600):
        if ready.is_file():
            try:
                port = json.loads(ready.read_text())["port"]
                return proc, f"http://127.0.0.1:{port}", tmp
            except Exception:
                pass
        if proc.poll() is not None:
            err = proc.stderr.read() if proc.stderr else ""
            tmp.cleanup()
            raise RuntimeError(f"obscura exited early: {err[-500:]}")
        await asyncio.sleep(0.1)
    proc.terminate()
    tmp.cleanup()
    raise RuntimeError("obscura did not publish a ready file within 60s")


async def collect_page(browser, url, viewport, wait_ms, timeout_ms, user_agent=None):
    context = await browser.new_context(
        viewport={"width": viewport[0], "height": viewport[1]},
        device_scale_factor=1,
        locale="en-US",
        timezone_id="UTC",
        user_agent=user_agent,
    )
    try:
        page = await context.new_page()
        try:
            await page.goto(url, wait_until="load", timeout=timeout_ms)
        except Exception as exc:  # navigation errors surface per page
            return {"error": str(exc)}
        await page.wait_for_timeout(wait_ms)
        try:
            await page.add_style_tag(
                content="*,*::before,*::after{animation:none!important;transition:none!important;"
                "caret-color:transparent!important}",
                timeout=3000,
            )
        except Exception:
            # Some engines tear down the execution context on injection; the
            # fixtures below are already animation-free, so carry on.
            pass
        try:
            data = await page.evaluate(COLLECT_JS, STYLE_PROPS)
        except Exception as exc:
            return {"error": f"evaluate failed: {exc}"}
        return data
    finally:
        await context.close()


def resolve_urls(args):
    urls = []
    if args.urls_file:
        for line in Path(args.urls_file).read_text().splitlines():
            line = line.strip()
            if line and not line.startswith("#"):
                urls.append(line)
    for url in args.urls:
        if Path(url).is_file() and not url.startswith("http"):
            urls.append(Path(url).resolve().as_uri())
        else:
            urls.append(url)
    if urls:
        return urls
    fixtures = sorted(FIXTURE_DIR.glob("*.html"))
    if not fixtures:
        raise SystemExit(f"no fixtures found in {FIXTURE_DIR}")
    if args.fixture_base:
        return [args.fixture_base.rstrip("/") + "/" + f.stem for f in fixtures]
    return [f.as_uri() for f in fixtures]


def trim_payload(payload):
    """Keep committed results readable by bounding per-page detail lists."""
    for page in payload.get("pages", []):
        diff = page.get("diff")
        if not isinstance(diff, dict):
            continue
        for key in ("over_threshold", "categorical"):
            items = diff.get(key)
            if isinstance(items, list) and len(items) > 25:
                diff[key] = items[:25]
    return payload


def label_for(url):
    if url.startswith("file://"):
        return Path(url.replace("file://", "")).stem
    return url


def render_report(payload):
    cfg = payload["config"]
    pages = payload["pages"]
    summary = payload["summary"]
    lines = []
    lines.append("# Layout / DOM diff report")
    lines.append("")
    lines.append(f"- Backend A (reference): `{cfg['backend_a']}` {cfg['endpoint_a'] or '(playwright bundled chromium)'}")
    lines.append(f"- Backend B (under test): `{cfg['backend_b']}` {cfg['endpoint_b'] or '(launched)'}")
    lines.append(f"- Viewport: {cfg['viewport'][0]}x{cfg['viewport'][1]} @ DPR 1, locale en-US")
    lines.append(f"- User agent (both backends): `{cfg.get('user_agent', '')}`")
    lines.append(f"- Failure threshold: **>{cfg['tolerance']:g}px** on any measured pixel property")
    lines.append(
        f"- Pages: {summary['pages']} — PASS {summary['pass']}, FAIL {summary['fail']}, "
        f"STRUCT {summary['struct']} (DOM differs, excluded from the pass rate), ERROR {summary['error']}"
    )
    lines.append(
        f"- Elements within {cfg['tolerance']:g}px: **{summary['elements_within']}/{summary['elements_compared']}** "
        f"({summary['element_pass_rate'] * 100:.1f}%) over {summary['pages_scored']} scored pages"
    )
    lines.append("")
    lines.append("## Top 20 worst page/element pairs")
    lines.append("")
    lines.append("| # | page | element | max px | worst props |")
    lines.append("| --- | --- | --- | ---: | --- |")
    top = payload["top"]
    if not top:
        lines.append("| — | — | — | — | *(no element over threshold)* |")
    for i, item in enumerate(top, 1):
        props = ", ".join(f"{d['prop']} ({d['delta']}px)" for d in item["diffs"][:3])
        el = item["tag"] + (f"#{item['id']}" if item["id"] else "")
        lines.append(f"| {i} | {item['page']} | `{el}` `{item['key']}` | {item['max_px']} | {props} |")
    lines.append("")
    lines.append("## Category gap summary")
    lines.append("")
    lines.append("| category | elements | within 2px | pass rate | over 2px | share of gaps |")
    lines.append("| --- | ---: | ---: | ---: | ---: | ---: |")
    for cat, stats in (summary.get("category_summary") or {}).items():
        lines.append(
            f"| {cat} | {stats['elements_compared']} | {stats['elements_within']} | "
            f"{stats['pass_rate'] * 100:.1f}% | {stats['over_threshold']} | "
            f"{stats.get('gap_share', 0.0) * 100:.1f}% |"
        )
    lines.append("")
    if summary.get("genre_summary"):
        lines.append("## Genre pass rate")
        lines.append("")
        lines.append("| genre | pages | scored pages | elements | within 2px | pass rate | errors |")
        lines.append("| --- | ---: | ---: | ---: | ---: | ---: | ---: |")
        for genre, stats in summary["genre_summary"].items():
            lines.append(
                f"| {genre} | {stats['pages']} | {stats['scored_pages']} | "
                f"{stats['elements_compared']} | {stats['elements_within']} | "
                f"{stats['pass_rate'] * 100:.1f}% | {stats['error']} |"
            )
        lines.append("")
    lines.append("## Per-page summary")
    lines.append("")
    lines.append("| page | elements | within 2px | pass rate | max px | over 2px | missing | categorical style diffs | verdict |")
    lines.append("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |")
    for p in pages:
        if p.get("error"):
            lines.append(f"| {p['page']} | — | — | — | — | — | — | — | ERROR: {p['error']} |")
            continue
        d = p["diff"]
        missing = len(d["missing_in_a"]) + len(d["missing_in_b"])
        verdict = d["kind"]
        rate = p.get("pass_rate")
        if rate is None:
            rate = (
                d["elements_within"] / d["elements_compared"]
                if d["elements_compared"]
                else 0.0
            )
        lines.append(
            f"| {p['page']} | {d['elements_compared']} | {d['elements_within']} | "
            f"{rate * 100:.1f}% | {d['max_px']} | "
            f"{len(d['over_threshold'])} | {missing} | {d['categorical_count']} | {verdict} |"
        )
    lines.append("")
    lines.append("## Per-property worst pixel error")
    lines.append("")
    agg = {}
    for p in pages:
        if p.get("error"):
            continue
        for prop, value in p["diff"]["per_prop_max"].items():
            agg[prop] = max(agg.get(prop, 0.0), value)
    if agg:
        lines.append("| property | max px across all pages |")
        lines.append("| --- | ---: |")
        for prop, value in sorted(agg.items(), key=lambda kv: kv[1], reverse=True):
            lines.append(f"| {prop} | {value} |")
    else:
        lines.append("*(no measured pixel differences)*")
    lines.append("")
    lines.append("## Failing elements")
    lines.append("")
    any_fail = False
    for p in pages:
        if p.get("error"):
            continue
        d = p["diff"]
        if not (d["over_threshold"] or d["missing_in_a"] or d["missing_in_b"]):
            continue
        any_fail = True
        lines.append(f"### {p['page']}")
        lines.append("")
        if d["missing_in_a"]:
            lines.append(f"- missing in A (only in B): {', '.join('`' + k + '`' for k in d['missing_in_a'][:20])}")
        if d["missing_in_b"]:
            lines.append(f"- missing in B (only in A): {', '.join('`' + k + '`' for k in d['missing_in_b'][:20])}")
        if d["over_threshold"]:
            lines.append("")
            lines.append("| element | max px | diffs |")
            lines.append("| --- | ---: | --- |")
            for item in d["over_threshold"][:40]:
                el = item["tag"] + (f"#{item['id']}" if item["id"] else "")
                diffs = "; ".join(
                    f"{x['prop']}: {x['a']} vs {x['b']} ({x['delta']}px)" for x in item["diffs"][:4]
                )
                lines.append(f"| `{el}` `{item['key']}` | {item['max_px']} | {diffs} |")
        lines.append("")
    if not any_fail:
        lines.append("*(none)*")
        lines.append("")
    return "\n".join(lines) + "\n"


async def run(args):
    try:
        from playwright.async_api import async_playwright
    except ImportError:
        print("playwright is required: pip install playwright && playwright install chromium", file=sys.stderr)
        return 2

    urls = resolve_urls(args)
    viewport = [int(v) for v in args.viewport.split("x")]
    obscura_proc = None
    obscura_tmp = None
    obscura_endpoint = args.obscura_cdp
    if not obscura_endpoint and args.obscura_bin:
        obscura_proc, obscura_endpoint, obscura_tmp = await launch_obscura(args)

    pages_out = []
    try:
        async with async_playwright() as pw:
            browser_a = await connect_browser(pw, "chromium", args.chromium_cdp, args)
            browser_b = await connect_browser(pw, "obscura", obscura_endpoint, args)
            for url in urls:
                name = label_for(url)
                print(f"[layout-diff] {name}", flush=True)
                _t0 = time.monotonic()
                snap_a = await collect_page(
                    browser_a, url, viewport, args.wait_ms, args.timeout_ms, args.user_agent
                )
                _t1 = time.monotonic()
                snap_b = await collect_page(
                    browser_b, url, viewport, args.wait_ms, args.timeout_ms, args.user_agent
                )
                _t2 = time.monotonic()
                if args.timing:
                    print(f"[timing] {name} A={_t1 - _t0:.1f}s B={_t2 - _t1:.1f}s", flush=True)
                if "error" in snap_a or "error" in snap_b:
                    pages_out.append(
                        {
                            "url": url,
                            "page": name,
                            "error": f"A: {snap_a.get('error', 'ok')} / B: {snap_b.get('error', 'ok')}",
                        }
                    )
                    continue
                diff = diff_page(snap_a, snap_b)
                page_rate = (
                    round(diff["elements_within"] / diff["elements_compared"], 4)
                    if diff["elements_compared"]
                    else 0.0
                )
                pages_out.append(
                    {
                        "url": url,
                        "page": name,
                        "diff": diff,
                        "failed": diff["failed"],
                        "kind": diff["kind"],
                        "max_px": diff["max_px"],
                        "elements_compared": diff["elements_compared"],
                        "elements_within": diff["elements_within"],
                        "pass_rate": page_rate,
                    }
                )
            if not args.chromium_cdp:
                await browser_a.close()
    finally:
        if obscura_proc is not None:
            obscura_proc.terminate()
            try:
                obscura_proc.wait(timeout=10)
            except Exception:
                obscura_proc.kill()
        if obscura_tmp is not None:
            obscura_tmp.cleanup()

    top = []
    for p in pages_out:
        if p.get("error"):
            continue
        for item in p["diff"]["over_threshold"]:
            entry = dict(item)
            entry["page"] = p["page"]
            top.append(entry)
    top.sort(key=lambda it: it["max_px"], reverse=True)
    top = top[:20]

    scored = [p for p in pages_out if not p.get("error") and p["diff"]["kind"] != "STRUCT"]
    scored_elements = sum(p["diff"]["elements_compared"] for p in scored)
    scored_within = sum(p["diff"]["elements_within"] for p in scored)
    category_summary = {}
    for p in scored:
        for cat, stats in p["diff"].get("categories", {}).items():
            agg = category_summary.setdefault(
                cat,
                {"elements_compared": 0, "elements_within": 0, "over_threshold": 0},
            )
            for field in ("elements_compared", "elements_within", "over_threshold"):
                agg[field] += stats.get(field, 0)
    for cat, agg in category_summary.items():
        compared = agg["elements_compared"]
        agg["pass_rate"] = round(agg["elements_within"] / compared, 4) if compared else 0.0
    total_gap = sum(v["over_threshold"] for v in category_summary.values())
    for cat in category_summary:
        agg = category_summary[cat]
        agg["gap_share"] = round(agg["over_threshold"] / total_gap, 4) if total_gap else 0.0
    ordered_categories = {
        c: category_summary[c] for c in CATEGORY_ORDER if c in category_summary
    }
    for c, v in category_summary.items():
        ordered_categories.setdefault(c, v)
    summary = {
        "pages": len(pages_out),
        "pass": sum(1 for p in pages_out if p.get("kind") == "PASS"),
        "fail": sum(1 for p in pages_out if p.get("kind") == "FAIL"),
        "struct": sum(1 for p in pages_out if p.get("kind") == "STRUCT"),
        "error": sum(1 for p in pages_out if p.get("error")),
        "pages_scored": len(scored),
        "elements_compared": scored_elements,
        "elements_within": scored_within,
        "element_pass_rate": round(scored_within / scored_elements, 4) if scored_elements else 0.0,
        "category_summary": ordered_categories,
    }

    genres = None
    cats_path = getattr(args, "site_categories", None)
    if cats_path:
        try:
            cats_path_obj = Path(cats_path)
            if not cats_path_obj.is_absolute() and not cats_path_obj.exists():
                cats_path_obj = Path(args.urls_file).resolve().parent / cats_path_obj
            cats_data = json.loads(cats_path_obj.read_text())
            genres = cats_data.get("sites", {})
        except Exception as exc:  # keep the run going if the tag file is missing
            print(f"[layout-diff] category file ignored: {exc}", file=sys.stderr)
    genre_summary = {}
    if genres:
        for p in pages_out:
            genre = genres.get(p["url"], "other")
            agg = genre_summary.setdefault(
                genre,
                {
                    "pages": 0,
                    "scored_pages": 0,
                    "elements_compared": 0,
                    "elements_within": 0,
                    "struct": 0,
                    "error": 0,
                },
            )
            agg["pages"] += 1
            if p.get("error"):
                agg["error"] += 1
                continue
            if p.get("kind") == "STRUCT":
                agg["struct"] += 1
                continue
            agg["scored_pages"] += 1
            agg["elements_compared"] += p["diff"]["elements_compared"]
            agg["elements_within"] += p["diff"]["elements_within"]
        for agg in genre_summary.values():
            compared = agg["elements_compared"]
            agg["pass_rate"] = (
                round(agg["elements_within"] / compared, 4) if compared else 0.0
            )
        summary["genre_summary"] = dict(
            sorted(genre_summary.items(), key=lambda kv: kv[1]["elements_compared"], reverse=True)
        )

    payload = {
        "config": {
            "backend_a": "chromium",
            "endpoint_a": args.chromium_cdp,
            "backend_b": "obscura",
            "endpoint_b": obscura_endpoint or args.obscura_cdp,
            "viewport": viewport,
            "tolerance": PIXEL_TOLERANCE,
            "wait_ms": args.wait_ms,
            "user_agent": args.user_agent,
            "urls": urls,
        },
        "pages": pages_out,
        "top": top,
        "summary": summary,
    }

    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / "layout-diff.json").write_text(
        json.dumps(trim_payload(payload), indent=2, ensure_ascii=False)
    )
    report = render_report(payload)
    (out_dir / "layout-diff.md").write_text(report)
    print(f"[layout-diff] report: {out_dir / 'layout-diff.md'}")
    failed = any(p.get("failed") or p.get("error") for p in pages_out)
    return 1 if failed else 0


def main():
    parser = argparse.ArgumentParser(description="Layout/DOM parity diff between Chromium and Obscura")
    parser.add_argument("urls", nargs="*", help="URLs or local files; default: 20 bundled fixtures")
    parser.add_argument("--urls-file", help="file with one URL per line (# comments allowed)")
    parser.add_argument(
        "--site-categories",
        help="JSON file with {sites: {url: genre}} (relative paths resolve next to --urls-file)",
    )
    parser.add_argument("--fixture-base", help="load bundled fixtures from this URL prefix (e.g. FastInk http://127.0.0.1:8793/render)")
    parser.add_argument("--chromium-cdp", help="CDP endpoint of an external Chromium (default: launch playwright chromium)")
    parser.add_argument("--chromium-bin", help="path to a Chromium binary to launch instead of playwright's bundled one")
    parser.add_argument("--obscura-cdp", help="CDP endpoint of Obscura / FastInk engine (http://host:port or ws://...)")
    parser.add_argument("--obscura-bin", help="path to obscura binary; launched as `obscura serve` if --obscura-cdp is omitted")
    parser.add_argument("--obscura-stealth", action="store_true", help="pass --stealth when launching obscura")
    parser.add_argument(
        "--user-agent",
        default=DEFAULT_USER_AGENT,
        help="user agent sent by both backends (identical, so sites serve the same markup)",
    )
    parser.add_argument("--viewport", default="1280x800")
    parser.add_argument("--wait-ms", type=int, default=300, help="settle wait after load")
    parser.add_argument("--timeout-ms", type=int, default=30000)
    parser.add_argument("--out", default="layout-diff-out", help="output directory")
    parser.add_argument("--timing", action="store_true", help="print per-backend page timings")
    args = parser.parse_args()
    if not args.obscura_cdp and not args.obscura_bin:
        parser.error("one of --obscura-cdp or --obscura-bin is required")
    sys.exit(asyncio.run(run(args)))


if __name__ == "__main__":
    main()
