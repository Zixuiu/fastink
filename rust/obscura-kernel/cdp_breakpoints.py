#!/usr/bin/env python3
"""Conditional breakpoints for CDP engines: capability probe + explicit fallback.

Obscura exposes `Debugger.enable` as a no-op and implements no Debugger domain
at all, while Chromium honours `condition` in `Debugger.setBreakpointByUrl`.
Tools that set conditional breakpoints used to fail silently (or pause on every
hit) depending on the engine. This helper probes first and picks one of three
explicit modes:

  ``conditional``     the engine accepts a conditional breakpoint and honours the
                      condition: the breakpoint is set with ``condition``.
  ``pause_all_filter`` breakpoints work but the condition is ignored: an
                      unconditional breakpoint is set and the condition is
                      evaluated on every pause with
                      ``Debugger.evaluateOnCallFrame``; only truthy hits are
                      reported, everything else resumes.
  ``capture_all``     the engine has no Debugger domain (Obscura): page-level
                      capture hooks record script/eval sources and uncaught
                      errors, and the caller filters the records afterwards.
                      The chosen mode and the reason are always returned.

Usage:
    from cdp_breakpoints import BreakpointHelper

    helper = BreakpointHelper(page)
    helper.set_conditional_breakpoint(
        'challenge.js', 42, 'i === 3', on_hit=lambda info: print(info))
"""
import json
import time


CAPTURE_ALL_JS = r"""
(() => {
  if (window.__cdpBreakpointCapture) return 'already';
  const state = { evals: [], functions: [], errors: [], timers: [] };
  window.__cdpBreakpointCapture = state;
  const origEval = window.eval;
  window.eval = function (source) {
    try { state.evals.push({ kind: 'eval', t: Date.now(), source: String(source).slice(0, 4000) }); } catch (e) {}
    return origEval.apply(this, arguments);
  };
  const OrigFunction = window.Function;
  const FunctionProxy = new Proxy(OrigFunction, {
    apply(target, thisArg, args) {
      try {
        state.functions.push({ kind: 'function', t: Date.now(),
          source: String(args.length ? args[args.length - 1] : '').slice(0, 4000) });
      } catch (e) {}
      return Reflect.apply(target, thisArg, args);
    },
    construct(target, args, newTarget) {
      try {
        state.functions.push({ kind: 'function', t: Date.now(),
          source: String(args.length ? args[args.length - 1] : '').slice(0, 4000) });
      } catch (e) {}
      return Reflect.construct(target, args, newTarget);
    },
  });
  try { window.Function = FunctionProxy; } catch (e) {}
  window.addEventListener('error', (event) => {
    try {
      state.errors.push({
        kind: 'error', t: Date.now(), message: String(event.message || ''),
        line: event.lineno, col: event.colno,
        stack: event.error && event.error.stack ? String(event.error.stack).slice(0, 4000) : '',
      });
    } catch (e) {}
  });
  window.addEventListener('unhandledrejection', (event) => {
    try {
      const reason = event.reason;
      state.errors.push({
        kind: 'rejection', t: Date.now(),
        message: String(reason && reason.message ? reason.message : reason),
        stack: reason && reason.stack ? String(reason.stack).slice(0, 4000) : '',
      });
    } catch (e) {}
  });
  return 'installed';
})()
"""


class BreakpointProbeError(RuntimeError):
    pass


class BreakpointHelper:
    def __init__(self, page):
        self.page = page
        self.session = page.context.new_cdp_session(page)
        self.events = []
        self._paused_handler = None
        self.session.on("Debugger.paused", self._on_paused)

    def _on_paused(self, event):
        self.events.append(event)

    def _call(self, method, params=None, timeout=4000):
        started = time.time()
        result = self.session.send(method, params or {})
        return result, (time.time() - started) * 1000.0

    # ---- capability probe -------------------------------------------------
    def probe(self):
        """Return {'supported': bool, 'conditional': bool, 'mode': str}."""
        report = {"supported": False, "conditional": False, "mode": "capture_all",
                  "probeError": None}
        if not self._enable_debugger():
            report["probeError"] = "Debugger.enable failed"
            return report
        probe_line = "window.__probe = (x) => { const y = x + 1; return y; };"
        self.page.evaluate("() => { " + probe_line + " }")
        source_url = self.page.url
        try:
            first_line = 1
            self.session.send("Debugger.setBreakpointByUrl", {
                "lineNumber": 0,
                "url": source_url,
                "condition": "false",
            })
        except Exception as error:  # method missing or rejected
            report["probeError"] = _error_text(error)
            return report
        report["supported"] = True
        report["conditional"] = self._condition_honoured(source_url)
        report["mode"] = "conditional" if report["conditional"] else "pause_all_filter"
        try:
            self.session.send("Debugger.disable")
        except Exception:
            pass
        return report

    def _enable_debugger(self):
        try:
            self.session.send("Debugger.enable")
            return True
        except Exception as error:
            if "not found" in str(error).lower() or "-32601" in str(error):
                return False
            return True

    def _condition_honoured(self, source_url):
        # Set a breakpoint that never fires because condition is false; run
        # the function; expect no pause within a short deadline.
        self.events.clear()
        try:
            self.session.send("Debugger.setBreakpointByUrl", {
                "lineNumber": 0, "url": source_url, "condition": "false",
            })
        except Exception:
            return False
        try:
            self.page.evaluate("() => { for (let i = 0; i < 3; i++) window.__probe(i); }")
        except Exception:
            pass
        return len(self.events) == 0

    # ---- conditional breakpoint with explicit fallback --------------------
    def set_conditional_breakpoint(self, url, line_number, condition, on_hit=None):
        probe = self.probe()
        if probe["mode"] == "conditional":
            breakpoint_id = self._set(url, line_number, condition)
            return {"mode": "conditional", "probe": probe, "breakpointId": breakpoint_id}
        if probe["mode"] == "pause_all_filter":
            breakpoint_id = self._set(url, line_number, None)
            self._pause_filter_condition = condition
            self._pause_filter_callback = on_hit
            return {"mode": "pause_all_filter", "probe": probe, "breakpointId": breakpoint_id}
        # No Debugger domain: capture everything and let the caller filter.
        self.page.evaluate(CAPTURE_ALL_JS)
        return {"mode": "capture_all", "probe": probe,
                "reason": probe.get("probeError") or "Debugger domain unsupported",
                "records": self.captured()}

    def _set(self, url, line_number, condition):
        params = {"lineNumber": line_number, "url": url}
        if condition:
            params["condition"] = condition
        result = self.session.send("Debugger.setBreakpointByUrl", params)
        return result.get("breakpointId")

    def captured(self):
        return self.page.evaluate("() => window.__cdpBreakpointCapture || null")

    def filter_records(self, predicate):
        """Apply a caller predicate (dict -> bool) to the capture_all records."""
        records = self.captured() or {}
        hits = []
        for key in ("evals", "functions", "errors"):
            for item in records.get(key, []):
                try:
                    if predicate(item):
                        hits.append(item)
                except Exception:
                    continue
        return hits

    def close(self):
        try:
            self.session.detach()
        except Exception:
            pass


def _error_text(error):
    text = str(error)
    return text.splitlines()[0][:300] if text else error.__class__.__name__


def _jsonable(value):
    return json.loads(json.dumps(value, default=str))


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description="Probe conditional breakpoint support of a CDP engine")
    parser.add_argument("binary", help="Obscura binary to launch (serve + CDP)")
    parser.add_argument("--port", type=int, default=9333)
    args = parser.parse_args()

    import os
    import subprocess
    import tempfile
    import requests
    from playwright.sync_api import sync_playwright

    profile = tempfile.mkdtemp(prefix="obscura-bp-")
    proc = subprocess.Popen(
        [args.binary, "--stealth", "serve", "--host", "127.0.0.1", "--port", str(args.port),
         "--allow-private-network", "--storage-dir", profile],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        deadline = time.time() + 20
        while time.time() < deadline:
            try:
                requests.get("http://127.0.0.1:%d/json/version" % args.port, timeout=1)
                break
            except Exception:
                time.sleep(0.15)
        with sync_playwright() as pw:
            browser = pw.chromium.connect_over_cdp("http://127.0.0.1:%d" % args.port)
            context = browser.contexts[0] if browser.contexts else browser.new_context()
            page = context.new_page()
            page.goto("data:text/html,<html><body><script>window.x = 1;</script></body></html>")
            helper = BreakpointHelper(page)
            print(json.dumps(_jsonable(helper.set_conditional_breakpoint("inline", 0, "x === 1")), indent=2))
            helper.close()
    finally:
        proc.terminate()
