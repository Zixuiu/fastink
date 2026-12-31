#!/usr/bin/env python3
"""Measure Obscura's Cloudflare Turnstile pass rate on public demo pages.

Runs a fresh Obscura process per attempt (bare or --stealth), loads a public
Turnstile demo page and waits for a non-empty cf-turnstile-response token.
If a Challenge iframe is present, it moves the mouse and clicks the checkbox
inside the widget (up to twice) before continuing to wait for the token.
The script uses only the Python standard library and the CDP WebSocket client
from tools/fingerprint-baseline/wsclient.py.

Example:
  python3 rust/bench_turnstile.py --binary /root/obscura-base \
      --runs 5 --mode both --out /tmp/turnstile-bench.json
"""

from __future__ import annotations

import argparse
import json
import os
import platform
import random
import shutil
import socket
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request
from pathlib import Path

TOOLS = Path(__file__).resolve().parent.parent / "tools" / "fingerprint-baseline"
sys.path.insert(0, str(TOOLS))

from wsclient import JsonChannel, WebSocket  # noqa: E402

PAGES = {
    "demo_turnstile_workers": {
        "url": "https://demo.turnstile.workers.dev/",
        "note": "Cloudflare Turnstile dummy login demo (test sitekey 1x...AA, always passes)",
    },
    "captcha_test_turnstile": {
        "url": "https://captcha-test.pages.dev/?type=turnstile",
        "note": "Captcha test page, Turnstile tab (test sitekey 1x...AA, always passes)",
    },
    "halit_test_keys": {
        "url": "https://projects.halit.org/nest-cloudflare-turnstile/demo/",
        "note": "Turnstile demo with Cloudflare public test keys (default 1x...AA)",
    },
    "bypass_so": {
        "url": "https://bypass.so/demo/cloudflare-turnstile",
        "note": "Turnstile demo using the always-passes test sitekey (1x...AA)",
    },
    "solvegate": {
        "url": "https://solvegate.io/demo",
        "note": "Live managed Turnstile widget with a real sitekey and server-side siteverify",
    },
}

TOKEN_JS = """(() => {
  const fields = Array.from(document.querySelectorAll(
    'input[name="cf-turnstile-response"], textarea[name="cf-turnstile-response"]'));
  const token = fields.reduce((best, f) => {
    const v = (f.value || '');
    return v.length > best.length ? v : best;
  }, '');
  return {
    token_len: token.length,
    has_widget: !!document.querySelector('.cf-turnstile, [class*="cf-turnstile"], iframe[src*="challenges.cloudflare.com"]'),
    title: document.title || '',
    body_len: document.body ? document.body.innerText.length : 0
  };
})()"""


def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def proc_tree_pids(root_pid: int) -> list[int]:
    children: dict[int, list[int]] = {}
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        try:
            with open(f"/proc/{name}/stat", "rb") as fh:
                data = fh.read().decode(errors="replace")
            rparen = data.rfind(")")
            ppid = int(data[rparen + 2:].split()[1])
            children.setdefault(ppid, []).append(int(name))
        except (OSError, IndexError, ValueError):
            continue
    out, stack = [], [root_pid]
    while stack:
        pid = stack.pop()
        out.append(pid)
        stack.extend(children.get(pid, []))
    return out


def tree_rss_mb(root_pid: int) -> float:
    total = 0
    for pid in proc_tree_pids(root_pid):
        try:
            with open(f"/proc/{pid}/status") as fh:
                for line in fh:
                    if line.startswith("VmRSS:"):
                        total += int(line.split()[1])
                        break
        except OSError:
            continue
    return round(total / 1024.0, 1)


class RssSampler(threading.Thread):
    def __init__(self, pid: int, interval: float = 0.1):
        super().__init__(daemon=True)
        self.pid = pid
        self.interval = interval
        self.peak = 0.0
        self.stop_flag = threading.Event()

    def run(self):
        while not self.stop_flag.is_set():
            rss = tree_rss_mb(self.pid)
            self.peak = max(self.peak, rss)
            self.stop_flag.wait(self.interval)

    def stop(self) -> float:
        self.stop_flag.set()
        self.join(timeout=1.0)
        return self.peak


class Obscura:
    def __init__(self, binary: str, stealth: bool, platform_name: str | None):
        self.binary = binary
        self.stealth = stealth
        self.platform_name = platform_name
        self.proc: subprocess.Popen | None = None
        self.tmpdir: str | None = None
        self.port = 0
        self.sampler: RssSampler | None = None
        self.ch: JsonChannel | None = None
        self.session_id: str | None = None
        self.startup_s = 0.0

    def start(self):
        self.port = free_port()
        self.tmpdir = tempfile.mkdtemp(prefix="turnstile-bench-")
        args = [
            self.binary, "serve", "--host", "127.0.0.1", "--port", str(self.port),
            "--quiet", "--max-connections", "16",
            "--storage-dir", os.path.join(self.tmpdir, "storage"),
        ]
        if self.stealth:
            args.append("--stealth")
            if self.platform_name:
                args += ["--platform", self.platform_name]
        t0 = time.time()
        self.proc = subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.sampler = RssSampler(self.proc.pid)
        self.sampler.start()
        deadline = t0 + 20
        while time.time() < deadline:
            if self.proc.poll() is not None:
                raise RuntimeError("obscura exited during startup")
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/json/version", timeout=1) as r:
                    if r.status == 200:
                        break
            except OSError:
                time.sleep(0.02)
        else:
            raise RuntimeError("obscura did not open its CDP port")
        self.startup_s = round(time.time() - t0, 3)

    def connect(self):
        ws = WebSocket(f"ws://127.0.0.1:{self.port}/devtools/browser", timeout=60)
        self.ch = JsonChannel(ws)
        params = {"url": "about:blank"}
        try:
            ctx = self.ch.call("Target.createBrowserContext", {}, timeout=10)
            params["browserContextId"] = ctx.get("browserContextId")
        except Exception:
            pass
        target = self.ch.call("Target.createTarget", params)
        attach = self.ch.call("Target.attachToTarget", {"targetId": target["targetId"], "flatten": True})
        self.session_id = attach["sessionId"]
        self.call("Page.enable")
        self.call("Runtime.enable")

    def call(self, method: str, params: dict | None = None, timeout: float = 60.0) -> dict:
        assert self.ch is not None
        body = {"id": 0, "method": method, "params": params or {}, "sessionId": self.session_id}
        self.ch._id += 1
        body["id"] = self.ch._id
        self.ch.ws.send(json.dumps(body))
        while True:
            raw = self.ch.ws.recv(timeout)
            msg = json.loads(raw)
            if msg.get("id") == body["id"]:
                if msg.get("error"):
                    raise RuntimeError(f"{method}: {msg['error']}")
                return msg.get("result", {})

    def evaluate(self, expr: str, timeout: float = 30.0):
        res = self.call("Runtime.evaluate", {"expression": expr, "returnByValue": True, "awaitPromise": True}, timeout)
        return res.get("result", {}).get("value")

    def close(self):
        peak = self.sampler.stop() if self.sampler else 0.0
        if self.proc and self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait(timeout=5)
        if self.tmpdir:
            shutil.rmtree(self.tmpdir, ignore_errors=True)
        return peak


DIAG_JS = """(() => {
  const c = document.createElement('canvas');
  const widget = document.querySelector('.cf-turnstile, [class*="cf-turnstile"]');
  const r = widget ? widget.getBoundingClientRect() : null;
  return {
    webgl: !!c.getContext('webgl'),
    webgl2: !!c.getContext('webgl2'),
    iframes: document.querySelectorAll('iframe').length,
    widget_rect: r ? {x: r.x, y: r.y, w: r.width, h: r.height} : null
  };
})()"""


def challenge_frames(engine: Obscura) -> list[dict]:
    try:
        tree = engine.call("Page.getFrameTree", timeout=10).get("frameTree", {})
    except Exception:
        return []
    found: list[dict] = []

    def walk(node: dict):
        frame = node.get("frame", {})
        if "challenges.cloudflare.com" in frame.get("url", ""):
            found.append(frame)
        for child in node.get("childFrames", []):
            walk(child)

    walk(tree)
    return found


def challenge_frame_state(engine: Obscura) -> dict:
    state: dict = {}
    frames = challenge_frames(engine)
    state["challenge_frames"] = len(frames)
    if not frames:
        return state
    frame = frames[0]
    state["frame_url"] = frame.get("url", "")[:160]
    try:
        world = engine.call("Page.createIsolatedWorld", {
            "frameId": frame["id"], "worldName": "turnstile-diag", "grantUniveralAccess": True,
        }, timeout=10)
        ctx = world.get("executionContextId")
        res = engine.call("Runtime.evaluate", {
            "expression": """(() => ({
              title: document.title || '',
              ready: document.readyState || '',
              body_children: document.body ? document.body.children.length : -1,
              body_text_len: document.body ? (document.body.innerText || '').length : -1,
              doc_len: document.documentElement ? document.documentElement.innerHTML.length : 0
            }))()""",
            "contextId": ctx,
            "returnByValue": True,
        }, timeout=10)
        state.update(res.get("result", {}).get("value") or {})
    except Exception as exc:
        state["frame_error"] = f"{type(exc).__name__}: {exc}"
    return state


def widget_box(engine: Obscura) -> tuple[float, float, float, float] | None:
    try:
        engine.evaluate("(() => { const w = document.querySelector('.cf-turnstile'); if (w) w.scrollIntoView({block: 'center'}); return 1; })()", timeout=10)
    except Exception:
        pass
    for frame in challenge_frames(engine):
        try:
            owner = engine.call("DOM.getFrameOwner", {"frameId": frame["id"]}, timeout=10)
            model = engine.call("DOM.getBoxModel", {"backendNodeId": owner["backendNodeId"]}, timeout=10).get("model", {})
            quad = model.get("content") or []
            if len(quad) != 8:
                continue
            xs, ys = quad[0::2], quad[1::2]
            x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
            if x1 - x0 >= 20 and y1 - y0 >= 20:
                return x0, y0, x1, y1
        except Exception:
            continue
    return None


def click_box(engine: Obscura, box: tuple[float, float, float, float]) -> tuple[float, float]:
    x0, y0, x1, y1 = box
    width = x1 - x0
    target_x = x0 + min(28.0, width * 0.15)
    target_y = (y0 + y1) / 2.0
    start_x = max(1.0, target_x + random.uniform(80.0, 140.0))
    start_y = max(1.0, target_y + random.uniform(-50.0, -20.0))
    steps = 8
    for i in range(1, steps + 1):
        t = i / steps
        x = start_x + (target_x - start_x) * t
        y = start_y + (target_y - start_y) * t
        engine.call("Input.dispatchMouseEvent", {"type": "mouseMoved", "x": round(x, 1), "y": round(y, 1),
                                                 "button": "none", "clickCount": 0}, timeout=10)
        time.sleep(0.02)
    engine.call("Input.dispatchMouseEvent", {"type": "mousePressed", "x": round(target_x, 1),
                                             "y": round(target_y, 1), "button": "left",
                                             "buttons": 1, "clickCount": 1}, timeout=10)
    time.sleep(random.uniform(0.05, 0.12))
    engine.call("Input.dispatchMouseEvent", {"type": "mouseReleased", "x": round(target_x, 1),
                                             "y": round(target_y, 1), "button": "left",
                                             "buttons": 0, "clickCount": 1}, timeout=10)
    return round(target_x, 1), round(target_y, 1)


def attempt(binary: str, stealth: bool, platform_name: str | None, url: str, timeout_s: float,
            interact: bool = True) -> dict:
    engine = Obscura(binary, stealth, platform_name)
    entry: dict = {}
    t_start = time.time()
    try:
        engine.start()
        engine.connect()
        engine.call("Page.navigate", {"url": url}, timeout=timeout_s + 10)
        t_nav = time.time()
        last = {}
        passed = False
        clicked = 0
        click_points: list[list[float]] = []
        last_click = 0.0
        deadline = t_nav + timeout_s
        while time.time() < deadline:
            try:
                last = engine.evaluate(TOKEN_JS, timeout=10) or {}
            except Exception:
                last = {}
            if isinstance(last, dict) and int(last.get("token_len", 0) or 0) > 0:
                passed = True
                break
            if interact and clicked < 2 and time.time() - last_click > 4.0:
                box = widget_box(engine)
                if box:
                    try:
                        click_points.append(list(click_box(engine, box)))
                        clicked += 1
                        last_click = time.time()
                    except Exception:
                        pass
            time.sleep(0.25)
        entry["ok"] = passed
        entry["token_ms"] = round((time.time() - t_nav) * 1000) if passed else None
        entry["click_attempts"] = clicked
        entry["click_points"] = click_points
        entry["elapsed_s"] = round(time.time() - t_start, 2)
        entry["rss_after_mb"] = tree_rss_mb(engine.proc.pid) if engine.proc else 0.0
        entry["title"] = last.get("title", "") if isinstance(last, dict) else ""
        entry["has_widget"] = bool(last.get("has_widget")) if isinstance(last, dict) else False
        entry["diagnostics"] = {}
        try:
            entry["diagnostics"].update(engine.evaluate(DIAG_JS, timeout=10) or {})
        except Exception:
            pass
        try:
            entry["diagnostics"].update(challenge_frame_state(engine))
        except Exception:
            pass
    except Exception as exc:
        entry["ok"] = False
        entry["error"] = f"{type(exc).__name__}: {exc}"
        entry["elapsed_s"] = round(time.time() - t_start, 2)
    finally:
        entry["startup_s"] = engine.startup_s
        entry["rss_peak_mb"] = engine.close()
    return entry


def pct(n: int, d: int) -> float:
    return round(100.0 * n / d, 1) if d else 0.0


def summarize(runs: list[dict]) -> dict:
    total = len(runs)
    ok = sum(1 for r in runs if r.get("ok"))
    times = sorted(r["token_ms"] for r in runs if r.get("token_ms") is not None)
    rss = sorted(r["rss_peak_mb"] for r in runs if r.get("rss_peak_mb"))
    out = {
        "runs": total,
        "passed": ok,
        "pass_rate_pct": pct(ok, total),
    }
    if times:
        out["token_ms"] = {
            "median": round(statistics.median(times)),
            "min": times[0],
            "max": times[-1],
        }
    if rss:
        out["rss_peak_mb"] = {
            "median": round(statistics.median(rss), 1),
            "max": rss[-1],
        }
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--binary", default="/root/obscura-base")
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--mode", choices=["bare", "stealth", "both"], default="both")
    parser.add_argument("--platform", default=None, help="Obscura --stealth platform (windows default)")
    parser.add_argument("--timeout", type=float, default=20.0, help="seconds to wait for a token per attempt")
    parser.add_argument("--pages", default="", help="comma-separated page keys, default all")
    parser.add_argument("--no-click", action="store_true",
                        help="disable automatic checkbox click and only observe the page")
    parser.add_argument("--out", default="")
    args = parser.parse_args()

    keys = [k.strip() for k in args.pages.split(",") if k.strip()] or list(PAGES)
    modes = ["bare", "stealth"] if args.mode == "both" else [args.mode]
    version = subprocess.run([args.binary, "--version"], capture_output=True, text=True).stdout.strip()
    interact = not args.no_click

    report: dict = {
        "binary": args.binary,
        "version": version,
        "host": {
            "platform": platform.platform(),
            "machine": platform.machine(),
            "python": platform.python_version(),
        },
        "timestamp": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "settings": {
            "runs": args.runs,
            "timeout_s": args.timeout,
            "platform": args.platform,
            "interact": interact,
        },
        "pages": {k: PAGES[k] for k in keys},
        "results": {},
    }
    for mode in modes:
        stealth = mode == "stealth"
        report["results"][mode] = {}
        for key in keys:
            url = PAGES[key]["url"]
            runs = []
            for i in range(args.runs):
                entry = attempt(args.binary, stealth, args.platform, url, args.timeout, interact)
                runs.append(entry)
                print(f"[{mode}] {key} run {i + 1}/{args.runs}: ok={entry['ok']} "
                      f"token_ms={entry.get('token_ms')} rss={entry.get('rss_peak_mb')}", flush=True)
            report["results"][mode][key] = {"summary": summarize(runs), "runs": runs}
            if args.out:
                Path(args.out).write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    if args.out:
        Path(args.out).write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    print(json.dumps({m: {k: v["summary"] for k, v in p.items()} for m, p in report["results"].items()},
                     indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
