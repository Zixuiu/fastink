#!/usr/bin/env python3
"""Patch Obscura's V8 bootstrap, WebGL layer, ops and browser context so the
stealth build answers canvas / speech / font probes and gives every browser
context its own stable fingerprint seed instead of rolling a new identity on
every navigation or sharing one across contexts in the same process.

Usage:
  python3 kernel_patch.py <obscura-source-root>
  python3 kernel_patch.py <bootstrap.js> [<webgl.js> [<ops.rs>]]   # legacy
"""
import sys
from pathlib import Path

HELPERS = r"""
/* ---- obscura stealth kernel patch: seeded canvas noise / voices / fonts ---- */
var _obscuraFontPoolWin = ['Arial','Arial Black','Calibri','Cambria','Consolas','Courier New','Georgia','Impact','Segoe UI','Tahoma','Times New Roman','Trebuchet MS','Verdana','Microsoft YaHei','SimSun','Comic Sans MS'];
var _obscuraFontPoolMac = ['Arial','Helvetica','Helvetica Neue','Menlo','Monaco','Georgia','Times New Roman','Verdana','Courier New','Avenir','Futura','Optima','PingFang SC'];
var _obscuraFontPoolLinux = ['DejaVu Sans','DejaVu Sans Mono','DejaVu Serif','Liberation Sans','Liberation Mono','Liberation Serif','Noto Sans','Noto Serif','Ubuntu','Cantarell','FreeSans','Droid Sans'];
var _obscuraFontsCache = null;
var _obscuraFontsSeed = -1;
function _obscuraIdentityFonts() {
  if (_obscuraFontsCache !== null && _obscuraFontsSeed === _fpSeed) return _obscuraFontsCache;
  var plat = globalThis.__obscura_ua_platform || 'Windows';
  var pool = plat === 'macOS' ? _obscuraFontPoolMac : plat === 'Linux' ? _obscuraFontPoolLinux : _obscuraFontPoolWin;
  var out = [];
  for (var i = 0; i < pool.length; i++) if (_fpRand(7000 + i) < 0.5) out.push(pool[i]);
  if (!out.length) out.push(pool[0]);
  _obscuraFontsCache = out;
  _obscuraFontsSeed = _fpSeed;
  return out;
}
function _obscuraFontFamilyOf(font) {
  var s = String(font || '');
  var m = s.match(/\d+(?:\.\d+)?(?:px|pt|em|rem|%)/);
  if (m) s = s.slice(s.indexOf(m[0]) + m[0].length);
  s = s.split(',')[0].trim().replace(/^["']|["']$/g, '');
  return s;
}
function _obscuraNoisePixels(data, w, h) {
  var n = w * h;
  if (!(n > 0) || !data || data.length < n * 4) return;
  var k = n < 16 ? n : 16;
  for (var i = 0; i < k; i++) {
    var px = Math.floor(_fpRand(9100 + i) * n);
    var off = px * 4;
    if (data[off + 3] === 0) continue;
    var ch = Math.floor(_fpRand(9200 + i) * 3);
    var delta = _fpRand(9300 + i) < 0.5 ? -1 : 1;
    var v = data[off + ch] + delta;
    data[off + ch] = v < 0 ? 0 : v > 255 ? 255 : v;
  }
}
var _obscuraNoisedCanvases = typeof WeakSet === 'function' ? new WeakSet() : null;
function _obscuraNoiseCanvas(canvas) {
  if (!canvas) return;
  var _ctx = canvas._ctx;
  if (_ctx && typeof _ctx._snapshotForCanvas === 'function') { try { _ctx = _ctx._snapshotForCanvas(); } catch (e) { return; } }
  if (!_ctx || !_ctx._buf) return;
  if (_obscuraNoisedCanvases) {
    if (_obscuraNoisedCanvases.has(canvas)) return;
    _obscuraNoisedCanvases.add(canvas);
  }
  _obscuraNoisePixels(_ctx._buf, _ctx._w, _ctx._h);
}
var _obscuraVoicesWin = [
  { name: 'Microsoft David - English (United States)', lang: 'en-US', default: true, localService: true, voiceURI: 'Microsoft David - English (United States)' },
  { name: 'Microsoft Zira - English (United States)', lang: 'en-US', default: false, localService: true, voiceURI: 'Microsoft Zira - English (United States)' },
  { name: 'Microsoft Mark - English (United States)', lang: 'en-US', default: false, localService: true, voiceURI: 'Microsoft Mark - English (United States)' },
  { name: 'Microsoft Hazel - English (Great Britain)', lang: 'en-GB', default: false, localService: true, voiceURI: 'Microsoft Hazel - English (Great Britain)' },
  { name: 'Microsoft Susan - English (Great Britain)', lang: 'en-GB', default: false, localService: true, voiceURI: 'Microsoft Susan - English (Great Britain)' }
];
var _obscuraVoicesMac = [
  { name: 'Samantha', lang: 'en-US', default: true, localService: true, voiceURI: 'Samantha' },
  { name: 'Alex', lang: 'en-US', default: false, localService: true, voiceURI: 'Alex' },
  { name: 'Daniel', lang: 'en-GB', default: false, localService: true, voiceURI: 'Daniel' },
  { name: 'Karen', lang: 'en-AU', default: false, localService: true, voiceURI: 'Karen' },
  { name: 'Moira', lang: 'en-IE', default: false, localService: true, voiceURI: 'Moira' }
];
var _obscuraVoicesLinux = [
  { name: 'English (United States)', lang: 'en-US', default: true, localService: true, voiceURI: 'english-us' }
];
function _obscuraVoices() {
  var plat = globalThis.__obscura_ua_platform || 'Windows';
  var src = plat === 'macOS' ? _obscuraVoicesMac : plat === 'Linux' ? _obscuraVoicesLinux : _obscuraVoicesWin;
  return src.map(function (v) { return { name: v.name, lang: v.lang, default: v.default, localService: v.localService, voiceURI: v.voiceURI }; });
}

function _obscuraIdentityLocale() {
  if (_obscuraLocaleCache !== null && _obscuraLocaleSeed === _fpSeed) return _obscuraLocaleCache;
  var profiles = [
    ['en-US', 'America/New_York'], ['en-US', 'America/Chicago'], ['en-US', 'America/Los_Angeles'],
    ['en-US', 'America/Denver'], ['en-GB', 'Europe/London'], ['en-CA', 'America/Toronto'],
    ['en-AU', 'Australia/Sydney'], ['en-IN', 'Asia/Kolkata'], ['de-DE', 'Europe/Berlin'],
    ['fr-FR', 'Europe/Paris'], ['es-ES', 'Europe/Madrid'], ['pt-BR', 'America/Sao_Paulo'],
    ['ja-JP', 'Asia/Tokyo'], ['zh-CN', 'Asia/Shanghai'], ['ru-RU', 'Europe/Moscow']
  ];
  var p = profiles[Math.floor(_fpRand(8100) * profiles.length)];
  _obscuraLocaleCache = { locale: p[0], timezone: p[1] };
  _obscuraLocaleSeed = _fpSeed;
  return _obscuraLocaleCache;
}
var _obscuraLocaleCache = null;
var _obscuraLocaleSeed = -1;
var _obscuraOrigDTF = null;
function _obscuraTzParts(date, opts) {
  var I = _obscuraIdentityLocale();
  try {
    if (_obscuraOrigDTF === null) _obscuraOrigDTF = Intl.DateTimeFormat;
    var o = { timeZone: I.timezone, hourCycle: 'h23' };
    if (opts) for (var k in opts) o[k] = opts[k];
    return new _obscuraOrigDTF('en-US', o).formatToParts(date);
  } catch (e) { return null; }
}
function _obscuraTzOffset(date) {
  var parts = _obscuraTzParts(date, { year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit', second: '2-digit' });
  if (!parts) return Date.prototype.getTimezoneOffset.call(date);
  var map = {};
  for (var i = 0; i < parts.length; i++) map[parts[i].type] = parts[i].value;
  var asUTC = Date.UTC(+map.year, +map.month - 1, +map.day, +map.hour, +map.minute, +map.second);
  return -Math.round((asUTC - (date.getTime() - date.getMilliseconds())) / 60000);
}
function _obscuraGmtSuffix(date) {
  var offset = _obscuraTzOffset(date);
  var sign = offset <= 0 ? '+' : '-';
  var abs = Math.abs(offset);
  var hh = String(Math.floor(abs / 60));
  var mm = String(abs % 60);
  if (hh.length < 2) hh = '0' + hh;
  if (mm.length < 2) mm = '0' + mm;
  return 'GMT' + sign + hh + mm;
}
function _obscuraLocalMap(date) {
  var parts = _obscuraTzParts(date, { weekday: 'short', month: 'short', day: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit', second: '2-digit', timeZoneName: 'long' });
  if (!parts) return null;
  var map = {};
  for (var i = 0; i < parts.length; i++) map[parts[i].type] = parts[i].value;
  return map;
}
function _obscuraInstallTimezone() {
  var I = _obscuraIdentityLocale();
  try { globalThis.__obscura_language = I.locale; } catch (e) {}
  try {
    if (globalThis.navigator) {
      var langs = [I.locale, I.locale.split('-')[0]];
      Object.defineProperty(globalThis.navigator, 'language', {
        get: _markNative(function () { return I.locale; }), configurable: true, enumerable: true
      });
      Object.defineProperty(globalThis.navigator, 'languages', {
        get: _markNative(function () { return Object.freeze(langs.slice()); }), configurable: true, enumerable: true
      });
    }
  } catch (e) {}
  try {
    var OrigDTF = Intl.DateTimeFormat;
    _obscuraOrigDTF = OrigDTF;
    var normalize = function (args) {
      var loc = args[0] === undefined ? I.locale : args[0];
      var opts = args[1];
      if (opts && typeof opts === 'object' && opts.timeZone) return [loc, opts];
      var o = {};
      if (opts && typeof opts === 'object') for (var k in opts) o[k] = opts[k];
      o.timeZone = I.timezone;
      return [loc, o];
    };
    var DTFProxy = new Proxy(OrigDTF, {
      construct: function (target, args) { var a = normalize(args); return new OrigDTF(a[0], a[1]); },
      apply: function (target, thisArg, args) { var a = normalize(args); return new OrigDTF(a[0], a[1]); },
      get: function (target, prop) { return Reflect.get(target, prop); }
    });
    Object.defineProperty(Intl, 'DateTimeFormat', { value: DTFProxy, configurable: true, writable: true });
  } catch (e) {}
  try {
    Object.defineProperty(Date.prototype, 'getTimezoneOffset', {
      value: _markNative(function getTimezoneOffset() { return _obscuraTzOffset(this); }), configurable: true, writable: true
    });
    var origDateToString = Date.prototype.toString;
    Object.defineProperty(Date.prototype, 'toString', {
      value: _markNative(function toString() {
        try {
          var m = _obscuraLocalMap(this);
          if (m) return m.weekday + ' ' + m.month + ' ' + m.day + ' ' + m.year + ' ' + m.hour + ':' + m.minute + ':' + m.second + ' ' + _obscuraGmtSuffix(this) + ' (' + (m.timeZoneName || I.timezone) + ')';
        } catch (e) {}
        return origDateToString.call(this);
      }), configurable: true, writable: true
    });
    var origTimeString = Date.prototype.toTimeString;
    Object.defineProperty(Date.prototype, 'toTimeString', {
      value: _markNative(function toTimeString() {
        try {
          var m = _obscuraLocalMap(this);
          if (m) return m.hour + ':' + m.minute + ':' + m.second + ' ' + _obscuraGmtSuffix(this) + ' (' + (m.timeZoneName || I.timezone) + ')';
        } catch (e) {}
        return origTimeString.call(this);
      }), configurable: true, writable: true
    });
    var origDateString = Date.prototype.toDateString;
    Object.defineProperty(Date.prototype, 'toDateString', {
      value: _markNative(function toDateString() {
        try {
          var m = _obscuraLocalMap(this);
          if (m) return m.weekday + ' ' + m.month + ' ' + m.day + ' ' + m.year;
        } catch (e) {}
        return origDateString.call(this);
      }), configurable: true, writable: true
    });
    var locMethods = ['toLocaleString', 'toLocaleDateString', 'toLocaleTimeString'];
    for (var li = 0; li < locMethods.length; li++) {
      (function (method) {
        var orig = Date.prototype[method];
        Object.defineProperty(Date.prototype, method, {
          value: _markNative(function (locales, options) {
            try {
              var o = {};
              if (options && typeof options === 'object') for (var k in options) o[k] = options[k];
              if (!o.timeZone) o.timeZone = I.timezone;
              return new Intl.DateTimeFormat(locales === undefined ? I.locale : locales, o).format(this);
            } catch (e) { return orig.apply(this, arguments); }
          }), configurable: true, writable: true
        });
      })(locMethods[li]);
    }
  } catch (e) {}
}
function _obscuraNoiseAudio(buffer) {
  try {
    var nch = buffer.numberOfChannels || 1;
    for (var c = 0; c < nch; c++) {
      var ch = buffer.getChannelData(c);
      var n = ch.length < 8192 ? ch.length : 8192;
      for (var i = 0; i < n; i++) ch[i] = ch[i] + (_fpRand(12000 + c * 4096 + i) - 0.5) * 4e-5;
    }
  } catch (e) {}
}
function _obscuraWebGLVendor() { return _fp('gpuVendor'); }
function _obscuraWebGLRenderer() { return _fp('gpu'); }
"""

ANCHOR_HELPERS = "function _fpNoise(x, y, channel) {\n  return (_fpRand(x * 7919 + y * 6271 + channel * 8923) - 0.5) * 4;\n}\n"

ANCHOR_GETIMAGEDATA_END = """      data.set(this._buf.subarray(start, start + (right - left) * 4), ((row - y) * w + left - x) * 4);
    }
    return result;
  }
  putImageData("""

NEW_GETIMAGEDATA_END = """      data.set(this._buf.subarray(start, start + (right - left) * 4), ((row - y) * w + left - x) * 4);
    }
    if (globalThis.__obscura_stealth) _obscuraNoisePixels(data, w, h);
    return result;
  }
  putImageData("""

ANCHOR_TODATAURL = """  toDataURL(type = 'image/png', quality = undefined) {
    if (!_canvasHas(this)) return _canvasForeign(this, 'toDataURL', arguments);
    type = `${type}`;
    return _canvasDataURL(this);
  },"""

NEW_TODATAURL = """  toDataURL(type = 'image/png', quality = undefined) {
    if (!_canvasHas(this)) return _canvasForeign(this, 'toDataURL', arguments);
    type = `${type}`;
    if (globalThis.__obscura_stealth) _obscuraNoiseCanvas(this);
    return _canvasDataURL(this);
  },"""

ANCHOR_TOBLOB = """    type = `${type}`;
    const url = _canvasDataURL(this);"""

NEW_TOBLOB = """    type = `${type}`;
    if (globalThis.__obscura_stealth) _obscuraNoiseCanvas(this);
    const url = _canvasDataURL(this);"""

ANCHOR_VOICES = """  getVoices() { return [{ name:'Google US English', lang:'en-US', default:true, localService:true, voiceURI:'Google US English' }]; },"""

NEW_VOICES = """  getVoices() { if (globalThis.__obscura_stealth) return _obscuraVoices(); return [{ name:'Google US English', lang:'en-US', default:true, localService:true, voiceURI:'Google US English' }]; },"""

ANCHOR_FONTSET_CHECK = """    check(font, text=' ') {
      const sample = String(text);
      this._discoverCssFaces();"""

NEW_FONTSET_CHECK = """    check(font, text=' ') {
      if (globalThis.__obscura_stealth) {
        const _fam = _obscuraFontFamilyOf(font);
        if (_fam && !_obscuraIdentityFonts().some(n => n.toLowerCase() === _fam.toLowerCase())) return false;
      }
      const sample = String(text);
      this._discoverCssFaces();"""

ANCHOR_COMMONFONTS_CHECK = """    _set.check = (font) => {
      const m = typeof font === 'string' ? font.match(/["']([^"']+)["']/) : null;
      return m ? _commonFonts.some(n => n.toLowerCase() === m[1].toLowerCase()) : true;
    };"""

NEW_COMMONFONTS_CHECK = """    _set.check = (font) => {
      if (globalThis.__obscura_stealth) { const _fam = _obscuraFontFamilyOf(font); if (_fam) return _obscuraIdentityFonts().some(n => n.toLowerCase() === _fam.toLowerCase()); }
      const m = typeof font === 'string' ? font.match(/["']([^"']+)["']/) : null;
      return m ? _commonFonts.some(n => n.toLowerCase() === m[1].toLowerCase()) : true;
    };"""

ANCHOR_FP_RESET = """  _fpCache = null;
  // A real navigation just completed (this runs after set_url), so drop any"""
NEW_FP_RESET = """  _fpCache = null;
  if (globalThis.__obscura_stealth) _obscuraInstallTimezone();
  // A real navigation just completed (this runs after set_url), so drop any"""

ANCHOR_OFFLINE_RENDER = """      _renderOffline(this, buffer);
      this.#time = buffer.duration;"""
NEW_OFFLINE_RENDER = """      _renderOffline(this, buffer);
      if (globalThis.__obscura_stealth) _obscuraNoiseAudio(buffer);
      this.#time = buffer.duration;"""

ANCHOR_WEBGL_GETPARAM = """    getParameter(pname) {
      const s = context(this);
      if (arguments.length < 1) throw new TypeError('Missing parameter name');
      pname >>>= 0;
      if (!alive(s)) return null;"""
NEW_WEBGL_GETPARAM = """    getParameter(pname) {
      const s = context(this);
      if (arguments.length < 1) throw new TypeError('Missing parameter name');
      pname >>>= 0;
      if (!alive(s)) return null;
      if (globalThis.__obscura_stealth) {
        if (pname === 0x9245 || pname === 0x1F00) return _obscuraWebGLVendor();
        if (pname === 0x9246 || pname === 0x1F01) return _obscuraWebGLRenderer();
        if (pname === 0x1F02) return s.webgl2 ? 'WebGL 2.0 (OpenGL ES 3.0 Chromium)' : 'WebGL 1.0 (OpenGL ES 2.0 Chromium)';
        if (pname === 0x8B8C) return s.webgl2 ? 'WebGL GLSL ES 3.00 (OpenGL ES GLSL ES 3.00 Chromium)' : 'WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.00 Chromium)';
        if (pname === 0x1F03) return '';
      }"""

ANCHOR_FTOSTRING_NAME = "_nativeFnAdd(_functionToString);\n"

NEW_FTOSTRING_NAME = """_nativeFnAdd(_functionToString);
// V8 names the Function.prototype[Symbol.hasInstance] stack frame after the
// receiver's own `name`; a JS replacement called "toString" produced
// `at toString.[Symbol.hasInstance]` and tripped CreepJS hasToStringProxy.
Object.defineProperty(_functionToString, 'name', { value: '', configurable: true });
"""

ANCHOR_CROSS_REALM_TOSTRING = """    if (_nativeFnHas(this)) {
      return `function ${this.name || ''}() { [native code] }`;
    }
    return _origToString.call(this);"""

NEW_CROSS_REALM_TOSTRING = """    if (_nativeFnHas(this)) {
      return `function ${this.name || ''}() { [native code] }`;
    }
    // The native-function marks are per realm; when a same-origin iframe's
    // Function.prototype.toString is called on a function patched in this
    // (ancestor) realm, delegate to the top realm's replacement before
    // falling back to the raw source.
    try {
      const top = globalThis.top;
      if (top && top !== globalThis && top.Function && top.Function.prototype) {
        const topToString = top.Function.prototype.toString;
        if (topToString && topToString !== _functionToString) return topToString.call(this);
      }
    } catch (e) {}
    return _origToString.call(this);"""

PATCHES = [
    ("helpers", ANCHOR_HELPERS, ANCHOR_HELPERS + HELPERS),
    ("function.toString name", ANCHOR_FTOSTRING_NAME, NEW_FTOSTRING_NAME),
    ("cross-realm toString", ANCHOR_CROSS_REALM_TOSTRING, NEW_CROSS_REALM_TOSTRING),
    ("getImageData", ANCHOR_GETIMAGEDATA_END, NEW_GETIMAGEDATA_END),
    ("toDataURL", ANCHOR_TODATAURL, NEW_TODATAURL),
    ("toBlob", ANCHOR_TOBLOB, NEW_TOBLOB),
    ("voices", ANCHOR_VOICES, NEW_VOICES),
    ("fontset.check", ANCHOR_FONTSET_CHECK, NEW_FONTSET_CHECK),
    ("commonfonts.check", ANCHOR_COMMONFONTS_CHECK, NEW_COMMONFONTS_CHECK),
    ("timezone", ANCHOR_FP_RESET, NEW_FP_RESET),
    ("audio", ANCHOR_OFFLINE_RENDER, NEW_OFFLINE_RENDER),
]


WEBGL_PATCHES = [
    ("webgl", ANCHOR_WEBGL_GETPARAM, NEW_WEBGL_GETPARAM),
]

# Obscura derives _fpSeed from op_fingerprint_seed(), which returned -1 when
# OBSCURA_FINGERPRINT_SEED was unset, so bootstrap.js re-randomized hardware,
# memory, screen and canvas on every navigation. Cache one random seed per
# browser process instead: a context reload keeps its identity, and a new
# session (process) or an explicit seed gets a different one.
ANCHOR_OPS_SEED = """#[op2(fast)]
fn op_fingerprint_seed() -> f64 {
    static SEED: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    SEED.get_or_init(|| {
        match std::env::var("OBSCURA_FINGERPRINT_SEED") {
            Ok(value) => {
                if let Ok(seed) = value.trim().parse::<u32>() {
                    return Some(seed);
                }
            }
            Err(std::env::VarError::NotPresent) => return None,
            Err(std::env::VarError::NotUnicode(_)) => {}
        }
        tracing::warn!("Ignoring invalid OBSCURA_FINGERPRINT_SEED; expected an unsigned 32-bit decimal integer");
        None
    }).map_or(-1.0, f64::from)
}"""

NEW_OPS_SEED = """#[op2(fast)]
fn op_fingerprint_seed() -> f64 {
    // One identity per browser process (session): every page, frame and worker
    // keeps the same seed across navigations; a new process gets a fresh random
    // seed unless OBSCURA_FINGERPRINT_SEED pins it.
    static SEED: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *SEED.get_or_init(|| {
        match std::env::var("OBSCURA_FINGERPRINT_SEED") {
            Ok(value) => {
                if let Ok(seed) = value.trim().parse::<u32>() {
                    return f64::from(seed);
                }
            }
            Err(std::env::VarError::NotPresent) => {}
            Err(std::env::VarError::NotUnicode(_)) => {}
        }
        if std::env::var_os("OBSCURA_FINGERPRINT_SEED").is_some() {
            tracing::warn!("Ignoring invalid OBSCURA_FINGERPRINT_SEED; expected an unsigned 32-bit decimal integer");
        }
        let mut bytes = [0u8; 4];
        if getrandom::getrandom(&mut bytes).is_err() {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos() as u64);
            bytes = ((nanos as u32) ^ (std::process::id())).to_le_bytes();
        }
        f64::from(u32::from_le_bytes(bytes))
    })
}"""

OPS_PATCHES = [
    ("seed", ANCHOR_OPS_SEED, NEW_OPS_SEED),
]


ANCHOR_WEBGL_SANDBOX_FN = """fn sandbox_for(helper: &Path, runtime: &Path, gpu: Option<&radv::Device>) -> Command {
    let mut command = Command::new("bwrap");"""

NEW_WEBGL_SANDBOX_FN = """fn sandbox_for(helper: &Path, runtime: &Path, gpu: Option<&radv::Device>) -> Command {
    // Opt-in for hosts whose container blocks unprivileged user namespaces
    // (bwrap fails): run the seccomp-restricted software helper directly.
    if gpu.is_none()
        && std::env::var_os("OBSCURA_WEBGL_UNSANDBOXED").is_some_and(|value| value == "1")
    {
        let mut command = Command::new(helper);
        command.args(["--session", "--runtime-dir"]).arg(runtime);
        return command;
    }
    let mut command = Command::new("bwrap");"""

ANCHOR_WEBGL_SANDBOX_ARGS = """            let mut command = sandbox_for(&helper, &runtime, gpu);
            let mode = if gpu.is_some() { "--session-radv" } else { "--session" };
            let child = command
                .args([mode, "--runtime-dir", "/runtime"])
                .env_clear()"""

NEW_WEBGL_SANDBOX_ARGS = """            let mut command = sandbox_for(&helper, &runtime, gpu);
            let mode = if gpu.is_some() { "--session-radv" } else { "--session" };
            if gpu.is_some()
                || std::env::var_os("OBSCURA_WEBGL_UNSANDBOXED").map_or(true, |value| value != "1")
            {
                command.args([mode, "--runtime-dir", "/runtime"]);
            }
            let child = command
                .env_clear()"""

WEBGL_SANDBOX_PATCHES = [
    ("sandbox_for", ANCHOR_WEBGL_SANDBOX_FN, NEW_WEBGL_SANDBOX_FN),
    ("sandbox_args", ANCHOR_WEBGL_SANDBOX_ARGS, NEW_WEBGL_SANDBOX_ARGS),
]

SEED_PATCHES = [
    (
        "seed op",
        "  const seed = __obscuraCore.ops.op_fingerprint_seed();\n",
        "  const seed = typeof globalThis.__obscura_fingerprint_seed === 'number'\n"
        "    ? globalThis.__obscura_fingerprint_seed\n"
        "    : __obscuraCore.ops.op_fingerprint_seed();\n",
    ),
]

CONTEXT_PATCHES = [
    (
        "context field",
        """    pub obey_robots: bool,
    pub stealth: bool,
    /// When true, CDP-driven navigation to file:// URLs is permitted.""",
        """    pub obey_robots: bool,
    pub stealth: bool,
    /// Per-context fingerprint seed: stable within this context, distinct
    /// from every other context in the same browser process.
    pub fingerprint_seed: u32,
    /// When true, CDP-driven navigation to file:// URLs is permitted.""",
    ),
    (
        "context helpers",
        """impl BrowserContext {
    pub fn new(id: String) -> Self {""",
        """/// Explicit `OBSCURA_FINGERPRINT_SEED` pins every context to one identity.
fn pinned_fingerprint_seed() -> Option<u32> {
    match std::env::var("OBSCURA_FINGERPRINT_SEED") {
        Ok(value) => {
            if let Ok(seed) = value.trim().parse::<u32>() {
                return Some(seed);
            }
            tracing::warn!("Ignoring invalid OBSCURA_FINGERPRINT_SEED; expected an unsigned 32-bit decimal integer");
            None
        }
        Err(_) => None,
    }
}

/// Draw a seed that differs from `previous` and from earlier draws in this
/// process, so two contexts never share an identity.
fn fresh_fingerprint_seed(previous: Option<u32>) -> u32 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static DRAWN: AtomicU32 = AtomicU32::new(0);
    loop {
        let drawn = DRAWN.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
        let mut x = nanos
            ^ (u64::from(std::process::id()) << 32)
            ^ u64::from(drawn).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        x ^= x >> 30;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 27;
        x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        let seed = (x as u32) ^ ((x >> 32) as u32);
        if seed != 0 && Some(seed) != previous {
            return seed;
        }
    }
}

impl BrowserContext {
    pub fn new(id: String) -> Self {""",
    ),
    (
        "context init",
        """            obey_robots: false,
            stealth,
            allow_file_access: false,""",
        """            obey_robots: false,
            stealth,
            fingerprint_seed: pinned_fingerprint_seed()
                .unwrap_or_else(|| fresh_fingerprint_seed(None)),
            allow_file_access: false,""",
    ),
    (
        "context copy",
        """            obey_robots: self.obey_robots,
            stealth: self.stealth,
            allow_file_access: self.allow_file_access,""",
        """            obey_robots: self.obey_robots,
            stealth: self.stealth,
            fingerprint_seed: pinned_fingerprint_seed().unwrap_or_else(|| {
                if persistent {
                    self.fingerprint_seed
                } else {
                    fresh_fingerprint_seed(Some(self.fingerprint_seed))
                }
            }),
            allow_file_access: self.allow_file_access,""",
    ),
]

RUNTIME_PATCHES = [
    (
        "initial navigator field",
        """    pub stealth: bool,
    pub locale: Option<&'a str>,
    pub geolocation: Option<(f64, f64)>,
}""",
        """    pub stealth: bool,
    pub locale: Option<&'a str>,
    pub geolocation: Option<(f64, f64)>,
    pub fingerprint_seed: Option<u32>,
}""",
    ),
    (
        "initial navigator global",
        """            if let Some((lat, lon)) = nav.geolocation {
                for (name, number) in [("__obscura_geo_lat", lat), ("__obscura_geo_lon", lon)] {""",
        """            if let Some(seed) = nav.fingerprint_seed {
                let key = v8::String::new(scope, "__obscura_fingerprint_seed").unwrap();
                let value = v8::Number::new(scope, f64::from(seed));
                let _ = global.set(scope, key.into(), value.into());
            }
            if let Some((lat, lon)) = nav.geolocation {
                for (name, number) in [("__obscura_geo_lat", lat), ("__obscura_geo_lon", lon)] {""",
    ),
    (
        "initial navigator test",
        """                        locale: configured.then_some("fr-CA"),
                        geolocation: configured.then_some((-0.0, 4.25)),
                    };""",
        """                        locale: configured.then_some("fr-CA"),
                        geolocation: configured.then_some((-0.0, 4.25)),
                        fingerprint_seed: configured.then_some(7),
                    };""",
    ),
]

PAGE_PATCHES = [
    (
        "default navigator seed",
        """                platform: &self.context.platform,
                ua_platform: &self.context.ua_platform,
                ua_platform_version: &self.context.ua_platform_version,
                stealth: false,
                locale,
                geolocation,
            });""",
        """                platform: &self.context.platform,
                ua_platform: &self.context.ua_platform,
                ua_platform_version: &self.context.ua_platform_version,
                stealth: false,
                locale,
                geolocation,
                fingerprint_seed: Some(self.context.fingerprint_seed),
            });""",
    ),
    (
        "stealth navigator seed",
        """                platform: p.navigator_platform(),
                ua_platform: p.ua_platform(),
                ua_platform_version: p.ua_platform_version(),
                stealth: true,
                locale,
                geolocation,
            });""",
        """                platform: p.navigator_platform(),
                ua_platform: p.ua_platform(),
                ua_platform_version: p.ua_platform_version(),
                stealth: true,
                locale,
                geolocation,
                fingerprint_seed: Some(self.context.fingerprint_seed),
            });""",
    ),
]


JS_MARKERS = ("_obscuraIdentityFonts", "_obscuraIdentityLocale", "_obscuraWebGLVendor()")
OPS_MARKERS = ("One identity per browser process (session)",)
WEBGL_SANDBOX_MARKERS = ("OBSCURA_WEBGL_UNSANDBOXED",)

# `serve` otherwise forces `--no-optimize-for-size --min-semi-space-size=4`,
# which keeps V8's young generation large enough to push Obscura past the
# 200 MiB peak / 80 MiB steady RSS gates on the fingerprint baseline. Use the
# same memory-lean V8 profile browser_runtime.py already passes in production.
ANCHOR_CLI_V8_FLAGS = '        return effective_v8_flags(Some("--no-optimize-for-size --min-semi-space-size=4"));'
NEW_CLI_V8_FLAGS = '        return effective_v8_flags(Some("--max-old-space-size=1024 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size"));'
ANCHOR_CLI_V8_TEST = '            assert_eq!(fetch, format!("{DEFAULT_V8_FLAGS} --no-optimize-for-size --min-semi-space-size=4"));'
NEW_CLI_V8_TEST = '            assert_eq!(fetch, format!("{DEFAULT_V8_FLAGS} --max-old-space-size=1024 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size"));'
CLI_PATCHES = [
    ("serve v8 flags", ANCHOR_CLI_V8_FLAGS, NEW_CLI_V8_FLAGS),
    ("serve v8 flags test", ANCHOR_CLI_V8_TEST, NEW_CLI_V8_TEST),
]
CLI_MARKERS = ("--max-old-space-size=1024 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size",)



# --- storage subsystem: navigator.storage, ServiceWorker registrations, Cache
# Storage. Service Worker registrations and cache entries live in a private
# origin-keyed store on the browser context, so they survive same-context
# reloads without being visible through localStorage or indexedDB.
STORAGE_JS = r"""
/* ---- Obscura storage subsystem: StorageManager / CacheStorage / ServiceWorker ---- */
(function () {
  function _ops() { return typeof __obscuraCore !== 'undefined' && __obscuraCore ? __obscuraCore.ops : null; }
  function _mark(fn) { try { return typeof _markNative === 'function' ? _markNative(fn) : fn; } catch (e) { return fn; } }
  function _auxCall(cmd, key, value) {
    try {
      var raw = _ops().op_aux_storage(cmd, String(key == null ? '' : key), value == null ? '' : String(value));
      if (cmd === 'usage') return Number(raw) || 0;
      return JSON.parse(raw);
    } catch (e) { return cmd === 'list' ? [] : (cmd === 'usage' ? 0 : null); }
  }
  function _auxSet(key, value) { _auxCall('set', key, value); }
  function _auxGet(key) { return _auxCall('get', key, ''); }
  function _auxList(prefix) { var v = _auxCall('list', prefix, ''); return Array.isArray(v) ? v : []; }
  function _hasStorage() { try { return globalThis.location.origin !== 'null'; } catch (e) { return false; } }

  // ---------- StorageManager ----------
  function _storageUsageJson() {
    try { return JSON.parse(_ops().op_storage_usage()); } catch (e) { return {}; }
  }
  function _storageEstimate() {
    var u = _storageUsageJson();
    var cacheBytes = _auxCall('usage', 'cache\u001f', '');
    var swBytes = _auxCall('usage', 'sw\u001f', '');
    var indexed = u.indexedDB || 0;
    var local = u.localStorage || 0;
    var details = { caches: cacheBytes, indexedDB: indexed, serviceWorker: swBytes };
    var total = indexed + cacheBytes + swBytes + local;
    var quota = 6442450944;
    return { quota: quota, usage: total, usageDetails: details };
  }
  class StorageManager {
    estimate() { return Promise.resolve(_storageEstimate()); }
    persist() {
      if (!_hasStorage()) return Promise.resolve(false);
      _auxSet('meta\u001fpersisted', '1');
      return Promise.resolve(true);
    }
    persisted() {
      if (!_hasStorage()) return Promise.resolve(false);
      return Promise.resolve(_auxGet('meta\u001fpersisted') === '1');
    }
  }
  Object.defineProperty(StorageManager.prototype, Symbol.toStringTag, { value: 'StorageManager', configurable: true });
  _mark(StorageManager);
  _mark(StorageManager.prototype.estimate); _mark(StorageManager.prototype.persist); _mark(StorageManager.prototype.persisted);
  Object.defineProperty(globalThis, 'StorageManager', { value: StorageManager, writable: true, enumerable: false, configurable: true });
  var _storageManagerInstance = new StorageManager();

  // ---------- Cache Storage ----------
  var _cacheToken = {};
  var _cacheNameFor = new WeakMap();
  function _stripHash(url) { var i = url.indexOf('#'); return i >= 0 ? url.slice(0, i) : url; }
  function _resolveUrl(input) {
    var raw = input;
    if (input && typeof input === 'object') raw = input.url || input.href || String(input);
    if (raw == null) raw = globalThis.location.href;
    try { return _stripHash(new URL(String(raw), globalThis.location.href).href); }
    catch (e) { return _stripHash(String(raw)); }
  }
  function _cacheNameKey() { return 'meta\u001fcaches'; }
  function _cacheList() {
    var raw = _auxGet(_cacheNameKey());
    if (!raw) return [];
    try { var v = JSON.parse(raw); return Array.isArray(v) ? v : []; } catch (e) { return []; }
  }
  function _cacheSetNames(names) { _auxSet(_cacheNameKey(), JSON.stringify(names)); }
  function _cacheEntryPrefix(name) { return 'cache\u001f' + name + '\u001f'; }
  function _cacheEntries(name) {
    return _auxList(_cacheEntryPrefix(name)).map(function (pair) { return { key: pair[0], value: pair[1] }; });
  }
  function _encodeBytes(bytes) { return btoa(_bytesToBinaryString(bytes)); }
  function _decodeBytes(b64) { try { return _base64ToUint8Array(b64 || ''); } catch (e) { return new Uint8Array(0); } }
  function _responseFromStored(json) {
    var d = JSON.parse(json);
    var headers = new Headers();
    (d.headers || []).forEach(function (h) { try { headers.append(h[0], h[1]); } catch (e) {} });
    var r = new Response(_decodeBytes(d.body), { status: d.status || 200, statusText: d.statusText || '', headers: headers });
    try { Object.defineProperty(r, 'url', { value: d.url || '', configurable: true }); } catch (e) {}
    return r;
  }
  function _storeResponse(key, response) {
    return response.arrayBuffer().then(function (buf) {
      var headers = [];
      try { response.headers.forEach(function (v, k) { headers.push([k, v]); }); } catch (e) {}
      var record = { url: key, status: response.status || 200, statusText: response.statusText || '', headers: headers, body: _encodeBytes(new Uint8Array(buf)) };
      _auxSet(key, JSON.stringify(record));
    });
  }
  function _matchUrl(storedUrl, requestUrl, options) {
    if (options && options.ignoreSearch) return storedUrl.split('?')[0] === requestUrl.split('?')[0];
    return storedUrl === requestUrl;
  }
  function _requestObject(url) {
    try { return new Request(url, { method: 'GET' }); } catch (e) { return { url: url, method: 'GET' }; }
  }
  class Cache {
    constructor(token, name) {
      if (token !== _cacheToken) throw new TypeError('Illegal constructor');
      _cacheNameFor.set(this, name);
    }
    _name() { var n = _cacheNameFor.get(this); if (n === undefined) throw new TypeError('Illegal invocation'); return n; }
    match(request, options) {
      var self = this;
      return new Promise(function (resolve) {
        var name = self._name();
        var url = _resolveUrl(request);
        var method = (request && request.method) || 'GET';
        if (method !== 'GET' && !(options && options.ignoreMethod)) return resolve(undefined);
        var found;
        _cacheEntries(name).some(function (entry) {
          if (_matchUrl(entry.key, url, options)) { found = entry.value; return true; }
          return false;
        });
        resolve(found === undefined ? undefined : _responseFromStored(found));
      });
    }
    matchAll(request, options) {
      var self = this;
      return new Promise(function (resolve) {
        var name = self._name();
        var entries = _cacheEntries(name);
        if (request !== undefined && request !== null) {
          var url = _resolveUrl(request);
          var method = (request && request.method) || 'GET';
          if (method !== 'GET' && !(options && options.ignoreMethod)) return resolve([]);
          entries = entries.filter(function (entry) { return _matchUrl(entry.key, url, options); });
        }
        resolve(entries.map(function (entry) { return _responseFromStored(entry.value); }));
      });
    }
    add(request) {
      var self = this;
      return globalThis.fetch(request).then(function (response) {
        if (!response.ok) throw new TypeError('Request failed');
        return self.put(request, response);
      });
    }
    addAll(requests) {
      var self = this;
      var list = Array.prototype.slice.call(requests || []);
      return Promise.all(list.map(function (req) { return self.add(req); })).then(function () { return undefined; });
    }
    put(request, response) {
      var self = this;
      return new Promise(function (resolve, reject) {
        var name = self._name();
        var method = (request && request.method) || 'GET';
        if (method !== 'GET') return reject(new TypeError('Request method must be GET'));
        var key = _resolveUrl(request);
        _storeResponse(_cacheEntryPrefix(name) + key, response).then(resolve, reject);
      });
    }
    delete(request, options) {
      var self = this;
      return new Promise(function (resolve) {
        var name = self._name();
        var url = _resolveUrl(request);
        var removed = false;
        _cacheEntries(name).forEach(function (entry) {
          if (_matchUrl(entry.key, url, options)) { _auxCall('remove', _cacheEntryPrefix(name) + entry.key, ''); removed = true; }
        });
        resolve(removed);
      });
    }
    keys(request, options) {
      var self = this;
      return new Promise(function (resolve) {
        var name = self._name();
        var entries = _cacheEntries(name);
        if (request !== undefined && request !== null) {
          var url = _resolveUrl(request);
          entries = entries.filter(function (entry) { return _matchUrl(entry.key, url, options); });
        }
        resolve(entries.map(function (entry) { return _requestObject(entry.key); }));
      });
    }
    get [Symbol.toStringTag]() { return 'Cache'; }
  }
  ['match', 'matchAll', 'add', 'addAll', 'put', 'delete', 'keys'].forEach(function (m) { _mark(Cache.prototype[m]); });
  _mark(Cache);
  class CacheStorage {
    open(name) {
      var n = String(name);
      var names = _cacheList();
      if (names.indexOf(n) < 0) { names.push(n); _cacheSetNames(names); }
      return Promise.resolve(new Cache(_cacheToken, n));
    }
    has(name) { return Promise.resolve(_cacheList().indexOf(String(name)) >= 0); }
    delete(name) {
      var n = String(name);
      var names = _cacheList();
      if (names.indexOf(n) < 0) return Promise.resolve(false);
      _cacheEntries(n).forEach(function (entry) { _auxCall('remove', _cacheEntryPrefix(n) + entry.key, ''); });
      _cacheSetNames(names.filter(function (x) { return x !== n; }));
      return Promise.resolve(true);
    }
    keys() { return Promise.resolve(_cacheList().slice()); }
    match(request, options) {
      var self = this;
      var names = _cacheList();
      function next(i) {
        if (i >= names.length) return Promise.resolve(undefined);
        return self.open(names[i]).then(function (cache) { return cache.match(request, options); })
          .then(function (hit) { return hit !== undefined ? hit : next(i + 1); });
      }
      return next(0);
    }
    get [Symbol.toStringTag]() { return 'CacheStorage'; }
  }
  ['open', 'has', 'delete', 'keys', 'match'].forEach(function (m) { _mark(CacheStorage.prototype[m]); });
  _mark(CacheStorage);
  Object.defineProperty(globalThis, 'CacheStorage', { value: CacheStorage, writable: true, enumerable: false, configurable: true });
  Object.defineProperty(globalThis, 'caches', { value: new CacheStorage(), writable: false, enumerable: false, configurable: true });

  // ---------- Service Worker ----------
  var _swToken = {};
  var _swWorkerState = new WeakMap();
  var _swRegStateFor = new WeakMap();
  var _swContainerState = new WeakMap();
  var _SW_PREFIX = 'sw\u001f';
  var _swContainer = null;

  function _swWorker(scriptURL, state) {
    var worker = new ServiceWorker(_swToken, scriptURL);
    _swWorkerState.get(worker).state = state;
    return worker;
  }
  function _swSetState(worker, state) {
    var st = _swWorkerState.get(worker);
    if (!st || st.state === state) return;
    st.state = state;
    try { _eventTargetDispatch(worker, new Event('statechange'), false); } catch (e) {}
    if (typeof st.onstatechange === 'function') { try { st.onstatechange.call(worker, new Event('statechange')); } catch (e) {} }
  }
  class ServiceWorker {
    constructor(token, scriptURL) {
      if (token !== _swToken) throw new TypeError('Illegal constructor');
      _swWorkerState.set(this, { scriptURL: scriptURL, state: 'installing', onstatechange: null, onmessage: null, onmessageerror: null });
    }
    get scriptURL() { return _swWorkerState.get(this).scriptURL; }
    get state() { return _swWorkerState.get(this).state; }
    get onstatechange() { return _swWorkerState.get(this).onstatechange; }
    set onstatechange(v) { _swWorkerState.get(this).onstatechange = typeof v === 'function' ? v : null; }
    get onmessage() { return _swWorkerState.get(this).onmessage; }
    set onmessage(v) { _swWorkerState.get(this).onmessage = typeof v === 'function' ? v : null; }
    get onmessageerror() { return _swWorkerState.get(this).onmessageerror; }
    set onmessageerror(v) { _swWorkerState.get(this).onmessageerror = typeof v === 'function' ? v : null; }
    addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); }
    removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); }
    dispatchEvent(event) { return _eventTargetDispatch(this, event, true); }
    postMessage(message) {
      var data = message;
      try { if (globalThis.structuredClone) data = structuredClone(message); } catch (e) {}
      var container = _swContainer;
      if (container) setTimeout(function () {
        try { _eventTargetDispatch(container, new MessageEvent('message', { data: data, origin: globalThis.location.origin }), false); } catch (e) {}
        var st = _swContainerState.get(container);
        if (st && typeof st.onmessage === 'function') { try { st.onmessage.call(container, new MessageEvent('message', { data: data, origin: globalThis.location.origin })); } catch (e) {} }
      }, 0);
    }
    get [Symbol.toStringTag]() { return 'ServiceWorker'; }
  }
  _mark(ServiceWorker);
  Object.defineProperty(globalThis, 'ServiceWorker', { value: ServiceWorker, writable: true, enumerable: false, configurable: true });

  function _swRecords() {
    return _auxList(_SW_PREFIX).map(function (pair) {
      try { return JSON.parse(pair[1]); } catch (e) { return null; }
    }).filter(Boolean);
  }
  function _swPersistRecord(rec) { _auxSet(_SW_PREFIX + rec.scope, JSON.stringify(rec)); }
  function _swOriginOk() { try { return globalThis.location.origin !== 'null'; } catch (e) { return false; } }

  class ServiceWorkerRegistration {
    constructor(token) { if (token !== _swToken) throw new TypeError('Illegal constructor'); }
    get scope() { return _swRegStateFor.get(this).scope; }
    get updateViaCache() { return _swRegStateFor.get(this).updateViaCache; }
    get installing() { return _swRegStateFor.get(this).installing; }
    get waiting() { return _swRegStateFor.get(this).waiting; }
    get active() { return _swRegStateFor.get(this).active; }
    get navigationPreload() {
      var st = _swRegStateFor.get(this);
      if (!st.navigationPreload) {
        st.navigationPreload = {
          enable: function () { return Promise.resolve(); },
          disable: function () { return Promise.resolve(); },
          setHeaderValue: function () { return Promise.resolve(); },
          getState: function () { return Promise.resolve({ enabled: false, headerValue: 'true' }); },
        };
      }
      return st.navigationPreload;
    }
    update() { return Promise.resolve(this); }
    unregister() {
      var self = this;
      return new Promise(function (resolve) {
        var st = _swRegStateFor.get(self);
        _auxCall('remove', _SW_PREFIX + st.scope, '');
        if (st.active) _swSetState(st.active, 'redundant');
        st.active = null; st.installing = null; st.waiting = null;
        var container = _swContainer;
        if (container) {
          var cst = _swContainerState.get(container);
          cst.registrations.delete(st.scope);
          if (cst.controller && st.active === cst.controller) cst.controller = null;
        }
        resolve(true);
      });
    }
    showNotification(title, options) {
      return Promise.reject(new TypeError('Notification permission has not been granted.'));
    }
    getNotifications() { return Promise.resolve([]); }
    get [Symbol.toStringTag]() { return 'ServiceWorkerRegistration'; }
  }
  _mark(ServiceWorkerRegistration);
  Object.defineProperty(globalThis, 'ServiceWorkerRegistration', { value: ServiceWorkerRegistration, writable: true, enumerable: false, configurable: true });

  function _swRunScript(text, reg, worker) {
    var listeners = {};
    var state = _swRegStateFor.get(reg);
    var claimed = false;
    function addListener(type, fn) {
      if (typeof fn === 'function' || (fn && typeof fn.handleEvent === 'function')) (listeners[type] = listeners[type] || []).push(fn);
    }
    var clients = {
      claim: function () { claimed = true; return Promise.resolve(); },
      matchAll: function () { return Promise.resolve([]); },
      get: function () { return Promise.resolve(null); },
    };
    var loc = { href: worker.scriptURL, origin: globalThis.location.origin, pathname: '', search: '', hash: '' };
    try { var u = new URL(worker.scriptURL); loc = { href: u.href, origin: u.origin, pathname: u.pathname, search: u.search, hash: u.hash }; } catch (e) {}
    var sandbox = {
      addEventListener: addListener,
      removeEventListener: function () {},
      skipWaiting: function () { return Promise.resolve(); },
      clients: clients,
      registration: reg,
      caches: globalThis.caches,
      fetch: globalThis.fetch,
      console: globalThis.console,
      location: loc,
      importScripts: function () {},
      setTimeout: setTimeout,
      clearTimeout: clearTimeout,
      navigator: globalThis.navigator,
      origin: globalThis.location.origin,
    };
    sandbox.self = sandbox;
    try {
      var fn = new Function('self', 'addEventListener', 'removeEventListener', 'skipWaiting', 'clients', 'registration', 'caches', 'fetch', 'console', 'location', 'importScripts', 'setTimeout', 'clearTimeout', text);
      fn.call(sandbox, sandbox, addListener, sandbox.removeEventListener, sandbox.skipWaiting, clients, reg, globalThis.caches, globalThis.fetch, globalThis.console, loc, sandbox.importScripts, setTimeout, clearTimeout);
    } catch (e) {}
    function dispatchLifecycle(type) {
      var fns = (listeners[type] || []).slice();
      var pending = [];
      var event = { type: type, waitUntil: function (p) { try { pending.push(Promise.resolve(p)); } catch (e) {} } };
      fns.forEach(function (fn) {
        try {
          var r = fn.call(sandbox, event);
          if (r && typeof r.then === 'function') pending.push(r);
        } catch (e) {}
      });
      return Promise.all(pending.map(function (p) { return p.then(function () {}, function () {}); }));
    }
    return dispatchLifecycle('install').then(function () {
      state.installing = null;
      state.waiting = worker;
      _swSetState(worker, 'installed');
      state.waiting = null;
      state.active = worker;
      _swSetState(worker, 'activating');
      return dispatchLifecycle('activate');
    }).then(function () {
      _swSetState(worker, 'activated');
      _swPersistRecord({ scriptURL: worker.scriptURL, scope: state.scope, state: 'active', updateViaCache: state.updateViaCache, updatedAt: Date.now() });
      var container = _swContainer;
      if (container) {
        var cst = _swContainerState.get(container);
        var current = '';
        try { current = globalThis.location.href; } catch (e) {}
        if (claimed && current.indexOf(state.scope) === 0 && cst.controller !== worker) {
          cst.controller = worker;
          try { _eventTargetDispatch(container, new Event('controllerchange'), false); } catch (e) {}
        }
        if (cst.readyResolve) { var resolve = cst.readyResolve; cst.readyResolve = null; resolve(reg); }
      }
    }, function () { _swSetState(worker, 'redundant'); });
  }

  class ServiceWorkerContainer {
    constructor(token) {
      if (token !== _swToken) throw new TypeError('Illegal constructor');
      var self = this;
      var st = { controller: null, registrations: new Map(), readyPromise: null, readyResolve: null, oncontrollerchange: null, onmessage: null, onmessageerror: null };
      _swContainerState.set(this, st);
      var href = '';
      try { href = globalThis.location.href; } catch (e) {}
      var best = null;
      _swRecords().forEach(function (rec) {
        if (rec.state !== 'active') return;
        if (href.indexOf(rec.scope) === 0 && (!best || rec.scope.length > best.scope.length)) best = rec;
      });
      if (best) {
        var reg = self._registrationFor(best);
        st.controller = _swRegStateFor.get(reg).active;
      }
    }
    get scriptURL() { var s = ''; try { s = globalThis.location.href; } catch (e) {} return s; }
    get controller() { return _swContainerState.get(this).controller; }
    get ready() {
      var st = _swContainerState.get(this);
      if (st.readyPromise) return st.readyPromise;
      st.readyPromise = new Promise(function (resolve) { st.readyResolve = resolve; });
      var active = this._activeRegistration();
      if (active) { st.readyResolve = null; st.readyPromise = Promise.resolve(active); return st.readyPromise; }
      return st.readyPromise;
    }
    get oncontrollerchange() { return _swContainerState.get(this).oncontrollerchange; }
    set oncontrollerchange(v) { _swContainerState.get(this).oncontrollerchange = typeof v === 'function' ? v : null; }
    get onmessage() { return _swContainerState.get(this).onmessage; }
    set onmessage(v) { _swContainerState.get(this).onmessage = typeof v === 'function' ? v : null; }
    get onmessageerror() { return _swContainerState.get(this).onmessageerror; }
    set onmessageerror(v) { _swContainerState.get(this).onmessageerror = typeof v === 'function' ? v : null; }
    addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); }
    removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); }
    dispatchEvent(event) { return _eventTargetDispatch(this, event, true); }
    startMessages() {}
    _registrationFor(rec) {
      var st = _swContainerState.get(this);
      var reg = st.registrations.get(rec.scope);
      if (!reg) {
        reg = new ServiceWorkerRegistration(_swToken);
        _swRegStateFor.set(reg, { scope: rec.scope, scriptURL: rec.scriptURL, installing: null, waiting: null, active: null, updateViaCache: rec.updateViaCache || 'imports', navigationPreload: null });
        st.registrations.set(rec.scope, reg);
      }
      var state = _swRegStateFor.get(reg);
      if (rec.state === 'active' && !state.active) {
        state.active = _swWorker(rec.scriptURL, 'activated');
        state.installing = null; state.waiting = null;
      }
      return reg;
    }
    _activeRegistration() {
      var href = '';
      try { href = globalThis.location.href; } catch (e) {}
      var best = null;
      var self = this;
      _swRecords().forEach(function (rec) {
        if (rec.state !== 'active') return;
        if (href.indexOf(rec.scope) === 0 && (!best || rec.scope.length > best.scope.length)) best = rec;
      });
      if (!best) return null;
      var reg = self._registrationFor(best);
      return _swRegStateFor.get(reg).active ? reg : null;
    }
    register(scriptURL, options) {
      var self = this;
      return new Promise(function (resolve, reject) {
        var loc;
        try { loc = new URL(String(scriptURL), globalThis.location.href); }
        catch (e) { reject(new TypeError('Failed to register a ServiceWorker: The script URL is invalid')); return; }
        if (!_swOriginOk()) { reject(new DOMException('The operation is insecure.', 'SecurityError')); return; }
        var origin = globalThis.location.origin;
        if (loc.origin !== origin) { reject(new DOMException('The operation is insecure.', 'SecurityError')); return; }
        if (loc.protocol !== 'http:' && loc.protocol !== 'https:') { reject(new TypeError('Failed to register a ServiceWorker: The URL protocol of the script is not supported.')); return; }
        var scopeUrl;
        try { scopeUrl = options && options.scope !== undefined ? new URL(String(options.scope), globalThis.location.href) : new URL('./', loc); }
        catch (e) { reject(new TypeError('Failed to register a ServiceWorker: The scope URL is invalid')); return; }
        if (scopeUrl.origin !== origin) { reject(new DOMException('The operation is insecure.', 'SecurityError')); return; }
        if (loc.href.indexOf(scopeUrl.href) !== 0) { reject(new DOMException('The operation is insecure.', 'SecurityError')); return; }
        var scope = scopeUrl.href;
        var st = _swContainerState.get(self);
        var rec = { scriptURL: loc.href, scope: scope, state: 'installing', updateViaCache: (options && options.updateViaCache) || 'imports', updatedAt: Date.now() };
        var reg = self._registrationFor(rec);
        var rstate = _swRegStateFor.get(reg);
        rstate.installing = _swWorker(loc.href, 'installing');
        st.registrations.set(scope, reg);
        try { _eventTargetDispatch(self, new Event('updatefound'), false); } catch (e) {}
        globalThis.fetch(loc.href, { credentials: 'same-origin' }).then(function (response) {
          var ct = '';
          try { ct = response.headers && response.headers.get ? (response.headers.get('content-type') || '') : ''; } catch (e) {}
          if (ct && !/^(?:text|application)\/(?:x-)?(?:javascript|ecmascript)/i.test(ct)) {
            throw new TypeError('Failed to register a ServiceWorker: The script has an unsupported MIME type (' + ct + ').');
          }
          if (!response.ok && response.status !== 0) {
            throw new TypeError('Failed to register a ServiceWorker: A bad HTTP response code (' + response.status + ') was received when fetching the script.');
          }
          return response.text();
        }).then(function (text) {
          resolve(reg);
          _swRunScript(text, reg, rstate.installing);
        }, function (error) {
          var failed = rstate.installing;
          rstate.installing = null;
          if (failed) _swSetState(failed, 'redundant');
          reject(error instanceof Error ? error : new TypeError('Failed to register a ServiceWorker'));
        });
      });
    }
    getRegistration(clientURL) {
      var self = this;
      var url;
      try { url = new URL(String(clientURL === undefined ? globalThis.location.href : clientURL), globalThis.location.href).href; } catch (e) { url = ''; }
      var best = null;
      _swRecords().forEach(function (rec) { if (url.indexOf(rec.scope) === 0 && (!best || rec.scope.length > best.scope.length)) best = rec; });
      if (!best) return Promise.resolve(undefined);
      return Promise.resolve(self._registrationFor(best));
    }
    getRegistrations() {
      var self = this;
      return Promise.resolve(_swRecords().map(function (rec) { return self._registrationFor(rec); }));
    }
    get [Symbol.toStringTag]() { return 'ServiceWorkerContainer'; }
  }
  _mark(ServiceWorkerContainer);
  ['register', 'getRegistration', 'getRegistrations', 'addEventListener', 'removeEventListener', 'dispatchEvent', 'startMessages'].forEach(function (m) { _mark(ServiceWorkerContainer.prototype[m]); });
  Object.defineProperty(globalThis, 'ServiceWorkerContainer', { value: ServiceWorkerContainer, writable: true, enumerable: false, configurable: true });

  // Install navigator.storage / navigator.serviceWorker as prototype getters,
  // matching Chrome where neither is an own property of the navigator object.
  try { delete globalThis.navigator.storage; } catch (e) {}
  try { delete globalThis.navigator.serviceWorker; } catch (e) {}
  var _storageGetter = _mark(function () { return _storageManagerInstance; });
  var _swGetter = _mark(function () {
    if (!_swContainer) _swContainer = new ServiceWorkerContainer(_swToken);
    return _swContainer;
  });
  try {
    Object.defineProperty(globalThis.Navigator.prototype, 'storage', { get: _storageGetter, enumerable: true, configurable: true });
    Object.defineProperty(globalThis.Navigator.prototype, 'serviceWorker', { get: _swGetter, enumerable: true, configurable: true });
  } catch (e) {}
})();

"""

ANCHOR_SW_STUB = """  serviceWorker: { ready: new Promise(() => {}), register(){return Promise.resolve();}, getRegistrations(){return Promise.resolve([]);}, controller: null, oncontrollerchange: null, onmessage: null, addEventListener(){}, removeEventListener(){}, dispatchEvent(event){_demoteAuthorEvent(event);return true;} },
"""
ANCHOR_STORAGE_STUB = """  storage: {
    estimate() { return Promise.resolve({ quota: 5000000000, usage: Math.floor(_fpRand(640) * 100000000) }); },
    persist() { return Promise.resolve(false); },
    persisted() { return Promise.resolve(false); },
  },
"""
ANCHOR_INDEXED_DB_MARKER = "/* INDEXED_DB */\n"

STORAGE_JS_PATCHES = [
    ("serviceWorker stub", ANCHOR_SW_STUB, ""),
    ("storage stub", ANCHOR_STORAGE_STUB, ""),
    ("storage module", ANCHOR_INDEXED_DB_MARKER, STORAGE_JS + "\n" + ANCHOR_INDEXED_DB_MARKER),
]
STORAGE_JS_MARKERS = ("Obscura storage subsystem",)


AUX_OPS_ANCHOR_TYPES = """#[derive(Default)]
pub struct OriginStorage {"""
AUX_OPS_NEW_TYPES = """/// Origin-keyed auxiliary store shared by every page of a context: Service
/// Worker registrations, Cache Storage entries and storage metadata. Kept out
/// of the page-visible storage APIs so it cannot be enumerated.
#[derive(Default)]
pub struct AuxStorage {
    inner: std::sync::Mutex<HashMap<String, String>>,
}

impl AuxStorage {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        self.inner.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn usage(&self, prefix: &str) -> usize {
        let map = self.lock();
        map.iter()
            .filter(|(key, _)| key.starts_with(prefix))
            .map(|(key, value)| key.len() + value.len())
            .sum()
    }
}

#[derive(Default)]
pub struct OriginStorage {"""

AUX_OPS_ANCHOR_STATE_FIELD = """    pub indexed_db: Arc<crate::indexed_db::IndexedDbStorage>,
    pub(crate) indexed_db_owner: Option<crate::indexed_db::IndexedDbOwner>,"""
AUX_OPS_NEW_STATE_FIELD = """    pub indexed_db: Arc<crate::indexed_db::IndexedDbStorage>,
    /// Context-scoped private store backing Cache Storage and the Service
    /// Worker registration table, keyed by origin.
    pub aux_storage: Arc<AuxStorage>,
    pub(crate) indexed_db_owner: Option<crate::indexed_db::IndexedDbOwner>,"""

AUX_OPS_ANCHOR_INHERIT = """        self.indexed_db = parent.indexed_db.clone();"""
AUX_OPS_NEW_INHERIT = """        self.indexed_db = parent.indexed_db.clone();
        self.aux_storage = parent.aux_storage.clone();"""

AUX_OPS_ANCHOR_NEW = """            indexed_db: Arc::new(crate::indexed_db::IndexedDbStorage::default()),
            indexed_db_owner: None,"""
AUX_OPS_NEW_NEW = """            indexed_db: Arc::new(crate::indexed_db::IndexedDbStorage::default()),
            aux_storage: Arc::new(AuxStorage::default()),
            indexed_db_owner: None,"""

AUX_OPS_ANCHOR_LOCAL = """/// `localStorage` backend. Returns JSON: an array of `[key, value]` pairs for
/// "snapshot", a string or null for "get", and a boolean for the mutations so
/// the shim can raise `QuotaExceededError` exactly where a browser would.
#[op2]
#[string]
fn op_local_storage("""
AUX_OPS_NEW_LOCAL = """/// Origin-keyed private store for Service Worker registrations and Cache
/// Storage entries. Shared by every page of the context and invisible to the
/// page-visible storage APIs.
#[op2]
#[string]
fn op_aux_storage(
    scope: &mut v8::PinScope,
    state: &OpState,
    #[string] command: &str,
    #[string] key: &str,
    #[string] value: &str,
) -> String {
    let gs = realm_state(scope, state);
    let (store, origin) = {
        let gs = gs.borrow();
        (gs.aux_storage.clone(), storage_origin(&gs).to_string())
    };
    if origin == "null" {
        return if command == "list" || command == "usage" { "0".into() } else { "null".into() };
    }
    let prefix = format!("{origin}\\u{1f}");
    let full = format!("{prefix}{key}");
    match command {
        "get" => serde_json::to_string(&store.lock().get(&full).cloned())
            .unwrap_or_else(|_| "null".into()),
        "set" => {
            let mut map = store.lock();
            if value.is_empty() {
                map.remove(&full);
            } else {
                map.insert(full, value.to_string());
            }
            "true".into()
        }
        "remove" => {
            store.lock().remove(&full);
            "true".into()
        }
        "list" => {
            let map = store.lock();
            let mut out: Vec<serde_json::Value> = map
                .iter()
                .filter_map(|(entry, value)| {
                    entry
                        .strip_prefix(&prefix)
                        .filter(|rest| rest.starts_with(key))
                        .map(|rest| serde_json::json!([rest, value]))
                })
                .collect();
            out.sort_by(|a, b| a[0].as_str().cmp(&b[0].as_str()));
            serde_json::to_string(&out).unwrap_or_else(|_| "[]".into())
        }
        "usage" => {
            let map = store.lock();
            map.iter()
                .filter(|(entry, _)| {
                    entry
                        .strip_prefix(&prefix)
                        .is_some_and(|rest| rest.starts_with(key))
                })
                .map(|(entry, value)| entry.len() + value.len())
                .sum::<usize>()
                .to_string()
        }
        _ => "null".into(),
    }
}

/// Per-origin storage usage for navigator.storage.estimate(), in bytes.
#[op2]
#[string]
fn op_storage_usage(scope: &mut v8::PinScope, state: &OpState) -> String {
    let gs = realm_state(scope, state);
    let gs = gs.borrow();
    let origin = storage_origin(&gs).to_string();
    if origin == "null" {
        return "{}".into();
    }
    let indexed_db = gs.indexed_db.origin_bytes(&origin);
    let local_storage = gs.local_storage.as_ref().map_or(0, |store| {
        store
            .snapshot(&origin)
            .iter()
            .map(|(key, value)| key.len() + value.len())
            .sum::<usize>()
    });
    serde_json::json!({
        "indexedDB": indexed_db,
        "localStorage": local_storage,
        "aux": gs.aux_storage.usage(&format!("{origin}\\u{1f}")),
    })
    .to_string()
}

/// `localStorage` backend. Returns JSON: an array of `[key, value]` pairs for
/// "snapshot", a string or null for "get", and a boolean for the mutations so
/// the shim can raise `QuotaExceededError` exactly where a browser would.
#[op2]
#[string]
fn op_local_storage("""

AUX_OPS_ANCHOR_REGISTER = """        op_indexed_db(),
        op_javascript_task_generation(),"""
AUX_OPS_NEW_REGISTER = """        op_indexed_db(),
        op_aux_storage(),
        op_storage_usage(),
        op_javascript_task_generation(),"""

AUX_OPS_PATCHES = [
    ("aux types", AUX_OPS_ANCHOR_TYPES, AUX_OPS_NEW_TYPES),
    ("state field", AUX_OPS_ANCHOR_STATE_FIELD, AUX_OPS_NEW_STATE_FIELD),
    ("inherit", AUX_OPS_ANCHOR_INHERIT, AUX_OPS_NEW_INHERIT),
    ("new", AUX_OPS_ANCHOR_NEW, AUX_OPS_NEW_NEW),
    ("ops", AUX_OPS_ANCHOR_LOCAL, AUX_OPS_NEW_LOCAL),
    ("register", AUX_OPS_ANCHOR_REGISTER, AUX_OPS_NEW_REGISTER),
]
AUX_OPS_MARKERS = ("op_aux_storage",)

AUX_RUNTIME_ANCHOR = """    pub fn set_indexed_db(&self, storage: std::sync::Arc<crate::indexed_db::IndexedDbStorage>) {
        let mut state = self.state.borrow_mut();
        state.indexed_db_owner = None;
        state.indexed_db = storage;
    }
"""
AUX_RUNTIME_NEW = """    pub fn set_indexed_db(&self, storage: std::sync::Arc<crate::indexed_db::IndexedDbStorage>) {
        let mut state = self.state.borrow_mut();
        state.indexed_db_owner = None;
        state.indexed_db = storage;
    }

    pub fn set_aux_storage(&self, storage: std::sync::Arc<crate::ops::AuxStorage>) {
        let mut state = self.state.borrow_mut();
        state.aux_storage = storage;
    }
"""
AUX_RUNTIME_PATCHES = [("aux setter", AUX_RUNTIME_ANCHOR, AUX_RUNTIME_NEW)]
AUX_RUNTIME_MARKERS = ("set_aux_storage",)

AUX_CONTEXT_ANCHOR_FIELD = """    pub indexed_db: Arc<obscura_js::indexed_db::IndexedDbStorage>,"""
AUX_CONTEXT_NEW_FIELD = """    pub indexed_db: Arc<obscura_js::indexed_db::IndexedDbStorage>,
    pub aux_storage: Arc<obscura_js::ops::AuxStorage>,"""
AUX_CONTEXT_ANCHOR_INIT = """            indexed_db: Arc::new(obscura_js::indexed_db::IndexedDbStorage::default()),
            http_client,"""
AUX_CONTEXT_NEW_INIT = """            indexed_db: Arc::new(obscura_js::indexed_db::IndexedDbStorage::default()),
            aux_storage: Arc::new(obscura_js::ops::AuxStorage::default()),
            http_client,"""
AUX_CONTEXT_ANCHOR_COPY = """        copy.indexed_db = Arc::new(obscura_js::indexed_db::IndexedDbStorage::default());"""
AUX_CONTEXT_NEW_COPY = """        copy.indexed_db = Arc::new(obscura_js::indexed_db::IndexedDbStorage::default());
        copy.aux_storage = Arc::new(obscura_js::ops::AuxStorage::default());"""
AUX_CONTEXT_ANCHOR_PERSIST = """            indexed_db: if persistent { self.indexed_db.clone() }
                else { Arc::new(obscura_js::indexed_db::IndexedDbStorage::default()) },"""
AUX_CONTEXT_NEW_PERSIST = """            indexed_db: if persistent { self.indexed_db.clone() }
                else { Arc::new(obscura_js::indexed_db::IndexedDbStorage::default()) },
            aux_storage: if persistent { self.aux_storage.clone() }
                else { Arc::new(obscura_js::ops::AuxStorage::default()) },"""
AUX_CONTEXT_PATCHES = [
    ("field", AUX_CONTEXT_ANCHOR_FIELD, AUX_CONTEXT_NEW_FIELD),
    ("init", AUX_CONTEXT_ANCHOR_INIT, AUX_CONTEXT_NEW_INIT),
    ("copy", AUX_CONTEXT_ANCHOR_COPY, AUX_CONTEXT_NEW_COPY),
    ("persist", AUX_CONTEXT_ANCHOR_PERSIST, AUX_CONTEXT_NEW_PERSIST),
]
AUX_CONTEXT_MARKERS = ("aux_storage",)

AUX_PAGE_ANCHOR = """        rt.set_indexed_db(self.context.indexed_db.clone());"""
AUX_PAGE_NEW = """        rt.set_indexed_db(self.context.indexed_db.clone());
        rt.set_aux_storage(self.context.aux_storage.clone());"""
AUX_PAGE_PATCHES = [("aux storage", AUX_PAGE_ANCHOR, AUX_PAGE_NEW)]
AUX_PAGE_MARKERS = ("set_aux_storage",)

IDB_USAGE_ANCHOR = """impl IndexedDbStorage {
    pub fn has_pending_notifications(&self) -> bool {"""
IDB_USAGE_NEW = """impl IndexedDbStorage {
    /// Bytes currently stored for one origin (schemas plus records).
    pub fn origin_bytes(&self, origin: &str) -> usize {
        let inner = self.inner.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        inner
            .databases
            .iter()
            .filter(|((owner, _), _)| owner == origin)
            .map(|(_, db)| {
                let schema: usize = db.schema.iter().map(|value| value.to_string().len()).sum();
                let records: usize = db
                    .records
                    .values()
                    .flat_map(|store| store.iter())
                    .map(|(key, value)| key.len() + value.len())
                    .sum();
                schema + records
            })
            .sum()
    }

    pub fn has_pending_notifications(&self) -> bool {"""
IDB_USAGE_PATCHES = [("usage", IDB_USAGE_ANCHOR, IDB_USAGE_NEW)]
IDB_USAGE_MARKERS = ("origin_bytes",)

SOURCE_PATCHES = [
    ("crates/obscura-js/js/bootstrap.js", JS_MARKERS, PATCHES),
    ("crates/obscura-js/js/bootstrap.js", ("globalThis.__obscura_fingerprint_seed",), SEED_PATCHES),
    ("crates/obscura-js/js/webgl.js", JS_MARKERS, WEBGL_PATCHES),
    ("crates/obscura-js/src/ops.rs", OPS_MARKERS, OPS_PATCHES),
    ("crates/obscura-webgl/src/process.rs", WEBGL_SANDBOX_MARKERS, WEBGL_SANDBOX_PATCHES),
    ("crates/obscura-browser/src/context.rs", ("fresh_fingerprint_seed",), CONTEXT_PATCHES),
    ("crates/obscura-browser/src/page.rs", ("fingerprint_seed: Some(self.context.fingerprint_seed)",), PAGE_PATCHES),
    ("crates/obscura-js/src/runtime.rs", ("__obscura_fingerprint_seed",), RUNTIME_PATCHES),
    ("crates/obscura-cli/src/main.rs", CLI_MARKERS, CLI_PATCHES),
    ("crates/obscura-js/js/bootstrap.js", STORAGE_JS_MARKERS, STORAGE_JS_PATCHES),
    ("crates/obscura-js/src/ops.rs", AUX_OPS_MARKERS, AUX_OPS_PATCHES),
    ("crates/obscura-js/src/runtime.rs", AUX_RUNTIME_MARKERS, AUX_RUNTIME_PATCHES),
    ("crates/obscura-browser/src/context.rs", AUX_CONTEXT_MARKERS, AUX_CONTEXT_PATCHES),
    ("crates/obscura-browser/src/page.rs", AUX_PAGE_MARKERS, AUX_PAGE_PATCHES),
    ("crates/obscura-js/src/indexed_db.rs", IDB_USAGE_MARKERS, IDB_USAGE_PATCHES),
]


def apply(path, patches, markers):
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if any(marker in src for marker in markers):
        print(f"already patched: {path}")
        return 0
    for name, anchor, repl in patches:
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor {name} in {path}: found {count} times")
            return 1
        src = src.replace(anchor, repl)
        print(f"patched {name} in {path}")
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(src)
    return 0


def legacy_main(argv):
    # python3 kernel_patch.py <bootstrap.js> [<webgl.js> [<ops.rs> [<process.rs>]]]
    steps = [PATCHES, WEBGL_PATCHES, OPS_PATCHES, WEBGL_SANDBOX_PATCHES]
    markers = [JS_MARKERS, JS_MARKERS, OPS_MARKERS, WEBGL_SANDBOX_MARKERS]
    for index, (patches, marker) in enumerate(zip(steps, markers), start=1):
        if len(argv) > index:
            rc = apply(argv[index], patches, marker)
            if rc:
                return rc
    return 0


def main():
    if len(sys.argv) > 1 and Path(sys.argv[1]).is_dir():
        root = Path(sys.argv[1]).resolve()
        for relative, markers, patches in SOURCE_PATCHES:
            rc = apply(str(root / relative), patches, markers)
            if rc:
                return rc
    elif len(sys.argv) > 1:
        rc = legacy_main(sys.argv)
        if rc:
            return rc
    else:
        print(__doc__.strip())
        return 2
    print("done")
    return 0


if __name__ == "__main__":
    sys.exit(main())
