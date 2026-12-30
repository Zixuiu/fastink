#!/usr/bin/env python3
"""Patch Obscura's bootstrap.js so the stealth build answers canvas / speech /
font probes from the kernel instead of needing a page-level spoof init script.

Usage: python3 kernel_patch.py /root/obscura/crates/obscura-js/js/bootstrap.js
"""
import sys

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

PATCHES = [
    ("helpers", ANCHOR_HELPERS, ANCHOR_HELPERS + HELPERS),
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


def apply(path, patches):
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if "_obscuraIdentityFonts" in src or "_obscuraIdentityLocale" in src or "_obscuraWebGLVendor()" in src:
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


def main():
    rc = apply(sys.argv[1], PATCHES)
    if rc:
        return rc
    if len(sys.argv) > 2:
        rc = apply(sys.argv[2], WEBGL_PATCHES)
    print("done")
    return rc


if __name__ == "__main__":
    sys.exit(main())
