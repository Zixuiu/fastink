#!/usr/bin/env python3
"""FastInk fingerprint + cost baseline harness.

Drives one engine (Obscura over CDP, or Camoufox over WebDriver BiDi) on a
fresh process per run, collects:

  * local probe signals (probe.js): per-group hashes, overall id, stability
    across runs and across reloads in one context
  * public projects: CreepJS, BrowserLeaks canvas, FingerprintJS demo
  * timing: engine start, probe navigation, reload, public pages
  * memory: peak RSS of the engine process tree

Only the standard library is used, so it runs without pip/playwright/node.

Example:
  python3 run_baseline.py --engine obscura --binary /root/obscura-base \
      --stealth --runs 3 --public --out results/obscura-stealth.json
  python3 run_baseline.py --engine camoufox --binary /path/to/camoufox \
      --runs 3 --public --out results/camoufox.json
"""

from __future__ import annotations

import argparse
import functools
import http.server
import json
import os
import platform
import re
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

from wsclient import JsonChannel, WebSocket, WebSocketError

HERE = Path(__file__).resolve().parent

PUBLIC_PAGES = {
    "creepjs": {
        "url": "https://abrahamjuliot.github.io/creepjs/",
        "wait_for": "FP ID:",
        "min_len": 1500,
        "settle": 4.0,
        "max_wait": 45.0,
    },
    "browserleaks_canvas": {
        "url": "https://browserleaks.com/canvas",
        "wait_for": "Uniqueness",
        "min_len": 500,
        "settle": 1.0,
        "max_wait": 25.0,
    },
    "fingerprintjs": {
        "url": "https://fingerprintjs.github.io/fingerprintjs/",
        "wait_for": "Confidence score:",
        "min_len": 300,
        "settle": 1.0,
        "max_wait": 25.0,
    },
}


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
    """1 Hz RSS peak sampler for a process tree."""

    def __init__(self, pid: int, interval: float = 0.25):
        super().__init__(daemon=True)
        self.pid = pid
        self.interval = interval
        self.peak = 0.0
        self.last = 0.0
        self.stop_flag = threading.Event()

    def run(self):
        while not self.stop_flag.is_set():
            rss = tree_rss_mb(self.pid)
            self.last = rss
            self.peak = max(self.peak, rss)
            self.stop_flag.wait(self.interval)

    def stop(self) -> float:
        self.stop_flag.set()
        self.join(timeout=1.0)
        return self.peak


class ProbeServer:
    """Serves probe.html + probe.js on 127.0.0.1."""

    def __init__(self):
        handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(HERE))
        handler.log_message = lambda *a, **k: None

        class Quiet(http.server.SimpleHTTPRequestHandler):
            def log_message(self, *args):
                pass

        self.httpd = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=str(HERE)))
        self.port = self.httpd.server_address[1]
        self.thread = threading.Thread(target=self.httpd.serve_forever, daemon=True)
        self.thread.start()

    @property
    def url(self) -> str:
        return f"http://127.0.0.1:{self.port}/probe.html"

    def close(self):
        self.httpd.shutdown()


class Engine:
    """Common interface: start(), new_page(), close()."""

    name = "engine"

    def __init__(self, binary: str, extra: list[str] | None = None):
        self.binary = binary
        self.extra = extra or []
        self.proc: subprocess.Popen | None = None
        self.tmpdir: str | None = None
        self.startup_s = 0.0
        self.sampler: RssSampler | None = None

    def start(self):  # pragma: no cover - implemented by subclasses
        raise NotImplementedError

    def new_page(self, url: str):
        raise NotImplementedError

    def stop(self):
        if self.sampler:
            self.sampler.stop()
        if self.proc and self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait(timeout=5)
        if self.tmpdir:
            shutil.rmtree(self.tmpdir, ignore_errors=True)


class ObscuraEngine(Engine):
    name = "obscura"

    def __init__(self, binary: str, stealth: bool = False, platform_name: str | None = None, extra: list[str] | None = None, fingerprint_seed: int | None = None):
        super().__init__(binary, extra)
        self.stealth = stealth
        self.platform_name = platform_name
        self.fingerprint_seed = fingerprint_seed
        self.port = 0
        self.ch: JsonChannel | None = None
        self.session_id: str | None = None
        self.browser_context_id: str | None = None

    def start(self):
        self.port = free_port()
        self.tmpdir = tempfile.mkdtemp(prefix="fb-obscura-")
        args = [
            self.binary, "serve", "--host", "127.0.0.1", "--port", str(self.port),
            "--quiet", "--allow-private-network", "--max-connections", "16",
            "--storage-dir", os.path.join(self.tmpdir, "storage"),
        ]
        if self.stealth:
            args.append("--stealth")
            if self.platform_name:
                args += ["--platform", self.platform_name]
        args += self.extra
        t0 = time.time()
        env = None
        if self.fingerprint_seed is not None:
            env = dict(os.environ)
            env["OBSCURA_FINGERPRINT_SEED"] = str(self.fingerprint_seed)
        self.proc = subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env)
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

    def _connect(self):
        ws = WebSocket(f"ws://127.0.0.1:{self.port}/devtools/browser", timeout=120)
        ch = JsonChannel(ws)
        self.ch = ch
        try:
            ctx = ch.call("Target.createBrowserContext", {}, timeout=10)
            self.browser_context_id = ctx.get("browserContextId")
        except Exception:
            self.browser_context_id = None
        params = {"url": "about:blank"}
        if self.browser_context_id:
            params["browserContextId"] = self.browser_context_id
        target = ch.call("Target.createTarget", params)
        attach = ch.call("Target.attachToTarget", {"targetId": target["targetId"], "flatten": True})
        self.session_id = attach["sessionId"]
        ch.call("Page.enable")

    def new_page(self, url: str):
        if self.ch is None:
            self._connect()

        def call(method, params=None, timeout=60):
            self.ch._id += 1
            msg = {"id": self.ch._id, "method": method, "params": params or {}, "sessionId": self.session_id}
            self.ch.ws.send(json.dumps(msg))
            while True:
                raw = self.ch.ws.recv(timeout)
                resp = json.loads(raw)
                if resp.get("id") == msg["id"]:
                    if resp.get("error"):
                        raise RuntimeError(f"{method}: {resp['error']}")
                    return resp.get("result", {})

        def evaluate(expr, await_promise=False, timeout=60):
            res = call("Runtime.evaluate", {"expression": expr, "returnByValue": True, "awaitPromise": await_promise}, timeout)
            return res.get("result", {}).get("value")

        return ObscuraPage(call, evaluate, url, self)


class ObscuraPage:
    def __init__(self, call, evaluate, url, engine):
        self.call = call
        self.evaluate = evaluate
        self.engine = engine
        self.t_nav = 0.0
        self.navigate(url)

    def navigate(self, url: str, timeout: float = 60.0):
        t0 = time.time()
        self.call("Page.navigate", {"url": url}, timeout)
        self.t_nav = time.time() - t0
        return self.t_nav

    def wait_text(self, needle: str, max_wait: float, settle: float = 0.0, min_len: int = 0):
        deadline = time.time() + max_wait
        while time.time() < deadline:
            try:
                txt = self.evaluate("document.body ? document.body.innerText : ''")
            except Exception:
                txt = ""
            if txt and needle in txt and len(txt) >= min_len:
                if settle:
                    time.sleep(settle)
                return txt
            time.sleep(0.25)
        return self.evaluate("document.body ? document.body.innerText : ''")

    def close(self):
        pass


class CamoufoxEngine(Engine):
    name = "camoufox"

    def __init__(self, binary: str, extra: list[str] | None = None):
        super().__init__(binary, extra)
        self.port = 0
        self.ch: JsonChannel | None = None

    def start(self):
        self.port = free_port()
        self.tmpdir = tempfile.mkdtemp(prefix="fb-camoufox-")
        profile = os.path.join(self.tmpdir, "profile")
        os.makedirs(profile, exist_ok=True)
        args = [
            self.binary, "--headless", "--remote-debugging-port", str(self.port),
            "-no-remote", "-profile", profile,
        ] + self.extra
        env = dict(os.environ, MOZ_HEADLESS="1")
        t0 = time.time()
        self.proc = subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env)
        self.sampler = RssSampler(self.proc.pid)
        self.sampler.start()
        deadline = t0 + 30
        ws = None
        while time.time() < deadline:
            if self.proc.poll() is not None:
                raise RuntimeError("camoufox exited during startup")
            try:
                ws = WebSocket(f"ws://127.0.0.1:{self.port}/session", timeout=5)
                break
            except (OSError, WebSocketError):
                time.sleep(0.05)
        if ws is None:
            raise RuntimeError("camoufox did not open its BiDi port")
        ws.sock.settimeout(120)
        self.ch = JsonChannel(ws)
        self.ch.call("session.new", {"capabilities": {"alwaysMatch": {"webSocketUrl": True}}}, timeout=30)
        self.startup_s = round(time.time() - t0, 3)

    def new_page(self, url: str):
        """A fresh Camoufox process already owns one window/context; reuse it.

        browsingContext.create({type: "tab"}) reliably times out in headless
        Camoufox 135, and a per-run process already gives an isolated
        profile, so the existing context is the run's page.
        """
        tree = self.ch.call("browsingContext.getTree", {}, timeout=30)
        contexts = tree.get("contexts", [])
        if contexts:
            ctx = contexts[0]["context"]
        else:
            ctx = self.ch.call("browsingContext.create", {"type": "window"}, timeout=30)["context"]
        return CamoufoxPage(self.ch, ctx, url)


class CamoufoxPage:
    def __init__(self, ch: JsonChannel, context: str, url: str):
        self.ch = ch
        self.context = context
        self.t_nav = 0.0
        self.navigate(url)

    def evaluate(self, expr: str, await_promise=False, timeout: float = 60.0):
        res = self.ch.call(
            "script.evaluate",
            {"expression": expr, "target": {"context": self.context}, "awaitPromise": await_promise, "resultOwnership": "none"},
            timeout=timeout,
        )
        if res.get("type") == "exception":
            raise RuntimeError(f"script error: {json.dumps(res)[:300]}")
        return res.get("result", {}).get("value")

    def call(self, method, params, timeout=60.0):
        return self.ch.call(method, params, timeout=timeout)

    def navigate(self, url: str, timeout: float = 60.0):
        t0 = time.time()
        self.ch.call("browsingContext.navigate", {"context": self.context, "url": url, "wait": "complete"}, timeout=timeout)
        self.t_nav = time.time() - t0
        return self.t_nav

    def wait_text(self, needle: str, max_wait: float, settle: float = 0.0, min_len: int = 0):
        deadline = time.time() + max_wait
        while time.time() < deadline:
            try:
                txt = self.evaluate("document.body ? document.body.innerText : ''")
            except Exception:
                txt = ""
            if txt and needle in txt and len(txt) >= min_len:
                if settle:
                    time.sleep(settle)
                return txt
            time.sleep(0.25)
        return self.evaluate("document.body ? document.body.innerText : ''")

    def close(self):
        try:
            self.ch.call("browsingContext.close", {"context": self.context}, timeout=10)
        except Exception:
            pass


def run_probe(page, probe_url: str) -> tuple[str | None, float]:
    t0 = time.time()
    page.navigate(probe_url)
    deadline = time.time() + 20
    while time.time() < deadline:
        done = page.evaluate("window.__probeDone === true")
        if done:
            break
        time.sleep(0.05)
    result = page.evaluate("window.__probeResult")
    return result, round(time.time() - t0, 3)


def extract_creepjs(text: str) -> dict:
    out: dict = {}
    m = re.search(r"FP ID:\s*([0-9a-f]{16,})", text)
    if m:
        out["fp_id"] = m.group(1)
    m = re.search(r"trust score\s*\n?\s*([0-9.]+)", text, re.I)
    if m:
        out["trust_score"] = float(m.group(1))
    for key, pat in (
        ("like_headless_pct", r"(\d+)% like headless"),
        ("headless_pct", r"(?<!like )(\d+)% headless"),
        ("stealth_pct", r"(\d+)% stealth"),
    ):
        m = re.search(pat, text)
        if m:
            out[key] = int(m.group(1))
    for key, pat in (("lies", r"lies\s*\n?\s*(\d+)"), ("bot", r"\bbot\s*\n?\s*(\d+)")):
        m = re.search(pat, text)
        if m:
            out[key] = int(m.group(1))
    out["text_len"] = len(text)
    return out


def extract_browserleaks_canvas(text: str) -> dict:
    out: dict = {}
    m = re.search(r"Signature\s*\n+\s*([0-9a-f]{32})", text)
    if m:
        out["signature"] = m.group(1)
    m = re.search(r"Uniqueness\s*\n+\s*([0-9.]+)%", text)
    if m:
        out["uniqueness_pct"] = float(m.group(1))
    m = re.search(r"File Size\s*\n+\s*(\d+) bytes", text)
    if m:
        out["png_bytes"] = int(m.group(1))
    return out


def extract_fingerprintjs(text: str) -> dict:
    out: dict = {}
    m = re.search(r"Visitor identifier:\s*\n+\s*([0-9a-f]{20,})", text)
    if m:
        out["visitor_id"] = m.group(1)
    m = re.search(r"Time took to get the identifier:\s*\n+\s*(\d+)\s*ms", text)
    if m:
        out["compute_ms"] = int(m.group(1))
    m = re.search(r"Confidence score:\s*\n+\s*([0-9.]+)", text)
    if m:
        out["confidence"] = float(m.group(1))
    return out


EXTRACTORS = {
    "creepjs": extract_creepjs,
    "browserleaks_canvas": extract_browserleaks_canvas,
    "fingerprintjs": extract_fingerprintjs,
}


def run_once(engine: Engine, probe_url: str, use_public: bool, public_pages: list[str], host_rss_offset: float) -> dict:
    entry: dict = {}
    run_start_rss = None
    engine.start()
    try:
        page = engine.new_page("about:blank")
        result, probe_s = run_probe(page, probe_url)
        entry["probe_s"] = probe_s
        if result:
            parsed = json.loads(result)
            entry["probe"] = {"overall": parsed["overall"], "groups": parsed["groups"], "ua": parsed["ua"], "raw": parsed["raw"]}
        else:
            entry["probe"] = None
        # reload in the same context to measure identity stability
        result2, reload_s = run_probe(page, probe_url)
        entry["reload_s"] = reload_s
        parsed2 = json.loads(result2) if result2 else None
        entry["reload_same_id"] = bool(parsed2 and entry["probe"] and parsed2["overall"] == entry["probe"]["overall"])
        entry["reload_same_groups"] = bool(parsed2 and entry["probe"] and parsed2["groups"] == entry["probe"]["groups"])
        if parsed2:
            entry["reload_groups"] = parsed2["groups"]
        entry["rss_after_probe_mb"] = tree_rss_mb(engine.proc.pid)
        if use_public:
            pub = {}
            for name in public_pages:
                cfg = PUBLIC_PAGES[name]
                t0 = time.time()
                try:
                    page.navigate(cfg["url"])
                    text = page.wait_text(cfg["wait_for"], cfg["max_wait"], cfg["settle"], cfg.get("min_len", 0))
                    info = EXTRACTORS[name](text)
                    info["ok"] = bool(info)
                    info["elapsed_s"] = round(time.time() - t0, 3)
                    info["rss_mb"] = tree_rss_mb(engine.proc.pid)
                    pub[name] = info
                except Exception as exc:  # keep going, record failure
                    pub[name] = {"ok": False, "error": f"{type(exc).__name__}: {exc}", "elapsed_s": round(time.time() - t0, 3)}
            entry["public"] = pub
    finally:
        peak = engine.sampler.stop() if engine.sampler else 0.0
        entry["rss_peak_mb"] = peak
        entry["startup_s"] = engine.startup_s
        engine.stop()
    return entry


def summarize(engine_name: str, runs: list[dict]) -> dict:
    summary: dict = {"engine": engine_name, "runs": len(runs)}
    ids = [r["probe"]["overall"] for r in runs if r.get("probe")]
    summary["unique_probe_ids"] = len(set(ids))
    summary["stable_probe_id"] = len(set(ids)) == 1
    group_names = sorted({g for r in runs if r.get("probe") for g in r["probe"]["groups"]})
    varying = {}
    for g in group_names:
        vals = [r["probe"]["groups"].get(g) for r in runs if r.get("probe")]
        distinct = len(set(vals))
        varying[g] = {"distinct_over_runs": distinct, "stable": distinct == 1}
    summary["groups_stable_over_runs"] = {g: v["stable"] for g, v in varying.items()}
    summary["groups_varying_over_runs"] = [g for g, v in varying.items() if not v["stable"]]
    summary["reload_same_id_ratio"] = round(sum(1 for r in runs if r.get("reload_same_id")) / max(1, len(runs)), 3)
    for key in ("probe_s", "reload_s", "startup_s"):
        vals = sorted(r[key] for r in runs if key in r)
        if vals:
            summary[key] = {
                "median": round(statistics.median(vals), 3),
                "p95": round(vals[min(len(vals) - 1, int(round(0.95 * (len(vals) - 1))))], 3),
                "min": round(vals[0], 3),
                "max": round(vals[-1], 3),
            }
    for key in ("rss_peak_mb", "rss_after_probe_mb"):
        vals = [r[key] for r in runs if key in r]
        if vals:
            summary[key] = {"median": round(statistics.median(vals), 1), "max": round(max(vals), 1)}
    # public pages aggregate
    pub_names = sorted({n for r in runs for n in (r.get("public") or {})})
    pub_summary = {}
    for name in pub_names:
        rows = [r["public"][name] for r in runs if r.get("public") and name in r["public"]]
        ok_rows = [x for x in rows if x.get("ok")]
        info: dict = {"ok": len(ok_rows), "of": len(rows)}
        if ok_rows:
            times = sorted(x["elapsed_s"] for x in ok_rows)
            info["elapsed_s_median"] = round(statistics.median(times), 3)
            info["rss_mb_max"] = max(x.get("rss_mb", 0) for x in ok_rows)
            keys = sorted({k for x in ok_rows for k in x if k not in ("ok", "elapsed_s", "rss_mb")})
            for k in keys:
                vals = [x[k] for x in ok_rows if k in x]
                distinct = sorted(set(map(str, vals)))
                if len(distinct) == 1:
                    info[k] = vals[0]
                else:
                    info[k] = {"distinct": len(distinct), "values": distinct[:6]}
        pub_summary[name] = info
    summary["public"] = pub_summary
    return summary


def binary_version(path: str) -> str | None:
    try:
        out = subprocess.run([path, "--version"], capture_output=True, text=True, timeout=10)
        return (out.stdout or out.stderr).strip().splitlines()[0] if (out.stdout or out.stderr).strip() else None
    except Exception:
        return None


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--engine", choices=["obscura", "camoufox"], required=True)
    ap.add_argument("--binary", required=True)
    ap.add_argument("--stealth", action="store_true", help="obscura: pass --stealth")
    ap.add_argument("--platform", default=None, help="obscura stealth platform (windows/macos/linux/android/host)")
    ap.add_argument("--runs", type=int, default=3)
    ap.add_argument("--public", action="store_true", help="also run CreepJS/BrowserLeaks/FingerprintJS")
    ap.add_argument("--public-pages", default="creepjs,browserleaks_canvas,fingerprintjs")
    ap.add_argument("--out", default=None)
    ap.add_argument("--extra", default="", help="extra engine arguments, space separated")
    ap.add_argument("--fingerprint-seed", type=int, default=None, help="obscura: pin OBSCURA_FINGERPRINT_SEED for every run")
    args = ap.parse_args()

    extra = args.extra.split() if args.extra else []
    public_pages = [p.strip() for p in args.public_pages.split(",") if p.strip()]
    server = ProbeServer()
    results = []
    try:
        for i in range(args.runs):
            if args.engine == "obscura":
                engine: Engine = ObscuraEngine(args.binary, stealth=args.stealth, platform_name=args.platform, extra=extra, fingerprint_seed=args.fingerprint_seed)
                label = "obscura" + ("-stealth" if args.stealth else "") + (f"-{args.platform}" if args.platform else "")
            else:
                engine = CamoufoxEngine(args.binary, extra=extra)
                label = "camoufox"
            entry = run_once(engine, server.url, args.public, public_pages, 0.0)
            entry["run"] = i + 1
            results.append(entry)
            print(f"[{label}] run {i + 1}/{args.runs}: id={entry['probe']['overall'] if entry.get('probe') else None} "
                  f"probe_s={entry.get('probe_s')} reload_same_id={entry.get('reload_same_id')} peak_rss_mb={entry.get('rss_peak_mb')}", flush=True)
    finally:
        server.close()

    label = results and args.engine or args.engine
    if args.engine == "obscura":
        label = "obscura" + ("-stealth" if args.stealth else "") + (f"-{args.platform}" if args.platform else "")
    else:
        label = "camoufox"
    report = {
        "engine": label,
        "binary": args.binary,
        "version": binary_version(args.binary),
        "args": extra + (["--stealth", "--platform", args.platform] if args.engine == "obscura" and args.stealth else []),
        "fingerprint_seed": args.fingerprint_seed if args.engine == "obscura" else None,
        "host": {"platform": platform.platform(), "machine": platform.machine(), "python": platform.python_version()},
        "timestamp": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "summary": summarize(label, results),
        "runs": results,
    }
    text = json.dumps(report, indent=2, ensure_ascii=False)
    if args.out:
        out_path = Path(args.out)
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(text)
        print(f"wrote {out_path}")
        brief = dict(report)
        brief["runs"] = [{"run": r["run"], "probe_overall": (r.get("probe") or {}).get("overall"), "probe_s": r.get("probe_s"),
                          "reload_s": r.get("reload_s"), "reload_same_id": r.get("reload_same_id"),
                          "startup_s": r.get("startup_s"), "rss_peak_mb": r.get("rss_peak_mb"),
                          "rss_after_probe_mb": r.get("rss_after_probe_mb"), "public": r.get("public")} for r in results]
        print(json.dumps(brief["summary"], indent=2, ensure_ascii=False))
    else:
        print(text)


if __name__ == "__main__":
    sys.exit(main())
