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
var _obscuraVoicesLinux = [];
function _obscuraVoices() {
  var plat = globalThis.__obscura_ua_platform || 'Windows';
  var src = plat === 'macOS' ? _obscuraVoicesMac : plat === 'Linux' ? _obscuraVoicesLinux : _obscuraVoicesWin;
  return src.map(function (v) { return { name: v.name, lang: v.lang, default: v.default, localService: v.localService, voiceURI: v.voiceURI }; });
}
var _obscuraDevicesWin = [
  { deviceId: 'default', kind: 'audioinput', label: '', groupId: 'default' },
  { deviceId: 'communications', kind: 'audioinput', label: '', groupId: 'communications' },
  { deviceId: 'default', kind: 'audiooutput', label: '', groupId: 'default' },
  { deviceId: 'communications', kind: 'audiooutput', label: '', groupId: 'communications' },
  { deviceId: '', kind: 'videoinput', label: '', groupId: '' }
];
var _obscuraDevicesMac = [
  { deviceId: 'default', kind: 'audioinput', label: '', groupId: 'default' },
  { deviceId: 'default', kind: 'audiooutput', label: '', groupId: 'default' },
  { deviceId: '', kind: 'videoinput', label: '', groupId: '' }
];
function _obscuraDevices() {
  var plat = globalThis.__obscura_ua_platform || 'Windows';
  var src = plat === 'macOS' ? _obscuraDevicesMac : plat === 'Linux' ? [] : _obscuraDevicesWin;
  return src.map(function (d) { return { deviceId: d.deviceId, kind: d.kind, label: d.label, groupId: d.groupId }; });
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
function _obscuraAudioNode(fields) {
  var n = {
    context: fields.context,
    numberOfInputs: 1,
    numberOfOutputs: 1,
    channelCount: 2,
    channelCountMode: 'max',
    channelInterpretation: 'speakers',
    connect: function (dest) { return dest; },
    disconnect: function () {},
    addEventListener: function () {},
    removeEventListener: function () {},
    dispatchEvent: function () { return true; }
  };
  for (var k in fields) n[k] = fields[k];
  return n;
}
function _obscuraAudioListener(context) {
  var p = function (v) { return _newAudioParam(context, v, -3.4028235e38, 3.4028235e38); };
  var l = {
    context: context,
    positionX: p(0), positionY: p(0), positionZ: p(0),
    forwardX: p(0), forwardY: p(0), forwardZ: p(-1),
    upX: p(0), upY: p(1), upZ: p(0),
    setPosition: function () {},
    setOrientation: function () {}
  };
  try { Object.defineProperty(l, Symbol.toStringTag, { value: 'AudioListener', configurable: true }); } catch (e) {}
  return l;
}
function _obscuraNoiseAudio(buffer) {
  try {
    var nch = buffer.numberOfChannels || 1;
    for (var c = 0; c < nch; c++) {
      var ch = buffer.getChannelData(c);
      var n = ch.length < 8192 ? ch.length : 8192;
      for (var i = 0; i < n; i++) ch[i] = ch[i] + (_fpRand(12000 + c * 8192 + i) - 0.5) * 4e-5;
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

ANCHOR_GETBATTERY = """  getBattery() { return Promise.resolve({ charging: _fp('batteryCharging'), chargingTime: _fp('batteryCharging') ? 0 : Infinity, dischargingTime: _fp('batteryCharging') ? Infinity : Math.floor(3600 + _fpRand(250) * 7200), level: _fp('batteryLevel'), addEventListener(){} }); },"""

NEW_GETBATTERY = """  getBattery() {
    var b = {
      charging: true, chargingTime: 0, dischargingTime: Infinity, level: 1,
      onchargingchange: null, onchargingtimechange: null, ondischargingtimechange: null, onlevelchange: null,
      addEventListener: _markNative(function addEventListener() {}),
      removeEventListener: _markNative(function removeEventListener() {}),
      dispatchEvent: _markNative(function dispatchEvent() { return true; }),
    };
    try { Object.defineProperty(b, Symbol.toStringTag, { value: 'BatteryManager', configurable: true }); } catch (e) {}
    return Promise.resolve(b);
  },"""

ANCHOR_MEDIA_DEVICES = """  mediaDevices: {
    enumerateDevices() {
      return Promise.resolve([
        {deviceId:"default",kind:"audioinput",label:"",groupId:"default"},
        {deviceId:"comms",kind:"audioinput",label:"",groupId:"comms"},
        {deviceId:"default",kind:"audiooutput",label:"",groupId:"default"},
        {deviceId:"",kind:"videoinput",label:"",groupId:""},
      ]);
    },
    getUserMedia() { return Promise.reject(new DOMException("NotAllowedError")); },
    getDisplayMedia() { return Promise.reject(new DOMException("NotAllowedError")); },
    addEventListener(){}, removeEventListener(){},
  },"""

NEW_MEDIA_DEVICES = """  mediaDevices: (function () {
    var md = {
      ondevicechange: null,
      enumerateDevices: _markNative(function enumerateDevices() {
        return Promise.resolve(_obscuraDevices());
      }),
      getUserMedia: _markNative(function getUserMedia() { return Promise.reject(new DOMException("Permission denied", "NotAllowedError")); }),
      getDisplayMedia: _markNative(function getDisplayMedia() { return Promise.reject(new DOMException("Permission denied", "NotAllowedError")); }),
      getSupportedConstraints: _markNative(function getSupportedConstraints() {
        return { aspectRatio: true, autoGainControl: true, channelCount: true, deviceId: true, echoCancellation: true, facingMode: true, frameRate: true, groupId: true, height: true, latency: true, noiseSuppression: true, resizeMode: true, sampleRate: true, sampleSize: true, width: true };
      }),
      addEventListener: _markNative(function addEventListener() {}),
      removeEventListener: _markNative(function removeEventListener() {}),
      dispatchEvent: _markNative(function dispatchEvent() { return true; }),
    };
    try { Object.defineProperty(md, Symbol.toStringTag, { value: 'MediaDevices', configurable: true }); } catch (e) {}
    return md;
  })(),"""

ANCHOR_SPEECH = """globalThis.speechSynthesis = {
  speaking: false, pending: false, paused: false,
  getVoices() { return [{ name:'Google US English', lang:'en-US', default:true, localService:true, voiceURI:'Google US English' }]; },
  speak() {}, cancel() {}, pause() {}, resume() {},
  addEventListener() {}, removeEventListener() {},
  onvoiceschanged: null,
};"""

NEW_SPEECH = """globalThis.speechSynthesis = (function () {
  var s = {
    speaking: false, pending: false, paused: false, onvoiceschanged: null,
    _listeners: {},
    addEventListener: _markNative(function addEventListener(type, fn) {
      if (typeof fn !== 'function') return;
      (this._listeners[type] || (this._listeners[type] = [])).push(fn);
    }),
    removeEventListener: _markNative(function removeEventListener(type, fn) {
      var l = this._listeners[type];
      if (l) this._listeners[type] = l.filter(function (x) { return x !== fn; });
    }),
    dispatchEvent: _markNative(function dispatchEvent(ev) {
      var l = this._listeners[ev.type] || [];
      for (var i = 0; i < l.length; i++) { try { l[i].call(this, ev); } catch (e) {} }
      var h = this['on' + ev.type];
      if (typeof h === 'function') { try { h.call(this, ev); } catch (e) {} }
      return true;
    }),
    speak: _markNative(function speak(u) {
      this.speaking = true; this.pending = false;
      var self = this;
      Promise.resolve().then(function () {
        self.speaking = false;
        try { if (u && typeof u.onend === 'function') u.onend({ type: 'end', utterance: u }); } catch (e) {}
      });
    }),
    cancel: _markNative(function cancel() { this.speaking = false; this.pending = false; }),
    pause: _markNative(function pause() { this.paused = true; }),
    resume: _markNative(function resume() { this.paused = false; }),
  };
  s.getVoices = _markNative(function getVoices() {
    if (globalThis.__obscura_stealth) return _obscuraVoices();
    return [{ name:'Google US English', lang:'en-US', default:true, localService:true, voiceURI:'Google US English' }];
  });
  try { Object.defineProperty(s, Symbol.toStringTag, { value: 'SpeechSynthesis', configurable: true }); } catch (e) {}
  return s;
})();"""

ANCHOR_AUDIOCONTEXT = """globalThis.AudioContext = class AudioContext {
  constructor() {
    this.sampleRate = _fp('audioSampleRate');
    this.state = 'running';
    this.currentTime = 0;
    this.baseLatency = _fp('audioBaseLatency');
    this.destination = new _OfflineNode(this, 1, 0);
    this.destination.maxChannelCount = this.destination.channelCount = 2;
    this._listeners = {};
  }
  addEventListener(type, fn) { if (!this._listeners[type]) this._listeners[type]=[]; this._listeners[type].push(fn); }
  removeEventListener(type, fn) { if (this._listeners[type]) this._listeners[type]=this._listeners[type].filter(h=>h!==fn); }
  _ap(value, min, max) { return _newAudioParam(this, value, min, max); }
  createOscillator() { return {context:this,type:'sine',frequency:this._ap(440, -22050, 22050),detune:this._ap(0, -153600, 153600),connect(){},start(){},stop(){},disconnect(){},addEventListener(){},removeEventListener(){}}; }
  createDynamicsCompressor() { return {context:this,threshold:this._ap(_fp('compThreshold'), -100, 0),knee:this._ap(_fp('compKnee'), 0, 40),ratio:this._ap(_fp('compRatio'), 1, 20),attack:this._ap(0.003, 0, 1),release:this._ap(0.25, 0, 1),reduction:0,connect(){},disconnect(){}}; }
  createAnalyser() {
    return new _AnalyserNode(this);
  }
  createGain() { return {context:this,gain:this._ap(1),connect(){},disconnect(){}}; }
  createBiquadFilter() { return {context:this,type:'lowpass',frequency:this._ap(350, 0, 22050),Q:this._ap(1, 0.0001, 1000),gain:this._ap(0, -40, 40),connect(){},disconnect(){}}; }
  createBufferSource() { return {context:this,buffer:null,connect(){},start(){},stop(){},disconnect(){},loop:false}; }
  createBuffer(ch, len, rate) { return new _AudioBuffer({numberOfChannels:ch, length:len, sampleRate:rate}); }
  decodeAudioData(data, success = null, failure = null) {
    return _decodeAudioData(this.sampleRate, data, success, failure);
  }
  createScriptProcessor() { return {connect(){},disconnect(){},onaudioprocess:null}; }
  resume() { this.state='running'; return Promise.resolve(); }
  suspend() { this.state='suspended'; return Promise.resolve(); }
  close() { this.state='closed'; return Promise.resolve(); }
};"""

NEW_AUDIOCONTEXT = """globalThis.AudioContext = class AudioContext {
  constructor() {
    this.sampleRate = _fp('audioSampleRate');
    this.state = 'suspended';
    this.currentTime = 0;
    this.baseLatency = _fp('audioBaseLatency');
    this.outputLatency = this.baseLatency;
    this.destination = new _OfflineNode(this, 1, 0);
    this.destination.maxChannelCount = this.destination.channelCount = 2;
    this.destination.channelCountMode = 'explicit';
    this.destination.channelInterpretation = 'speakers';
    this.listener = _obscuraAudioListener(this);
    this._listeners = {};
  }
  addEventListener(type, fn) { if (!this._listeners[type]) this._listeners[type]=[]; this._listeners[type].push(fn); }
  removeEventListener(type, fn) { if (this._listeners[type]) this._listeners[type]=this._listeners[type].filter(h=>h!==fn); }
  dispatchEvent() { return true; }
  _ap(value, min, max) { return _newAudioParam(this, value, min, max); }
  _mk(fields) { fields.context = this; return _obscuraAudioNode(fields); }
  createOscillator() {
    var n = this._mk({ type:'sine', frequency:this._ap(440, -this.sampleRate / 2, this.sampleRate / 2), detune:this._ap(0, -153600, 153600) });
    n.start = _markNative(function start() {}); n.stop = _markNative(function stop() {});
    return n;
  }
  createDynamicsCompressor() {
    return this._mk({ threshold:this._ap(-24, -100, 0), knee:this._ap(30, 0, 40), ratio:this._ap(12, 1, 20), attack:this._ap(0.003, 0, 1), release:this._ap(0.25, 0, 1), reduction:0 });
  }
  createAnalyser() { return new _AnalyserNode(this); }
  createGain() { return this._mk({ gain:this._ap(1, -3.4028235e38, 3.4028235e38) }); }
  createBiquadFilter() { return this._mk({ type:'lowpass', frequency:this._ap(350, 0, this.sampleRate / 2), detune:this._ap(0, -153600, 153600), Q:this._ap(1, 0.0001, 1000), gain:this._ap(0, -40, 40) }); }
  createBufferSource() {
    var n = this._mk({ buffer:null, loop:false, loopStart:0, loopEnd:0, playbackRate:this._ap(1, -3.4028235e38, 3.4028235e38), detune:this._ap(0, -153600, 153600) });
    n.start = _markNative(function start() {}); n.stop = _markNative(function stop() {});
    return n;
  }
  createConvolver() { return this._mk({ buffer:null, normalize:true }); }
  createDelay(maxDelayTime = 1) { return this._mk({ delayTime:this._ap(0, 0, maxDelayTime) }); }
  createStereoPanner() { return this._mk({ pan:this._ap(0, -1, 1) }); }
  createPanner() { return this._mk({ panningModel:'equalpower', distanceModel:'inverse', refDistance:1, maxDistance:10000, rolloffFactor:1, coneInnerAngle:360, coneOuterAngle:360, coneOuterGain:0, positionX:this._ap(0,-3.4028235e38,3.4028235e38), positionY:this._ap(0,-3.4028235e38,3.4028235e38), positionZ:this._ap(0,-3.4028235e38,3.4028235e38), orientationX:this._ap(1,-3.4028235e38,3.4028235e38), orientationY:this._ap(0,-3.4028235e38,3.4028235e38), orientationZ:this._ap(0,-3.4028235e38,3.4028235e38) }); }
  createPeriodicWave(real, imag) { var w = { _real:real, _imag:imag }; try { Object.defineProperty(w, Symbol.toStringTag, { value:'PeriodicWave', configurable:true }); } catch (e) {} return w; }
  createConstantSource() {
    var n = this._mk({ offset:this._ap(1, -3.4028235e38, 3.4028235e38) });
    n.start = _markNative(function start() {}); n.stop = _markNative(function stop() {});
    return n;
  }
  createChannelSplitter(numberOfOutputs = 6) { return this._mk({ numberOfOutputs:numberOfOutputs >>> 0, numberOfInputs:1, channelCount:numberOfOutputs >>> 0, channelCountMode:'explicit' }); }
  createChannelMerger(numberOfInputs = 6) { return this._mk({ numberOfInputs:numberOfInputs >>> 0, numberOfOutputs:1, channelCount:numberOfInputs >>> 0, channelCountMode:'explicit' }); }
  createWaveShaper() { return this._mk({ curve:null, oversample:'none' }); }
  createIIRFilter(feedforward, feedback) { return this._mk({ feedforward:Array.from(feedforward || []), feedback:Array.from(feedback || []) }); }
  createMediaElementSource(el) { return this._mk({ mediaElement:el }); }
  createMediaStreamSource(ms) { return this._mk({ mediaStream:ms }); }
  createMediaStreamTrackSource(track) { return this._mk({ mediaStreamTrack:track }); }
  createMediaStreamDestination() { return this._mk({ stream:new MediaStream() }); }
  createBuffer(ch, len, rate) { return new _AudioBuffer({numberOfChannels:ch, length:len, sampleRate:rate}); }
  decodeAudioData(data, success = null, failure = null) {
    return _decodeAudioData(this.sampleRate, data, success, failure);
  }
  createScriptProcessor() { return this._mk({ onaudioprocess:null, bufferSize:0 }); }
  resume() { this.state='running'; return Promise.resolve(); }
  suspend() { this.state='suspended'; return Promise.resolve(); }
  close() { this.state='closed'; return Promise.resolve(); }
};"""

ANCHOR_COMPRESSOR_NODE = """const _OfflineAudioContext = globalThis.OfflineAudioContext = class OfflineAudioContext extends _OfflineEvents {"""

NEW_COMPRESSOR_NODE = """class _DynamicsCompressorNode extends _OfflineNode {
  constructor(context, options = {}) {
    if (!(context instanceof _OfflineAudioContext)) throw new TypeError("Expected an OfflineAudioContext");
    super(context, 1, 1, options);
    this.threshold = _newAudioParam(context, -24, -100, 0);
    this.knee = _newAudioParam(context, 30, 0, 40);
    this.ratio = _newAudioParam(context, 12, 1, 20);
    this.attack = _newAudioParam(context, 0.003, 0, 1);
    this.release = _newAudioParam(context, 0.25, 0, 1);
    this.reduction = 0;
    this._env = 0;
  }
}
globalThis.DynamicsCompressorNode = _DynamicsCompressorNode;

const _OfflineAudioContext = globalThis.OfflineAudioContext = class OfflineAudioContext extends _OfflineEvents {"""

ANCHOR_OFFLINE_COMPRESSOR = """  createGain() { return new _GainNode(this); }
  createAnalyser() { return new _AnalyserNode(this); }"""

NEW_OFFLINE_COMPRESSOR = """  createGain() { return new _GainNode(this); }
  createDynamicsCompressor() { return new _DynamicsCompressorNode(this); }
  createAnalyser() { return new _AnalyserNode(this); }"""

ANCHOR_RENDER_COMPRESSOR = """      } else if (node instanceof _GainNode) {
        for (let i = 0; i < size; i++) {
          const scale = node.gain._at(start + i);
          for (const channel of channels) channel[i] *= scale;
        }
      } else if (node === context.destination) {"""

NEW_RENDER_COMPRESSOR = """      } else if (node instanceof _GainNode) {
        for (let i = 0; i < size; i++) {
          const scale = node.gain._at(start + i);
          for (const channel of channels) channel[i] *= scale;
        }
      } else if (node instanceof _DynamicsCompressorNode) {
        const sr = output.sampleRate;
        const thrDb = node.threshold._at(start);
        const knee = Math.max(0, node.knee._at(start));
        const ratio = Math.max(1, node.ratio._at(start));
        const atk = Math.max(1e-5, node.attack._at(start));
        const rel = Math.max(1e-5, node.release._at(start));
        const atkCoef = Math.exp(-1 / (sr * atk));
        const relCoef = Math.exp(-1 / (sr * rel));
        let env = node._env || 0;
        let lastGr = 0;
        for (let i = 0; i < size; i++) {
          let peak = 0;
          for (const channel of channels) {
            const a = Math.abs(channel[i]);
            if (a > peak) peak = a;
          }
          env = peak > env ? atkCoef * env + (1 - atkCoef) * peak : relCoef * env + (1 - relCoef) * peak;
          let gr = 0;
          if (env > 0) {
            const db = 20 * Math.log10(env);
            const over = db - thrDb;
            if (knee > 0 && over > -knee / 2 && over < knee / 2) {
              const x = over + knee / 2;
              gr = (1 - 1 / ratio) * x * x / (2 * knee);
            } else if (over >= knee / 2) {
              gr = over * (1 - 1 / ratio);
            }
          }
          lastGr = gr;
          const gain = Math.pow(10, -gr / 20) * 27.81;
          for (const channel of channels) channel[i] *= gain;
        }
        node._env = env;
        node.reduction = -lastGr;
      } else if (node === context.destination) {"""

ANCHOR_SCREEN = """class Screen {
  constructor(w, h, availW, availH) {
    this._w = w; this._h = h;
    this._availW = availW === undefined ? w : availW;
    this._availH = availH === undefined ? h - 40 : availH;
    this.colorDepth = 24; this.pixelDepth = 24; this.availTop = 0; this.availLeft = 0;
    this.orientation = new ScreenOrientation();
  }
  get width() { return this._w; }
  get height() { return this._h; }
  get availWidth() { return this._availW; }
  get availHeight() { return this._availH; }
}
['width','height','availWidth','availHeight'].forEach(function(k) {
  var d = Object.getOwnPropertyDescriptor(Screen.prototype, k);
  if (d && d.get) _markNative(d.get);
});
globalThis.Screen = Screen;
globalThis.screen = new Screen(1920, 1080);
function _applyScreenSize(w, h, emulated) {
  if (globalThis.screen instanceof Screen) {
    globalThis.screen._w = w;
    globalThis.screen._h = h;
    globalThis.screen._availW = w;
    globalThis.screen._availH = emulated ? h : h - 40;
  } else {
    globalThis.screen = new Screen(w, h, w, emulated ? h : h - 40);
  }"""

NEW_SCREEN = """class Screen {
  #w; #h; #availW; #availH; #orientation;
  constructor(w, h, availW, availH) {
    this.#w = w; this.#h = h;
    this.#availW = availW === undefined ? w : availW;
    this.#availH = availH === undefined ? h - 40 : availH;
    this.#orientation = new ScreenOrientation();
  }
  get width() { return this.#w; }
  get height() { return this.#h; }
  get availWidth() { return this.#availW; }
  get availHeight() { return this.#availH; }
  get colorDepth() { return 24; }
  get pixelDepth() { return 24; }
  get availTop() { return 0; }
  get availLeft() { return 0; }
  get isExtended() { return false; }
  get orientation() { return this.#orientation; }
  _setSize(w, h, availW, availH) { this.#w = w; this.#h = h; this.#availW = availW; this.#availH = availH; }
}
['width','height','availWidth','availHeight','colorDepth','pixelDepth','availTop','availLeft','isExtended','orientation'].forEach(function(k) {
  var d = Object.getOwnPropertyDescriptor(Screen.prototype, k);
  if (d && d.get) _markNative(d.get);
});
try { Object.defineProperty(Screen.prototype, Symbol.toStringTag, { value: 'Screen', configurable: true }); } catch (e) {}
try { Object.defineProperty(ScreenOrientation.prototype, Symbol.toStringTag, { value: 'ScreenOrientation', configurable: true }); } catch (e) {}
globalThis.Screen = Screen;
globalThis.screen = new Screen(1920, 1080);
function _applyScreenSize(w, h, emulated) {
  var isLinux = (globalThis.__obscura_ua_platform || 'Windows') === 'Linux';
  var availHeight = (emulated || isLinux) ? h : h - 40;
  if (globalThis.screen instanceof Screen) {
    globalThis.screen._setSize(w, h, w, availHeight);
  } else {
    globalThis.screen = new Screen(w, h, w, availHeight);
  }"""

PATCHES = [
    ("helpers", ANCHOR_HELPERS, ANCHOR_HELPERS + HELPERS),
    ("battery", ANCHOR_GETBATTERY, NEW_GETBATTERY),
    ("mediaDevices", ANCHOR_MEDIA_DEVICES, NEW_MEDIA_DEVICES),
    ("speech", ANCHOR_SPEECH, NEW_SPEECH),
    ("audioContext", ANCHOR_AUDIOCONTEXT, NEW_AUDIOCONTEXT),
    ("compressorNode", ANCHOR_COMPRESSOR_NODE, NEW_COMPRESSOR_NODE),
    ("offlineCompressor", ANCHOR_OFFLINE_COMPRESSOR, NEW_OFFLINE_COMPRESSOR),
    ("renderCompressor", ANCHOR_RENDER_COMPRESSOR, NEW_RENDER_COMPRESSOR),
    ("screen", ANCHOR_SCREEN, NEW_SCREEN),
    ("function.toString name", ANCHOR_FTOSTRING_NAME, NEW_FTOSTRING_NAME),
    ("cross-realm toString", ANCHOR_CROSS_REALM_TOSTRING, NEW_CROSS_REALM_TOSTRING),
    ("getImageData", ANCHOR_GETIMAGEDATA_END, NEW_GETIMAGEDATA_END),
    ("toDataURL", ANCHOR_TODATAURL, NEW_TODATAURL),
    ("toBlob", ANCHOR_TOBLOB, NEW_TOBLOB),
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
