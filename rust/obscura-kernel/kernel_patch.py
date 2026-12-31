#!/usr/bin/env python3
"""Patch Obscura's V8 bootstrap, WebGL layer, ops and browser context so the
stealth build answers canvas / speech / font probes and gives every browser
context its own stable fingerprint seed instead of rolling a new identity on
every navigation or sharing one across contexts in the same process.

Usage:
  python3 kernel_patch.py <obscura-source-root>
  python3 kernel_patch.py <bootstrap.js> [<webgl.js> [<ops.rs>]]   # legacy
"""
import json
import sys
from pathlib import Path

# Locale / timezone / navigator.languages profiles. The context fingerprint seed
# picks one entry; the same entry drives Intl/Date (bootstrap), navigator.language
# and the Accept-Language request header (obscura-browser/net).
LOCALE_PROFILES = [
    ("en-US", "America/New_York", ("en-US", "en")),
    ("en-US", "America/Chicago", ("en-US", "en")),
    ("en-US", "America/Los_Angeles", ("en-US", "en")),
    ("en-US", "America/Denver", ("en-US", "en")),
    ("en-GB", "Europe/London", ("en-GB", "en")),
    ("en-CA", "America/Toronto", ("en-CA", "en", "fr-CA")),
    ("en-AU", "Australia/Sydney", ("en-AU", "en")),
    ("en-IN", "Asia/Kolkata", ("en-IN", "en")),
    ("de-DE", "Europe/Berlin", ("de-DE", "de", "en")),
    ("fr-FR", "Europe/Paris", ("fr-FR", "fr", "en")),
    ("es-ES", "Europe/Madrid", ("es-ES", "es")),
    ("pt-BR", "America/Sao_Paulo", ("pt-BR", "pt")),
    ("ja-JP", "Asia/Tokyo", ("ja-JP", "ja")),
    ("zh-CN", "Asia/Shanghai", ("zh-CN", "zh")),
    ("ru-RU", "Europe/Moscow", ("ru-RU", "ru")),
]


def _js_locale_profiles():
    rows = []
    for locale, timezone, langs in LOCALE_PROFILES:
        rows.append("[%s,%s,[%s]]" % (
            json.dumps(locale), json.dumps(timezone),
            ",".join(json.dumps(lang) for lang in langs)))
    return "[" + ",".join(rows) + "]"


def _rust_locale_profiles():
    rows = []
    for locale, timezone, langs in LOCALE_PROFILES:
        joined = ", ".join('"%s"' % lang for lang in langs)
        rows.append('    ("%s", "%s", &[%s]),' % (locale, timezone, joined))
    return "\n".join(rows)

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

var _obscuraLocaleProfiles = __JS_LOCALE_PROFILES__;
function _obscuraIdentityLocale() {
  var injectedTz = typeof globalThis.__obscura_identity_timezone === 'string' ? globalThis.__obscura_identity_timezone : '';
  if (injectedTz) {
    var injectedLocale = typeof globalThis.__obscura_language === 'string' && globalThis.__obscura_language
      ? globalThis.__obscura_language : 'en-US';
    var key = injectedLocale + '|' + injectedTz;
    if (_obscuraLocaleCache !== null && _obscuraLocaleKey === key) return _obscuraLocaleCache;
    _obscuraLocaleCache = { locale: injectedLocale, timezone: injectedTz };
    _obscuraLocaleKey = key;
    return _obscuraLocaleCache;
  }
  if (_obscuraLocaleCache !== null && _obscuraLocaleSeed === _fpSeed) return _obscuraLocaleCache;
  var p = _obscuraLocaleProfiles[Math.floor(_fpRand(8100) * _obscuraLocaleProfiles.length)];
  _obscuraLocaleCache = { locale: p[0], timezone: p[1] };
  _obscuraLocaleSeed = _fpSeed;
  return _obscuraLocaleCache;
}
function _obscuraIdentityLanguages() {
  var loc = _obscuraIdentityLocale().locale;
  for (var i = 0; i < _obscuraLocaleProfiles.length; i++) {
    if (_obscuraLocaleProfiles[i][0] === loc) return _obscuraLocaleProfiles[i][2].slice();
  }
  var primary = loc.split('-')[0];
  return primary && primary !== loc ? [loc, primary] : [loc];
}
var _obscuraLocaleCache = null;
var _obscuraLocaleSeed = -1;
var _obscuraLocaleKey = null;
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
  try { if (!globalThis.__obscura_language) globalThis.__obscura_language = _obscuraIdentityLocale().locale; } catch (e) {}
  if (globalThis.__obscura_tz_installed) return;
  try { globalThis.__obscura_tz_installed = true; } catch (e) {}
  try {
    if (globalThis.navigator) {
      Object.defineProperty(globalThis.navigator, 'language', {
        get: _markNative(function () { return _obscuraIdentityLocale().locale; }), configurable: true, enumerable: true
      });
      Object.defineProperty(globalThis.navigator, 'languages', {
        get: _markNative(function () { return Object.freeze(_obscuraIdentityLanguages()); }), configurable: true, enumerable: true
      });
    }
  } catch (e) {}
  try {
    var OrigDTF = Intl.DateTimeFormat;
    _obscuraOrigDTF = OrigDTF;
    var normalize = function (args) {
      var loc = args[0] === undefined ? _obscuraIdentityLocale().locale : args[0];
      var opts = args[1];
      if (opts && typeof opts === 'object' && opts.timeZone) return [loc, opts];
      var o = {};
      if (opts && typeof opts === 'object') for (var k in opts) o[k] = opts[k];
      o.timeZone = _obscuraIdentityLocale().timezone;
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
          if (m) return m.weekday + ' ' + m.month + ' ' + m.day + ' ' + m.year + ' ' + m.hour + ':' + m.minute + ':' + m.second + ' ' + _obscuraGmtSuffix(this) + ' (' + (m.timeZoneName || _obscuraIdentityLocale().timezone) + ')';
        } catch (e) {}
        return origDateToString.call(this);
      }), configurable: true, writable: true
    });
    var origTimeString = Date.prototype.toTimeString;
    Object.defineProperty(Date.prototype, 'toTimeString', {
      value: _markNative(function toTimeString() {
        try {
          var m = _obscuraLocalMap(this);
          if (m) return m.hour + ':' + m.minute + ':' + m.second + ' ' + _obscuraGmtSuffix(this) + ' (' + (m.timeZoneName || _obscuraIdentityLocale().timezone) + ')';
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
              if (!o.timeZone) o.timeZone = _obscuraIdentityLocale().timezone;
              return new Intl.DateTimeFormat(locales === undefined ? _obscuraIdentityLocale().locale : locales, o).format(this);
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

HELPERS = HELPERS.replace("__JS_LOCALE_PROFILES__", _js_locale_profiles())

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
        """/// Locale / timezone / languages table shared with the V8 bootstrap identity.
const IDENTITY_LOCALES: &[(&str, &str, &[&str])] = &[
__RUST_LOCALE_PROFILES__
];

/// Seeded identity profile: the same selection as the bootstrap's `_fpRand(8100)`.
pub fn identity_profile(seed: u32) -> (&'static str, &'static str, &'static [&'static str]) {
    let mut h = seed ^ 8100;
    h = (h ^ (h >> 16)).wrapping_mul(0x45d9_f3b);
    h = (h ^ (h >> 13)).wrapping_mul(0x45d9_f3b);
    h ^= h >> 16;
    let index = ((f64::from(h) / 4_294_967_296.0) * IDENTITY_LOCALES.len() as f64).floor() as usize;
    IDENTITY_LOCALES[index.min(IDENTITY_LOCALES.len() - 1)]
}

/// Accept-Language header matching a locale / language list.
pub fn accept_language_for(languages: &[&str]) -> String {
    let mut out = String::new();
    for (index, language) in languages.iter().enumerate() {
        if index > 0 {
            out.push(',');
            out.push_str(language);
            if index > 1 {
                out.push_str(&format!(";q=0.{}", 10 - index));
            } else {
                out.push_str(";q=0.9");
            }
        } else {
            out.push_str(language);
        }
    }
    out
}

pub fn accept_language_for_locale(locale: &str) -> String {
    if let Some((_, _, languages)) = IDENTITY_LOCALES.iter().find(|row| row.0 == locale) {
        return accept_language_for(languages);
    }
    let primary = locale.split('-').next().unwrap_or(locale);
    let languages: Vec<&str> = if primary != locale { vec![locale, primary] } else { vec![locale] };
    accept_language_for(&languages)
}

/// Explicit `OBSCURA_FINGERPRINT_SEED` pins every context to one identity.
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
        "context ctor client",
        """        if stealth {
            client.block_trackers = true;
        }""",
        """        let identity_seed = pinned_fingerprint_seed()
            .unwrap_or_else(|| fresh_fingerprint_seed(None));
        if stealth {
            client.block_trackers = true;
            let (_, _, languages) = identity_profile(identity_seed);
            if let Ok(mut guard) = client.accept_language.try_write() {
                *guard = accept_language_for(languages);
            }
        }""",
    ),
    (
        "context init",
        """            obey_robots: false,
            stealth,
            allow_file_access: false,""",
        """            obey_robots: false,
            stealth,
            fingerprint_seed: identity_seed,
            allow_file_access: false,""",
    ),
    (
        "context copy client",
        """        if self.stealth {
            client.block_trackers = true;
        }""",
        """        let identity_seed = pinned_fingerprint_seed().unwrap_or_else(|| {
            if persistent {
                self.fingerprint_seed
            } else {
                fresh_fingerprint_seed(Some(self.fingerprint_seed))
            }
        });
        if self.stealth {
            client.block_trackers = true;
            let (_, _, languages) = identity_profile(identity_seed);
            if let Ok(mut guard) = client.accept_language.try_write() {
                *guard = accept_language_for(languages);
            }
        }""",
    ),
    (
        "context copy",
        """            obey_robots: self.obey_robots,
            stealth: self.stealth,
            allow_file_access: self.allow_file_access,""",
        """            obey_robots: self.obey_robots,
            stealth: self.stealth,
            fingerprint_seed: identity_seed,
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
    pub identity_timezone: Option<&'a str>,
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
            if let Some(timezone) = nav.identity_timezone {
                let key = v8::String::new(scope, "__obscura_identity_timezone").unwrap();
                if let Some(value) = v8::String::new(scope, timezone) {
                    let _ = global.set(scope, key.into(), value.into());
                }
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
                        identity_timezone: configured.then_some("Europe/Berlin"),
                    };""",
    ),
]

PAGE_PATCHES = [
    (
        "page locale identity",
        """        let locale = self.locale_override.as_deref();
        let geolocation = env_geolocation();""",
        """        let (identity_locale, identity_timezone, _) = crate::context::identity_profile(self.context.fingerprint_seed);
        let stealth_identity = self.context.stealth;
        let locale = self.locale_override.as_deref().or_else(|| stealth_identity.then_some(identity_locale));
        let identity_timezone = stealth_identity.then_some(identity_timezone);
        let geolocation = env_geolocation();""",
    ),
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
                identity_timezone,
            });""",
    ),
    (
        "stealth client accept-language",
        """            ).with_user_agent(context.user_agent_override.clone());
            client.allow_file_access = context.allow_file_access;
            Some(Arc::new(client))""",
        """            ).with_user_agent(context.user_agent_override.clone());
            client.allow_file_access = context.allow_file_access;
            {
                let (_, _, languages) = crate::context::identity_profile(context.fingerprint_seed);
                if let Ok(mut extra) = client.extra_headers.try_write() {
                    extra.insert("accept-language".to_string(), crate::context::accept_language_for(languages));
                }
            }
            Some(Arc::new(client))""",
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
                identity_timezone,
            });""",
    ),
]


CONTEXT_PATCHES = [(name, anchor, repl.replace("__RUST_LOCALE_PROFILES__", _rust_locale_profiles())) for name, anchor, repl in CONTEXT_PATCHES]
RUNTIME_PATCHES = [(name, anchor, repl.replace("__RUST_LOCALE_PROFILES__", _rust_locale_profiles())) for name, anchor, repl in RUNTIME_PATCHES]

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

EMULATION_PATCHES = [
    (
        "locale override header",
        """        "setLocaleOverride" => {
            let locale = params
                .get("locale")
                .and_then(Value::as_str)
                .ok_or("Emulation.setLocaleOverride requires locale")?;
            let page = ctx
                .get_session_page_mut(session_id)
                .ok_or("No page for session")?;
            page.set_locale_override((!locale.is_empty()).then(|| locale.to_string()));
            Ok(json!({}))
        }""",
        """        "setLocaleOverride" => {
            let locale = params
                .get("locale")
                .and_then(Value::as_str)
                .ok_or("Emulation.setLocaleOverride requires locale")?;
            let (locale, http_client) = {
                let page = ctx
                    .get_session_page_mut(session_id)
                    .ok_or("No page for session")?;
                let locale = (!locale.is_empty()).then(|| locale.to_string());
                page.set_locale_override(locale.clone());
                (locale, page.http_client.clone())
            };
            if let Some(locale) = &locale {
                let accept_language = obscura_browser::context::accept_language_for_locale(locale);
                http_client.set_accept_language(&accept_language).await;
                #[cfg(feature = "stealth")]
                {
                    let stealth = ctx
                        .get_session_page(session_id)
                        .and_then(|page| page.stealth_client.clone());
                    if let Some(stealth) = stealth {
                        stealth
                            .extra_headers
                            .write()
                            .await
                            .insert("accept-language".to_string(), accept_language);
                    }
                }
                #[cfg(not(feature = "stealth"))]
                let _ = accept_language;
            }
            Ok(json!({}))
        }""",
    ),
    (
        "locale override header test",
        """        assert_eq!(http_client.accept_language.read().await.as_str(), "de-DE");""",
        """        assert_eq!(
            http_client.accept_language.read().await.as_str(),
            "de-DE,de;q=0.9"
        );""",
    ),
]
EMULATION_MARKERS = ("accept_language_for_locale",)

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
    ("crates/obscura-cdp/src/domains/emulation.rs", EMULATION_MARKERS, EMULATION_PATCHES),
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
