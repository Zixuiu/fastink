#!/usr/bin/env python3
"""V8 behaviour parity probe for the single-binary engine (§1.9 / §1.8).

Runs 67 behaviour checks inside a browser page and compares every result with
the value real Chrome returns for the same expression. A failing check is a
gap to fix in the engine, not a bug in the probe: the expected values are
pinned to Chrome 151 (Linux x86_64, `en-US`, `TZ=UTC`, secure loopback page).

Usage:
    python3 tools/v8_behavior_probe.py --cdp http://127.0.0.1:9222
    python3 tools/v8_behavior_probe.py --base-url http://127.0.0.1:8793 --policy economy
    python3 tools/v8_behavior_probe.py --cdp http://127.0.0.1:9222 --json out.json

`--cdp` connects to any DevTools endpoint (real Chrome, `browser_runtime.py
--cdp-port`, `fastink-engine`) and evaluates the probe in a fresh page served
from a loopback HTTP server (a secure context, so `crypto.subtle` exists).
`--base-url` goes through the FastInk `/render` endpoint: the same page runs
the probe on load and writes its base64 result into the snapshot text.

Exit code: 0 when all 67 checks pass, 1 when at least one fails, 2 on harness
errors (endpoint unreachable, no result found in the page).
"""

from __future__ import annotations

import argparse
import base64
import http.server
import json
import re
import sys
import threading
import time
import urllib.parse
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "fingerprint-baseline"))
from wsclient import JsonChannel, WebSocket  # noqa: E402

RESULT_MARKER = "V8PROBE:"


def _raw(js: str) -> str:
    return js


# --------------------------------------------------------------------------
# The 67 checks. `expect` is what Chrome 151 returns for `js`; `expect_regex`
# is used where Chrome's answer contains a value that legitimately varies
# (timezone, port, stack line numbers) but whose shape is still pinned.
# --------------------------------------------------------------------------

CHECKS: list[dict] = [
    # --- Error.stack (5) ---------------------------------------------------
    {
        "id": "error-stack.first-line",
        "group": "error-stack",
        "what": "TypeError stack starts with `TypeError: <message>`",
        "js": "(()=>{try{null.x}catch(e){return e.stack.split('\\n')[0]}})()",
        "expect": "TypeError: Cannot read properties of null (reading 'x')",
    },
    {
        "id": "error-stack.frame-shape",
        "group": "error-stack",
        "what": "stack frame line has Chrome's `    at <fn> (<file>:<line>:<col>)` shape",
        "js": "(()=>{const f=__v8ProbeStackFrame();return /^\\s+at .+:\\d+:\\d+\\)?$/.test(f)})()",
        "expect": True,
    },
    {
        "id": "error-stack.source-url",
        "group": "error-stack",
        "what": "stack frame from a page script carries the page URL as source link",
        "js": "(()=>{const f=__v8ProbeStackFrame();return /index\\.html:\\d+:\\d+\\)?$/.test(f)})()",
        "expect": True,
    },
    {
        "id": "error-stack.empty-message",
        "group": "error-stack",
        "what": "`new Error()` first line is just `Error` (no trailing colon)",
        "js": "new Error().stack.split('\\n')[0]",
        "expect": "Error",
    },
    {
        "id": "error-stack.custom-name",
        "group": "error-stack",
        "what": "setting `name` on an Error changes the stack first line",
        "js": "(()=>{const e=new Error('m');e.name='CustomError';return e.stack.split('\\n')[0]})()",
        "expect": "CustomError: m",
    },
    # --- Function.prototype.toString (6) -----------------------------------
    {
        "id": "native.navigator-getter",
        "group": "native-toString",
        "what": "Navigator.prototype.userAgent getter stringifies as native code",
        "js": "Object.getOwnPropertyDescriptor(Navigator.prototype,'userAgent').get.toString()",
        "expect": "function get userAgent() { [native code] }",
    },
    {
        "id": "native.navigator-ctor",
        "group": "native-toString",
        "what": "Navigator constructor stringifies as native code",
        "js": "Navigator.toString()",
        "expect": "function Navigator() { [native code] }",
    },
    {
        "id": "native.fetch",
        "group": "native-toString",
        "what": "fetch stringifies as native code",
        "js": "fetch.toString()",
        "expect": "function fetch() { [native code] }",
    },
    {
        "id": "native.performance-now",
        "group": "native-toString",
        "what": "performance.now stringifies as native code",
        "js": "performance.now.toString()",
        "expect": "function now() { [native code] }",
    },
    {
        "id": "native.alert",
        "group": "native-toString",
        "what": "window.alert stringifies as native code",
        "js": "window.alert.toString()",
        "expect": "function alert() { [native code] }",
    },
    {
        "id": "native.function-toString",
        "group": "native-toString",
        "what": "Function.prototype.toString itself stringifies as native code",
        "js": "Function.prototype.toString.toString()",
        "expect": "function toString() { [native code] }",
    },
    # --- Object.prototype.toString.call (8) --------------------------------
    {
        "id": "tag.navigator",
        "group": "object-toString",
        "what": "navigator tag is [object Navigator]",
        "js": "Object.prototype.toString.call(navigator)",
        "expect": "[object Navigator]",
    },
    {
        "id": "tag.screen",
        "group": "object-toString",
        "what": "screen tag is [object Screen]",
        "js": "Object.prototype.toString.call(screen)",
        "expect": "[object Screen]",
    },
    {
        "id": "tag.window",
        "group": "object-toString",
        "what": "window tag is [object Window]",
        "js": "Object.prototype.toString.call(window)",
        "expect": "[object Window]",
    },
    {
        "id": "tag.crypto",
        "group": "object-toString",
        "what": "crypto tag is [object Crypto]",
        "js": "Object.prototype.toString.call(crypto)",
        "expect": "[object Crypto]",
    },
    {
        "id": "tag.subtle-crypto",
        "group": "object-toString",
        "what": "crypto.subtle tag is [object SubtleCrypto] (needs a secure context)",
        "js": "Object.prototype.toString.call(crypto.subtle)",
        "expect": "[object SubtleCrypto]",
    },
    {
        "id": "tag.offline-audio-context",
        "group": "object-toString",
        "what": "OfflineAudioContext instance tag is [object OfflineAudioContext]",
        "js": "Object.prototype.toString.call(new OfflineAudioContext(1,1,44100))",
        "expect": "[object OfflineAudioContext]",
    },
    {
        "id": "tag.html-canvas-element",
        "group": "object-toString",
        "what": "canvas element tag is [object HTMLCanvasElement]",
        "js": "Object.prototype.toString.call(document.createElement('canvas'))",
        "expect": "[object HTMLCanvasElement]",
    },
    {
        "id": "tag.css-style-declaration",
        "group": "object-toString",
        "what": "element.style tag is [object CSSStyleDeclaration]",
        "js": "Object.prototype.toString.call(document.createElement('div').style)",
        "expect": "[object CSSStyleDeclaration]",
    },
    # --- prototype chain and own property counts (5) -----------------------
    {
        "id": "prototype.navigator-chain",
        "group": "prototype-chain",
        "what": "navigator -> Navigator.prototype -> Object.prototype",
        "js": "(()=>{let p=navigator;const out=[];while(p){out.push((p.constructor&&p.constructor.name)||'null');p=Object.getPrototypeOf(p)}return out})()",
        "expect": ["Navigator", "Navigator", "Object"],
    },
    {
        "id": "prototype.screen-chain",
        "group": "prototype-chain",
        "what": "screen -> Screen.prototype -> EventTarget.prototype -> Object.prototype",
        "js": "(()=>{let p=screen;const out=[];while(p){out.push((p.constructor&&p.constructor.name)||'null');p=Object.getPrototypeOf(p)}return out})()",
        "expect": ["Screen", "Screen", "EventTarget", "Object"],
    },
    {
        "id": "prototype.navigator-own-count",
        "group": "prototype-chain",
        "what": "own property count of Navigator.prototype (Chrome 151: 81)",
        "js": "Object.getOwnPropertyNames(Navigator.prototype).length",
        "expect": 81,
    },
    {
        "id": "prototype.screen-own-count",
        "group": "prototype-chain",
        "what": "own property count of Screen.prototype (Chrome 151: 12)",
        "js": "Object.getOwnPropertyNames(Screen.prototype).length",
        "expect": 12,
    },
    {
        "id": "prototype.window-chain",
        "group": "prototype-chain",
        "what": "window -> Window.prototype -> WindowProperties.prototype -> EventTarget.prototype",
        "js": "(()=>{let p=window;const out=[];for(let i=0;i<4&&p;i++){out.push(Object.prototype.toString.call(p));p=Object.getPrototypeOf(p)}return out})()",
        "expect": ["[object Window]", "[object Window]", "[object WindowProperties]", "[object EventTarget]"],
    },
    # --- Intl (7) ----------------------------------------------------------
    {
        "id": "intl.dtf-locale",
        "group": "intl",
        "what": "Intl.DateTimeFormat().resolvedOptions().locale matches navigator.language",
        "js": "(()=>{const l=Intl.DateTimeFormat().resolvedOptions().locale;const n=navigator.language;return l===n})()",
        "expect": True,
    },
    {
        "id": "intl.dtf-calendar",
        "group": "intl",
        "what": "resolvedOptions().calendar is gregory",
        "js": "Intl.DateTimeFormat().resolvedOptions().calendar",
        "expect": "gregory",
    },
    {
        "id": "intl.dtf-numbering-system",
        "group": "intl",
        "what": "resolvedOptions().numberingSystem is latn",
        "js": "Intl.DateTimeFormat().resolvedOptions().numberingSystem",
        "expect": "latn",
    },
    {
        "id": "intl.dtf-timezone",
        "group": "intl",
        "what": "resolvedOptions().timeZone is an IANA zone name",
        "js": "Intl.DateTimeFormat().resolvedOptions().timeZone",
        "expect_regex": r"^(UTC|Etc/UTC|[A-Za-z_]+(\/[A-Za-z0-9_+\-]+)+)$",
    },
    {
        "id": "intl.number-en-US",
        "group": "intl",
        "what": "Intl.NumberFormat('en-US') groups with commas and a dot",
        "js": "Intl.NumberFormat('en-US').format(1234567.89)",
        "expect": "1,234,567.89",
    },
    {
        "id": "intl.number-de-DE",
        "group": "intl",
        "what": "Intl.NumberFormat('de-DE') groups with dots and a comma",
        "js": "Intl.NumberFormat('de-DE').format(1234567.89)",
        "expect": "1.234.567,89",
    },
    {
        "id": "intl.date-fixed-format",
        "group": "intl",
        "what": "Intl.DateTimeFormat en-US UTC numeric date formats as MM/DD/YYYY",
        "js": "new Intl.DateTimeFormat('en-US',{timeZone:'UTC',year:'numeric',month:'2-digit',day:'2-digit'}).format(new Date('2027-01-01T00:00:00Z'))",
        "expect": "01/01/2027",
    },
    # --- Date (4) ----------------------------------------------------------
    {
        "id": "date.parse-iso-date",
        "group": "date",
        "what": "Date.parse('2027-01-01') is UTC midnight in ms",
        "js": "Date.parse('2027-01-01')",
        "expect": 1798761600000,
    },
    {
        "id": "date.parse-invalid",
        "group": "date",
        "what": "invalid date strings parse to NaN, not a guess",
        "js": "Number.isNaN(Date.parse('not a date'))",
        "expect": True,
    },
    {
        "id": "date.epoch-to-string",
        "group": "date",
        "what": "new Date(0).toString() has Chrome's `Www Mmm DD YYYY HH:MM:SS GMT+HHMM (Zone)` shape for the session timezone",
        "js": "(()=>{const d=new Date(0);const s=d.toString();const m=/^(Sun|Mon|Tue|Wed|Thu|Fri|Sat) (Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) (\\d{2}) (\\d{4}) (\\d{2}):(\\d{2}):(\\d{2}) GMT([+-])(\\d{2})(\\d{2}) \\(([^)]+)\\)$/.exec(s);if(!m)return false;const month='JanFebMarAprMayJunJulAugSepOctNovDec'.indexOf(m[2])/3;const off=(m[8]==='-'?-1:1)*(parseInt(m[9],10)*60+parseInt(m[10],10));const local=Date.UTC(parseInt(m[4],10),month,parseInt(m[3],10),parseInt(m[5],10),parseInt(m[6],10),parseInt(m[7],10));return local-off*60000===0&&off===-d.getTimezoneOffset();})()",
        "expect": True,
    },
    {
        "id": "date.epoch-to-iso",
        "group": "date",
        "what": "new Date(0).toISOString() is the exact ISO epoch",
        "js": "new Date(0).toISOString()",
        "expect": "1970-01-01T00:00:00.000Z",
    },
    # --- JSON / numbers (4) ------------------------------------------------
    {
        "id": "json.double-precision",
        "group": "json-number",
        "what": "JSON.stringify(0.1+0.2) keeps full IEEE-754 precision",
        "js": "JSON.stringify(0.1+0.2)",
        "expect": "0.30000000000000004",
    },
    {
        "id": "json.negative-zero",
        "group": "json-number",
        "what": "JSON.stringify(-0) is '0'",
        "js": "JSON.stringify(-0)",
        "expect": "0",
    },
    {
        "id": "json.non-finite",
        "group": "json-number",
        "what": "NaN / Infinity serialize as null",
        "js": "JSON.stringify({a:NaN,b:Infinity,c:-Infinity})",
        "expect": '{"a":null,"b":null,"c":null}',
    },
    {
        "id": "json.number-format",
        "group": "json-number",
        "what": "number-to-string uses V8's shortest round-trip and exponent rules",
        "js": "JSON.stringify([1e21,1e-7,1e20])",
        "expect": "[1e+21,1e-7,100000000000000000000]",
    },
    # --- performance (3) ---------------------------------------------------
    {
        "id": "performance.time-origin-integer",
        "group": "performance",
        "what": "performance.timeOrigin is a high-resolution float, not an integer",
        "js": "Number.isInteger(performance.timeOrigin)",
        "expect": False,
    },
    {
        "id": "performance.time-origin-epoch",
        "group": "performance",
        "what": "performance.timeOrigin is a wall-clock epoch close to Date.now()",
        "js": "Math.abs(performance.timeOrigin - Date.now()) < 60000",
        "expect": True,
    },
    {
        "id": "performance.now-precision",
        "group": "performance",
        "what": "performance.now() advances with sub-millisecond resolution",
        "js": "(()=>{let hits=0;for(let k=0;k<5;k++){const t=performance.now();while(performance.now()-t<2){}if(performance.now()%1!==0)hits++}return hits>0})()",
        "expect": True,
    },
    # --- structuredClone / WeakRef / TypedArray / Array (6) ----------------
    {
        "id": "structured-clone.roundtrip",
        "group": "collections",
        "what": "structuredClone preserves nested objects, Map, Date and TypedArray",
        "js": "(()=>{const o=structuredClone({a:[1,2,{b:3}],m:new Map([[1,'x']]),d:new Date(0),t:new Uint8Array([1,2])});return [o.a[2].b,o.m.get(1),o.d.toISOString(),o.t[1],o.t instanceof Uint8Array]})()",
        "expect": [3, "x", "1970-01-01T00:00:00.000Z", 2, True],
    },
    {
        "id": "structured-clone.function-throws",
        "group": "collections",
        "what": "structuredClone rejects functions with DataCloneError",
        "js": "(()=>{try{structuredClone(()=>1);return 'no-throw'}catch(e){return e.name}})()",
        "expect": "DataCloneError",
    },
    {
        "id": "weakref.deref",
        "group": "collections",
        "what": "WeakRef.deref returns the live target",
        "js": "(()=>{const o={};const r=new WeakRef(o);return r.deref()===o})()",
        "expect": True,
    },
    {
        "id": "typedarray.float32-rounding",
        "group": "collections",
        "what": "Float32Array rounds 0.1 to single precision",
        "js": "new Float32Array([0.1])[0]",
        "expect": 0.10000000149011612,
    },
    {
        "id": "typedarray.uint8-wrap-and-clamp",
        "group": "collections",
        "what": "Uint8Array wraps modulo 256 while Uint8ClampedArray clamps",
        "js": "(()=>{const a=new Uint8Array([256,-1]);const c=new Uint8ClampedArray([300,-5,1.5]);return [a[0],a[1],c[0],c[1],c[2]]})()",
        "expect": [0, 255, 255, 0, 2],
    },
    {
        "id": "array.sort-lexicographic",
        "group": "collections",
        "what": "Array.prototype.sort without a comparator sorts as strings",
        "js": "[10,9,1].sort()",
        "expect": [1, 10, 9],
    },
    # --- events (2) --------------------------------------------------------
    {
        "id": "event.synthetic-click-is-trusted",
        "group": "events",
        "what": "el.click() dispatches an event with isTrusted === false",
        "js": "(()=>{let v=null;const el=document.createElement('button');el.addEventListener('click',e=>{v=e.isTrusted});el.click();return v})()",
        "expect": False,
    },
    {
        "id": "event.constructed-is-trusted",
        "group": "events",
        "what": "new Event('x').isTrusted is false",
        "js": "new Event('x').isTrusted",
        "expect": False,
    },
    # --- Error.stack async frames (2) --------------------------------------
    {
        "id": "error-stack.async-frame",
        "group": "error-stack",
        "what": "stack of an error propagated through await carries Chrome's `    at async <fn> (<url>:<line>:<col>)` frame",
        "js": "(async()=>{let s='';async function g(){await 0;throw new Error('x')}async function f(){try{await g()}catch(e){s=e.stack}}await f();return s.split('\\n').some(l=>/^\\s+at async f \\(.+:\\d+:\\d+\\)$/.test(l))})()",
        "expect": True,
    },
    {
        "id": "error-stack.async-top-frame",
        "group": "error-stack",
        "what": "the throwing async function itself is a normal `    at <fn> (<url>:<line>:<col>)` frame",
        "js": "(async()=>{let s='';async function g(){await 0;throw new Error('x')}async function f(){try{await g()}catch(e){s=e.stack}}await f();return s.split('\\n').some(l=>/^\\s+at g \\(.+:\\d+:\\d+\\)$/.test(l))})()",
        "expect": True,
    },
    # --- Triple check of disguised properties (10) -------------------------
    {
        "id": "triple.navigator-getter-descriptor",
        "group": "triple-check",
        "what": "Navigator.prototype.userAgent descriptor: native getter, no setter, enumerable, configurable",
        "js": "(()=>{const d=Object.getOwnPropertyDescriptor(Navigator.prototype,'userAgent');return [d.get.toString(),typeof d.set,d.enumerable,d.configurable]})()",
        "expect": ["function get userAgent() { [native code] }", "undefined", True, True],
    },
    {
        "id": "triple.screen-getter-descriptor",
        "group": "triple-check",
        "what": "Screen.prototype.width descriptor: native getter, no setter, enumerable, configurable",
        "js": "(()=>{const d=Object.getOwnPropertyDescriptor(Screen.prototype,'width');return [d.get.toString(),typeof d.set,d.enumerable,d.configurable]})()",
        "expect": ["function get width() { [native code] }", "undefined", True, True],
    },
    {
        "id": "triple.navigator-getter-object-create",
        "group": "triple-check",
        "what": "calling the Navigator getter on Object.create(Navigator.prototype) throws Illegal invocation",
        "js": "(()=>{try{Object.getOwnPropertyDescriptor(Navigator.prototype,'userAgent').get.call(Object.create(Navigator.prototype));return 'ok'}catch(e){return e.name+': '+e.message}})()",
        "expect": "TypeError: Illegal invocation",
    },
    {
        "id": "triple.screen-getter-object-create",
        "group": "triple-check",
        "what": "calling the Screen getter on Object.create(Screen.prototype) throws Illegal invocation",
        "js": "(()=>{try{Object.getOwnPropertyDescriptor(Screen.prototype,'width').get.call(Object.create(Screen.prototype));return 'ok'}catch(e){return e.name+': '+e.message}})()",
        "expect": "TypeError: Illegal invocation",
    },
    {
        "id": "triple.navigator-getter-proxy-receiver",
        "group": "triple-check",
        "what": "calling the Navigator getter with a Proxy receiver throws Illegal invocation",
        "js": "(()=>{try{return Object.getOwnPropertyDescriptor(Navigator.prototype,'userAgent').get.call(new Proxy(navigator,{}))}catch(e){return e.name+': '+e.message}})()",
        "expect": "TypeError: Illegal invocation",
    },
    {
        "id": "triple.navigator-proxy-read",
        "group": "triple-check",
        "what": "reading navigator.userAgent through a Proxy throws Illegal invocation (WebIDL brand check)",
        "js": "(()=>{try{return new Proxy(navigator,{}).userAgent}catch(e){return e.name+': '+e.message}})()",
        "expect": "TypeError: Illegal invocation",
    },
    {
        "id": "triple.networkinfo-tag",
        "group": "triple-check",
        "what": "navigator.connection is tagged [object NetworkInformation]",
        "js": "Object.prototype.toString.call(navigator.connection)",
        "expect": "[object NetworkInformation]",
    },
    {
        "id": "triple.networkinfo-getter-descriptor",
        "group": "triple-check",
        "what": "NetworkInformation.prototype.downlink is a native enumerable configurable getter",
        "js": "(()=>{const d=Object.getOwnPropertyDescriptor(NetworkInformation.prototype,'downlink');return [d.get.toString(),typeof d.set,d.enumerable,d.configurable]})()",
        "expect": ["function get downlink() { [native code] }", "undefined", True, True],
    },
    {
        "id": "triple.networkinfo-getter-forged-receiver",
        "group": "triple-check",
        "what": "NetworkInformation getter on a forged receiver throws Illegal invocation",
        "js": "(()=>{try{Object.getOwnPropertyDescriptor(NetworkInformation.prototype,'downlink').get.call({});return 'ok'}catch(e){return e.name+': '+e.message}})()",
        "expect": "TypeError: Illegal invocation",
    },
    {
        "id": "triple.define-getter-native",
        "group": "triple-check",
        "what": "Object.prototype.__defineGetter__ stringifies as native code",
        "js": "Object.prototype.__defineGetter__.toString()",
        "expect": "function __defineGetter__() { [native code] }",
    },
    {
        "id": "triple.define-getter-roundtrip",
        "group": "triple-check",
        "what": "__defineGetter__ / __lookupGetter__ still work on a plain object",
        "js": "(()=>{const o={};o.__defineGetter__('x',function(){return 7});return [o.x,Object.prototype.__lookupGetter__('userAgent')===undefined,o.__lookupGetter__('x')===Object.getOwnPropertyDescriptor(o,'x').get]})()",
        "expect": [7, True, True],
    },
    {
        "id": "triple.navigator-lookup-getter",
        "group": "triple-check",
        "what": "Navigator.prototype.__lookupGetter__ returns the same native getter as the descriptor",
        "js": "Navigator.prototype.__lookupGetter__('userAgent')===Object.getOwnPropertyDescriptor(Navigator.prototype,'userAgent').get",
        "expect": True,
    },
    {
        "id": "triple.navigator-constructor-name",
        "group": "triple-check",
        "what": "Navigator / Screen constructor and prototype.constructor names match Chrome",
        "js": "(()=>{const d=Object.getOwnPropertyDescriptor(Navigator.prototype,'userAgent');return [Navigator.name, Navigator.prototype.constructor.name, Navigator.prototype.constructor===Navigator, Screen.prototype.constructor.name]})()",
        "expect": ["Navigator", "Navigator", True, "Screen"],
    },
    {
        "id": "triple.uadata-tag",
        "group": "triple-check",
        "what": "navigator.userAgentData is tagged [object NavigatorUAData]",
        "js": "Object.prototype.toString.call(navigator.userAgentData)",
        "expect": "[object NavigatorUAData]",
    },
    {
        "id": "triple.uadata-getter-forged-receiver",
        "group": "triple-check",
        "what": "NavigatorUAData getter on a forged receiver throws Illegal invocation",
        "js": "(()=>{try{Object.getOwnPropertyDescriptor(NavigatorUAData.prototype,'platform').get.call({});return 'ok'}catch(e){return e.name+': '+e.message}})()",
        "expect": "TypeError: Illegal invocation",
    },
]

assert len(CHECKS) == 67, f"probe must define exactly 67 checks, got {len(CHECKS)}"
assert len({c["id"] for c in CHECKS}) == 67, "duplicate check id"


# --------------------------------------------------------------------------
# In-page runner
# --------------------------------------------------------------------------

RUNNER = r"""
(async function () {
  var checks = __CHECKS__;
  var out = [];
  for (var i = 0; i < checks.length; i++) {
    var c = checks[i];
    var actual, missing = false, err = null;
    try {
      actual = await (0, eval)(c.js);
      if (actual === undefined) { missing = true; actual = "__undefined__"; }
    } catch (e) {
      err = String((e && e.message) || e);
      actual = null;
    }
    var rec = { id: c.id, actual: actual };
    if (err !== null) rec.error = err;
    else if (missing) rec.missing = true;
    out.push(rec);
  }
  return JSON.stringify(out);
})()
"""

PAGE_TEMPLATE = """<!doctype html>
<html><head><meta charset="utf-8"><title>v8 behaviour probe</title></head>
<body><pre id="v8probe-result">pending</pre>
<script>
function __v8ProbeStackFrame() {
  try { null.x; } catch (e) { return e.stack.split("\\n")[1] || ""; }
}
__PROBE_PAYLOAD__
</script>
</body></html>
"""


def runner_source(checks: list[dict]) -> str:
    payload = json.dumps([{"id": c["id"], "js": c["js"]} for c in checks], ensure_ascii=False)
    return RUNNER.replace("__CHECKS__", payload)


def page_html(checks: list[dict]) -> str:
    run = (
        "try {\n"
        f"  var __v8probeRun = {runner_source(checks)};\n"
        "  Promise.resolve(__v8probeRun).then(function (__v8probeResult) {\n"
        "    document.getElementById('v8probe-result').textContent = "
        f"'{RESULT_MARKER}' + btoa(unescape(encodeURIComponent(__v8probeResult)));\n"
        "  }).catch(function (e) {\n"
        "    document.getElementById('v8probe-result').textContent = 'V8PROBE-ERROR:' + e;\n"
        "  });\n"
        "} catch (e) {\n"
        "  document.getElementById('v8probe-result').textContent = 'V8PROBE-ERROR:' + e;\n"
        "}\n"
    )
    return PAGE_TEMPLATE.replace("__PROBE_PAYLOAD__", run)


# --------------------------------------------------------------------------
# Transports
# --------------------------------------------------------------------------

class _ProbeServer:
    """Loopback HTTP server for the probe page (127.0.0.1 is a secure context)."""

    def __init__(self, html: str):
        body = html.encode("utf-8")

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                if self.path.split("?")[0] in ("/", "/index.html"):
                    self.send_response(200)
                    self.send_header("Content-Type", "text/html; charset=utf-8")
                    self.send_header("Content-Length", str(len(body)))
                    self.end_headers()
                    self.wfile.write(body)
                else:
                    self.send_response(404)
                    self.end_headers()

            def log_message(self, *_args):
                pass

        self.httpd = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.port = self.httpd.server_address[1]
        self.thread = threading.Thread(target=self.httpd.serve_forever, daemon=True)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *_exc):
        self.httpd.shutdown()
        self.httpd.server_close()

    @property
    def url(self) -> str:
        return f"http://127.0.0.1:{self.port}/index.html"


class _Session:
    """CDP connection that can address either the browser or one flattened page."""

    def __init__(self, ws_url: str, session_id: str | None, timeout: float, ws: WebSocket | None = None):
        self.ws = ws if ws is not None else WebSocket(ws_url, timeout=timeout)
        self.channel = JsonChannel(self.ws)
        self.session_id = session_id

    def for_page(self, session_id: str) -> "_Session":
        return _Session("", session_id, 0.0, ws=self.ws)

    def call(self, method: str, params: dict | None = None, timeout: float = 60.0) -> dict:
        msg = {"id": self.channel._id + 1, "method": method, "params": params or {}}
        if self.session_id:
            msg["sessionId"] = self.session_id
        self.channel._id += 1
        self.ws.send(json.dumps(msg))
        while True:
            raw = self.ws.recv(timeout)
            resp = json.loads(raw)
            if resp.get("id") == msg["id"]:
                if resp.get("error"):
                    raise RuntimeError(f"{method}: {resp['error']}")
                return resp.get("result", {})

    def evaluate(self, expression: str, timeout: float = 60.0):
        res = self.call(
            "Runtime.evaluate",
            {"expression": expression, "returnByValue": True, "awaitPromise": True},
            timeout,
        )
        if res.get("exceptionDetails"):
            raise RuntimeError(f"evaluation failed: {res['exceptionDetails']}")
        return res.get("result", {}).get("value")

    def close(self):
        self.ws.close()


def _get_json(url: str, timeout: float = 10.0):
    with urllib.request.urlopen(url, timeout=timeout) as resp:
        return json.loads(resp.read().decode("utf-8"))


def _http_base(endpoint: str) -> str:
    endpoint = endpoint.rstrip("/")
    if endpoint.startswith("ws://"):
        parsed = urllib.parse.urlsplit(endpoint)
        host = parsed.netloc or parsed.path.split("/")[0]
        return f"http://{host}"
    if endpoint.startswith("http://") or endpoint.startswith("https://"):
        return endpoint
    return f"http://{endpoint}"


def _wait_ready(session: _Session, timeout: float):
    end = time.time() + timeout
    while time.time() < end:
        try:
            if session.evaluate("document.readyState", 5) == "complete":
                return
        except Exception:
            pass
        time.sleep(0.1)
    raise RuntimeError("probe page did not finish loading")


def cdp_collect(endpoint: str, page_url: str, checks: list[dict], timeout: float) -> list[dict]:
    base = _http_base(endpoint)
    runner = runner_source(checks)
    errors: list[str] = []

    browser: _Session | None = None
    target_id: str | None = None
    try:
        version = _get_json(f"{base}/json/version", timeout=10)
        browser_ws = version.get("webSocketDebuggerUrl")
        if not browser_ws:
            raise RuntimeError("no webSocketDebuggerUrl in /json/version")
        browser = _Session(browser_ws, None, timeout)
        created = browser.call("Target.createTarget", {"url": page_url}, timeout)
        target_id = created["targetId"]
        attached = browser.call(
            "Target.attachToTarget", {"targetId": target_id, "flatten": True}, timeout
        )
        page = browser.for_page(attached["sessionId"])
    except Exception as exc:  # fall back to driving an existing page target
        errors.append(f"browser-level CDP failed: {exc}")
        if browser is not None:
            browser.close()
        browser = None
        targets = _get_json(f"{base}/json/list", timeout=10)
        pages = [t for t in targets if t.get("type") == "page" and t.get("webSocketDebuggerUrl")]
        if not pages:
            raise RuntimeError(f"no CDP page target available ({'; '.join(errors)})")
        page = _Session(pages[0]["webSocketDebuggerUrl"], None, timeout)
        page.call("Page.enable", {}, timeout)
        page.call("Page.navigate", {"url": page_url}, timeout)

    try:
        try:
            page.call("Runtime.enable", {}, timeout)
        except Exception:
            pass
        _wait_ready(page, timeout)
        raw = page.evaluate(runner, timeout)
        if not isinstance(raw, str):
            raise RuntimeError(f"unexpected evaluate result: {raw!r}")
        return json.loads(raw)
    finally:
        if browser is not None:
            try:
                browser.call("Target.closeTarget", {"targetId": target_id}, 10)
            except Exception:
                pass
            browser.close()
        else:
            page.close()


def base_url_collect(base_url: str, page_url: str, policy: str, timeout: float) -> list[dict]:
    query = urllib.parse.urlencode({"url": page_url, "policy": policy})
    url = f"{base_url.rstrip('/')}/render?{query}"
    with urllib.request.urlopen(url, timeout=timeout) as resp:
        body = resp.read().decode("utf-8", errors="replace")
    match = re.search(RESULT_MARKER + r"([A-Za-z0-9+/=\s]+)", body)
    if not match:
        snippet = body[:400].replace("\n", " ")
        raise RuntimeError(f"probe result not found in FastInk snapshot: {snippet}")
    encoded = re.sub(r"\s+", "", match.group(1))
    decoded = base64.b64decode(encoded).decode("utf-8")
    return json.loads(decoded)


# --------------------------------------------------------------------------
# Comparison and reporting
# --------------------------------------------------------------------------

def _same(expected, actual) -> bool:
    if isinstance(expected, bool) or isinstance(actual, bool):
        return isinstance(expected, bool) and isinstance(actual, bool) and expected == actual
    if isinstance(expected, (int, float)) and isinstance(actual, (int, float)):
        return expected == actual
    if isinstance(expected, list) and isinstance(actual, list):
        return len(expected) == len(actual) and all(_same(a, b) for a, b in zip(expected, actual))
    if isinstance(expected, dict) and isinstance(actual, dict):
        return expected.keys() == actual.keys() and all(_same(expected[k], actual[k]) for k in expected)
    return type(expected) is type(actual) and expected == actual


def judge(check: dict, record: dict) -> dict:
    actual = record.get("actual")
    error = record.get("error")
    if "expect_regex" in check:
        shown = {"regex": check["expect_regex"]}
        passed = bool(not error and isinstance(actual, str) and re.search(check["expect_regex"], actual))
    else:
        shown = check["expect"]
        passed = bool(not error and not record.get("missing") and _same(check["expect"], actual))
    result = {
        "id": check["id"],
        "group": check["group"],
        "what": check["what"],
        "expect": shown,
        "actual": actual,
        "pass": passed,
    }
    if error:
        result["error"] = error
    if record.get("missing"):
        result["missing"] = True
    return result


def format_value(value) -> str:
    if isinstance(value, dict) and set(value) == {"regex"}:
        return f"~ /{value['regex']}/"
    return json.dumps(value, ensure_ascii=False)


def print_report(results: list[dict], json_only: bool = False):
    passed = sum(1 for r in results if r["pass"])
    failed = [r for r in results if not r["pass"]]
    if json_only:
        print(json.dumps({"total": len(results), "pass": passed, "fail": len(failed),
                          "results": results}, ensure_ascii=False, indent=2))
        return

    group = None
    for r in results:
        if r["group"] != group:
            group = r["group"]
            print(f"\n[{group}]")
        mark = "PASS" if r["pass"] else "FAIL"
        print(f"  {mark}  {r['id']}")
        if not r["pass"]:
            print(f"        what:   {r['what']}")
            print(f"        expect: {format_value(r['expect'])}")
            actual = "ERROR: " + r["error"] if "error" in r else (
                "__undefined__" if r.get("missing") else format_value(r["actual"]))
            print(f"        actual: {actual}")

    print(f"\nV8 behaviour parity: {passed}/{len(results)} pass, {len(failed)} fail")
    if failed:
        print("failures:")
        for r in failed:
            print(f"  - {r['id']} ({r['group']})")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    source = parser.add_mutually_exclusive_group()
    source.add_argument("--cdp", help="DevTools endpoint, e.g. http://127.0.0.1:9222")
    source.add_argument("--base-url", help="FastInk base URL, e.g. http://127.0.0.1:8793")
    parser.add_argument("--policy", default="economy", help="policy for --base-url /render (default economy)")
    parser.add_argument("--only", help="run only checks whose id starts with this prefix")
    parser.add_argument("--json", dest="json_path", help="write the full result set as JSON ('-' for stdout)")
    parser.add_argument("--timeout", type=float, default=60.0, help="per-request timeout in seconds")
    parser.add_argument("--list", action="store_true", help="print the 67 checks and exit")
    args = parser.parse_args(argv)

    all_checks = CHECKS
    checks = [c for c in all_checks if c["id"].startswith(args.only)] if args.only else all_checks
    if not checks:
        parser.error(f"--only {args.only!r} matches no check")
    if args.list:
        for n, c in enumerate(all_checks, 1):
            print(f"{n:2d}. {c['id']:<38} {c['what']}")
        return 0
    if not args.cdp and not args.base_url:
        parser.error("one of --cdp or --base-url is required")

    with _ProbeServer(page_html(checks)) as server:
        if args.cdp:
            records = cdp_collect(args.cdp, server.url, checks, args.timeout)
        else:
            records = base_url_collect(args.base_url, server.url, args.policy, args.timeout)
    by_id = {r["id"]: r for r in records}

    results = []
    for check in checks:
        record = by_id.get(check["id"])
        if record is None:
            record = {"actual": None, "error": "check missing from page output"}
        results.append(judge(check, record))

    json_only = args.json_path == "-"
    print_report(results, json_only=json_only)
    if args.json_path and args.json_path != "-":
        summary = {
            "total": len(results),
            "pass": sum(1 for r in results if r["pass"]),
            "fail": sum(1 for r in results if not r["pass"]),
            "results": results,
        }
        Path(args.json_path).write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf-8")
        print(f"json written to {args.json_path}")
    return 0 if all(r["pass"] for r in results) else 1


if __name__ == "__main__":
    try:
        sys.exit(main())
    except RuntimeError as exc:
        print(f"harness error: {exc}", file=sys.stderr)
        sys.exit(2)
