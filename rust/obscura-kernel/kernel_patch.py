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
import os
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
var _obscuraFontsKey = '';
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
function _obscuraFontAvailable(family) {
  var name = String(family || '').trim().replace(/^["']|["']$/g, '').trim();
  if (!name) return true;
  try {
    var ops = __obscuraCore && __obscuraCore.ops;
    var check = ops && ops.op_obscura_font_available;
    if (typeof check === 'function') return !!check(name);
  } catch (e) {}
  var allowed = _obscuraIdentityFonts();
  for (var i = 0; i < allowed.length; i++) {
    if (String(allowed[i]).toLowerCase() === name.toLowerCase()) return true;
  }
  return false;
}
function _obscuraNoisePixels(data, w, h) {
  if (!data) return;
  var noise = __obscuraCore.ops.op_obscura_canvas_pixel_noise;
  if (typeof noise === 'function') noise(new Uint8Array(data.buffer, data.byteOffset || 0, data.byteLength), w, h);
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
    var noise = __obscuraCore.ops.op_obscura_audio_noise;
    if (typeof noise !== 'function') return;
    if ((buffer.length || 0) < 4096) return;
    var nch = buffer.numberOfChannels || 1;
    for (var c = 0; c < nch; c++) {
      var ch = buffer.getChannelData(c);
      if (ch && ch.buffer) noise(new Uint8Array(ch.buffer, ch.byteOffset || 0, ch.byteLength), c);
    }
  } catch (e) {}
}
function _obscuraWebGLVendor() { return _fp('gpuVendor'); }
function _obscuraWebGLRenderer() { return _fp('gpu'); }
var _obscuraWebGLExtensions1 = ["ANGLE_instanced_arrays","EXT_blend_minmax","EXT_clip_control","EXT_color_buffer_half_float","EXT_depth_clamp","EXT_float_blend","EXT_frag_depth","EXT_polygon_offset_clamp","EXT_shader_texture_lod","EXT_texture_compression_bptc","EXT_texture_compression_rgtc","EXT_texture_filter_anisotropic","EXT_texture_mirror_clamp_to_edge","EXT_sRGB","OES_element_index_uint","OES_fbo_render_mipmap","OES_standard_derivatives","OES_texture_float","OES_texture_float_linear","OES_texture_half_float","OES_texture_half_float_linear","OES_vertex_array_object","WEBGL_color_buffer_float","WEBGL_compressed_texture_astc","WEBGL_compressed_texture_etc","WEBGL_compressed_texture_etc1","WEBGL_compressed_texture_s3tc","WEBGL_compressed_texture_s3tc_srgb","WEBGL_debug_renderer_info","WEBGL_debug_shaders","WEBGL_depth_texture","WEBGL_draw_buffers","WEBGL_lose_context","WEBGL_multi_draw","WEBGL_polygon_mode"];
var _obscuraWebGLExtensions2 = ["EXT_clip_control","EXT_color_buffer_float","EXT_color_buffer_half_float","EXT_conservative_depth","EXT_depth_clamp","EXT_float_blend","EXT_polygon_offset_clamp","EXT_texture_compression_bptc","EXT_texture_compression_rgtc","EXT_texture_filter_anisotropic","EXT_texture_mirror_clamp_to_edge","NV_shader_noperspective_interpolation","OES_draw_buffers_indexed","OES_sample_variables","OES_shader_multisample_interpolation","OES_texture_float_linear","OVR_multiview2","WEBGL_clip_cull_distance","WEBGL_compressed_texture_astc","WEBGL_compressed_texture_etc","WEBGL_compressed_texture_etc1","WEBGL_compressed_texture_s3tc","WEBGL_compressed_texture_s3tc_srgb","WEBGL_debug_renderer_info","WEBGL_debug_shaders","WEBGL_lose_context","WEBGL_multi_draw","WEBGL_polygon_mode","WEBGL_stencil_texturing"];
var _obscuraWebGLExtDefs = {
  "ANGLE_instanced_arrays": ["ANGLEInstancedArrays", {"VERTEX_ATTRIB_ARRAY_DIVISOR_ANGLE":35070}, ["drawArraysInstancedANGLE","drawElementsInstancedANGLE","vertexAttribDivisorANGLE"]],
  "EXT_blend_minmax": ["EXTBlendMinMax", {"MIN_EXT":32775,"MAX_EXT":32776}, []],
  "EXT_clip_control": ["EXTClipControl", {"LOWER_LEFT_EXT":36001,"UPPER_LEFT_EXT":36002,"NEGATIVE_ONE_TO_ONE_EXT":37726,"ZERO_TO_ONE_EXT":37727,"CLIP_ORIGIN_EXT":37724,"CLIP_DEPTH_MODE_EXT":37725}, ["clipControlEXT"]],
  "EXT_color_buffer_float": ["EXTColorBufferFloat", {}, []],
  "EXT_color_buffer_half_float": ["EXTColorBufferHalfFloat", {"RGBA16F_EXT":34842,"RGB16F_EXT":34843,"FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE_EXT":33297,"UNSIGNED_NORMALIZED_EXT":35863}, []],
  "EXT_conservative_depth": ["EXTConservativeDepth", {}, []],
  "EXT_depth_clamp": ["EXTDepthClamp", {"DEPTH_CLAMP_EXT":34383}, []],
  "EXT_float_blend": ["EXTFloatBlend", {}, []],
  "EXT_frag_depth": ["EXTFragDepth", {}, []],
  "EXT_polygon_offset_clamp": ["EXTPolygonOffsetClamp", {"POLYGON_OFFSET_CLAMP_EXT":36379}, ["polygonOffsetClampEXT"]],
  "EXT_sRGB": ["EXTsRGB", {"SRGB_EXT":35904,"SRGB_ALPHA_EXT":35906,"SRGB8_ALPHA8_EXT":35907,"FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING_EXT":33296}, []],
  "EXT_shader_texture_lod": ["EXTShaderTextureLOD", {}, []],
  "EXT_texture_compression_bptc": ["EXTTextureCompressionBPTC", {"COMPRESSED_RGBA_BPTC_UNORM_EXT":36492,"COMPRESSED_SRGB_ALPHA_BPTC_UNORM_EXT":36493,"COMPRESSED_RGB_BPTC_SIGNED_FLOAT_EXT":36494,"COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT_EXT":36495}, []],
  "EXT_texture_compression_rgtc": ["EXTTextureCompressionRGTC", {"COMPRESSED_RED_RGTC1_EXT":36283,"COMPRESSED_SIGNED_RED_RGTC1_EXT":36284,"COMPRESSED_RED_GREEN_RGTC2_EXT":36285,"COMPRESSED_SIGNED_RED_GREEN_RGTC2_EXT":36286}, []],
  "EXT_texture_filter_anisotropic": ["EXTTextureFilterAnisotropic", {"TEXTURE_MAX_ANISOTROPY_EXT":34046,"MAX_TEXTURE_MAX_ANISOTROPY_EXT":34047}, []],
  "EXT_texture_mirror_clamp_to_edge": ["EXTTextureMirrorClampToEdge", {"MIRROR_CLAMP_TO_EDGE_EXT":34627}, []],
  "NV_shader_noperspective_interpolation": ["NVShaderNoperspectiveInterpolation", {}, []],
  "OES_draw_buffers_indexed": ["OESDrawBuffersIndexed", {}, ["blendEquationSeparateiOES","blendEquationiOES","blendFuncSeparateiOES","blendFunciOES","colorMaskiOES","disableiOES","enableiOES"]],
  "OES_element_index_uint": ["OESElementIndexUint", {}, []],
  "OES_fbo_render_mipmap": ["OESFboRenderMipmap", {}, []],
  "OES_sample_variables": ["OESSampleVariables", {}, []],
  "OES_shader_multisample_interpolation": ["OESShaderMultisampleInterpolation", {"MIN_FRAGMENT_INTERPOLATION_OFFSET_OES":36443,"MAX_FRAGMENT_INTERPOLATION_OFFSET_OES":36444,"FRAGMENT_INTERPOLATION_OFFSET_BITS_OES":36445}, []],
  "OES_standard_derivatives": ["OESStandardDerivatives", {"FRAGMENT_SHADER_DERIVATIVE_HINT_OES":35723}, []],
  "OES_texture_float": ["OESTextureFloat", {}, []],
  "OES_texture_float_linear": ["OESTextureFloatLinear", {}, []],
  "OES_texture_half_float": ["OESTextureHalfFloat", {"HALF_FLOAT_OES":36193}, []],
  "OES_texture_half_float_linear": ["OESTextureHalfFloatLinear", {}, []],
  "OES_vertex_array_object": ["OESVertexArrayObject", {"VERTEX_ARRAY_BINDING_OES":34229}, ["bindVertexArrayOES","createVertexArrayOES","deleteVertexArrayOES","isVertexArrayOES"]],
  "OVR_multiview2": ["OVRMultiview2", {"FRAMEBUFFER_ATTACHMENT_TEXTURE_NUM_VIEWS_OVR":38448,"FRAMEBUFFER_ATTACHMENT_TEXTURE_BASE_VIEW_INDEX_OVR":38450,"MAX_VIEWS_OVR":38449,"FRAMEBUFFER_INCOMPLETE_VIEW_TARGETS_OVR":38451}, ["framebufferTextureMultiviewOVR"]],
  "WEBGL_clip_cull_distance": ["WebGLClipCullDistance", {"MAX_CLIP_DISTANCES_WEBGL":3378,"MAX_CULL_DISTANCES_WEBGL":33529,"MAX_COMBINED_CLIP_AND_CULL_DISTANCES_WEBGL":33530,"CLIP_DISTANCE0_WEBGL":12288,"CLIP_DISTANCE1_WEBGL":12289,"CLIP_DISTANCE2_WEBGL":12290,"CLIP_DISTANCE3_WEBGL":12291,"CLIP_DISTANCE4_WEBGL":12292,"CLIP_DISTANCE5_WEBGL":12293,"CLIP_DISTANCE6_WEBGL":12294,"CLIP_DISTANCE7_WEBGL":12295}, []],
  "WEBGL_color_buffer_float": ["WebGLColorBufferFloat", {"RGBA32F_EXT":34836,"FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE_EXT":33297,"UNSIGNED_NORMALIZED_EXT":35863}, []],
  "WEBGL_compressed_texture_astc": ["WebGLCompressedTextureASTC", {"COMPRESSED_RGBA_ASTC_4x4_KHR":37808,"COMPRESSED_RGBA_ASTC_5x4_KHR":37809,"COMPRESSED_RGBA_ASTC_5x5_KHR":37810,"COMPRESSED_RGBA_ASTC_6x5_KHR":37811,"COMPRESSED_RGBA_ASTC_6x6_KHR":37812,"COMPRESSED_RGBA_ASTC_8x5_KHR":37813,"COMPRESSED_RGBA_ASTC_8x6_KHR":37814,"COMPRESSED_RGBA_ASTC_8x8_KHR":37815,"COMPRESSED_RGBA_ASTC_10x5_KHR":37816,"COMPRESSED_RGBA_ASTC_10x6_KHR":37817,"COMPRESSED_RGBA_ASTC_10x8_KHR":37818,"COMPRESSED_RGBA_ASTC_10x10_KHR":37819,"COMPRESSED_RGBA_ASTC_12x10_KHR":37820,"COMPRESSED_RGBA_ASTC_12x12_KHR":37821,"COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR":37840,"COMPRESSED_SRGB8_ALPHA8_ASTC_5x4_KHR":37841,"COMPRESSED_SRGB8_ALPHA8_ASTC_5x5_KHR":37842,"COMPRESSED_SRGB8_ALPHA8_ASTC_6x5_KHR":37843,"COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR":37844,"COMPRESSED_SRGB8_ALPHA8_ASTC_8x5_KHR":37845,"COMPRESSED_SRGB8_ALPHA8_ASTC_8x6_KHR":37846,"COMPRESSED_SRGB8_ALPHA8_ASTC_8x8_KHR":37847,"COMPRESSED_SRGB8_ALPHA8_ASTC_10x5_KHR":37848,"COMPRESSED_SRGB8_ALPHA8_ASTC_10x6_KHR":37849,"COMPRESSED_SRGB8_ALPHA8_ASTC_10x8_KHR":37850,"COMPRESSED_SRGB8_ALPHA8_ASTC_10x10_KHR":37851,"COMPRESSED_SRGB8_ALPHA8_ASTC_12x10_KHR":37852,"COMPRESSED_SRGB8_ALPHA8_ASTC_12x12_KHR":37853}, ["getSupportedProfiles"]],
  "WEBGL_compressed_texture_etc": ["WebGLCompressedTextureETC", {"COMPRESSED_R11_EAC":37488,"COMPRESSED_SIGNED_R11_EAC":37489,"COMPRESSED_RG11_EAC":37490,"COMPRESSED_SIGNED_RG11_EAC":37491,"COMPRESSED_RGB8_ETC2":37492,"COMPRESSED_SRGB8_ETC2":37493,"COMPRESSED_RGB8_PUNCHTHROUGH_ALPHA1_ETC2":37494,"COMPRESSED_SRGB8_PUNCHTHROUGH_ALPHA1_ETC2":37495,"COMPRESSED_RGBA8_ETC2_EAC":37496,"COMPRESSED_SRGB8_ALPHA8_ETC2_EAC":37497}, []],
  "WEBGL_compressed_texture_etc1": ["WebGLCompressedTextureETC1", {"COMPRESSED_RGB_ETC1_WEBGL":36196}, []],
  "WEBGL_compressed_texture_s3tc": ["WebGLCompressedTextureS3TC", {"COMPRESSED_RGB_S3TC_DXT1_EXT":33776,"COMPRESSED_RGBA_S3TC_DXT1_EXT":33777,"COMPRESSED_RGBA_S3TC_DXT3_EXT":33778,"COMPRESSED_RGBA_S3TC_DXT5_EXT":33779}, []],
  "WEBGL_compressed_texture_s3tc_srgb": ["WebGLCompressedTextureS3TCsRGB", {"COMPRESSED_SRGB_S3TC_DXT1_EXT":35916,"COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT":35917,"COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT":35918,"COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT":35919}, []],
  "WEBGL_debug_renderer_info": ["WebGLDebugRendererInfo", {"UNMASKED_VENDOR_WEBGL":37445,"UNMASKED_RENDERER_WEBGL":37446}, []],
  "WEBGL_debug_shaders": ["WebGLDebugShaders", {}, ["getTranslatedShaderSource"]],
  "WEBGL_depth_texture": ["WebGLDepthTexture", {"UNSIGNED_INT_24_8_WEBGL":34042}, []],
  "WEBGL_draw_buffers": ["WebGLDrawBuffers", {"COLOR_ATTACHMENT0_WEBGL":36064,"COLOR_ATTACHMENT1_WEBGL":36065,"COLOR_ATTACHMENT2_WEBGL":36066,"COLOR_ATTACHMENT3_WEBGL":36067,"COLOR_ATTACHMENT4_WEBGL":36068,"COLOR_ATTACHMENT5_WEBGL":36069,"COLOR_ATTACHMENT6_WEBGL":36070,"COLOR_ATTACHMENT7_WEBGL":36071,"COLOR_ATTACHMENT8_WEBGL":36072,"COLOR_ATTACHMENT9_WEBGL":36073,"COLOR_ATTACHMENT10_WEBGL":36074,"COLOR_ATTACHMENT11_WEBGL":36075,"COLOR_ATTACHMENT12_WEBGL":36076,"COLOR_ATTACHMENT13_WEBGL":36077,"COLOR_ATTACHMENT14_WEBGL":36078,"COLOR_ATTACHMENT15_WEBGL":36079,"DRAW_BUFFER0_WEBGL":34853,"DRAW_BUFFER1_WEBGL":34854,"DRAW_BUFFER2_WEBGL":34855,"DRAW_BUFFER3_WEBGL":34856,"DRAW_BUFFER4_WEBGL":34857,"DRAW_BUFFER5_WEBGL":34858,"DRAW_BUFFER6_WEBGL":34859,"DRAW_BUFFER7_WEBGL":34860,"DRAW_BUFFER8_WEBGL":34861,"DRAW_BUFFER9_WEBGL":34862,"DRAW_BUFFER10_WEBGL":34863,"DRAW_BUFFER11_WEBGL":34864,"DRAW_BUFFER12_WEBGL":34865,"DRAW_BUFFER13_WEBGL":34866,"DRAW_BUFFER14_WEBGL":34867,"DRAW_BUFFER15_WEBGL":34868,"MAX_COLOR_ATTACHMENTS_WEBGL":36063,"MAX_DRAW_BUFFERS_WEBGL":34852}, ["drawBuffersWEBGL"]],
  "WEBGL_lose_context": ["WebGLLoseContext", {}, ["loseContext","restoreContext"]],
  "WEBGL_multi_draw": ["WebGLMultiDraw", {}, ["multiDrawArraysInstancedWEBGL","multiDrawArraysWEBGL","multiDrawElementsInstancedWEBGL","multiDrawElementsWEBGL"]],
  "WEBGL_polygon_mode": ["WebGLPolygonMode", {"POLYGON_MODE_WEBGL":2880,"POLYGON_OFFSET_LINE_WEBGL":10754,"LINE_WEBGL":6913,"FILL_WEBGL":6914}, ["polygonModeWEBGL"]],
  "WEBGL_stencil_texturing": ["WebGLStencilTexturing", {"DEPTH_STENCIL_TEXTURE_MODE_WEBGL":37098,"STENCIL_INDEX_WEBGL":6401}, []],
};
var _obscuraWebGLExtCache = { 1: {}, 2: {} };
var _obscuraWebGLExtLookup = null;
function _obscuraWebGLExtensionList(version) { return version === 2 ? _obscuraWebGLExtensions2 : _obscuraWebGLExtensions1; }
function _obscuraWebGLExtension(version, name) {
  if (!_obscuraWebGLExtLookup) {
    _obscuraWebGLExtLookup = { 1: {}, 2: {} };
    for (var v = 1; v <= 2; v++) {
      var names = _obscuraWebGLExtensionList(v);
      for (var j = 0; j < names.length; j++) _obscuraWebGLExtLookup[v][names[j].toUpperCase()] = names[j];
    }
  }
  var key = _obscuraWebGLExtLookup[version === 2 ? 2 : 1][String(name || '').toUpperCase()];
  if (!key) return null;
  var cache = version === 2 ? _obscuraWebGLExtCache[2] : _obscuraWebGLExtCache[1];
  if (Object.prototype.hasOwnProperty.call(cache, key)) return cache[key];
  var def = _obscuraWebGLExtDefs[key];
  var proto = {};
  if (def) {
    for (var k in def[1]) {
      if (!Object.prototype.hasOwnProperty.call(def[1], k)) continue;
      try { Object.defineProperty(proto, k, { value: def[1][k], enumerable: true, writable: false, configurable: true }); } catch (e) {}
    }
    for (var i = 0; i < def[2].length; i++) {
      var mname = def[2][i];
      var fn = (mname === 'getSupportedProfiles')
        ? (function () { return ['ASTC LDR']; })
        : (mname === 'getTranslatedShaderSource' ? (function (shader) { try { return String(shader && shader.source || ''); } catch (e) { return ''; } }) : function () {});
      try { Object.defineProperty(fn, 'name', { value: mname, configurable: true }); } catch (e) {}
      try { _markNative(fn); } catch (e) {}
      try { Object.defineProperty(proto, mname, { value: fn, enumerable: true, writable: true, configurable: true }); } catch (e) {}
    }
    try { Object.defineProperty(proto, Symbol.toStringTag, { value: def[0], configurable: true }); } catch (e) {}
  }
  var obj = Object.create(proto);
  cache[key] = obj;
  return obj;
}
function _obscuraCanPlayType(type) {
  var t = String(type || '').toLowerCase();
  if (!t) return '';
  if (/^video\/(mp4|webm|ogg)/.test(t)) {
    if (/avc1|avc3|h264|mp4v|vp8|vp9|av01|mp4a|opus|vorbis/.test(t)) return 'probably';
    return 'maybe';
  }
  if (/^audio\/(mpeg|mp3|wav|wave|flac|ogg|opus|aac|mp4)/.test(t)) return 'probably';
  return '';
}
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
        if (_fam && !_obscuraFontAvailable(_fam)) return false;
      }
      const sample = String(text);
      this._discoverCssFaces();"""

ANCHOR_COMMONFONTS_CHECK = """    _set.check = (font) => {
      const m = typeof font === 'string' ? font.match(/["']([^"']+)["']/) : null;
      return m ? _commonFonts.some(n => n.toLowerCase() === m[1].toLowerCase()) : true;
    };"""

NEW_COMMONFONTS_CHECK = """    _set.check = (font) => {
      if (globalThis.__obscura_stealth) { const _fam = _obscuraFontFamilyOf(font); if (_fam) return _obscuraFontAvailable(_fam); }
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
        if (pname === 0x1F00) return 'WebKit';
        if (pname === 0x1F01) return 'WebKit WebGL';
        if (pname === 0x9245) return _obscuraWebGLVendor();
        if (pname === 0x9246) return _obscuraWebGLRenderer();
        if (pname === 0x1F02) return s.webgl2 ? 'WebGL 2.0 (OpenGL ES 3.0 Chromium)' : 'WebGL 1.0 (OpenGL ES 2.0 Chromium)';
        if (pname === 0x8B8C) return s.webgl2 ? 'WebGL GLSL ES 3.00 (OpenGL ES GLSL ES 3.0 Chromium)' : 'WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)';
        if (pname === 0x1F03) { error(s, INVALID_ENUM); return null; }
      }"""

ANCHOR_WEBGL_EXTENSIONS = """    getSupportedExtensions() { const s = context(this); return alive(s) ? s.owner.array(['WEBGL_debug_renderer_info', 'WEBGL_lose_context']) : null; }
    getExtension(name) {
      const s = context(this);
      if (arguments.length === 0) throw new TypeError('getExtension requires an extension name');
      name = `${name}`.replace(/[A-Z]/g, letter => String.fromCharCode(letter.charCodeAt(0) + 32));
      if (!alive(s)) return null;
      if (name === 'webgl_lose_context') return s.lossExtension ||= s.owner.lossExtension(s);
      if (name === 'webgl_debug_renderer_info') return s.debugRendererInfo ||= s.owner.debugRendererInfo();
      return null;
    }"""

NEW_WEBGL_EXTENSIONS = """    getSupportedExtensions() {
      const s = context(this);
      if (!alive(s)) return null;
      if (globalThis.__obscura_stealth) return s.owner.array(_obscuraWebGLExtensionList(s.webgl2 ? 2 : 1));
      return s.owner.array(['WEBGL_debug_renderer_info', 'WEBGL_lose_context']);
    }
    getExtension(name) {
      const s = context(this);
      if (arguments.length === 0) throw new TypeError('getExtension requires an extension name');
      name = `${name}`.replace(/[A-Z]/g, letter => String.fromCharCode(letter.charCodeAt(0) + 32));
      if (!alive(s)) return null;
      if (name === 'webgl_lose_context') return _obscuraWebGLTagExtension(s.lossExtension ||= s.owner.lossExtension(s), 'WEBGL_lose_context');
      if (name === 'webgl_debug_renderer_info') return _obscuraWebGLTagExtension(s.debugRendererInfo ||= s.owner.debugRendererInfo(), 'WEBGL_debug_renderer_info');
      if (globalThis.__obscura_stealth) {
        const ext = _obscuraWebGLExtension(s.webgl2 ? 2 : 1, name);
        if (ext) return ext;
      }
      return null;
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

ANCHOR_CANPLAYTYPE = """  canPlayType(type) {
    if (!arguments.length) throw new TypeError("Expected a content type");
    // Convert the required DOMString even when no decoder is available.
    `${type}`;
    return '';
  }"""

NEW_CANPLAYTYPE = """  canPlayType(type) {
    if (!arguments.length) throw new TypeError("Expected a content type");
    // Convert the required DOMString even when no decoder is available.
    const _type = `${type}`;
    if (globalThis.__obscura_stealth) return _obscuraCanPlayType(_type);
    return '';
  }"""

ANCHOR_NAV_APPNAME = """  defGetter('platform', function() {
    return globalThis.__obscura_platform || "Win32";
  });"""

NEW_NAV_APPNAME = """  defGetter('platform', function() {
    return globalThis.__obscura_platform || "Win32";
  });
  defGetter('appName', function() { return "Netscape"; });
  defGetter('appCodeName', function() { return "Mozilla"; });"""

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
    ("canPlayType", ANCHOR_CANPLAYTYPE, NEW_CANPLAYTYPE),
    ("navigator appName/appCodeName", ANCHOR_NAV_APPNAME, NEW_NAV_APPNAME),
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
    ("webgl extensions", ANCHOR_WEBGL_EXTENSIONS, NEW_WEBGL_EXTENSIONS),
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
            command.env_clear();
            for key in ["OBSCURA_WEBGL_AS_MIB", "OBSCURA_WEBGL_CPU_SECONDS"] {
                if let Some(value) = std::env::var_os(key) {
                    command.env(key, value);
                }
            }
            let child = command"""

ANCHOR_WEBGL_LIMITS = """pub fn apply() -> Result<()> {
    for (resource, ceiling) in [
        (libc::RLIMIT_AS, 1024 * 1024 * 1024),
        (libc::RLIMIT_CPU, 5),"""

NEW_WEBGL_LIMITS = """const DEFAULT_AS_MIB: u64 = 6144;
const DEFAULT_CPU_SECONDS: u64 = 120;

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

// The upstream 1 GiB address-space cap is below what SwiftShader reserves
// (ANGLE + Vulkan + a >=192 MiB arena per worker thread): its allocator gets
// NULL from mmap and the Subzero JIT then segfaults on the first draw.
pub fn apply() -> Result<()> {
    let as_bytes = env_u64("OBSCURA_WEBGL_AS_MIB", DEFAULT_AS_MIB) * 1024 * 1024;
    let cpu_seconds = env_u64("OBSCURA_WEBGL_CPU_SECONDS", DEFAULT_CPU_SECONDS);
    for (resource, ceiling) in [
        (libc::RLIMIT_AS, as_bytes),
        (libc::RLIMIT_CPU, cpu_seconds),"""

ANCHOR_WEBGL_LIMITS_TEST = """        assert!(actual.rlim_cur <= 5 && actual.rlim_max <= 5);"""

NEW_WEBGL_LIMITS_TEST = """        assert!(
            actual.rlim_cur <= super::DEFAULT_CPU_SECONDS
                && actual.rlim_max <= super::DEFAULT_CPU_SECONDS
        );"""

WEBGL_LIMITS_PATCHES = [
    ("limits", ANCHOR_WEBGL_LIMITS, NEW_WEBGL_LIMITS),
    ("limits test", ANCHOR_WEBGL_LIMITS_TEST, NEW_WEBGL_LIMITS_TEST),
]

WEBGL_SANDBOX_PATCHES = [
    ("sandbox_for", ANCHOR_WEBGL_SANDBOX_FN, NEW_WEBGL_SANDBOX_FN),
    ("sandbox_args", ANCHOR_WEBGL_SANDBOX_ARGS, NEW_WEBGL_SANDBOX_ARGS),
]

# Shared WebGL helper: instead of one SwiftShader process per context, the
# first context starts one shared graphics helper that listens on an abstract
# Unix socket; every context then talks to it through a tiny relay process
# speaking the unchanged stdin/stdout session protocol. Only enabled for the
# unsandboxed software path (abstract sockets do not cross bwrap's netns).
ANCHOR_HELPER_SERVE = """fn serve_session(directory: &Path, radv: bool) -> Result<()> {
    use obscura_webgl::protocol::{Batch, Command, GL_ERRORS, MAX_REQUEST_BYTES};
    use std::io::{Read, Write};
    #[cfg(target_os = "linux")]
    limits::apply()?;
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    let mut header = [0; 12];"""

NEW_HELPER_SERVE = """fn serve_session(directory: &Path, radv: bool) -> Result<()> {
    #[cfg(target_os = "linux")]
    limits::apply()?;
    let input = std::io::stdin().lock();
    let output = std::io::stdout().lock();
    serve_stream(directory, radv, input, output)
}

#[cfg(target_os = "linux")]
fn serve_pool(directory: &Path, socket: &str) -> Result<()> {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixListener};
    limits::apply()?;
    let address = SocketAddr::from_abstract_name(socket.as_bytes())?;
    let listener = UnixListener::bind_addr(&address)?;
    let active = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let last = std::sync::Arc::new(std::sync::Mutex::new(std::time::Instant::now()));
    {
        let active = active.clone();
        let last = last.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(15));
            let idle = active.load(std::sync::atomic::Ordering::SeqCst) == 0
                && last
                    .lock()
                    .map_or(true, |instant| instant.elapsed() > std::time::Duration::from_secs(90));
            if idle {
                std::process::exit(0);
            }
        });
    }
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let directory = directory.to_path_buf();
        let active = active.clone();
        let last = last.clone();
        active.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut instant) = last.lock() {
            *instant = std::time::Instant::now();
        }
        std::thread::spawn(move || {
            if let Err(error) = serve_stream(&directory, false, &stream, &stream) {
                eprintln!("shared graphics session failed: {error:#}");
            }
            active.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
            if let Ok(mut instant) = last.lock() {
                *instant = std::time::Instant::now();
            }
        });
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn run_relay(directory: &Path, socket: &str) -> Result<()> {
    let _ = directory;
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixStream};
    let address = SocketAddr::from_abstract_name(socket.as_bytes())?;
    let mut stream = UnixStream::connect_addr(&address)?;
    let mut reader = stream.try_clone()?;
    let writer = std::thread::spawn(move || {
        let stdin = std::io::stdin();
        let mut input = stdin.lock();
        let _ = std::io::copy(&mut input, &mut stream);
        let _ = stream.shutdown(std::net::Shutdown::Write);
    });
    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    let mut buffer = [0u8; 65536];
    loop {
        match std::io::Read::read(&mut reader, &mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(length) => {
                if std::io::Write::write_all(&mut output, &buffer[..length]).is_err() {
                    break;
                }
                let _ = std::io::Write::flush(&mut output);
            }
        }
    }
    let _ = writer.join();
    Ok(())
}

fn serve_stream<R: std::io::Read, W: std::io::Write>(
    directory: &Path,
    radv: bool,
    mut input: R,
    mut output: W,
) -> Result<()> {
    use obscura_webgl::protocol::{Batch, Command, GL_ERRORS, MAX_REQUEST_BYTES};
    use std::io::{Read, Write};
    let mut header = [0; 12];"""

ANCHOR_HELPER_RUN = """fn run() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 3"""

NEW_HELPER_RUN = """fn run() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 5 && args[1] == "--runtime-dir" && args[3] == "--socket" {
        if args[0] == "--serve" {
            #[cfg(target_os = "linux")]
            {
                return serve_pool(Path::new(&args[2]), &args[4].to_string_lossy());
            }
        }
        if args[0] == "--relay" {
            #[cfg(target_os = "linux")]
            {
                return run_relay(Path::new(&args[2]), &args[4].to_string_lossy());
            }
        }
    }
    if args.len() != 3"""

ANCHOR_HELPER_SECCOMP = """        libc::SYS_writev,
        libc::SYS_close,"""
NEW_HELPER_SECCOMP = """        libc::SYS_writev,
        libc::SYS_sendto,
        libc::SYS_recvfrom,
        libc::SYS_shutdown,
        libc::SYS_accept,
        libc::SYS_accept4,
        libc::SYS_prlimit64,
        libc::SYS_newfstatat,
        libc::SYS_readlinkat,
        libc::SYS_readlink,
        libc::SYS_statx,
        libc::SYS_close,"""

ANCHOR_HELPER_SINGLE_CONTEXT = """        ensure!(
            CONTEXT_ACTIVE
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .is_ok(),
            "this helper already owns a graphics context"
        );
        let lease = Lease;"""
NEW_HELPER_SINGLE_CONTEXT = """        // Multiple contexts may share this helper when sessions are multiplexed.
        let lease = Lease;"""

ANCHOR_HELPER_PATCHES = [
    ("helper serve", ANCHOR_HELPER_SERVE, NEW_HELPER_SERVE),
    ("helper run", ANCHOR_HELPER_RUN, NEW_HELPER_RUN),
]
HELPER_SECCOMP_PATCHES = [("helper seccomp sockets", ANCHOR_HELPER_SECCOMP, NEW_HELPER_SECCOMP)]
HELPER_MULTI_CONTEXT_PATCHES = [("helper multi context", ANCHOR_HELPER_SINGLE_CONTEXT, NEW_HELPER_SINGLE_CONTEXT)]
HELPER_SECCOMP_MARKERS = ("SYS_sendto",)
HELPER_MULTI_CONTEXT_MARKERS = ("Multiple contexts may share this helper",)
SHARED_HELPER_MARKERS = ("serve_pool",)
SHARED_POOL_MARKERS = ("shared_pool_socket",)

ANCHOR_SHARED_POOL = """struct OwnedChild {
    child: Child,
    reaped: bool,
}"""

NEW_SHARED_POOL = """static SHARED_WEBGL_POOL: std::sync::OnceLock<std::sync::Mutex<Option<SharedHelper>>> =
    std::sync::OnceLock::new();

struct SharedHelper {
    child: OwnedChild,
    socket: String,
}

fn shared_pool_socket(helper: &Path, runtime: &Path) -> Result<String> {
    use std::os::linux::net::SocketAddrExt;
    let cell = SHARED_WEBGL_POOL.get_or_init(|| std::sync::Mutex::new(None));
    let mut guard = cell
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(pool) = guard.as_mut() {
        let alive = pool.child.child.try_wait().ok().flatten().is_none();
        if alive {
            return Ok(pool.socket.clone());
        }
        *guard = None;
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let socket = format!("obscura-webgl-{}-{}", std::process::id(), nanos as u32);
    let mut command = Command::new(helper);
    command
        .args(["--serve", "--runtime-dir"])
        .arg(runtime)
        .args(["--socket", &socket]);
    command
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    let as_mib = std::env::var("OBSCURA_WEBGL_AS_MIB")
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .unwrap_or(0)
        .max(6144);
    command.env("OBSCURA_WEBGL_AS_MIB", as_mib.to_string());
    command.env("OBSCURA_WEBGL_CPU_SECONDS", "86400");
    let child = command.spawn().context("start shared graphics helper")?;
    let child = OwnedChild {
        child,
        reaped: false,
    };
    let deadline = Instant::now() + Duration::from_secs(10);
    let address = std::os::unix::net::SocketAddr::from_abstract_name(socket.as_bytes())?;
    loop {
        if std::os::unix::net::UnixStream::connect_addr(&address).is_ok() {
            break;
        }
        ensure!(
            Instant::now() < deadline,
            "shared graphics helper did not start"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    *guard = Some(SharedHelper {
        child,
        socket: socket.clone(),
    });
    Ok(socket)
}

struct OwnedChild {
    child: Child,
    reaped: bool,
}"""

ANCHOR_POOL_LAUNCH = NEW_WEBGL_SANDBOX_ARGS

NEW_POOL_LAUNCH = """            let pooled = if gpu.is_none()
                && std::env::var_os("OBSCURA_WEBGL_UNSANDBOXED").is_some_and(|value| value == "1")
                && std::env::var_os("OBSCURA_WEBGL_SHARED").is_some_and(|value| value == "1")
            {
                shared_pool_socket(&helper, &runtime).ok()
            } else {
                None
            };
            let mut command = if let Some(socket) = pooled.as_deref() {
                let mut command = Command::new(&helper);
                command.args(["--relay", "--runtime-dir"]).arg(&runtime);
                command.args(["--socket", socket]);
                command
            } else {
                sandbox_for(&helper, &runtime, gpu)
            };
            let mode = if gpu.is_some() { "--session-radv" } else { "--session" };
            if pooled.is_none()
                && (gpu.is_some()
                    || std::env::var_os("OBSCURA_WEBGL_UNSANDBOXED").map_or(true, |value| value != "1"))
            {
                command.args([mode, "--runtime-dir", "/runtime"]);
            }
            command.env_clear();
            for key in ["OBSCURA_WEBGL_AS_MIB", "OBSCURA_WEBGL_CPU_SECONDS"] {
                if let Some(value) = std::env::var_os(key) {
                    command.env(key, value);
                }
            }
            let child = command"""


SHARED_POOL_PATCHES = [
    ("shared pool", ANCHOR_SHARED_POOL, NEW_SHARED_POOL),
    ("shared launch", ANCHOR_POOL_LAUNCH, NEW_POOL_LAUNCH),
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
WEBGL_LIMITS_MARKERS = ("OBSCURA_WEBGL_AS_MIB",)

WEBAPI_SURFACE = r'''/* ==== obscura web API surface: Permissions / caches / Trusted Types / secure context /
   service workers / media devices / battery / gamepads / WebAuthn / storage / clipboard ==== */
(function _obscuraWebApiSurface() {
  var g = globalThis;

  function _wTag(proto, name) {
    try { Object.defineProperty(proto, Symbol.toStringTag, { value: name, configurable: true }); } catch (e) {}
  }
  function _wGetter(proto, name, getter) {
    _markNativeGetter(getter, name);
    Object.defineProperty(proto, name, { get: getter, set: undefined, enumerable: true, configurable: true });
  }
  function _wAccessor(proto, name, getter, setter) {
    _markNativeGetter(getter, name);
    _markNativeSetter(setter, name);
    Object.defineProperty(proto, name, { get: getter, set: setter, enumerable: true, configurable: true });
  }
  function _wMethod(proto, name, fn) {
    _markNative(fn);
    Object.defineProperty(proto, name, { value: fn, writable: true, enumerable: true, configurable: true });
  }
  function _wStatic(ctor, name, fn) {
    _markNative(fn);
    Object.defineProperty(ctor, name, { value: fn, writable: true, enumerable: true, configurable: true });
  }
  function _wIllegal(name) {
    var fn = function () { throw new TypeError("Illegal constructor"); };
    try { Object.defineProperty(fn, 'name', { value: name, configurable: true }); } catch (e) {}
    return _markNative(fn);
  }
  function _wEventTarget(proto) {
    if (typeof EventTarget === 'function') Object.setPrototypeOf(proto, EventTarget.prototype);
  }
  function _wEventHandler(proto, slots, attr, type) {
    _wAccessor(proto, attr, function () { return slots.get(this)[attr] || null; }, function (fn) {
      var slot = slots.get(this);
      if (!slot) return;
      if (slot['_listener_' + attr]) this.removeEventListener(type, slot['_listener_' + attr]);
      slot['_listener_' + attr] = typeof fn === 'function' ? fn : null;
      slot[attr] = typeof fn === 'function' ? fn : null;
      if (slot['_listener_' + attr]) this.addEventListener(type, slot['_listener_' + attr]);
    });
  }

  /* ---- secure context ---- */
  function _obscuraIsSecure() {
    try {
      var loc = g.location;
      var proto = String(loc && loc.protocol || '');
      if (proto === 'https:' || proto === 'wss:' || proto === 'file:') return true;
      if (proto === 'http:' || proto === 'ws:') {
        var host = String(loc.hostname || '').toLowerCase();
        return host === 'localhost' || host === '127.0.0.1' || host === '[::1]' || host === '::1' ||
          /\.localhost$/.test(host) || /^127\.\d+\.\d+\.\d+$/.test(host);
      }
    } catch (e) {}
    return false;
  }
  try {
    if (!('isSecureContext' in g)) {
      var _secureGetter = function () { return _obscuraIsSecure(); };
      _markNativeGetter(_secureGetter, 'isSecureContext');
      Object.defineProperty(g, 'isSecureContext', { get: _secureGetter, enumerable: true, configurable: true });
    }
    var _coiGetter = function () { return false; };
    _markNativeGetter(_coiGetter, 'crossOriginIsolated');
    Object.defineProperty(g, 'crossOriginIsolated', { get: _coiGetter, enumerable: true, configurable: true });
  } catch (e) {}

  /* ---- Permissions API ---- */
  var _PERMISSION_NAMES = [
    'geolocation', 'notifications', 'midi', 'camera', 'microphone', 'background-sync',
    'persistent-storage', 'push', 'screen-wake-lock', 'payment-handler', 'storage-access',
    'window-management', 'clipboard-read', 'clipboard-write', 'display-capture',
    'idle-detection', 'local-fonts', 'accelerometer', 'gyroscope', 'magnetometer'
  ];
  var _permSlots = new WeakMap();
  function PermissionStatus() { throw new TypeError("Illegal constructor"); }
  _wEventTarget(PermissionStatus.prototype);
  _wTag(PermissionStatus.prototype, 'PermissionStatus');
  _wGetter(PermissionStatus.prototype, 'state', function () { return _permSlots.get(this).state; });
  _wGetter(PermissionStatus.prototype, 'name', function () { return _permSlots.get(this).name; });
  _wEventHandler(PermissionStatus.prototype, _permSlots, 'onchange', 'change');
  _wMethod(PermissionStatus.prototype, 'addEventListener', function addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); });
  _wMethod(PermissionStatus.prototype, 'removeEventListener', function removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); });
  _wMethod(PermissionStatus.prototype, 'dispatchEvent', function dispatchEvent(event) { return _eventTargetDispatch(this, event, true); });
  g.PermissionStatus = _markNative(PermissionStatus);

  function _makePermissionStatus(name, state) {
    var status = Object.create(PermissionStatus.prototype);
    _permSlots.set(status, { name: name, state: state, onchange: null });
    return status;
  }
  function _permissionStateFor(name) {
    if (name === 'notifications') {
      var permission = g.Notification && g.Notification.permission;
      return permission === 'granted' || permission === 'denied' ? permission : 'prompt';
    }
    return 'prompt';
  }
  function Permissions() { throw new TypeError("Illegal constructor"); }
  _wTag(Permissions.prototype, 'Permissions');
  _wMethod(Permissions.prototype, 'query', function query(descriptor) {
    if (descriptor === null || typeof descriptor !== 'object') {
      return Promise.reject(new TypeError("Failed to execute 'query' on 'Permissions': The provided value is not of type 'PermissionDescriptor'."));
    }
    var name = descriptor.name;
    if (typeof name !== 'string') {
      return Promise.reject(new TypeError("Failed to execute 'query' on 'Permissions': Failed to read the 'name' property from 'PermissionDescriptor': Required member is undefined."));
    }
    if (_PERMISSION_NAMES.indexOf(name) < 0) {
      return Promise.reject(new TypeError("Failed to execute 'query' on 'Permissions': '" + name + "' is not a valid enum value of type PermissionName."));
    }
    return Promise.resolve(_makePermissionStatus(name, _permissionStateFor(name)));
  });
  g.Permissions = _markNative(Permissions);
  var _permissionsInstance = Object.create(Permissions.prototype);
  try { Object.defineProperty(g.navigator, 'permissions', { value: _permissionsInstance, writable: true, enumerable: true, configurable: true }); } catch (e) {}

  /* ---- CacheStorage (caches) ---- */
  var _cacheStores = null;
  function _cacheMap() { if (_cacheStores === null) _cacheStores = new Map(); return _cacheStores; }
  function _cacheKeyString(input, options) {
    var url = typeof input === 'string' ? input : (input && typeof input.url === 'string' ? input.url : String(input));
    if (options && options.ignoreSearch) { var q = url.indexOf('?'); if (q >= 0) url = url.slice(0, q); }
    return url;
  }
  function Cache() { throw new TypeError("Illegal constructor"); }
  _wTag(Cache.prototype, 'Cache');
  var _cacheNames = new WeakMap();
  _wGetter(Cache.prototype, 'name', function () { return _cacheNames.get(this); });
  function _cacheBucket(name) {
    var stores = _cacheMap();
    var bucket = stores.get(name);
    if (!bucket) { bucket = new Map(); stores.set(name, bucket); }
    return bucket;
  }
  function _cacheResultFor(bucket, request, options) {
    if (request === undefined) return Array.from(bucket.values());
    var wanted = _cacheKeyString(request, options);
    var exact = bucket.get(wanted);
    if (exact) return [exact];
    return [];
  }
  _wMethod(Cache.prototype, 'match', function match(request, options) {
    var bucket = _cacheBucket(_cacheNames.get(this));
    var entry = _cacheResultFor(bucket, request, options)[0];
    return Promise.resolve(entry === undefined ? undefined : (typeof entry.clone === 'function' ? entry.clone() : entry));
  });
  _wMethod(Cache.prototype, 'matchAll', function matchAll(request, options) {
    var bucket = _cacheBucket(_cacheNames.get(this));
    return Promise.resolve(_cacheResultFor(bucket, request, options).map(function (entry) {
      return typeof entry.clone === 'function' ? entry.clone() : entry;
    }));
  });
  _wMethod(Cache.prototype, 'put', function put(request, response) {
    if (!response || typeof response !== 'object') {
      return Promise.reject(new TypeError("Failed to execute 'put' on 'Cache': parameter 2 is not of type 'Response'."));
    }
    var bucket = _cacheBucket(_cacheNames.get(this));
    var key = _cacheKeyString(request);
    var stored = response;
    try { if (typeof response.clone === 'function') stored = response.clone(); } catch (e) {}
    bucket.set(key, stored);
    return Promise.resolve();
  });
  _wMethod(Cache.prototype, 'delete', function (request, options) {
    var bucket = _cacheBucket(_cacheNames.get(this));
    var key = _cacheKeyString(request, options);
    return Promise.resolve(bucket.delete(key));
  });
  _wMethod(Cache.prototype, 'keys', function (request, options) {
    var bucket = _cacheBucket(_cacheNames.get(this));
    var keys = Array.from(bucket.keys());
    if (request !== undefined) {
      var wanted = _cacheKeyString(request, options);
      keys = keys.indexOf(wanted) >= 0 ? [wanted] : [];
    }
    var RequestCtor = g.Request;
    return Promise.resolve(keys.map(function (url) {
      try { if (typeof RequestCtor === 'function') return new RequestCtor(url); } catch (e) {}
      return url;
    }));
  });
  _wMethod(Cache.prototype, 'add', function add(request) {
    return this.addAll([request]);
  });
  _wMethod(Cache.prototype, 'addAll', function addAll(requests) {
    var self = this;
    var list = Array.from(requests || []);
    if (typeof g.fetch !== 'function') return Promise.reject(new TypeError("Failed to execute 'addAll' on 'Cache': fetch is unavailable."));
    return Promise.all(list.map(function (request) {
      var url = _cacheKeyString(request);
      return g.fetch(request).then(function (response) {
        if (!response || (response.status !== undefined && (response.status < 200 || response.status > 299))) {
          throw new TypeError("Failed to execute 'addAll' on 'Cache': Request failed");
        }
        return self.put(url, response);
      });
    })).then(function () { return undefined; });
  });
  g.Cache = _markNative(Cache);
  function CacheStorage() { throw new TypeError("Illegal constructor"); }
  _wTag(CacheStorage.prototype, 'CacheStorage');
  function _makeCacheHandle(name) {
    var handle = Object.create(Cache.prototype);
    _cacheNames.set(handle, name);
    return handle;
  }
  _wMethod(CacheStorage.prototype, 'open', function open(name) {
    var key = String(name);
    var stores = _cacheMap();
    if (!stores.has(key)) stores.set(key, new Map());
    return Promise.resolve(_makeCacheHandle(key));
  });
  _wMethod(CacheStorage.prototype, 'has', function has(name) {
    return Promise.resolve(_cacheMap().has(String(name)));
  });
  _wMethod(CacheStorage.prototype, 'delete', function (name) {
    return Promise.resolve(_cacheMap().delete(String(name)));
  });
  _wMethod(CacheStorage.prototype, 'keys', function keys() {
    return Promise.resolve(Array.from(_cacheMap().keys()));
  });
  _wMethod(CacheStorage.prototype, 'match', function match(request, options) {
    var stores = _cacheMap();
    var entries = [];
    stores.forEach(function (bucket) {
      _cacheResultFor(bucket, request, options).forEach(function (entry) { entries.push(entry); });
    });
    var first = entries[0];
    return Promise.resolve(first === undefined ? undefined : (typeof first.clone === 'function' ? first.clone() : first));
  });
  g.CacheStorage = _markNative(CacheStorage);
  var _cachesInstance = Object.create(CacheStorage.prototype);
  try {
    var _cachesGetter = function () { return _obscuraIsSecure() ? _cachesInstance : undefined; };
    _markNativeGetter(_cachesGetter, 'caches');
    Object.defineProperty(g, 'caches', { get: _cachesGetter, enumerable: true, configurable: true });
  } catch (e) {}

  /* ---- Trusted Types ---- */
  var _trustedValues = new WeakMap();
  function _trustedValueProto(name) {
    var Ctor = _wIllegal(name);
    _wMethod(Ctor.prototype, 'toString', function toString() { return _trustedValues.get(this) || ''; });
    _wMethod(Ctor.prototype, 'toJSON', function toJSON() { return _trustedValues.get(this) || ''; });
    _wGetter(Ctor.prototype, 'length', function () { return (_trustedValues.get(this) || '').length; });
    _wTag(Ctor.prototype, name);
    g[name] = Ctor;
    return Ctor;
  }
  var TrustedHTML = _trustedValueProto('TrustedHTML');
  var TrustedScript = _trustedValueProto('TrustedScript');
  var TrustedScriptURL = _trustedValueProto('TrustedScriptURL');
  var TrustedURL = _trustedValueProto('TrustedURL');
  function _makeTrusted(Ctor, value) {
    var obj = Object.create(Ctor.prototype);
    _trustedValues.set(obj, String(value));
    return obj;
  }
  var _trustedPolicySlots = new WeakMap();
  var _trustedPolicies = null;
  var _ttDefaultPolicy = null;
  var _ttEmptyHTML = null;
  var _ttEmptyScript = null;
  function _trustedPolicyMap() { if (_trustedPolicies === null) _trustedPolicies = new Map(); return _trustedPolicies; }
  function _trustedHook(policy, hook, args) {
    var slot = _trustedPolicySlots.get(policy);
    var rules = slot && slot.rules;
    var fn = rules && rules[hook];
    var value = args.length ? String(args[0]) : '';
    if (typeof fn === 'function') value = String(fn.apply(rules, args));
    else if (args.length > 1 && args[1] && typeof args[1] === 'object' && typeof args[1].toString === 'function') value = String(args[0]);
    return value;
  }
  function TrustedTypePolicy() { throw new TypeError("Illegal constructor"); }
  _wTag(TrustedTypePolicy.prototype, 'TrustedTypePolicy');
  _wGetter(TrustedTypePolicy.prototype, 'name', function () { return _trustedPolicySlots.get(this).name; });
  _wMethod(TrustedTypePolicy.prototype, 'createHTML', function createHTML() {
    if (!arguments.length) throw new TypeError("Failed to execute 'createHTML' on 'TrustedTypePolicy': 1 argument required, but only 0 present.");
    return _makeTrusted(TrustedHTML, _trustedHook(this, 'createHTML', arguments));
  });
  _wMethod(TrustedTypePolicy.prototype, 'createScript', function createScript() {
    if (!arguments.length) throw new TypeError("Failed to execute 'createScript' on 'TrustedTypePolicy': 1 argument required, but only 0 present.");
    return _makeTrusted(TrustedScript, _trustedHook(this, 'createScript', arguments));
  });
  _wMethod(TrustedTypePolicy.prototype, 'createScriptURL', function createScriptURL() {
    if (!arguments.length) throw new TypeError("Failed to execute 'createScriptURL' on 'TrustedTypePolicy': 1 argument required, but only 0 present.");
    return _makeTrusted(TrustedScriptURL, _trustedHook(this, 'createScriptURL', arguments));
  });
  _wMethod(TrustedTypePolicy.prototype, 'createURL', function createURL() {
    if (!arguments.length) throw new TypeError("Failed to execute 'createURL' on 'TrustedTypePolicy': 1 argument required, but only 0 present.");
    return _makeTrusted(TrustedURL, _trustedHook(this, 'createURL', arguments));
  });
  g.TrustedTypePolicy = _markNative(TrustedTypePolicy);
  function TrustedTypePolicyFactory() { throw new TypeError("Illegal constructor"); }
  _wTag(TrustedTypePolicyFactory.prototype, 'TrustedTypePolicyFactory');
  _wMethod(TrustedTypePolicyFactory.prototype, 'createPolicy', function createPolicy(name, rules) {
    var policyName = String(name);
    if (!policyName) throw new TypeError("Failed to execute 'createPolicy' on 'TrustedTypePolicyFactory': Policy name cannot be empty.");
    var map = _trustedPolicyMap();
    if (map.has(policyName)) throw new TypeError("Failed to execute 'createPolicy' on 'TrustedTypePolicyFactory': Policy with name '" + policyName + "' already exists.");
    if (rules !== undefined && (rules === null || typeof rules !== 'object')) {
      throw new TypeError("Failed to execute 'createPolicy' on 'TrustedTypePolicyFactory': The provided value is not of type 'TrustedTypePolicyOptions'.");
    }
    var policy = Object.create(TrustedTypePolicy.prototype);
    _trustedPolicySlots.set(policy, { name: policyName, rules: rules || {} });
    map.set(policyName, policy);
    if (rules && rules.default && typeof rules.default === 'object' && _ttDefaultPolicy === null) _ttDefaultPolicy = policy;
    return policy;
  });
  _wGetter(TrustedTypePolicyFactory.prototype, 'defaultPolicy', function () { return _ttDefaultPolicy; });
  _wGetter(TrustedTypePolicyFactory.prototype, 'emptyHTML', function () {
    if (_ttEmptyHTML === null) _ttEmptyHTML = _makeTrusted(TrustedHTML, '');
    return _ttEmptyHTML;
  });
  _wGetter(TrustedTypePolicyFactory.prototype, 'emptyScript', function () {
    if (_ttEmptyScript === null) _ttEmptyScript = _makeTrusted(TrustedScript, '');
    return _ttEmptyScript;
  });
  _wMethod(TrustedTypePolicyFactory.prototype, 'isHTML', function isHTML(value) { return !!value && Object.getPrototypeOf(value) === TrustedHTML.prototype; });
  _wMethod(TrustedTypePolicyFactory.prototype, 'isScript', function isScript(value) { return !!value && Object.getPrototypeOf(value) === TrustedScript.prototype; });
  _wMethod(TrustedTypePolicyFactory.prototype, 'isScriptURL', function isScriptURL(value) { return !!value && Object.getPrototypeOf(value) === TrustedScriptURL.prototype; });
  _wMethod(TrustedTypePolicyFactory.prototype, 'isURL', function isURL(value) { return !!value && Object.getPrototypeOf(value) === TrustedURL.prototype; });
  _wMethod(TrustedTypePolicyFactory.prototype, 'getPropertyType', function getPropertyType() { return null; });
  _wMethod(TrustedTypePolicyFactory.prototype, 'getAttributeType', function getAttributeType() { return null; });
  _wMethod(TrustedTypePolicyFactory.prototype, 'getPolicyNames', function getPolicyNames() { return Array.from(_trustedPolicyMap().keys()); });
  g.TrustedTypePolicyFactory = _markNative(TrustedTypePolicyFactory);
  var _trustedTypesInstance = Object.create(TrustedTypePolicyFactory.prototype);
  try {
    var _trustedTypesGetter = function () { return _obscuraIsSecure() ? _trustedTypesInstance : undefined; };
    _markNativeGetter(_trustedTypesGetter, 'trustedTypes');
    Object.defineProperty(g, 'trustedTypes', { get: _trustedTypesGetter, enumerable: true, configurable: true });
  } catch (e) {}

  /* ---- Service workers ---- */
  var _swSlots = new WeakMap();
  function ServiceWorker() { throw new TypeError("Illegal constructor"); }
  _wEventTarget(ServiceWorker.prototype);
  _wTag(ServiceWorker.prototype, 'ServiceWorker');
  _wGetter(ServiceWorker.prototype, 'scriptURL', function () { return _swSlots.get(this).scriptURL || ''; });
  _wGetter(ServiceWorker.prototype, 'state', function () { return _swSlots.get(this).state || 'activated'; });
  _wEventHandler(ServiceWorker.prototype, _swSlots, 'onstatechange', 'statechange');
  _wMethod(ServiceWorker.prototype, 'postMessage', function postMessage() {});
  _wMethod(ServiceWorker.prototype, 'addEventListener', function addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); });
  _wMethod(ServiceWorker.prototype, 'removeEventListener', function removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); });
  _wMethod(ServiceWorker.prototype, 'dispatchEvent', function dispatchEvent(event) { return _eventTargetDispatch(this, event, true); });
  g.ServiceWorker = _markNative(ServiceWorker);

  function PushManager() { throw new TypeError("Illegal constructor"); }
  _wTag(PushManager.prototype, 'PushManager');
  _wMethod(PushManager.prototype, 'getSubscription', function getSubscription() { return Promise.resolve(null); });
  _wMethod(PushManager.prototype, 'permissionState', function permissionState() { return Promise.resolve('prompt'); });
  _wMethod(PushManager.prototype, 'subscribe', function subscribe() { return Promise.reject(new DOMException('Registration failed - push service error', 'AbortError')); });
  g.PushManager = _markNative(PushManager);
  var _pushManagerInstance = Object.create(PushManager.prototype);

  function ServiceWorkerRegistration() { throw new TypeError("Illegal constructor"); }
  _wEventTarget(ServiceWorkerRegistration.prototype);
  _wTag(ServiceWorkerRegistration.prototype, 'ServiceWorkerRegistration');
  _wGetter(ServiceWorkerRegistration.prototype, 'installing', function () { return null; });
  _wGetter(ServiceWorkerRegistration.prototype, 'waiting', function () { return null; });
  _wGetter(ServiceWorkerRegistration.prototype, 'active', function () { return null; });
  _wGetter(ServiceWorkerRegistration.prototype, 'scope', function () { return (g.location && g.location.origin ? g.location.origin : '') + '/'; });
  _wGetter(ServiceWorkerRegistration.prototype, 'updateViaCache', function () { return 'imports'; });
  _wGetter(ServiceWorkerRegistration.prototype, 'navigationPreload', function () { return null; });
  _wGetter(ServiceWorkerRegistration.prototype, 'pushManager', function () { return _pushManagerInstance; });
  _wGetter(ServiceWorkerRegistration.prototype, 'onupdatefound', function () { return null; });
  _wMethod(ServiceWorkerRegistration.prototype, 'update', function update() { return Promise.resolve(this); });
  _wMethod(ServiceWorkerRegistration.prototype, 'unregister', function unregister() { return Promise.resolve(true); });
  _wMethod(ServiceWorkerRegistration.prototype, 'showNotification', function showNotification() { return Promise.reject(new TypeError('No notification permission has been granted for this origin.')); });
  _wMethod(ServiceWorkerRegistration.prototype, 'getNotifications', function getNotifications() { return Promise.resolve([]); });
  _wMethod(ServiceWorkerRegistration.prototype, 'addEventListener', function addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); });
  _wMethod(ServiceWorkerRegistration.prototype, 'removeEventListener', function removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); });
  _wMethod(ServiceWorkerRegistration.prototype, 'dispatchEvent', function dispatchEvent(event) { return _eventTargetDispatch(this, event, true); });
  g.ServiceWorkerRegistration = _markNative(ServiceWorkerRegistration);

  function ServiceWorkerContainer() { throw new TypeError("Illegal constructor"); }
  _wEventTarget(ServiceWorkerContainer.prototype);
  _wTag(ServiceWorkerContainer.prototype, 'ServiceWorkerContainer');
  var _swReadyPromise = null;
  _wGetter(ServiceWorkerContainer.prototype, 'ready', function () {
    if (_swReadyPromise === null) _swReadyPromise = new Promise(function () {});
    return _swReadyPromise;
  });
  _wGetter(ServiceWorkerContainer.prototype, 'controller', function () { return null; });
  _wAccessor(ServiceWorkerContainer.prototype, 'oncontrollerchange',
    function () { return this._oncontrollerchange || null; },
    function (fn) { this._oncontrollerchange = typeof fn === 'function' ? fn : null; });
  _wAccessor(ServiceWorkerContainer.prototype, 'onmessage',
    function () { return this._onmessage || null; },
    function (fn) { this._onmessage = typeof fn === 'function' ? fn : null; });
  _wAccessor(ServiceWorkerContainer.prototype, 'onmessageerror',
    function () { return this._onmessageerror || null; },
    function (fn) { this._onmessageerror = typeof fn === 'function' ? fn : null; });
  _wMethod(ServiceWorkerContainer.prototype, 'register', function register(scriptURL, options) {
    try { new URL(String(scriptURL), g.location && g.location.href ? g.location.href : undefined); }
    catch (e) { return Promise.reject(new TypeError("Failed to execute 'register' on 'ServiceWorkerContainer': The provided value cannot be parsed as a URL.")); }
    if (!_obscuraIsSecure()) return Promise.reject(new DOMException('The operation is insecure.', 'SecurityError'));
    return Promise.reject(new DOMException('Failed to register a ServiceWorker: ServiceWorker script evaluation failed', 'AbortError'));
  });
  _wMethod(ServiceWorkerContainer.prototype, 'getRegistration', function getRegistration() { return Promise.resolve(undefined); });
  _wMethod(ServiceWorkerContainer.prototype, 'getRegistrations', function getRegistrations() { return Promise.resolve([]); });
  _wMethod(ServiceWorkerContainer.prototype, 'startMessages', function startMessages() {});
  _wMethod(ServiceWorkerContainer.prototype, 'addEventListener', function addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); });
  _wMethod(ServiceWorkerContainer.prototype, 'removeEventListener', function removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); });
  _wMethod(ServiceWorkerContainer.prototype, 'dispatchEvent', function dispatchEvent(event) { return _eventTargetDispatch(this, event, true); });
  g.ServiceWorkerContainer = _markNative(ServiceWorkerContainer);
  var _serviceWorkerContainer = Object.create(ServiceWorkerContainer.prototype);
  try { Object.defineProperty(g.navigator, 'serviceWorker', { value: _serviceWorkerContainer, writable: true, enumerable: true, configurable: true }); } catch (e) {}

  /* ---- MediaDevices & media interfaces ---- */
  var _mediaDeviceSlots = new WeakMap();
  function MediaDeviceInfo() { throw new TypeError("Illegal constructor"); }
  _wTag(MediaDeviceInfo.prototype, 'MediaDeviceInfo');
  ['deviceId', 'kind', 'label', 'groupId'].forEach(function (key) {
    _wGetter(MediaDeviceInfo.prototype, key, function () { return _mediaDeviceSlots.get(this)[key]; });
  });
  _wMethod(MediaDeviceInfo.prototype, 'toJSON', function toJSON() {
    var s = _mediaDeviceSlots.get(this);
    return { deviceId: s.deviceId, kind: s.kind, label: s.label, groupId: s.groupId };
  });
  g.MediaDeviceInfo = _markNative(MediaDeviceInfo);
  function InputDeviceInfo() { throw new TypeError("Illegal constructor"); }
  Object.setPrototypeOf(InputDeviceInfo.prototype, MediaDeviceInfo.prototype);
  _wTag(InputDeviceInfo.prototype, 'InputDeviceInfo');
  _wMethod(InputDeviceInfo.prototype, 'getCapabilities', function getCapabilities() { return { deviceId: _mediaDeviceSlots.get(this).deviceId }; });
  g.InputDeviceInfo = _markNative(InputDeviceInfo);
  function _makeMediaDevice(info) {
    var proto = (info.kind === 'audioinput' || info.kind === 'videoinput') ? InputDeviceInfo.prototype : MediaDeviceInfo.prototype;
    var obj = Object.create(proto);
    _mediaDeviceSlots.set(obj, info);
    return obj;
  }
  var _mediaDevicesSlots = new WeakMap();
  function MediaDevices() { throw new TypeError("Illegal constructor"); }
  _wEventTarget(MediaDevices.prototype);
  _wTag(MediaDevices.prototype, 'MediaDevices');
  _wMethod(MediaDevices.prototype, 'enumerateDevices', function enumerateDevices() {
    return Promise.resolve([
      { deviceId: 'default', kind: 'audioinput', label: '', groupId: 'default' },
      { deviceId: 'comms', kind: 'audioinput', label: '', groupId: 'comms' },
      { deviceId: 'default', kind: 'audiooutput', label: '', groupId: 'default' },
      { deviceId: '', kind: 'videoinput', label: '', groupId: '' }
    ].map(_makeMediaDevice));
  });
  _wMethod(MediaDevices.prototype, 'getUserMedia', function getUserMedia() {
    return Promise.reject(new DOMException('Permission denied', 'NotAllowedError'));
  });
  _wMethod(MediaDevices.prototype, 'getDisplayMedia', function getDisplayMedia() {
    return Promise.reject(new DOMException('Permission denied', 'NotAllowedError'));
  });
  _wEventHandler(MediaDevices.prototype, _mediaDevicesSlots, 'ondevicechange', 'devicechange');
  _wMethod(MediaDevices.prototype, 'addEventListener', function addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); });
  _wMethod(MediaDevices.prototype, 'removeEventListener', function removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); });
  _wMethod(MediaDevices.prototype, 'dispatchEvent', function dispatchEvent(event) { return _eventTargetDispatch(this, event, true); });
  g.MediaDevices = _markNative(MediaDevices);
  var _mediaDevicesInstance = Object.create(MediaDevices.prototype);
  _mediaDevicesSlots.set(_mediaDevicesInstance, { ondevicechange: null });
  try { Object.defineProperty(g.navigator, 'mediaDevices', { value: _mediaDevicesInstance, writable: true, enumerable: true, configurable: true }); } catch (e) {}
  (function () {
    var trackSlots = new WeakMap();
    function MediaStreamTrack() { throw new TypeError("Illegal constructor"); }
    _wEventTarget(MediaStreamTrack.prototype);
    _wTag(MediaStreamTrack.prototype, 'MediaStreamTrack');
    _wGetter(MediaStreamTrack.prototype, 'kind', function () { return trackSlots.get(this) ? trackSlots.get(this).kind : 'audio'; });
    _wGetter(MediaStreamTrack.prototype, 'id', function () { return trackSlots.get(this) ? trackSlots.get(this).id : ''; });
    _wGetter(MediaStreamTrack.prototype, 'label', function () { return trackSlots.get(this) ? trackSlots.get(this).label : ''; });
    _wGetter(MediaStreamTrack.prototype, 'enabled', function () { return trackSlots.get(this) ? trackSlots.get(this).enabled : true; });
    _wGetter(MediaStreamTrack.prototype, 'muted', function () { return false; });
    _wGetter(MediaStreamTrack.prototype, 'readyState', function () { return trackSlots.get(this) ? trackSlots.get(this).readyState : 'live'; });
    _wMethod(MediaStreamTrack.prototype, 'stop', function stop() { if (trackSlots.get(this)) trackSlots.get(this).readyState = 'ended'; });
    _wMethod(MediaStreamTrack.prototype, 'clone', function clone() { return _makeTrack('audio', '', ''); });
    _wMethod(MediaStreamTrack.prototype, 'getCapabilities', function getCapabilities() { return {}; });
    _wMethod(MediaStreamTrack.prototype, 'getSettings', function getSettings() { return {}; });
    _wMethod(MediaStreamTrack.prototype, 'getConstraints', function getConstraints() { return {}; });
    _wMethod(MediaStreamTrack.prototype, 'applyConstraints', function applyConstraints() { return Promise.resolve(); });
    _wMethod(MediaStreamTrack.prototype, 'addEventListener', function addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); });
    _wMethod(MediaStreamTrack.prototype, 'removeEventListener', function removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); });
    _wMethod(MediaStreamTrack.prototype, 'dispatchEvent', function dispatchEvent(event) { return _eventTargetDispatch(this, event, true); });
    function _makeTrack(kind, id, label) {
      var track = Object.create(MediaStreamTrack.prototype);
      trackSlots.set(track, { kind: kind || 'audio', id: id || '', label: label || '', enabled: true, readyState: 'live' });
      return track;
    }
    g.MediaStreamTrack = _markNative(MediaStreamTrack);

    function MediaStream() { throw new TypeError("Illegal constructor"); }
    _wEventTarget(MediaStream.prototype);
    _wTag(MediaStream.prototype, 'MediaStream');
    var streamSlots = new WeakMap();
    _wGetter(MediaStream.prototype, 'id', function () { return streamSlots.get(this) ? streamSlots.get(this).id : ''; });
    _wGetter(MediaStream.prototype, 'active', function () { return true; });
    _wMethod(MediaStream.prototype, 'getTracks', function getTracks() { return []; });
    _wMethod(MediaStream.prototype, 'getAudioTracks', function getAudioTracks() { return []; });
    _wMethod(MediaStream.prototype, 'getVideoTracks', function getVideoTracks() { return []; });
    _wMethod(MediaStream.prototype, 'getTrackById', function getTrackById() { return null; });
    _wMethod(MediaStream.prototype, 'addTrack', function addTrack() {});
    _wMethod(MediaStream.prototype, 'removeTrack', function removeTrack() {});
    _wMethod(MediaStream.prototype, 'clone', function clone() { return _makeStream(); });
    _wMethod(MediaStream.prototype, 'addEventListener', function addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); });
    _wMethod(MediaStream.prototype, 'removeEventListener', function removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); });
    _wMethod(MediaStream.prototype, 'dispatchEvent', function dispatchEvent(event) { return _eventTargetDispatch(this, event, true); });
    function _makeStream() {
      var stream = Object.create(MediaStream.prototype);
      streamSlots.set(stream, { id: 'm' + Math.floor(_fpRand(900) * 1e9).toString(36) });
      return stream;
    }
    g.MediaStream = _markNative(MediaStream);
    function MediaStreamTrackEvent() { throw new TypeError("Illegal constructor"); }
    _wTag(MediaStreamTrackEvent.prototype, 'MediaStreamTrackEvent');
    g.MediaStreamTrackEvent = _markNative(MediaStreamTrackEvent);
  })();

  /* ---- Notification (replaces the minimal stub) ---- */
  var _notifSlots = new WeakMap();
  function Notification(title, options) {
    if (!new.target) throw new TypeError("Failed to construct 'Notification': Please use the 'new' operator, this DOM object constructor cannot be called as a function.");
    var opts = options && typeof options === 'object' ? options : {};
    _notifSlots.set(this, {
      title: String(title),
      body: opts.body == null ? '' : String(opts.body),
      icon: opts.icon == null ? '' : String(opts.icon),
      badge: opts.badge == null ? '' : String(opts.badge),
      tag: opts.tag == null ? '' : String(opts.tag),
      data: opts.data === undefined ? null : opts.data,
      silent: !!opts.silent,
      requireInteraction: !!opts.requireInteraction,
      dir: opts.dir || 'auto',
      lang: opts.lang == null ? '' : String(opts.lang),
      timestamp: opts.timestamp === undefined ? Date.now() : +opts.timestamp,
      actions: Array.isArray(opts.actions) ? opts.actions.slice() : [],
      onclick: null, onclose: null, onerror: null, onshow: null
    });
  }
  Object.setPrototypeOf(Notification.prototype, EventTarget.prototype);
  _wTag(Notification.prototype, 'Notification');
  ['title', 'body', 'icon', 'badge', 'tag', 'data', 'silent', 'requireInteraction', 'dir', 'lang', 'timestamp', 'actions'].forEach(function (key) {
    _wGetter(Notification.prototype, key, function () { var s = _notifSlots.get(this); return s ? s[key] : undefined; });
  });
  ['onclick', 'onclose', 'onerror', 'onshow'].forEach(function (attr) {
    _wAccessor(Notification.prototype, attr,
      function () { var s = _notifSlots.get(this); return s ? s[attr] : null; },
      function (fn) { var s = _notifSlots.get(this); if (s) s[attr] = typeof fn === 'function' ? fn : null; });
  });
  _wMethod(Notification.prototype, 'close', function close() {});
  _wMethod(Notification.prototype, 'addEventListener', function addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); });
  _wMethod(Notification.prototype, 'removeEventListener', function removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); });
  _wMethod(Notification.prototype, 'dispatchEvent', function dispatchEvent(event) { return _eventTargetDispatch(this, event, true); });
  Object.defineProperty(Notification, 'permission', { value: 'default', writable: true, enumerable: true, configurable: true });
  Object.defineProperty(Notification, 'maxActions', { value: 2, writable: false, enumerable: true, configurable: true });
  _wStatic(Notification, 'requestPermission', function requestPermission(callback) {
    var state = Notification.permission === 'granted' ? 'granted' : (Notification.permission === 'denied' ? 'denied' : 'default');
    var promise = Promise.resolve(state);
    if (typeof callback === 'function') promise.then(function (value) { callback(value); });
    return promise;
  });
  g.Notification = _markNative(Notification);

  /* ---- Battery ---- */
  var _batterySlots = new WeakMap();
  function BatteryManager() { throw new TypeError("Illegal constructor"); }
  _wEventTarget(BatteryManager.prototype);
  _wTag(BatteryManager.prototype, 'BatteryManager');
  ['charging', 'chargingTime', 'dischargingTime', 'level'].forEach(function (key) {
    _wGetter(BatteryManager.prototype, key, function () { return _batterySlots.get(this)[key]; });
  });
  ['onchargingchange', 'onchargingtimechange', 'ondischargingtimechange', 'onlevelchange'].forEach(function (attr) {
    _wAccessor(BatteryManager.prototype, attr,
      function () { var s = _batterySlots.get(this); return s ? s[attr] : null; },
      function (fn) { var s = _batterySlots.get(this); if (s) s[attr] = typeof fn === 'function' ? fn : null; });
  });
  _wMethod(BatteryManager.prototype, 'addEventListener', function addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); });
  _wMethod(BatteryManager.prototype, 'removeEventListener', function removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); });
  _wMethod(BatteryManager.prototype, 'dispatchEvent', function dispatchEvent(event) { return _eventTargetDispatch(this, event, true); });
  g.BatteryManager = _markNative(BatteryManager);
  var _batteryInstance = null;
  function _makeBattery() {
    var charging = _fp('batteryCharging');
    var battery = Object.create(BatteryManager.prototype);
    _batterySlots.set(battery, {
      charging: charging,
      chargingTime: charging ? 0 : Infinity,
      dischargingTime: charging ? Infinity : Math.floor(3600 + _fpRand(250) * 7200),
      level: _fp('batteryLevel'),
      onchargingchange: null, onchargingtimechange: null, ondischargingtimechange: null, onlevelchange: null
    });
    return battery;
  }
  try { Object.defineProperty(g.navigator, 'getBattery', { value: _markNative(function getBattery() { if (_batteryInstance === null) _batteryInstance = _makeBattery(); return Promise.resolve(_batteryInstance); }), writable: true, enumerable: true, configurable: true }); } catch (e) {}

  /* ---- Gamepads ---- */
  function Gamepad() { throw new TypeError("Illegal constructor"); }
  _wTag(Gamepad.prototype, 'Gamepad');
  _wGetter(Gamepad.prototype, 'id', function () { return ''; });
  _wGetter(Gamepad.prototype, 'index', function () { return -1; });
  _wGetter(Gamepad.prototype, 'connected', function () { return false; });
  _wGetter(Gamepad.prototype, 'timestamp', function () { return 0; });
  _wGetter(Gamepad.prototype, 'mapping', function () { return 'xr-standard'; });
  _wGetter(Gamepad.prototype, 'axes', function () { return []; });
  _wGetter(Gamepad.prototype, 'buttons', function () { return []; });
  _wGetter(Gamepad.prototype, 'vibrationActuator', function () { return null; });
  _wGetter(Gamepad.prototype, 'hapticActuators', function () { return []; });
  g.Gamepad = _markNative(Gamepad);
  function GamepadButton() { throw new TypeError("Illegal constructor"); }
  _wTag(GamepadButton.prototype, 'GamepadButton');
  _wGetter(GamepadButton.prototype, 'pressed', function () { return false; });
  _wGetter(GamepadButton.prototype, 'touched', function () { return false; });
  _wGetter(GamepadButton.prototype, 'value', function () { return 0; });
  g.GamepadButton = _markNative(GamepadButton);
  function GamepadEvent() { throw new TypeError("Illegal constructor"); }
  _wEventTarget(GamepadEvent.prototype);
  _wTag(GamepadEvent.prototype, 'GamepadEvent');
  _wGetter(GamepadEvent.prototype, 'gamepad', function () { return null; });
  g.GamepadEvent = _markNative(GamepadEvent);
  function GamepadHapticActuator() { throw new TypeError("Illegal constructor"); }
  _wTag(GamepadHapticActuator.prototype, 'GamepadHapticActuator');
  _wGetter(GamepadHapticActuator.prototype, 'type', function () { return 'dual-rumble'; });
  _wMethod(GamepadHapticActuator.prototype, 'playEffect', function playEffect() { return Promise.resolve('complete'); });
  _wMethod(GamepadHapticActuator.prototype, 'reset', function reset() { return Promise.resolve('complete'); });
  g.GamepadHapticActuator = _markNative(GamepadHapticActuator);
  try { Object.defineProperty(g.navigator, 'getGamepads', { value: _markNative(function getGamepads() { return [null, null, null, null]; }), writable: true, enumerable: true, configurable: true }); } catch (e) {}

  /* ---- WebAuthn / Credentials ---- */
  function Credential() { throw new TypeError("Illegal constructor"); }
  _wTag(Credential.prototype, 'Credential');
  _wGetter(Credential.prototype, 'id', function () { return ''; });
  _wGetter(Credential.prototype, 'type', function () { return ''; });
  _wGetter(Credential.prototype, 'authenticatorAttachment', function () { return null; });
  g.Credential = _markNative(Credential);
  function CredentialsContainer() { throw new TypeError("Illegal constructor"); }
  _wTag(CredentialsContainer.prototype, 'CredentialsContainer');
  _wMethod(CredentialsContainer.prototype, 'get', function get() { return Promise.reject(new DOMException('The operation either timed out or was not allowed.', 'NotAllowedError')); });
  _wMethod(CredentialsContainer.prototype, 'create', function create() { return Promise.reject(new DOMException('The operation either timed out or was not allowed.', 'NotAllowedError')); });
  _wMethod(CredentialsContainer.prototype, 'store', function store() { return Promise.resolve(); });
  _wMethod(CredentialsContainer.prototype, 'preventSilentAccess', function preventSilentAccess() { return Promise.resolve(); });
  g.CredentialsContainer = _markNative(CredentialsContainer);
  var _credentialsContainer = Object.create(CredentialsContainer.prototype);
  try { Object.defineProperty(g.navigator, 'credentials', { value: _credentialsContainer, writable: true, enumerable: true, configurable: true }); } catch (e) {}
  function AuthenticatorResponse() { throw new TypeError("Illegal constructor"); }
  _wTag(AuthenticatorResponse.prototype, 'AuthenticatorResponse');
  _wGetter(AuthenticatorResponse.prototype, 'clientDataJSON', function () { return new ArrayBuffer(0); });
  g.AuthenticatorResponse = _markNative(AuthenticatorResponse);
  function AuthenticatorAssertionResponse() { throw new TypeError("Illegal constructor"); }
  Object.setPrototypeOf(AuthenticatorAssertionResponse.prototype, AuthenticatorResponse.prototype);
  _wTag(AuthenticatorAssertionResponse.prototype, 'AuthenticatorAssertionResponse');
  _wGetter(AuthenticatorAssertionResponse.prototype, 'authenticatorData', function () { return new ArrayBuffer(0); });
  _wGetter(AuthenticatorAssertionResponse.prototype, 'signature', function () { return new ArrayBuffer(0); });
  _wGetter(AuthenticatorAssertionResponse.prototype, 'userHandle', function () { return null; });
  g.AuthenticatorAssertionResponse = _markNative(AuthenticatorAssertionResponse);
  function AuthenticatorAttestationResponse() { throw new TypeError("Illegal constructor"); }
  Object.setPrototypeOf(AuthenticatorAttestationResponse.prototype, AuthenticatorResponse.prototype);
  _wTag(AuthenticatorAttestationResponse.prototype, 'AuthenticatorAttestationResponse');
  _wGetter(AuthenticatorAttestationResponse.prototype, 'attestationObject', function () { return new ArrayBuffer(0); });
  _wMethod(AuthenticatorAttestationResponse.prototype, 'getTransports', function getTransports() { return []; });
  _wMethod(AuthenticatorAttestationResponse.prototype, 'getAuthenticatorData', function getAuthenticatorData() { return new ArrayBuffer(0); });
  _wMethod(AuthenticatorAttestationResponse.prototype, 'getPublicKey', function getPublicKey() { return null; });
  _wMethod(AuthenticatorAttestationResponse.prototype, 'getPublicKeyAlgorithm', function getPublicKeyAlgorithm() { return -7; });
  g.AuthenticatorAttestationResponse = _markNative(AuthenticatorAttestationResponse);
  function PublicKeyCredential() { throw new TypeError("Illegal constructor"); }
  Object.setPrototypeOf(PublicKeyCredential.prototype, Credential.prototype);
  _wTag(PublicKeyCredential.prototype, 'PublicKeyCredential');
  _wGetter(PublicKeyCredential.prototype, 'response', function () { return null; });
  _wMethod(PublicKeyCredential.prototype, 'getClientExtensionResults', function getClientExtensionResults() { return {}; });
  _wMethod(PublicKeyCredential.prototype, 'toJSON', function toJSON() { return {}; });
  _wStatic(PublicKeyCredential, 'isUserVerifyingPlatformAuthenticatorAvailable', function isUserVerifyingPlatformAuthenticatorAvailable() { return Promise.resolve(false); });
  _wStatic(PublicKeyCredential, 'isConditionalMediationAvailable', function isConditionalMediationAvailable() { return Promise.resolve(false); });
  _wStatic(PublicKeyCredential, 'getClientCapabilities', function getClientCapabilities() { return Promise.resolve({ conditionalCreate: false, conditionalGet: true, hybridTransport: true }); });
  g.PublicKeyCredential = _markNative(PublicKeyCredential);

  /* ---- StorageManager / Clipboard / SpeechSynthesis ---- */
  function StorageManager() { throw new TypeError("Illegal constructor"); }
  _wTag(StorageManager.prototype, 'StorageManager');
  _wMethod(StorageManager.prototype, 'estimate', function estimate() {
    return Promise.resolve({ quota: 5000000000, usage: Math.floor(_fpRand(640) * 100000000) });
  });
  _wMethod(StorageManager.prototype, 'persist', function persist() { return Promise.resolve(false); });
  _wMethod(StorageManager.prototype, 'persisted', function persisted() { return Promise.resolve(false); });
  g.StorageManager = _markNative(StorageManager);
  var _storageManagerInstance = Object.create(StorageManager.prototype);
  try { Object.defineProperty(g.navigator, 'storage', { value: _storageManagerInstance, writable: true, enumerable: true, configurable: true }); } catch (e) {}

  function ClipboardItem() {
    if (!new.target) throw new TypeError("Failed to construct 'ClipboardItem': Please use the 'new' operator.");
    var items = arguments[0];
    this._items = items && typeof items === 'object' ? items : {};
    this._presentationStyle = arguments[1] || 'unspecified';
  }
  Object.defineProperty(ClipboardItem.prototype, 'types', { get: _markNativeGetter(function () { return Object.keys(this._items || {}); }, 'types'), enumerable: true, configurable: true });
  _wMethod(ClipboardItem.prototype, 'getType', function getType(type) {
    var entry = (this._items || {})[String(type)];
    return Promise.resolve(entry);
  });
  _wStatic(ClipboardItem, 'supports', function supports() { return true; });
  g.ClipboardItem = _markNative(ClipboardItem);
  function Clipboard() { throw new TypeError("Illegal constructor"); }
  _wEventTarget(Clipboard.prototype);
  _wTag(Clipboard.prototype, 'Clipboard');
  _wMethod(Clipboard.prototype, 'writeText', function writeText() { return Promise.resolve(); });
  _wMethod(Clipboard.prototype, 'readText', function readText() { return Promise.resolve(''); });
  _wMethod(Clipboard.prototype, 'write', function write() { return Promise.resolve(); });
  _wMethod(Clipboard.prototype, 'read', function read() { return Promise.resolve([]); });
  _wMethod(Clipboard.prototype, 'addEventListener', function addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); });
  _wMethod(Clipboard.prototype, 'removeEventListener', function removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); });
  _wMethod(Clipboard.prototype, 'dispatchEvent', function dispatchEvent(event) { return _eventTargetDispatch(this, event, true); });
  g.Clipboard = _markNative(Clipboard);
  var _clipboardInstance = Object.create(Clipboard.prototype);
  try { Object.defineProperty(g.navigator, 'clipboard', { value: _clipboardInstance, writable: true, enumerable: true, configurable: true }); } catch (e) {}

  var _speechSlots = new WeakMap();
  function SpeechSynthesis() { throw new TypeError("Illegal constructor"); }
  _wEventTarget(SpeechSynthesis.prototype);
  _wTag(SpeechSynthesis.prototype, 'SpeechSynthesis');
  _wGetter(SpeechSynthesis.prototype, 'speaking', function () { return false; });
  _wGetter(SpeechSynthesis.prototype, 'pending', function () { return false; });
  _wGetter(SpeechSynthesis.prototype, 'paused', function () { return false; });
  _wAccessor(SpeechSynthesis.prototype, 'onvoiceschanged',
    function () { var s = _speechSlots.get(this); return s ? s.onvoiceschanged : null; },
    function (fn) { var s = _speechSlots.get(this); if (s) s.onvoiceschanged = typeof fn === 'function' ? fn : null; });
  _wMethod(SpeechSynthesis.prototype, 'getVoices', function getVoices() {
    var list = g.__obscura_stealth && typeof _obscuraVoices === 'function'
      ? _obscuraVoices()
      : [{ name: 'Google US English', lang: 'en-US', default: true, localService: true, voiceURI: 'Google US English' }];
    return list.map(function (v) {
      var voice = Object.create(SpeechSynthesisVoice.prototype);
      Object.defineProperty(voice, 'name', { value: v.name, enumerable: true });
      Object.defineProperty(voice, 'lang', { value: v.lang, enumerable: true });
      Object.defineProperty(voice, 'default', { value: !!v.default, enumerable: true });
      Object.defineProperty(voice, 'localService', { value: !!v.localService, enumerable: true });
      Object.defineProperty(voice, 'voiceURI', { value: v.voiceURI, enumerable: true });
      return voice;
    });
  });
  _wMethod(SpeechSynthesis.prototype, 'speak', function speak() {});
  _wMethod(SpeechSynthesis.prototype, 'cancel', function cancel() {});
  _wMethod(SpeechSynthesis.prototype, 'pause', function pause() {});
  _wMethod(SpeechSynthesis.prototype, 'resume', function resume() {});
  _wMethod(SpeechSynthesis.prototype, 'addEventListener', function addEventListener(type, callback, options) { _eventTargetAdd(this, type, callback, options); });
  _wMethod(SpeechSynthesis.prototype, 'removeEventListener', function removeEventListener(type, callback, options) { _eventTargetRemove(this, type, callback, options); });
  _wMethod(SpeechSynthesis.prototype, 'dispatchEvent', function dispatchEvent(event) { return _eventTargetDispatch(this, event, true); });
  function SpeechSynthesisVoice() { throw new TypeError("Illegal constructor"); }
  _wTag(SpeechSynthesisVoice.prototype, 'SpeechSynthesisVoice');
  g.SpeechSynthesis = _markNative(SpeechSynthesis);
  g.SpeechSynthesisVoice = _markNative(SpeechSynthesisVoice);
  var _speechInstance = Object.create(SpeechSynthesis.prototype);
  _speechSlots.set(_speechInstance, { onvoiceschanged: null });
  g.speechSynthesis = _speechInstance;
})();

'''

WEBAPI_MARKERS = ("_obscuraWebApiSurface",)
WEBAPI_PATCHES = [
    ("web api surface", "(function _markBuiltinsNative() {", WEBAPI_SURFACE + "(function _markBuiltinsNative() {"),
]
# `serve` otherwise forces `--no-optimize-for-size --min-semi-space-size=4`,
# which keeps V8's young generation large enough to push Obscura past the
# 200 MiB peak / 80 MiB steady RSS gates on the fingerprint baseline. Use the
# same memory-lean V8 profile browser_runtime.py already passes in production;
# the 256 MiB old-space cap saves another ~12 MiB peak / ~10 MiB steady over
# the 1024 MiB cap on the 5-round fingerprint baseline (see rust/docs/memory-gate.md).
ANCHOR_CLI_V8_FLAGS = '        return effective_v8_flags(Some("--no-optimize-for-size --min-semi-space-size=4"));'
NEW_CLI_V8_FLAGS = '        return effective_v8_flags(Some("--max-old-space-size=256 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size"));'
ANCHOR_CLI_V8_TEST = '            assert_eq!(fetch, format!("{DEFAULT_V8_FLAGS} --no-optimize-for-size --min-semi-space-size=4"));'
NEW_CLI_V8_TEST = '            assert_eq!(fetch, format!("{DEFAULT_V8_FLAGS} --max-old-space-size=256 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size"));'
CLI_PATCHES = [
    ("serve v8 flags", ANCHOR_CLI_V8_FLAGS, NEW_CLI_V8_FLAGS),
    ("serve v8 flags test", ANCHOR_CLI_V8_TEST, NEW_CLI_V8_TEST),
]
CLI_MARKERS = ("--max-old-space-size=256 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size",)

# Firefox identity on the JS side: Firefox has no navigator.userAgentData and
# reports an empty navigator.vendor. Evaluated lazily because __obscura_ua can
# be assigned after bootstrap loads.
ANCHOR_NAV_OBJ_END = """    persisted() { return Promise.resolve(false); },
  },
};

// Put spoofed navigator props on a thin prototype above Navigator.prototype"""

NEW_NAV_OBJ_END = """    persisted() { return Promise.resolve(false); },
  },
};

var _obscuraUaHints = navigator.userAgentData;
try {
  Object.defineProperty(navigator, 'userAgentData', {
    get: function() { return /Firefox\\//.test(globalThis.__obscura_ua || '') ? undefined : _obscuraUaHints; },
    set: function(v) { _obscuraUaHints = v; },
    enumerable: true, configurable: true,
  });
  Object.defineProperty(navigator, 'vendor', {
    get: function() { return /Firefox\\//.test(globalThis.__obscura_ua || '') ? '' : 'Google Inc.'; },
    enumerable: true, configurable: true,
  });
  Object.defineProperty(navigator, 'productSub', {
    get: function() { return /Firefox\\//.test(globalThis.__obscura_ua || '') ? '20100101' : '20030107'; },
    enumerable: true, configurable: true,
  });
} catch (e) {}

// Put spoofed navigator props on a thin prototype above Navigator.prototype"""

FIREFOX_IDENTITY_PATCHES = [
    ("firefox_identity", ANCHOR_NAV_OBJ_END, NEW_NAV_OBJ_END),
]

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
    var prefix = _cacheEntryPrefix(name);
    return _auxList(prefix).map(function (pair) { return { key: String(pair[0]).slice(prefix.length), value: pair[1] }; });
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
ANCHOR_INDEXED_DB_MARKER = "(function _markBuiltinsNative() {"

STORAGE_JS_PATCHES = [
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
        let origin = storage_origin(&gs).to_string();
        (gs.aux_storage.clone(), origin)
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

# Prefer dark color scheme by default: a light default is one of CreepJS's
# "like headless" signals (prefersColorLight, 1/16 = 6%). Keep the JS media
# query state and the render/CSS media state on the same dark preference.
DARK_SCHEME_JS_PATCHES = [
    ("prefers dark default", "let _prefersDark = false;", "let _prefersDark = true;"),
]
DARK_SCHEME_JS_MARKERS = ("let _prefersDark = true;",)
DARK_SCHEME_OPS_PATCHES = [
    (
        "dark scheme default",
        "Self { reduce: false, dark: false, points: 0, scale: 1.0, orientation: None }",
        "Self { reduce: false, dark: true, points: 0, scale: 1.0, orientation: None }",
    ),
]
DARK_SCHEME_OPS_MARKERS = ("dark: true, points: 0, scale: 1.0, orientation: None",)


# ---- Engine debug hooks: WASM instance tracking + eval/Function capture ----
# Opt-in via OBSCURA_JS_HOOKS (wasm,eval|all); WASM tracking defaults on.
HOOKS_JS_MARKERS = ("__obscura_install_hooks",)
HOOKS_JS_BLOCK = "\n/* ---- obscura debug hooks: WASM instance tracking + eval/Function capture ----\n * Opt-in engine instrumentation for diagnostics (OBSCURA_JS_HOOKS=wasm,eval).\n * WASM tracking is on by default; eval/Function capture is opt-in because a\n * JS-level eval wrapper turns direct eval into global-scope (indirect) eval on\n * the main thread. Worker scopes keep their bindings through a with(scope)\n * wrapper. Everything recorded stays in this realm's __obscura_hooks registry.\n */\nfunction _obscuraHookHashBytes(bytes) {\n  var h = 2166136261;\n  for (var i = 0; i < bytes.length; i++) { h ^= bytes[i]; h = Math.imul(h, 16777619); }\n  return ('00000000' + (h >>> 0).toString(16)).slice(-8);\n}\nfunction _obscuraHookHashText(text) {\n  var h = 2166136261;\n  for (var i = 0; i < text.length; i++) { h ^= text.charCodeAt(i); h = Math.imul(h, 16777619); }\n  return ('00000000' + (h >>> 0).toString(16)).slice(-8);\n}\nfunction _obscuraHookBytesOf(source) {\n  try {\n    if (source instanceof ArrayBuffer) return new Uint8Array(source);\n    if (ArrayBuffer.isView(source)) return new Uint8Array(source.buffer, source.byteOffset, source.byteLength);\n  } catch (e) {}\n  return null;\n}\nfunction _obscuraHookStack(limit) {\n  try {\n    var lines = String(new Error().stack || '').split('\\n');\n    if (lines.length > limit) lines.length = limit;\n    return lines.join('\\n');\n  } catch (e) { return ''; }\n}\nfunction _obscuraHookConfig() {\n  var out = { wasm: true, eval: false };\n  var raw = globalThis.__obscura_hooks_config;\n  if (typeof raw === 'string' && raw.trim()) {\n    var toks = raw.toLowerCase().split(/[\\s,;]+/);\n    if (toks.length) { out.wasm = false; out.eval = false; }\n    for (var i = 0; i < toks.length; i++) {\n      var t = toks[i];\n      if (t === 'wasm' || t === 'webassembly') out.wasm = true;\n      else if (t === 'eval' || t === 'function' || t === 'js') out.eval = true;\n      else if (t === 'all' || t === 'full' || t === '1' || t === 'on') { out.wasm = true; out.eval = true; }\n      else if (t === 'off' || t === 'none' || t === '0') { out.wasm = false; out.eval = false; }\n    }\n  }\n  return out;\n}\nvar _obscuraHookOrigEval = globalThis.eval;\nvar _obscuraHookOrigFunction = globalThis.Function;\nvar _obscuraHookWorkerEvalDirect = _obscuraHookOrigFunction('scope', 'source', 'with (scope) { return eval(source); }');\n\nglobalThis.__obscura_hooks = (function _obscuraHookRegistry() {\n  var h = globalThis.__obscura_hooks;\n  if (h && h.__obscuraRegistry) return h;\n  h = {\n    __obscuraRegistry: true,\n    version: 1,\n    config: { wasm: false, eval: false, wasmInstalled: false, evalInstalled: false },\n    limits: { maxWasmEvents: 128, maxWasmInstances: 128, maxEvalEntries: 64, maxSource: 4 * 1024 * 1024, stackLines: 16 },\n    wasm: { events: [], instances: [], modules: [], count: 0 },\n    evals: { entries: [], count: 0 },\n    _ctx: { worker: false, onmessage: false, workerUrl: null, realm: 0 },\n  };\n  h._trim = function (arr, max) { if (arr.length > max) arr.splice(0, arr.length - max); };\n  h._context = function () {\n    var ctx = h._ctx || {};\n    var realm = 0;\n    try { realm = globalThis.__obscura_frameId >>> 0; } catch (e) {}\n    return { worker: !!ctx.worker, onmessage: !!ctx.onmessage, workerUrl: ctx.workerUrl || null, realm: realm };\n  };\n  h.recordEval = function (kind, source, extra) {\n    if (!h.config.eval) return;\n    if (typeof source !== 'string') return;\n    var limit = h.limits.maxSource;\n    var entry = {\n      id: ++h.evals.count,\n      kind: kind,\n      length: source.length,\n      hash: _obscuraHookHashText(source),\n      at: Date.now(),\n      context: h._context(),\n    };\n    if (extra) for (var k in extra) entry[k] = extra[k];\n    if (source.length > limit) { entry.source = source.slice(0, limit); entry.truncated = true; }\n    else entry.source = source;\n    entry.stack = _obscuraHookStack(h.limits.stackLines);\n    h.evals.entries.push(entry);\n    h._trim(h.evals.entries, h.limits.maxEvalEntries);\n  };\n  h._recordModule = function (module, source, kind) {\n    var bytes = _obscuraHookBytesOf(source);\n    var meta = {\n      id: h.wasm.modules.length + 1,\n      kind: kind,\n      at: Date.now(),\n      bytes: bytes ? bytes.length : null,\n      hash: bytes ? _obscuraHookHashBytes(bytes) : null,\n      context: h._context(),\n      stack: _obscuraHookStack(h.limits.stackLines),\n      module: module,\n    };\n    h.wasm.modules.push(meta);\n    h._trim(h.wasm.modules, h.limits.maxWasmEvents);\n    try { if (module && typeof module === 'object') h._moduleMeta.set(module, meta); } catch (e) {}\n    return meta;\n  };\n  try { h._moduleMeta = new WeakMap(); } catch (e) { h._moduleMeta = null; }\n  h.recordWasmEvent = function (kind, source) {\n    var bytes = _obscuraHookBytesOf(source);\n    var meta = {\n      id: ++h.wasm.count,\n      kind: kind,\n      at: Date.now(),\n      bytes: bytes ? bytes.length : null,\n      hash: bytes ? _obscuraHookHashBytes(bytes) : null,\n      context: h._context(),\n      stack: _obscuraHookStack(h.limits.stackLines),\n    };\n    h.wasm.events.push(meta);\n    h._trim(h.wasm.events, h.limits.maxWasmEvents);\n    return meta;\n  };\n  h.recordInstance = function (instance, meta) {\n    if (!h.config.wasm) return;\n    var memories = [];\n    var exportsSeen = [];\n    try {\n      var exps = instance && instance.exports;\n      if (exps) {\n        for (var k in exps) {\n          exportsSeen.push(k);\n          var v = exps[k];\n          if (v && typeof v === 'object' && typeof v.grow === 'function' && v.buffer instanceof ArrayBuffer) {\n            memories.push({ exportName: k, memory: v, byteLength: v.buffer.byteLength });\n          }\n        }\n      }\n    } catch (e) {}\n    meta.memories = memories;\n    meta.exportNames = exportsSeen;\n    meta.memoryCount = memories.length;\n    meta.totalBytes = memories.reduce(function (n, m) { return n + m.byteLength; }, 0);\n    meta.instance = instance;\n    h.wasm.instances.push(meta);\n    h._trim(h.wasm.instances, h.limits.maxWasmInstances);\n    return meta;\n  };\n  h.dump = function (opts) {\n    opts = opts || {};\n    var withSource = opts.sources !== false;\n    return {\n      version: h.version,\n      config: { wasm: h.config.wasm, eval: h.config.eval },\n      wasm: {\n        count: h.wasm.count,\n        events: h.wasm.events.map(function (e) {\n          return { id: e.id, kind: e.kind, at: e.at, bytes: e.bytes, hash: e.hash, context: e.context, stack: e.stack };\n        }),\n        modules: h.wasm.modules.map(function (m) {\n          return { id: m.id, kind: m.kind, at: m.at, bytes: m.bytes, hash: m.hash, context: m.context, stack: m.stack };\n        }),\n        instances: h.wasm.instances.map(function (i, idx) {\n          return {\n            index: idx, id: i.id, kind: i.kind, at: i.at, bytes: i.bytes, hash: i.hash, context: i.context,\n            stack: i.stack, exportNames: i.exportNames, memoryCount: i.memoryCount, totalBytes: i.totalBytes,\n            memories: (i.memories || []).map(function (m) {\n              return { exportName: m.exportName, byteLength: m.byteLength };\n            }),\n          };\n        }),\n      },\n      evals: {\n        count: h.evals.count,\n        entries: h.evals.entries.map(function (e) {\n          var row = { id: e.id, kind: e.kind, length: e.length, hash: e.hash, at: e.at, context: e.context, stack: e.stack };\n          if (e.params) row.params = e.params;\n          if (e.truncated) row.truncated = true;\n          if (withSource) row.source = e.source;\n          return row;\n        }),\n      },\n    };\n  };\n  h.clear = function () {\n    h.wasm.events.length = 0; h.wasm.instances.length = 0; h.wasm.modules.length = 0; h.wasm.count = 0;\n    h.evals.entries.length = 0; h.evals.count = 0;\n  };\n  h.enable = function (which) {\n    if (which === 'wasm' || which === 'all') h.config.wasm = true;\n    if (which === 'eval' || which === 'all') h.config.eval = true;\n    if (which === 'eval' || which === 'all') _obscuraHookInstallEval(h);\n  };\n  h.disable = function (which) {\n    if (which === 'wasm' || which === 'all') h.config.wasm = false;\n    if (which === 'eval' || which === 'all') h.config.eval = false;\n  };\n  return h;\n})();\n\nfunction _obscuraHookInstallWasm(h) {\n  if (globalThis.__obscura_hooks_wasm_installed) return;\n  var W = globalThis.WebAssembly;\n  if (!W) return;\n  try { Object.defineProperty(globalThis, '__obscura_hooks_wasm_installed', { value: true, writable: true, configurable: true, enumerable: false }); } catch (e) {}\n  var origInstantiate = W.instantiate;\n  var origInstantiateStreaming = W.instantiateStreaming;\n  var origCompile = W.compile;\n  var origCompileStreaming = W.compileStreaming;\n  var origModule = W.Module;\n  var origInstance = W.Instance;\n  var streamingDepth = 0;\n  function baseMeta(kind, source, stack) {\n    var bytes = _obscuraHookBytesOf(source);\n    var meta = {\n      id: ++h.wasm.count,\n      kind: kind,\n      at: Date.now(),\n      bytes: bytes ? bytes.length : null,\n      hash: bytes ? _obscuraHookHashBytes(bytes) : null,\n      context: h._context(),\n      stack: stack || _obscuraHookStack(h.limits.stackLines),\n    };\n    return meta;\n  }\n  function recordResult(result, meta) {\n    try {\n      var instance = result && result.instance ? result.instance : (result && result.exports ? result : null);\n      var module = result && result.module ? result.module : null;\n      if (module && h._moduleMeta && h._moduleMeta.has(module)) {\n        var mm = h._moduleMeta.get(module);\n        meta.moduleHash = mm.hash;\n        meta.moduleBytes = mm.bytes;\n        meta.moduleKind = mm.kind;\n      }\n      if (instance) h.recordInstance(instance, meta);\n      else if (meta.kind === 'compile') {\n        if (!h._moduleMeta || !h._moduleMeta.has(result)) {\n          var m = h._recordModule(result, null, 'compile');\n          meta.moduleHash = m.hash;\n        }\n      }\n      h.wasm.events.push(meta);\n      h._trim(h.wasm.events, h.limits.maxWasmEvents);\n    } catch (e) {}\n    return result;\n  }\n  if (typeof origInstantiate === 'function') {\n    var instantiate = function instantiate(source, imports) {\n      if (!h.config.wasm) return origInstantiate.apply(W, arguments);\n      var kind = streamingDepth > 0 ? 'instantiateStreaming' : 'instantiate';\n      var meta = baseMeta(kind, source);\n      var p = origInstantiate.apply(W, arguments);\n      if (p && typeof p.then === 'function') {\n        return p.then(function (res) { return recordResult(res, meta); });\n      }\n      return recordResult(p, meta);\n    };\n    _markNative(instantiate);\n    W.instantiate = instantiate;\n  }\n  if (typeof origInstantiateStreaming === 'function') {\n    var instantiateStreaming = function instantiateStreaming(source, imports) {\n      if (!h.config.wasm) return origInstantiateStreaming.apply(W, arguments);\n      var meta = baseMeta('instantiateStreaming', null);\n      streamingDepth++;\n      var p;\n      try { p = origInstantiateStreaming.apply(W, arguments); }\n      finally { streamingDepth--; }\n      if (p && typeof p.then === 'function') {\n        return p.then(function (res) { return recordResult(res, meta); });\n      }\n      return recordResult(p, meta);\n    };\n    _markNative(instantiateStreaming);\n    if (origInstantiateStreaming.__obscuraFallback) instantiateStreaming.__obscuraFallback = true;\n    W.instantiateStreaming = instantiateStreaming;\n  }\n  if (typeof origCompile === 'function') {\n    var compile = function compile(source) {\n      if (!h.config.wasm) return origCompile.apply(W, arguments);\n      var meta = baseMeta('compile', source);\n      var p = origCompile.apply(W, arguments);\n      if (p && typeof p.then === 'function') {\n        return p.then(function (mod) {\n          try { h._recordModule(mod, source, 'compile'); } catch (e) {}\n          h.wasm.events.push(meta);\n          h._trim(h.wasm.events, h.limits.maxWasmEvents);\n          return mod;\n        });\n      }\n      return p;\n    };\n    _markNative(compile);\n    W.compile = compile;\n  }\n  if (typeof origCompileStreaming === 'function') {\n    var compileStreaming = function compileStreaming(source) {\n      if (!h.config.wasm) return origCompileStreaming.apply(W, arguments);\n      var meta = baseMeta('compileStreaming', null);\n      var p = origCompileStreaming.apply(W, arguments);\n      if (p && typeof p.then === 'function') {\n        return p.then(function (mod) {\n          try { h._recordModule(mod, null, 'compileStreaming'); } catch (e) {}\n          h.wasm.events.push(meta);\n          h._trim(h.wasm.events, h.limits.maxWasmEvents);\n          return mod;\n        });\n      }\n      return p;\n    };\n    _markNative(compileStreaming);\n    if (origCompileStreaming.__obscuraFallback) compileStreaming.__obscuraFallback = true;\n    W.compileStreaming = compileStreaming;\n  }\n  if (typeof origModule === 'function') {\n    try {\n      W.Module = new Proxy(origModule, {\n        construct: function (target, args, newTarget) {\n          var mod = Reflect.construct(target, args, newTarget);\n          if (h.config.wasm) {\n            try { h._recordModule(mod, args[0], 'Module'); } catch (e) {}\n          }\n          return mod;\n        },\n      });\n    } catch (e) {}\n  }\n  if (typeof origInstance === 'function') {\n    try {\n      W.Instance = new Proxy(origInstance, {\n        construct: function (target, args, newTarget) {\n          var inst = Reflect.construct(target, args, newTarget);\n          if (h.config.wasm) {\n            try {\n              var meta = baseMeta('Instance', null);\n              var mod = args[0];\n              if (mod && h._moduleMeta && h._moduleMeta.has(mod)) {\n                var mm = h._moduleMeta.get(mod);\n                meta.moduleHash = mm.hash; meta.moduleBytes = mm.bytes; meta.moduleKind = mm.kind;\n              }\n              h.recordInstance(inst, meta);\n              h.wasm.events.push(meta);\n              h._trim(h.wasm.events, h.limits.maxWasmEvents);\n            } catch (e) {}\n          }\n          return inst;\n        },\n      });\n    } catch (e) {}\n  }\n}\n\nfunction _obscuraHookInstallEval(h) {\n  if (globalThis.__obscura_hooks_eval_installed) return;\n  try { Object.defineProperty(globalThis, '__obscura_hooks_eval_installed', { value: true, writable: true, configurable: true, enumerable: false }); } catch (e) {}\n  var origEval = _obscuraHookOrigEval;\n  var origFunction = _obscuraHookOrigFunction;\n  var evalWrapper = {\n    eval(source) {\n      if (typeof source === 'string' && h.config.eval) h.recordEval('eval', source);\n      return origEval(source);\n    },\n  }.eval;\n  _markNative(evalWrapper);\n  try { globalThis.eval = evalWrapper; } catch (e) {}\n  try {\n    var functionWrapper = new Proxy(origFunction, {\n      apply: function (target, thisArg, args) {\n        if (h.config.eval) {\n          var body = args.length ? String(args[args.length - 1]) : '';\n          var params = args.length > 1 ? args.slice(0, -1).map(String) : [];\n          h.recordEval('function', body, { params: params });\n        }\n        return Reflect.apply(target, thisArg, args);\n      },\n      construct: function (target, args, newTarget) {\n        if (h.config.eval) {\n          var body = args.length ? String(args[args.length - 1]) : '';\n          var params = args.length > 1 ? args.slice(0, -1).map(String) : [];\n          h.recordEval('function', body, { params: params });\n        }\n        return Reflect.construct(target, args, newTarget);\n      },\n    });\n    globalThis.Function = functionWrapper;\n  } catch (e) {}\n}\n\nfunction _obscuraHooksAttachWorker(scope) {\n  var h = globalThis.__obscura_hooks;\n  if (!h || !h.config || !globalThis.__obscura_hooks_eval_installed || !h.config.eval) return;\n  if (!scope || scope.__obscura_eval_hooked) return;\n  try {\n    Object.defineProperty(scope, 'eval', { value: _obscuraHookOrigEval, writable: true, configurable: true, enumerable: false });\n    Object.defineProperty(scope, '__obscura_eval_hooked', { value: true, writable: false, configurable: false, enumerable: false });\n  } catch (e) {}\n}\n\nfunction _obscuraHooksEnterWorker(scope) {\n  var h = globalThis.__obscura_hooks;\n  if (!h) return null;\n  var prev = h._ctx;\n  var url = null;\n  try { url = scope && scope.location ? scope.location.href : null; } catch (e) {}\n  h._ctx = { worker: true, onmessage: true, workerUrl: url, realm: prev && prev.realm ? prev.realm : 0 };\n  return prev;\n}\nfunction _obscuraHooksLeaveWorker(prev) {\n  var h = globalThis.__obscura_hooks;\n  if (!h) return;\n  h._ctx = prev || { worker: false, onmessage: false, workerUrl: null, realm: 0 };\n}\n\nglobalThis.__obscura_install_hooks = function _obscuraInstallHooks(force) {\n  var h = globalThis.__obscura_hooks;\n  if (globalThis.__obscura_hooks_installed && !force) return h;\n  var cfg = _obscuraHookConfig();\n  h.config.wasm = cfg.wasm;\n  h.config.eval = cfg.eval;\n  if (cfg.wasm) _obscuraHookInstallWasm(h);\n  if (cfg.eval) _obscuraHookInstallEval(h);\n  try { Object.defineProperty(globalThis, '__obscura_hooks_installed', { value: true, writable: true, configurable: true, enumerable: false }); } catch (e) {}\n  return h;\n};\n"
HOOKS_JS_PATCHES = [
    (
        "prehide hook globals",
        "    '__obscura_errors', '__obscura_init', '__obscura_hide_list',",
        "    '__obscura_errors', '__obscura_init', '__obscura_hide_list',\n"
        "    '__obscura_hooks', '__obscura_hooks_config', '__obscura_install_hooks',",
    ),
    (
        "hooks registry and installers",
        "globalThis.__obscura_hide_list = Object.getOwnPropertyNames(globalThis).filter(k =>",
        HOOKS_JS_BLOCK + "\nglobalThis.__obscura_hide_list = Object.getOwnPropertyNames(globalThis).filter(k =>",
    ),
    (
        "install hooks on page init",
        "globalThis.__obscura_init = (function(skipFrames, onWrittenLoad) {",
        "globalThis.__obscura_init = (function(skipFrames, onWrittenLoad) {\n"
        "  if (typeof __obscura_install_hooks === 'function') __obscura_install_hooks();",
    ),
    (
        "worker eval hook attachment",
        "    this.#bindTimers(scope);\n    scope.self = scope;",
        "    this.#bindTimers(scope);\n    scope.self = scope;\n"
        "    if (typeof _obscuraHooksAttachWorker === 'function') _obscuraHooksAttachWorker(scope);",
    ),
    (
        "worker listener context",
        "    const failure = __obscuraCore.ops.op_worker_invoke(scope, listener, event);\n"
        "    if (failure) this.#reportError(scope, failure[0], failure[1], failure[2]);",
        "    const _hookCtx = typeof _obscuraHooksEnterWorker === 'function' ? _obscuraHooksEnterWorker(scope) : null;\n"
        "    let failure;\n"
        "    try {\n"
        "      failure = __obscuraCore.ops.op_worker_invoke(scope, listener, event);\n"
        "    } finally { if (typeof _obscuraHooksLeaveWorker === 'function') _obscuraHooksLeaveWorker(_hookCtx); }\n"
        "    if (failure) this.#reportError(scope, failure[0], failure[1], failure[2]);",
    ),
    (
        "worker bootstrap context",
        "      const failure = __obscuraCore.ops.op_worker_invoke(scope, _workerEvaluate, source);",
        "      const _hookCtx = typeof _obscuraHooksEnterWorker === 'function' ? _obscuraHooksEnterWorker(scope) : null;\n"
        "      let failure;\n"
        "      try {\n"
        "        failure = __obscuraCore.ops.op_worker_invoke(scope, _workerEvaluate, source);\n"
        "      } finally { if (typeof _obscuraHooksLeaveWorker === 'function') _obscuraHooksLeaveWorker(_hookCtx); }",
    ),
    (
        "worker eval source record",
        "      _workerEvaluate ??= new _workerFunction('source', 'with (this) { eval(source); }');\n      const _hookCtx",
        "      _workerEvaluate ??= new _workerFunction('source', 'with (this) { eval(source); }');\n      try { if (__obscura_hooks && __obscura_hooks.config && __obscura_hooks.config.eval) __obscura_hooks.recordEval('worker-eval', String(source)); } catch (_he) {}\n      const _hookCtx",
    ),
]

HOOKS_RUNTIME_MARKERS = ("__obscura_hooks_config",)
HOOKS_RUNTIME_PATCHES = [
    (
        "identity array size",
        "const IDENTITY_GLOBALS: [&str; 10] = [",
        "const IDENTITY_GLOBALS: [&str; 12] = [",
    ),
    (
        "copy hook globals to frames",
        "            \"__obscura_stealth\",\n            \"__obscura_geo_lat\",",
        "            \"__obscura_stealth\",\n            \"__obscura_hooks\",\n"
        "            \"__obscura_hooks_config\",\n            \"__obscura_geo_lat\",",
    ),
    (
        "inject hooks config from environment",
        "            if let Some((lat, lon)) = nav.geolocation {\n"
        "                for (name, number) in [(\"__obscura_geo_lat\", lat), (\"__obscura_geo_lon\", lon)] {",
        "            if let Ok(hooks_config) = std::env::var(\"OBSCURA_JS_HOOKS\") {\n"
        "                if !hooks_config.is_empty() {\n"
        "                    let key = v8::String::new(scope, \"__obscura_hooks_config\").unwrap();\n"
        "                    if let Some(value) = v8::String::new(scope, &hooks_config) {\n"
        "                        let _ = global.set(scope, key.into(), value.into());\n"
        "                    }\n"
        "                }\n"
        "            }\n"
        "            if let Some((lat, lon)) = nav.geolocation {\n"
        "                for (name, number) in [(\"__obscura_geo_lat\", lat), (\"__obscura_geo_lon\", lon)] {",
    ),
]

SOURCE_PATCHES = [
    ("crates/obscura-js/js/bootstrap.js", JS_MARKERS, PATCHES),
    ("crates/obscura-js/js/bootstrap.js", ("globalThis.__obscura_fingerprint_seed",), SEED_PATCHES),
    ("crates/obscura-js/js/webgl.js", JS_MARKERS, WEBGL_PATCHES),
    ("crates/obscura-js/src/ops.rs", OPS_MARKERS, OPS_PATCHES),
    ("crates/obscura-webgl/src/process.rs", WEBGL_SANDBOX_MARKERS, WEBGL_SANDBOX_PATCHES),
    ("crates/obscura-webgl/src/process.rs", SHARED_POOL_MARKERS, SHARED_POOL_PATCHES),
    ("crates/obscura-webgl/src/main.rs", SHARED_HELPER_MARKERS, ANCHOR_HELPER_PATCHES),
    ("crates/obscura-webgl/src/sandbox.rs", HELPER_SECCOMP_MARKERS, HELPER_SECCOMP_PATCHES),
    ("crates/obscura-webgl/src/native.rs", HELPER_MULTI_CONTEXT_MARKERS, HELPER_MULTI_CONTEXT_PATCHES),
    ("crates/obscura-webgl/src/limits.rs", WEBGL_LIMITS_MARKERS, WEBGL_LIMITS_PATCHES),
    ("crates/obscura-browser/src/context.rs", ("fresh_fingerprint_seed",), CONTEXT_PATCHES),
    ("crates/obscura-browser/src/page.rs", ("fingerprint_seed: Some(self.context.fingerprint_seed)",), PAGE_PATCHES),
    ("crates/obscura-js/src/runtime.rs", ("__obscura_fingerprint_seed",), RUNTIME_PATCHES),
    ("crates/obscura-cli/src/main.rs", CLI_MARKERS, CLI_PATCHES),
    ("crates/obscura-js/js/bootstrap.js", WEBAPI_MARKERS, WEBAPI_PATCHES),
    # The firefox identity block writes `_obscuraUaHints`, which the later
    # device-profile step rewrites into `__obscura_ua_data`; either text means
    # this patch already ran and must not be applied again.
    ("crates/obscura-js/js/bootstrap.js", ("_obscuraUaHints", "__obscura_ua_data"), FIREFOX_IDENTITY_PATCHES),
    ("crates/obscura-cdp/src/domains/emulation.rs", EMULATION_MARKERS, EMULATION_PATCHES),
    ("crates/obscura-js/js/bootstrap.js", STORAGE_JS_MARKERS, STORAGE_JS_PATCHES),
    ("crates/obscura-js/src/ops.rs", AUX_OPS_MARKERS, AUX_OPS_PATCHES),
    ("crates/obscura-js/src/runtime.rs", AUX_RUNTIME_MARKERS, AUX_RUNTIME_PATCHES),
    ("crates/obscura-browser/src/context.rs", AUX_CONTEXT_MARKERS, AUX_CONTEXT_PATCHES),
    ("crates/obscura-browser/src/page.rs", AUX_PAGE_MARKERS, AUX_PAGE_PATCHES),
    ("crates/obscura-js/src/indexed_db.rs", IDB_USAGE_MARKERS, IDB_USAGE_PATCHES),
    ("crates/obscura-js/js/bootstrap.js", DARK_SCHEME_JS_MARKERS, DARK_SCHEME_JS_PATCHES),
    ("crates/obscura-js/src/ops.rs", DARK_SCHEME_OPS_MARKERS, DARK_SCHEME_OPS_PATCHES),
    ("crates/obscura-js/js/bootstrap.js", HOOKS_JS_MARKERS, HOOKS_JS_PATCHES),
    ("crates/obscura-js/src/runtime.rs", HOOKS_RUNTIME_MARKERS, HOOKS_RUNTIME_PATCHES),
]


# ---- Network-layer fingerprint alignment (Chrome TLS / HTTP2 / Client Hints) ----
# The economy engine (Obscura-Forged) claims desktop Chrome: `profile.ua` is
# Chrome/{143..146}.0.0.0 and device_profile.py pins the matching sec-ch-ua*
# set. wreq's Chrome145 emulation already sends the same ClientHello, HTTP/2
# SETTINGS/WINDOW_UPDATE and pseudo-header order as real Chrome 143-146
# (measured against Chrome for Testing; see
# rust/docs/network-fingerprint-alignment.md):
#   JA4        t13d1516h2_8daaf6152771_d8a2da3f94cd
#   peetprint  1d4ffe9b0e34acac0bd883fa7f79d7b5
#   SETTINGS   1:65536;2:0;4:6291456;6:262144 | WINDOW_UPDATE 15663105 | m,a,s,p
# The patches below keep the wire pinned to the Chrome version the identity
# claims:
#   * the wreq emulation profile follows the effective User-Agent's Chrome
#     major (132..148) instead of being hardwired to Chrome145;
#   * sec-ch-ua / sec-ch-ua-mobile / sec-ch-ua-platform are derived from that
#     same UA (same GREASE brand + permutation table as device_profile.py) and
#     are never sent for a non-Chrome UA;
#   * document and subresource headers go out in Chrome's wire order.
NET_PATCHES = {
    "crates/obscura-net/src/wreq_client.rs": {
        "marker": "chrome_emulation_profile",
        "patches": [
            (
                """pub struct StealthHttpClient {
    client: Result<wreq::Client, ObscuraNetError>,
    allow_private_network: bool,""",
                """pub struct StealthHttpClient {
    client: Result<wreq::Client, ObscuraNetError>,
    /// Proxy in effect, kept so `with_user_agent` can rebuild the client with
    /// the emulation profile of the Chrome version the identity claims.
    proxy_url: Option<String>,
    /// Chrome major of the wreq emulation profile the client was built with.
    chrome_major: u16,
    allow_private_network: bool,""",
            ),
            (
                """    fn build_client(
        proxy_url: Option<&str>,
        allow_private_network: bool,
        platform: StealthPlatform,
    ) -> Result<wreq::Client, ObscuraNetError> {
        let proxy = proxy_url.map(crate::client::stealth_proxy).transpose()?;
        let emulation_opts = wreq_util::Emulation::builder()
            .profile(wreq_util::Profile::Chrome145)
            .platform(platform.wreq())
            .build();""",
                """    fn build_client(
        proxy_url: Option<&str>,
        allow_private_network: bool,
        platform: StealthPlatform,
        chrome_major: u16,
    ) -> Result<wreq::Client, ObscuraNetError> {
        let proxy = proxy_url.map(crate::client::stealth_proxy).transpose()?;
        let emulation_opts = wreq_util::Emulation::builder()
            .profile(chrome_emulation_profile(chrome_major))
            .platform(platform.wreq())
            .build();""",
            ),
            (
                """        Self {
            client: Self::build_client(proxy_url, allow_private_network, platform),
            allow_private_network,""",
                """        Self {
            client: Self::build_client(
                proxy_url,
                allow_private_network,
                platform,
                CHROME_DEFAULT_MAJOR,
            ),
            proxy_url: proxy_url.map(str::to_string),
            chrome_major: CHROME_DEFAULT_MAJOR,
            allow_private_network,""",
            ),
            (
                """            platform: StealthPlatform::Windows,
            user_agent: None,
            user_agent_hints: None,
        };""",
                """            platform: StealthPlatform::Windows,
            proxy_url: None,
            chrome_major: CHROME_DEFAULT_MAJOR,
            user_agent: None,
            user_agent_hints: None,
        };""",
            ),
            (
                """    pub fn with_user_agent(mut self, user_agent: Option<String>) -> Self {
        self.user_agent_hints = user_agent.as_deref().map(chrome_client_hints);
        self.user_agent = user_agent;
        self
    }""",
                """    pub fn with_user_agent(mut self, user_agent: Option<String>) -> Self {
        let user_agent = user_agent.or_else(fastink_profile_user_agent);
        let major = user_agent
            .as_deref()
            .and_then(chrome_major_of)
            .unwrap_or(CHROME_DEFAULT_MAJOR);
        if major != self.chrome_major {
            self.chrome_major = major;
            self.client = Self::build_client(
                self.proxy_url.as_deref(),
                self.allow_private_network,
                self.platform,
                major,
            );
        }
        self.user_agent_hints = user_agent
            .as_deref()
            .filter(|ua| ua.contains("Chrome/"))
            .map(chrome_client_hints);
        self.user_agent = user_agent;
        self
    }""",
            ),
            (
                """#[cfg(feature = "stealth")]
fn is_tracker_blocked(url: &Url, block_trackers: bool) -> bool {""",
                """/// Chrome major of the built-in `--stealth` identity when no UA override is
/// in play (matches `StealthPlatform::user_agent` and the wreq preset).
const CHROME_DEFAULT_MAJOR: u16 = 145;

/// Chrome major of a User-Agent (`...Chrome/145.0.0.0 Safari/537.36` -> 145).
fn chrome_major_of(user_agent: &str) -> Option<u16> {
    user_agent
        .split("Chrome/")
        .nth(1)
        .and_then(|rest| rest.split('.').next())
        .and_then(|major| major.parse().ok())
        .filter(|major| (132..=148).contains(major))
}

/// The session DeviceProfile the FastInk runner exports for the engine
/// (`FASTINK_DEVICE_PROFILE`). Its `userAgent` is the string the page claims,
/// so the wire identity has to carry the very same one.
fn fastink_profile_user_agent() -> Option<String> {
    let raw = std::env::var("FASTINK_DEVICE_PROFILE").ok()?;
    let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
    value
        .get("userAgent")
        .and_then(serde_json::Value::as_str)
        .filter(|ua| ua.contains("Chrome/"))
        .map(str::to_string)
}

/// wreq emulation preset for the Chrome version the identity claims. Every
/// Chrome 132+ preset shares the same TLS and HTTP/2 config (the same
/// ClientHello and SETTINGS as real Chrome 143-146), so an unsupported major
/// falls back to the default (145) preset.
fn chrome_emulation_profile(major: u16) -> wreq_util::Profile {
    match major {
        132 => wreq_util::Profile::Chrome132,
        133 => wreq_util::Profile::Chrome133,
        134 => wreq_util::Profile::Chrome134,
        135 => wreq_util::Profile::Chrome135,
        136 => wreq_util::Profile::Chrome136,
        137 => wreq_util::Profile::Chrome137,
        138 => wreq_util::Profile::Chrome138,
        139 => wreq_util::Profile::Chrome139,
        140 => wreq_util::Profile::Chrome140,
        141 => wreq_util::Profile::Chrome141,
        142 => wreq_util::Profile::Chrome142,
        143 => wreq_util::Profile::Chrome143,
        144 => wreq_util::Profile::Chrome144,
        145 => wreq_util::Profile::Chrome145,
        146 => wreq_util::Profile::Chrome146,
        147 => wreq_util::Profile::Chrome147,
        148 => wreq_util::Profile::Chrome148,
        _ => wreq_util::Profile::Chrome145,
    }
}

/// Chrome's wire header order and Title-Case spelling for a document request
/// (measured against Chrome 145 on both HTTP/2 and HTTP/1.1). OrigHeaderMap
/// both restores the casing hyper lowercases and fixes the emission order.
#[cfg(feature = "stealth")]
fn chrome_document_header_order() -> wreq::header::OrigHeaderMap {
    let mut order = wreq::header::OrigHeaderMap::new();
    for name in [
        "Host",
        "Connection",
        "sec-ch-ua",
        "sec-ch-ua-mobile",
        "sec-ch-ua-platform",
        "Upgrade-Insecure-Requests",
        "User-Agent",
        "Accept",
        "Sec-Fetch-Site",
        "Sec-Fetch-Mode",
        "Sec-Fetch-User",
        "Sec-Fetch-Dest",
        "Accept-Encoding",
        "Accept-Language",
        "Priority",
        "Referer",
        "Origin",
        "Cookie",
        "Content-Type",
        "Content-Length",
    ] {
        order.insert(name);
    }
    order
}

/// Chrome's wire header order for scripted fetch()/XHR and subresources: the
/// client hints are spelled in the other order and neither
/// Upgrade-Insecure-Requests nor Sec-Fetch-User is present.
#[cfg(feature = "stealth")]
fn chrome_subresource_header_order() -> wreq::header::OrigHeaderMap {
    let mut order = wreq::header::OrigHeaderMap::new();
    for name in [
        "Host",
        "Connection",
        "sec-ch-ua-platform",
        "User-Agent",
        "sec-ch-ua",
        "sec-ch-ua-mobile",
        "Accept",
        "Sec-Fetch-Site",
        "Sec-Fetch-Mode",
        "Sec-Fetch-Dest",
        "Referer",
        "Accept-Encoding",
        "Accept-Language",
        "Origin",
        "Cookie",
        "Content-Type",
        "Content-Length",
        "Priority",
    ] {
        order.insert(name);
    }
    order
}

/// Apply Chrome's header order plus the explicit HTTP/1.1-only `Host` and
/// keep-alive `Connection` (HTTP/2 carries neither; `:authority` replaces
/// Host there and Chrome sends no `te`).
#[cfg(feature = "stealth")]
fn with_chrome_wire_headers(
    req: wreq::RequestBuilder,
    url: &Url,
    scripted: bool,
) -> wreq::RequestBuilder {
    let order = if scripted {
        chrome_subresource_header_order()
    } else {
        chrome_document_header_order()
    };
    let req = req.orig_headers(order);
    if url.scheme() == "http" {
        let authority = match url.port() {
            Some(port) => format!("{}:{}", url.host_str().unwrap_or(""), port),
            None => url.host_str().unwrap_or("").to_string(),
        };
        req.header("host", authority).header("connection", "keep-alive")
    } else {
        req
    }
}

#[cfg(feature = "stealth")]
fn is_tracker_blocked(url: &Url, block_trackers: bool) -> bool {""",
            ),
            (
                """            if let Some(ua) = header_ua.or(self.user_agent.as_deref()) {
                let computed_hints = header_ua.map(chrome_client_hints);""",
                """            if let Some(ua) = header_ua.or(self.user_agent.as_deref()) {
                let computed_hints = header_ua
                    .filter(|ua| ua.contains("Chrome/"))
                    .map(chrome_client_hints);""",
            ),
            (
                """        if let Some(ua) = header_ua.or(self.user_agent.as_deref()) {
            let computed_hints = header_ua.map(chrome_client_hints);
            req = req.header("user-agent", ua);
            if let Some((brands, platform, mobile)) = computed_hints.as_ref().or(self.user_agent_hints.as_ref()) {
                for (name, value) in [
                    ("sec-ch-ua", brands.as_str()),
                    ("sec-ch-ua-platform", platform.as_str()),
                    ("sec-ch-ua-mobile", *mobile),
                ] {
                    if !headers.keys().chain(extra_headers.keys()).any(|key| key.eq_ignore_ascii_case(name)) {""",
                """        if let Some(ua) = header_ua.or(self.user_agent.as_deref()) {
            let computed_hints = header_ua
                .filter(|ua| ua.contains("Chrome/"))
                .map(chrome_client_hints);
            req = req.header("user-agent", ua);
            if let Some((brands, platform, mobile)) = computed_hints.as_ref().or(self.user_agent_hints.as_ref()) {
                for (name, value) in [
                    ("sec-ch-ua", brands.as_str()),
                    ("sec-ch-ua-platform", platform.as_str()),
                    ("sec-ch-ua-mobile", *mobile),
                ] {
                    if !headers.keys().chain(extra_headers.keys()).any(|key| key.eq_ignore_ascii_case(name)) {""",
            ),
            (
                """            let in_flight = InFlightGuard::new(&self.in_flight);
            let resp = if method == wreq::Method::GET {""",
                """            req = with_chrome_wire_headers(
                req,
                &current_url,
                request.resource_type != crate::ResourceType::Document,
            );
            let in_flight = InFlightGuard::new(&self.in_flight);
            let resp = if method == wreq::Method::GET {""",
            ),
            (
                """        if !body.is_empty() {
            req = req.body(body.to_vec());
        }

        let in_flight = InFlightGuard::new(&self.in_flight);""",
                """        if !body.is_empty() {
            req = req.body(body.to_vec());
        }
        req = with_chrome_wire_headers(req, url, true);

        let in_flight = InFlightGuard::new(&self.in_flight);""",
            ),
        ],
    },
    "vendor/wreq-util/src/emulate/profile/chrome/http2.rs": {
        "marker": "StreamDependency::new(StreamId::zero(), 255, true)",
        "patches": [
            (
                """macro_rules! headers_stream_dependency {
    () => {
        StreamDependency::new(StreamId::zero(), 219, true)
    };
}""",
                """macro_rules! headers_stream_dependency {
    () => {
        // Chrome sends the document HEADERS frame with exclusive=1 and a
        // weight of 256 (wire value 255), not 220.
        StreamDependency::new(StreamId::zero(), 255, true)
    };
}""",
            ),
        ],
    },
}

# One wire identity per profile: the emulation profile (TLS ClientHello +
# HTTP/2 SETTINGS / WINDOW_UPDATE / pseudo-header order), the low-entropy
# Client Hints and the expected JA4 are generated together from the
# User-Agent the device profile chose. Nothing reads the Chrome major from a
# second table.
NET_IDENTITY_PATCHES = {
    "crates/obscura-net/src/wreq_client.rs": {
        "marker": "ChromeWireIdentity",
        "patches": [
            (
                """    fn build_client(
        proxy_url: Option<&str>,
        allow_private_network: bool,
        platform: StealthPlatform,
        chrome_major: u16,
    ) -> Result<wreq::Client, ObscuraNetError> {
        let proxy = proxy_url.map(crate::client::stealth_proxy).transpose()?;
        let emulation_opts = wreq_util::Emulation::builder()
            .profile(chrome_emulation_profile(chrome_major))
            .platform(platform.wreq())
            .build();""",
                """    fn build_client(
        proxy_url: Option<&str>,
        allow_private_network: bool,
        platform: StealthPlatform,
        emulation_profile: wreq_util::Profile,
    ) -> Result<wreq::Client, ObscuraNetError> {
        let proxy = proxy_url.map(crate::client::stealth_proxy).transpose()?;
        let emulation_opts = wreq_util::Emulation::builder()
            .profile(emulation_profile)
            .platform(platform.wreq())
            .build();""",
            ),
            (
                """            client: Self::build_client(
                proxy_url,
                allow_private_network,
                platform,
                CHROME_DEFAULT_MAJOR,
            ),""",
                """            client: Self::build_client(
                proxy_url,
                allow_private_network,
                platform,
                chrome_emulation_profile(CHROME_DEFAULT_MAJOR),
            ),""",
            ),
            (
                """    pub fn with_user_agent(mut self, user_agent: Option<String>) -> Self {
        let user_agent = user_agent.or_else(fastink_profile_user_agent);
        let major = user_agent
            .as_deref()
            .and_then(chrome_major_of)
            .unwrap_or(CHROME_DEFAULT_MAJOR);
        if major != self.chrome_major {
            self.chrome_major = major;
            self.client = Self::build_client(
                self.proxy_url.as_deref(),
                self.allow_private_network,
                self.platform,
                major,
            );
        }
        self.user_agent_hints = user_agent
            .as_deref()
            .filter(|ua| ua.contains("Chrome/"))
            .map(chrome_client_hints);
        self.user_agent = user_agent;
        self
    }""",
                """    pub fn with_user_agent(mut self, user_agent: Option<String>) -> Self {
        let user_agent = user_agent.or_else(fastink_profile_user_agent);
        let identity = user_agent
            .as_deref()
            .and_then(ChromeWireIdentity::from_user_agent);
        let major = identity
            .as_ref()
            .map(|identity| identity.major)
            .unwrap_or(CHROME_DEFAULT_MAJOR);
        if major != self.chrome_major {
            self.chrome_major = major;
            self.client = Self::build_client(
                self.proxy_url.as_deref(),
                self.allow_private_network,
                self.platform,
                identity
                    .as_ref()
                    .map(|identity| identity.emulation)
                    .unwrap_or_else(|| chrome_emulation_profile(CHROME_DEFAULT_MAJOR)),
            );
        }
        self.user_agent_hints = identity.as_ref().map(ChromeWireIdentity::hints);
        self.user_agent = user_agent;
        self
    }""",
            ),
            (
                """        _ => wreq_util::Profile::Chrome145,
    }
}

/// Chrome's wire header order and Title-Case spelling for a document request""",
                """        _ => wreq_util::Profile::Chrome145,
    }
}

/// The complete wire identity of one claimed Chrome version, generated in one
/// place: the emulation profile (TLS ClientHello + HTTP/2 SETTINGS /
/// WINDOW_UPDATE / pseudo-header order), the low-entropy Client Hints and the
/// JA4 the handshake must produce. Built from the User-Agent the device
/// profile chose, so TLS, HTTP/2 and Client Hints can never disagree.
#[derive(Clone, Debug)]
pub(crate) struct ChromeWireIdentity {
    pub major: u16,
    pub emulation: wreq_util::Profile,
    pub sec_ch_ua: String,
    pub sec_ch_ua_platform: String,
    pub sec_ch_ua_mobile: &'static str,
}

impl ChromeWireIdentity {
    /// JA4 every wreq Chrome132+ preset produces (real Chrome 143-147 too).
    #[allow(dead_code)]
    pub(crate) const JA4: &'static str = "t13d1516h2_8daaf6152771_d8a2da3f94cd";

    pub(crate) fn from_user_agent(ua: &str) -> Option<Self> {
        if !ua.contains("Chrome/") {
            return None;
        }
        let major = chrome_major_of(ua)?;
        let (sec_ch_ua, sec_ch_ua_platform, sec_ch_ua_mobile) = chrome_client_hints(ua);
        Some(Self {
            major,
            emulation: chrome_emulation_profile(major),
            sec_ch_ua,
            sec_ch_ua_platform,
            sec_ch_ua_mobile,
        })
    }

    pub(crate) fn hints(&self) -> (String, String, &'static str) {
        (
            self.sec_ch_ua.clone(),
            self.sec_ch_ua_platform.clone(),
            self.sec_ch_ua_mobile,
        )
    }
}

/// Chrome's wire header order and Title-Case spelling for a document request""",
            ),
            (
                """                let computed_hints = header_ua
                    .filter(|ua| ua.contains("Chrome/"))
                    .map(chrome_client_hints);""",
                """                let computed_hints = header_ua
                    .and_then(ChromeWireIdentity::from_user_agent)
                    .map(|identity| identity.hints());""",
            ),
            (
                """            let computed_hints = header_ua
                .filter(|ua| ua.contains("Chrome/"))
                .map(chrome_client_hints);""",
                """            let computed_hints = header_ua
                .and_then(ChromeWireIdentity::from_user_agent)
                .map(|identity| identity.hints());""",
            ),
        ],
    },
    "crates/obscura-net/src/client.rs": {
        "marker": "fastink_profile_client_hints",
        "patches": [
            (
                """pub(crate) fn chrome_client_hints(ua: &str) -> (String, String, &'static str) {""",
                """/// Low-entropy Client Hints from `FASTINK_DEVICE_PROFILE.uaClientHints`,
/// the single source of truth the device profile generates together with the
/// User-Agent. Only when the engine runs standalone (no device profile) do we
/// fall back to deriving them from the UA.
fn fastink_profile_client_hints() -> Option<(String, String, &'static str)> {
    let raw = std::env::var("FASTINK_DEVICE_PROFILE").ok()?;
    let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let hints = value.get("uaClientHints")?.as_object()?;
    let brands = hints.get("Sec-CH-UA")?.as_str()?.to_string();
    let platform = hints.get("Sec-CH-UA-Platform")?.as_str()?.to_string();
    let mobile = if hints.get("Sec-CH-UA-Mobile").and_then(|v| v.as_str()) == Some("?1") {
        "?1"
    } else {
        "?0"
    };
    Some((brands, platform, mobile))
}

pub(crate) fn chrome_client_hints(ua: &str) -> (String, String, &'static str) {
    if let Some(hints) = fastink_profile_client_hints() {
        return hints;
    }""",
            ),
        ],
    },
}

# The stock Chrome 132+ wreq-util presets already match Chrome 145-147 on the
# wire (ClientHello ciphers/extensions/groups, HTTP/2 SETTINGS + WINDOW_UPDATE
# + pseudo-header order); only the HEADERS priority weight above is adjusted.
NET_REPLACE_ALL = {}


# ---- Engine hardening tier 3 (checklist 11-16) ------------------------------
# 11. flow reach metrics: key-request arrival/success counters in the network
#     layer (finally + JS API __obscuraFlowMetrics()).
# 12. session snapshot/restore: `obscura session export/import` over cookies,
#     localStorage and profile.json (profile migrations for seed/timezone/UA).
# 13. automation trace coverage checklist: __obscuraCoverage() in-page checks.
# 15. stable script ids for inline/iframe/worker scripts: content hash + first
#     seen order via __obscuraScripts().
# 16. IPv6 unreachable -> mark host + retry resolved over IPv4.

T3_JS = r"""
/* ---- engine hardening tier 3: flow metrics, coverage, script ids ---- */
(function _obscuraTier3() {
  function _t3Def(name, fn) {
    try { Object.defineProperty(globalThis, name, { value: fn, writable: false, enumerable: false, configurable: true }); } catch (e) {}
  }
  _t3Def('__obscuraFlowMetrics', function __obscuraFlowMetrics() {
    var out;
    try { out = JSON.parse(__obscuraCore.ops.op_t3_flow_metrics('snapshot')); }
    catch (e) { return { error: String(e) }; }
    try {
      var pattern = out.tokenPattern || 'cf-turnstile-response';
      var seen = !!out.tokenRequests;
      if (!seen && typeof document !== 'undefined' && document.getElementsByTagName) {
        var tags = ['input', 'textarea'];
        for (var t = 0; t < tags.length && !seen; t++) {
          var els = document.getElementsByTagName(tags[t]);
          for (var i = 0; i < els.length; i++) {
            var el = els[i];
            if (!el || !el.getAttribute) continue;
            if ((el.getAttribute('name') === pattern || el.id === pattern) && (el.value || el.getAttribute('value'))) { seen = true; break; }
          }
        }
      }
      out.token = { pattern: pattern, seen: seen };
    } catch (e) {}
    return out;
  });
  _t3Def('__obscuraFlowReset', function __obscuraFlowReset() {
    try { return JSON.parse(__obscuraCore.ops.op_t3_flow_metrics('reset')); } catch (e) { return { error: String(e) }; }
  });
  _t3Def('__obscuraScripts', function __obscuraScripts() {
    try { return JSON.parse(__obscuraCore.ops.op_t3_scripts('list')); } catch (e) { return { error: String(e) }; }
  });
  _t3Def('__obscuraScriptReset', function __obscuraScriptReset() {
    try { return JSON.parse(__obscuraCore.ops.op_t3_scripts('reset')); } catch (e) { return { error: String(e) }; }
  });
  function _t3Check(id, fn) {
    try { var r = fn(); return { id: id, ok: !!(r && r.ok), detail: r && r.detail !== undefined ? String(r.detail) : '' }; }
    catch (e) { return { id: id, ok: false, detail: 'throw:' + (e && e.name) + ':' + (e && e.message) }; }
  }
  _t3Def('__obscuraCoverage', function __obscuraCoverage() {
    var items = [];
    items.push(_t3Check('webdriver', function() { var w = navigator.webdriver; return { ok: w !== true, detail: String(w) }; }));
    items.push(_t3Check('plugins', function() { var n = navigator.plugins ? navigator.plugins.length : -1; return { ok: n > 0, detail: n }; }));
    items.push(_t3Check('languages', function() {
      var l = navigator.languages;
      var ok = !!(l && l.length && navigator.language && Array.prototype.indexOf.call(l, navigator.language) >= 0);
      return { ok: ok, detail: navigator.language + ' / ' + (l ? Array.prototype.join.call(l, ',') : 'none') };
    }));
    items.push(_t3Check('ua_not_headless', function() { var ua = navigator.userAgent || ''; return { ok: !/Headless|Phantom|Electron/i.test(ua), detail: ua.slice(0, 40) }; }));
    items.push(_t3Check('chrome_object', function() { return { ok: typeof window.chrome === 'undefined', detail: typeof window.chrome }; }));
    items.push(_t3Check('permissions', function() { var p = navigator.permissions; return { ok: !!(p && typeof p.query === 'function'), detail: p ? p.constructor.name : 'none' }; }));
    items.push(_t3Check('speech_voices', function() { var s = globalThis.speechSynthesis; var n = s && s.getVoices ? s.getVoices().length : -1; return { ok: n > 0, detail: n }; }));
    items.push(_t3Check('media_devices', function() { var m = navigator.mediaDevices; return { ok: !!(m && typeof m.enumerateDevices === 'function'), detail: m ? m.constructor.name : 'none' }; }));
    items.push(_t3Check('battery_api', function() { return { ok: typeof navigator.getBattery === 'function', detail: typeof navigator.getBattery }; }));
    items.push(_t3Check('fonts_check', function() { var f = document.fonts; return { ok: !!(f && typeof f.check === 'function'), detail: f ? 'present' : 'none' }; }));
    items.push(_t3Check('timezone', function() {
      var tz = ''; try { tz = Intl.DateTimeFormat().resolvedOptions().timeZone || ''; } catch (e) {}
      var off = new Date().getTimezoneOffset();
      return { ok: !!tz && typeof off === 'number', detail: tz + ' offset=' + off };
    }));
    items.push(_t3Check('canvas_perturbed', function() {
      try {
        var c = document.createElement('canvas'); c.width = 8; c.height = 8;
        var ctx = c.getContext('2d');
        if (!ctx) return { ok: false, detail: 'no 2d context' };
        ctx.fillStyle = '#804020'; ctx.fillRect(0, 0, 8, 8);
        var d = ctx.getImageData(0, 0, 8, 8).data;
        var diff = 0;
        for (var i = 0; i < d.length; i += 4) {
          diff += Math.abs(d[i] - 128) + Math.abs(d[i + 1] - 64) + Math.abs(d[i + 2] - 32);
        }
        return { ok: diff > 0 && diff < 8 * 8 * 6, detail: 'pixel_diff=' + diff };
      } catch (e) { return { ok: false, detail: 'throw:' + (e && e.message) }; }
    }));
    var covered = 0;
    for (var i = 0; i < items.length; i++) if (items[i].ok) covered++;
    return { covered: covered, total: items.length, items: items };
  });
})();
"""

T3_JS_ANCHOR = "(function _markBuiltinsNative() {"

T3_BOOTSTRAP_PATCHES = [
    ("tier3 js", T3_JS_ANCHOR, T3_JS + "\n" + T3_JS_ANCHOR),
    (
        "tier3 classic script id",
        "function _executeClassicScript(source) {\n  __obscuraCore.ops.op_execute_classic_script(_executeClassicScript, source);\n}",
        "function _executeClassicScript(source) {\n  try { __obscuraCore.ops.op_t3_script_register(String(source), \"\", \"classic\"); } catch (_t3e) {}\n  __obscuraCore.ops.op_execute_classic_script(_executeClassicScript, source);\n}",
    ),
    (
        "tier3 worker script id",
        "      _workerEvaluate ??= new _workerFunction('source', 'with (this) { eval(source); }');",
        "      _workerEvaluate ??= new _workerFunction('source', 'with (this) { eval(source); }');\n      try { __obscuraCore.ops.op_t3_script_register(String(source), String(this._url || \"\"), \"worker\"); } catch (_t3e) {}",
    ),
]
T3_BOOTSTRAP_MARKERS = ("__obscuraCoverage",)


T3_OPS_CODE = r"""/// Tier-3 script identity registry: one entry per distinct script source,
/// identified by its SHA-256 content hash and first-seen order, shared by the
/// top page, iframes and workers. Stable across runs and frames.
struct T3ScriptEntry {
    hash: String,
    ordinal: usize,
    kind: String,
    url: String,
    length: usize,
    seen: usize,
}

fn t3_scripts_state() -> &'static std::sync::Mutex<Vec<T3ScriptEntry>> {
    static STATE: std::sync::OnceLock<std::sync::Mutex<Vec<T3ScriptEntry>>> =
        std::sync::OnceLock::new();
    STATE.get_or_init(|| std::sync::Mutex::new(Vec::new()))
}

pub fn t3_register_script(source: &str, url: &str, kind: &str) -> String {
    use sha2::Digest;
    let digest = format!("{:x}", sha2::Sha256::digest(source.as_bytes()));
    let mut list = t3_scripts_state()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(entry) = list.iter_mut().find(|entry| entry.hash == digest) {
        entry.seen += 1;
        return serde_json::json!({
            "id": format!("h:{}", &entry.hash[..16]),
            "ordinal": entry.ordinal,
            "first": false,
        })
        .to_string();
    }
    let ordinal = list.len() + 1;
    list.push(T3ScriptEntry {
        hash: digest.clone(),
        ordinal,
        kind: kind.to_string(),
        url: url.to_string(),
        length: source.len(),
        seen: 1,
    });
    serde_json::json!({
        "id": format!("h:{}", &digest[..16]),
        "ordinal": ordinal,
        "first": true,
    })
    .to_string()
}

#[op2]
#[string]
fn op_t3_script_register(
    #[string] source: &str,
    #[string] url: &str,
    #[string] kind: &str,
) -> String {
    t3_register_script(source, url, kind)
}

#[op2]
#[string]
fn op_t3_scripts(#[string] command: &str) -> String {
    let mut list = t3_scripts_state()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if command == "reset" {
        list.clear();
        return "{\"reset\":true}".to_string();
    }
    let items: Vec<serde_json::Value> = list
        .iter()
        .map(|entry| {
            serde_json::json!({
                "id": format!("h:{}", &entry.hash[..16]),
                "hash": entry.hash,
                "ordinal": entry.ordinal,
                "kind": entry.kind,
                "url": entry.url,
                "length": entry.length,
                "seen": entry.seen,
            })
        })
        .collect();
    serde_json::json!({ "count": items.len(), "items": items }).to_string()
}

#[op2]
#[string]
fn op_t3_flow_metrics(#[string] command: &str) -> String {
    match command {
        "reset" => {
            obscura_net::flow_metrics::reset();
            "{\"reset\":true}".to_string()
        }
        _ => obscura_net::flow_metrics::snapshot_json(),
    }
}

#[op2(fast)]
fn op_set_cookie("""

T3_OPS_ANCHOR = "#[op2(fast)]\nfn op_set_cookie("
T3_OPS_REGISTER_ANCHOR = "        op_indexed_db(),"
T3_OPS_REGISTER_NEW = """        op_indexed_db(),
        op_t3_script_register(),
        op_t3_scripts(),
        op_t3_flow_metrics(),"""
T3_OPS_PATCHES = [
    ("tier3 ops", T3_OPS_ANCHOR, T3_OPS_CODE),
    ("tier3 op register", T3_OPS_REGISTER_ANCHOR, T3_OPS_REGISTER_NEW),
]
T3_OPS_MARKERS = ("op_t3_flow_metrics",)


T3_NET_MODULE = r"""
/// Engine hardening tier 3: key-request ("flow") reach counters. Every request
/// that passes through either HTTP client is tallied per configured URL
/// substring so arrival/success rates of flow milestones (e.g. Turnstile's
/// `/fo/`, `/pat/` and token requests) are built-in metrics instead of manual
/// log greps. Configure with OBSCURA_FLOW_PATTERNS (comma-separated
/// `name=substring`, default `/fo/,/pat/`) and OBSCURA_FLOW_TOKEN (default
/// `cf-turnstile-response`). Read it from the page with
/// `__obscuraFlowMetrics()` or reset with `__obscuraFlowReset()`.
pub mod flow_metrics {
    use std::sync::{Mutex, MutexGuard, OnceLock};

    struct FlowPattern {
        name: String,
        needle: String,
        arrived: u64,
        succeeded: u64,
        failed: u64,
        last_status: Option<u16>,
        statuses: Vec<u16>,
    }

    struct FlowState {
        patterns: Vec<FlowPattern>,
        token: String,
        token_hits: u64,
        total: u64,
    }

    fn from_env() -> FlowState {
        let raw = std::env::var("OBSCURA_FLOW_PATTERNS")
            .unwrap_or_else(|_| "/fo/,/pat/".to_string());
        let mut patterns = Vec::new();
        for part in raw.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let (name, needle) = match part.split_once('=') {
                Some((name, needle)) => (name.trim().to_string(), needle.trim().to_string()),
                None => (part.to_string(), part.to_string()),
            };
            if needle.is_empty() {
                continue;
            }
            patterns.push(FlowPattern {
                name,
                needle,
                arrived: 0,
                succeeded: 0,
                failed: 0,
                last_status: None,
                statuses: Vec::new(),
            });
        }
        let token = std::env::var("OBSCURA_FLOW_TOKEN")
            .unwrap_or_else(|_| "cf-turnstile-response".to_string());
        FlowState { patterns, token, token_hits: 0, total: 0 }
    }

    fn state() -> MutexGuard<'static, FlowState> {
        static STATE: OnceLock<Mutex<FlowState>> = OnceLock::new();
        STATE
            .get_or_init(|| Mutex::new(from_env()))
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn record_request(url: &str) {
        let mut state = state();
        state.total += 1;
        if !state.token.is_empty() && url.contains(&state.token) {
            state.token_hits += 1;
        }
        for pattern in state.patterns.iter_mut() {
            if url.contains(&pattern.needle) {
                pattern.arrived += 1;
            }
        }
    }

    pub fn record_response(url: &str, status: u16) {
        let mut state = state();
        for pattern in state.patterns.iter_mut() {
            if url.contains(&pattern.needle) {
                if status > 0 && status < 400 {
                    pattern.succeeded += 1;
                } else {
                    pattern.failed += 1;
                }
                pattern.last_status = Some(status);
                if pattern.statuses.len() < 8 {
                    pattern.statuses.push(status);
                }
            }
        }
    }

    pub fn record_error(url: &str) {
        let mut state = state();
        for pattern in state.patterns.iter_mut() {
            if url.contains(&pattern.needle) {
                pattern.failed += 1;
                pattern.last_status = Some(0);
            }
        }
    }

    pub fn reset() {
        let mut state = state();
        state.total = 0;
        state.token_hits = 0;
        for pattern in state.patterns.iter_mut() {
            pattern.arrived = 0;
            pattern.succeeded = 0;
            pattern.failed = 0;
            pattern.last_status = None;
            pattern.statuses.clear();
        }
    }

    pub fn snapshot_json() -> String {
        let state = state();
        let patterns: Vec<serde_json::Value> = state
            .patterns
            .iter()
            .map(|pattern| {
                serde_json::json!({
                    "name": pattern.name,
                    "pattern": pattern.needle,
                    "arrived": pattern.arrived,
                    "succeeded": pattern.succeeded,
                    "failed": pattern.failed,
                    "lastStatus": pattern.last_status,
                    "statuses": pattern.statuses,
                })
            })
            .collect();
        serde_json::json!({
            "total": state.total,
            "patterns": patterns,
            "tokenPattern": state.token,
            "tokenRequests": state.token_hits,
        })
        .to_string()
    }
}

/// Engine hardening tier 3: IPv6-unreachable hosts fall back to IPv4.
///
/// When a connect attempt fails with an unreachable/timed-out style error the
/// host is remembered and subsequent DNS answers from the SSRF resolver drop
/// its IPv6 addresses (as long as an IPv4 address exists), and the request is
/// retried once over the IPv4 path.
pub mod ipv6_fallback {
    use std::collections::HashSet;
    use std::net::SocketAddr;
    use std::sync::{Mutex, MutexGuard, OnceLock};

    fn broken() -> MutexGuard<'static, HashSet<String>> {
        static BROKEN: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
        BROKEN
            .get_or_init(|| Mutex::new(HashSet::new()))
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn is_broken(host: &str) -> bool {
        broken().contains(host)
    }

    pub fn mark_broken(host: &str) {
        broken().insert(host.to_string());
    }

    pub fn clear() {
        broken().clear();
    }

    /// Whether a failed send looks like the host's IPv6 path is dead and the
    /// host has not been marked yet.
    pub fn should_fallback(host: &str, message: &str) -> bool {
        if is_broken(host) {
            return false;
        }
        let lower = message.to_ascii_lowercase();
        lower.contains("unreachable")
            || lower.contains("no route to host")
            || lower.contains("os error 101")
            || lower.contains("os error 113")
    }

    /// Drop IPv6 answers for a host already known to have a broken IPv6 path
    /// while keeping its IPv4 answers. Other hosts are returned unchanged.
    pub fn prefer_ipv4(host: &str, addrs: Vec<SocketAddr>) -> Vec<SocketAddr> {
        if !is_broken(host) {
            return addrs;
        }
        let v4: Vec<SocketAddr> = addrs.iter().copied().filter(|addr| addr.is_ipv4()).collect();
        if v4.is_empty() {
            addrs
        } else {
            v4
        }
    }
}
"""

T3_NET_LIB_ANCHOR = "pub use operator_hint::private_network_error_hint;"
T3_NET_LIB_REPL = "pub use operator_hint::private_network_error_hint;\n" + T3_NET_MODULE

T3_WREQ_PATCHES = [
    (
        "tier3 flow request",
        "            let request_info = RequestInfo {\n                url: current_url.clone(),\n                method: method.to_string(),\n                headers: effective_headers.clone(),\n                resource_type: request.resource_type,\n            };",
        "            crate::flow_metrics::record_request(current_url.as_str());\n            let request_info = RequestInfo {\n                url: current_url.clone(),\n                method: method.to_string(),\n                headers: effective_headers.clone(),\n                resource_type: request.resource_type,\n            };",
    ),
    (
        "tier3 flow response",
        "            let resp = if method == wreq::Method::GET {\n                send_get_with_connection_reset_retry(req, &current_url).await\n            } else { req.send().await }\n\n                .map_err(|e| {\n                    request_error(&current_url, &e)\n                })?;\n\n            let status = resp.status();",
        "            let resp = if method == wreq::Method::GET {\n                send_get_with_connection_reset_retry(req, &current_url).await\n            } else { send_with_ipv4_fallback(req, &current_url).await }\n\n                .map_err(|e| {\n                    crate::flow_metrics::record_error(current_url.as_str());\n                    request_error(&current_url, &e)\n                })?;\n\n            let status = resp.status();\n            crate::flow_metrics::record_response(current_url.as_str(), status.as_u16());",
    ),
    (
        "tier3 flow fetch metrics",
        "        let in_flight = InFlightGuard::new(&self.in_flight);\n        let resp = req.send().await.map_err(|e| {\n            request_error(url, &e)\n        })?;\n\n        let status = resp.status();",
        "        let in_flight = InFlightGuard::new(&self.in_flight);\n        crate::flow_metrics::record_request(url.as_str());\n        let resp = send_with_ipv4_fallback(req, url).await.map_err(|e| {\n            crate::flow_metrics::record_error(url.as_str());\n            request_error(url, &e)\n        })?;\n\n        let status = resp.status();\n        crate::flow_metrics::record_response(url.as_str(), status.as_u16());",
    ),
    (
        "tier3 wreq resolver ipv4",
        "            let addrs: Vec<std::net::SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))\n                .await\n                .map_err(|e| -> Box<dyn Error + Send + Sync> { Box::new(e) })?\n                .collect();\n            if !allow {",
        "            let addrs: Vec<std::net::SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))\n                .await\n                .map_err(|e| -> Box<dyn Error + Send + Sync> { Box::new(e) })?\n                .collect();\n            let addrs = crate::ipv6_fallback::prefer_ipv4(&host, addrs);\n            if !allow {",
    ),
    (
        "tier3 wreq get retry ipv4",
        "async fn send_get_with_connection_reset_retry(\n    request: wreq::RequestBuilder,\n    url: &Url,\n) -> Result<wreq::Response, wreq::Error> {\n    let retry = request.try_clone();\n    match request.send().await {\n        Err(error) if error.is_connection_reset() => {\n            let Some(retry) = retry else {\n                return Err(error);\n            };\n            tracing::debug!(%url, \"retrying GET after connection reset\");\n            retry.send().await\n        }\n        result => result,\n    }\n}",
        "async fn send_get_with_connection_reset_retry(\n    request: wreq::RequestBuilder,\n    url: &Url,\n) -> Result<wreq::Response, wreq::Error> {\n    let retry = request.try_clone();\n    match request.send().await {\n        Err(error) if error.is_connection_reset() => {\n            let Some(retry) = retry else {\n                return Err(error);\n            };\n            tracing::debug!(%url, \"retrying GET after connection reset\");\n            retry.send().await\n        }\n        Err(error) => {\n            if let (Some(host), Some(retry)) = (url.host_str(), retry) {\n                if crate::ipv6_fallback::should_fallback(host, &format!(\"{}: {}\", error, crate::client::error_chain(&error))) {\n                    crate::ipv6_fallback::mark_broken(host);\n                    tracing::debug!(%url, \"connect failed on IPv6, retrying over IPv4\");\n                    return retry.send().await;\n                }\n            }\n            Err(error)\n        }\n        result => result,\n    }\n}\n\n#[cfg(feature = \"stealth\")]\nasync fn send_with_ipv4_fallback(\n    request: wreq::RequestBuilder,\n    url: &Url,\n) -> Result<wreq::Response, wreq::Error> {\n    let retry = request.try_clone();\n    match request.send().await {\n        Err(error) => {\n            if let (Some(host), Some(retry)) = (url.host_str(), retry) {\n                if crate::ipv6_fallback::should_fallback(host, &format!(\"{}: {}\", error, crate::client::error_chain(&error))) {\n                    crate::ipv6_fallback::mark_broken(host);\n                    tracing::debug!(%url, \"connect failed on IPv6, retrying over IPv4\");\n                    return retry.send().await;\n                }\n            }\n            Err(error)\n        }\n        result => result,\n    }\n}",
    ),
]
T3_WREQ_MARKERS = ("crate::flow_metrics::record_response(url.as_str(), status.as_u16());",)

T3_CLIENT_PATCHES = [
    (
        "tier3 client resolver ipv4",
        "            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))\n                .await\n                .map_err(|e| -> Box<dyn std::error::Error + Send + Sync> { Box::new(e) })?\n                .collect();\n            if !allow {",
        "            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))\n                .await\n                .map_err(|e| -> Box<dyn std::error::Error + Send + Sync> { Box::new(e) })?\n                .collect();\n            let addrs = crate::ipv6_fallback::prefer_ipv4(&host, addrs);\n            if !allow {",
    ),
    (
        "tier3 client send ipv4",
        "            let in_flight = InFlightGuard::new(&self.in_flight);\n            let resp = send_request(Some(self), req_builder).await.map_err(|e| {\n                request_error(&current_url, &e)\n            })?;\n\n            let status = resp.status();",
        "            let in_flight = InFlightGuard::new(&self.in_flight);\n            crate::flow_metrics::record_request(current_url.as_str());\n            let t3_retry = req_builder.try_clone();\n            let resp = match send_request(Some(self), req_builder).await {\n                Ok(resp) => resp,\n                Err(e) => {\n                    let retried = match (t3_retry, current_url.host_str()) {\n                        (Some(builder), Some(host))\n                            if crate::ipv6_fallback::should_fallback(host, &format!(\"{}: {}\", e, error_chain(&e))) =>\n                        {\n                            crate::ipv6_fallback::mark_broken(host);\n                            tracing::debug!(%current_url, \"connect failed on IPv6, retrying over IPv4\");\n                            send_request(Some(self), builder).await\n                        }\n                        _ => Err(e),\n                    };\n                    retried.map_err(|e| {\n                        crate::flow_metrics::record_error(current_url.as_str());\n                        request_error(&current_url, &e)\n                    })?\n                }\n            };\n\n            let status = resp.status();\n            crate::flow_metrics::record_response(current_url.as_str(), status.as_u16());",
    ),
]
T3_CLIENT_MARKERS = (
    "crate::flow_metrics::record_response(current_url.as_str(), status.as_u16());",
    "crate::ipv6_fallback::prefer_ipv4",
)


# ---- 12. session snapshot/restore (CLI) ----
T3_RUNTIME_ANCHOR = """    fn execute_classic_script(&mut self, name: &str, source: &str, fetched: bool) -> Result<(), String> {
        self.begin_javascript_task();
        let script_url = name.to_string();"""
T3_RUNTIME_REPL = """    fn execute_classic_script(&mut self, name: &str, source: &str, fetched: bool) -> Result<(), String> {
        self.begin_javascript_task();
        let script_url = name.to_string();
        if !name.starts_with('<') && name.len() < 2048 {
            crate::ops::t3_register_script(
                source,
                name,
                if fetched { "classic-external" } else { "classic-inline" },
            );
        }"""
T3_RUNTIME_PATCHES = [("tier3 script id runtime", T3_RUNTIME_ANCHOR, T3_RUNTIME_REPL)]
T3_RUNTIME_MARKERS = ("t3_register_script",)


T3_FRAME_ANCHOR = """                let (previous, generation) = {
                    let mut state = state.borrow_mut();
                    (state.current_script.replace(script.node), state.document_generation)
                };
                let result = self.execute_script(parent, &source);"""
T3_FRAME_REPL = """                crate::ops::t3_register_script(
                    &source,
                    if script.src.is_empty() { self.url() } else { name.as_str() },
                    if script.src.is_empty() { "classic-inline" } else { "classic-external" },
                );
                let (previous, generation) = {
                    let mut state = state.borrow_mut();
                    (state.current_script.replace(script.node), state.document_generation)
                };
                let result = self.execute_script(parent, &source);"""
T3_FRAME_PATCHES = [("tier3 frame script id", T3_FRAME_ANCHOR, T3_FRAME_REPL)]
T3_FRAME_MARKERS = ("t3_register_script",)


T3_CLI_COMMAND_ANCHOR = """    /// Manage named identities: a proxy, browser profile, timezone,
    /// geolocation, User-Agent, and cookie storage used together via
    /// `--identity <NAME>`.
    Identity {
        #[command(subcommand)]
        action: IdentityAction,
    },
}"""
T3_CLI_COMMAND_REPL = """    /// Manage named identities: a proxy, browser profile, timezone,
    /// geolocation, User-Agent, and cookie storage used together via
    /// `--identity <NAME>`.
    Identity {
        #[command(subcommand)]
        action: IdentityAction,
    },
    /// Export or import a portable session snapshot (cookies, localStorage,
    /// profile metadata) for a storage directory.
    Session {
        #[command(subcommand)]
        action: SessionAction,
    },
}"""

T3_CLI_ENUM_ANCHOR = """    /// List the built-in browser profiles usable with --profile.
    Profiles,
}"""
T3_CLI_ENUM_REPL = """    /// List the built-in browser profiles usable with --profile.
    Profiles,
}

#[derive(Subcommand)]
enum SessionAction {
    /// Write cookies, localStorage and profile metadata into one JSON file.
    Export {
        /// Storage directory to snapshot. Defaults to --storage-dir.
        #[arg(long)]
        storage_dir: Option<std::path::PathBuf>,
        /// Destination file; prints to stdout when omitted.
        #[arg(long)]
        out: Option<std::path::PathBuf>,
    },
    /// Restore a snapshot into a storage directory.
    Import {
        /// Storage directory to restore into. Defaults to --storage-dir.
        #[arg(long)]
        storage_dir: Option<std::path::PathBuf>,
        /// Snapshot file written by `session export`, or - for stdin.
        #[arg(long)]
        input: std::path::PathBuf,
    },
}"""

T3_CLI_HANDLE_ANCHOR = """    if let Some(Command::Identity { .. }) = args.command {
        if args.identity.is_some() {
            anyhow::bail!("--identity cannot be combined with `obscura identity`");
        }
        let Some(Command::Identity { action }) = args.command.take() else {
            unreachable!()
        };
        return run_identity_command(action, &args);
    }"""
T3_CLI_HANDLE_REPL = T3_CLI_HANDLE_ANCHOR + """

    if let Some(Command::Session { .. }) = args.command {
        let Some(Command::Session { action }) = args.command.take() else {
            unreachable!()
        };
        return run_session_command(action, &args);
    }"""

T3_CLI_PROFILE_ANCHOR = """    // Pin the process timezone before V8/ICU reads it. V8 sources the zone for"""
T3_CLI_PROFILE_REPL = """    apply_session_profile(&mut args);

    // Pin the process timezone before V8/ICU reads it. V8 sources the zone for"""

T3_CLI_FUNCS_ANCHOR = """fn apply_identity(args: &mut Args, id: identity::Resolved) {"""
T3_CLI_FUNCS_NEW = r"""fn session_storage_dir(args: &Args) -> Option<std::path::PathBuf> {
    if let Some(dir) = args.storage_dir.clone() {
        return Some(dir);
    }
    match args.command.as_ref() {
        Some(Command::Fetch { storage_dir, .. })
        | Some(Command::Serve { storage_dir, .. }) => storage_dir.clone(),
        _ => None,
    }
}

fn apply_session_profile(args: &mut Args) {
    let Some(dir) = session_storage_dir(args) else { return; };
    let Ok(text) = std::fs::read_to_string(dir.join("profile.json")) else { return; };
    let Ok(profile) = serde_json::from_str::<serde_json::Value>(&text) else { return; };
    let Some(map) = profile.as_object() else { return; };
    for (key, value) in map {
        let Some(value) = value.as_str() else { continue; };
        if value.trim().is_empty() { continue; }
        match key.as_str() {
            "OBSCURA_FINGERPRINT_SEED" | "OBSCURA_TIMEZONE" | "OBSCURA_LOCALE"
            | "OBSCURA_PROFILE" | "OBSCURA_GEOLOCATION" => {
                if std::env::var_os(key).is_none() {
                    // SAFETY: runs before any V8 isolate or worker starts.
                    unsafe { std::env::set_var(key, value); }
                }
            }
            "OBSCURA_USER_AGENT" => {
                if args.user_agent.is_none() { args.user_agent = Some(value.to_string()); }
            }
            "OBSCURA_PLATFORM" => {
                if args.platform.is_none() { args.platform = Some(value.to_string()); }
            }
            _ => {}
        }
    }
}

fn session_export_snapshot(dir: &std::path::Path) -> anyhow::Result<serde_json::Value> {
    let cookies = std::fs::read_to_string(dir.join("cookies.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    let mut storage = serde_json::Map::new();
    if let Ok(entries) = std::fs::read_dir(dir.join("localStorage")) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") { continue; }
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else { continue; };
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
                    storage.insert(name.to_string(), value);
                }
            }
        }
    }
    let mut profile = serde_json::Map::new();
    for key in [
        "OBSCURA_FINGERPRINT_SEED", "OBSCURA_TIMEZONE", "OBSCURA_LOCALE",
        "OBSCURA_PROFILE", "OBSCURA_GEOLOCATION",
    ] {
        if let Ok(value) = std::env::var(key) {
            if !value.trim().is_empty() {
                profile.insert(key.to_string(), serde_json::Value::String(value));
            }
        }
    }
    if let Ok(text) = std::fs::read_to_string(dir.join("profile.json")) {
        if let Ok(existing) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(map) = existing.as_object() {
                for (key, value) in map {
                    profile.entry(key.clone()).or_insert_with(|| value.clone());
                }
            }
        }
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    Ok(serde_json::json!({
        "version": 1,
        "exported_at_unix": now,
        "cookies": cookies,
        "local_storage": serde_json::Value::Object(storage),
        "profile": serde_json::Value::Object(profile),
    }))
}

fn session_import_snapshot(
    dir: &std::path::Path,
    snapshot: &serde_json::Value,
) -> anyhow::Result<(usize, usize, bool)> {
    std::fs::create_dir_all(dir)?;
    let mut cookie_count = 0;
    if let Some(cookies) = snapshot.get("cookies") {
        if cookies.is_array() {
            std::fs::write(dir.join("cookies.json"), serde_json::to_string(cookies)?)?;
            cookie_count = cookies.as_array().map(|list| list.len()).unwrap_or(0);
        }
    }
    let mut files = 0;
    if let Some(storage) = snapshot.get("local_storage").and_then(|value| value.as_object()) {
        let root = dir.join("localStorage");
        std::fs::create_dir_all(&root)?;
        for (name, value) in storage {
            let safe = name.ends_with(".json")
                && !name.starts_with('.')
                && !name.contains('/')
                && !name.contains('\\');
            if !safe { continue; }
            std::fs::write(root.join(name), serde_json::to_string(value)?)?;
            files += 1;
        }
    }
    let mut has_profile = false;
    if let Some(profile) = snapshot.get("profile").and_then(|value| value.as_object()) {
        if !profile.is_empty() {
            std::fs::write(dir.join("profile.json"), serde_json::to_string_pretty(profile)?)?;
            has_profile = true;
        }
    }
    Ok((cookie_count, files, has_profile))
}

fn run_session_command(action: SessionAction, args: &Args) -> anyhow::Result<()> {
    match action {
        SessionAction::Export { storage_dir, out } => {
            let dir = storage_dir.or_else(|| args.storage_dir.clone()).ok_or_else(|| {
                anyhow::anyhow!("session export needs --storage-dir <dir>")
            })?;
            let snapshot = session_export_snapshot(&dir)?;
            let text = serde_json::to_string_pretty(&snapshot)?;
            match out {
                Some(path) => {
                    if let Some(parent) = path.parent() {
                        if !parent.as_os_str().is_empty() {
                            std::fs::create_dir_all(parent)?;
                        }
                    }
                    std::fs::write(&path, text.clone() + "\n")?;
                    eprintln!("session snapshot written to {} ({} bytes)", path.display(), text.len());
                }
                None => println!("{text}"),
            }
            Ok(())
        }
        SessionAction::Import { storage_dir, input } => {
            let dir = storage_dir.or_else(|| args.storage_dir.clone()).ok_or_else(|| {
                anyhow::anyhow!("session import needs --storage-dir <dir>")
            })?;
            let text = if input == std::path::Path::new("-") {
                let mut buffered = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut buffered)?;
                buffered
            } else {
                std::fs::read_to_string(&input)?
            };
            let snapshot: serde_json::Value = serde_json::from_str(&text)?;
            let (cookies, files, profile) = session_import_snapshot(&dir, &snapshot)?;
            eprintln!(
                "session imported into {}: {} cookies, {} storage files, profile={}",
                dir.display(), cookies, files, profile
            );
            Ok(())
        }
    }
}

fn apply_identity(args: &mut Args, id: identity::Resolved) {"""

T3_CLI_PATCHES = [
    ("tier3 session command", T3_CLI_COMMAND_ANCHOR, T3_CLI_COMMAND_REPL),
    ("tier3 session enum", T3_CLI_ENUM_ANCHOR, T3_CLI_ENUM_REPL),
    ("tier3 session handle", T3_CLI_HANDLE_ANCHOR, T3_CLI_HANDLE_REPL),
    ("tier3 session profile", T3_CLI_PROFILE_ANCHOR, T3_CLI_PROFILE_REPL),
    ("tier3 session funcs", T3_CLI_FUNCS_ANCHOR, T3_CLI_FUNCS_NEW),
    (
        "tier3 session unreachable",
        '        Some(Command::Identity { .. }) => unreachable!("handled before setup"),',
        '        Some(Command::Identity { .. }) => unreachable!("handled before setup"),\n        Some(Command::Session { .. }) => unreachable!("handled before setup"),',
    ),
]
T3_CLI_MARKERS = ("run_session_command",)


def apply_tier3(src_root):
    targets = [
        ("crates/obscura-js/js/bootstrap.js", T3_BOOTSTRAP_MARKERS, T3_BOOTSTRAP_PATCHES),
        ("crates/obscura-js/src/ops.rs", T3_OPS_MARKERS, T3_OPS_PATCHES),
        ("crates/obscura-net/src/lib.rs", ("pub mod flow_metrics",), [("tier3 net module", T3_NET_LIB_ANCHOR, T3_NET_LIB_REPL)]),
        ("crates/obscura-net/src/wreq_client.rs", T3_WREQ_MARKERS, T3_WREQ_PATCHES),
        ("crates/obscura-net/src/client.rs", T3_CLIENT_MARKERS, T3_CLIENT_PATCHES),
        ("crates/obscura-js/src/runtime.rs", T3_RUNTIME_MARKERS, T3_RUNTIME_PATCHES),
        ("crates/obscura-js/src/frame.rs", T3_FRAME_MARKERS, T3_FRAME_PATCHES),
        ("crates/obscura-cli/src/main.rs", T3_CLI_MARKERS, T3_CLI_PATCHES),
    ]
    for relative, markers, patches in targets:
        rc = apply(os.path.join(src_root, relative), patches, markers)
        if rc:
            return rc
    return 0


# ---- Wire header leaks (subresource semantics, Referer, empty placeholders) ----
# 1. The wreq profile default template no longer carries the navigation headers
#    (see NET_PATCHES), so recipe defaults are clean; ops.rs still inserts empty
#    "sec-fetch-user"/"upgrade-insecure-requests" placeholders to mask them. Drop
#    empty values so fetch/XHR do not send blank headers.
# 2. Scripted fetch/XHR only got an origin-level Referer because the JS fetch
#    path passed document_url for Script requests only; Firefox sends the full
#    document URL same-origin (origin cross-origin).
# 3. Parser-fetched classic <script src> went through the plain HTTP client
#    (Chrome UA + sec-ch-ua) instead of the stealth client, unlike stylesheets.

WIRE_PATCHES = {
    "crates/obscura-net/src/wreq_client.rs": [
        (
            """            for (k, v) in effective_headers.iter().filter(|(k, _)| !k.eq_ignore_ascii_case("user-agent")) {
                if k.eq_ignore_ascii_case("origin") {
                    continue;
                }
                req = req.header(k.as_str(), v.as_str());
            }""",
            """            for (k, v) in effective_headers.iter().filter(|(k, _)| !k.eq_ignore_ascii_case("user-agent")) {
                if k.eq_ignore_ascii_case("origin") || v.is_empty() {
                    continue;
                }
                req = req.header(k.as_str(), v.as_str());
            }""",
        ),
        (
            """        for (k, v) in headers.iter().filter(|(k, _)| !k.eq_ignore_ascii_case("user-agent")) {
            req = req.header(k.as_str(), v.as_str());
        }
        if !body.is_empty() {""",
            """        for (k, v) in headers.iter().filter(|(k, _)| !k.eq_ignore_ascii_case("user-agent")) {
            if v.is_empty() {
                continue;
            }
            req = req.header(k.as_str(), v.as_str());
        }
        if !body.is_empty() {""",
        ),
    ],
    "crates/obscura-js/src/ops.rs": [
        (
            """        let document_url = (resource_type == ResourceType::Script)
            .then(|| script_document_url(&gs.url, gs.about_base_url.as_deref())).flatten();""",
            """        let document_url = script_document_url(&gs.url, gs.about_base_url.as_deref());""",
        ),
    ],
    "crates/obscura-browser/src/page.rs": [
        (
            """                    let request = ResourceRequest::subresource(ResourceType::Script, &initiator);
                    match client
                        .fetch_resource_with_callbacks(&parsed, request, Some(&cbs))
                        .await
                    {""",
            """                    let request = ResourceRequest::subresource(ResourceType::Script, &initiator);
                    #[cfg(feature = "stealth")]
                    let fetched = match &page.stealth_client {
                        Some(stealth) => stealth
                            .fetch_resource_with_callbacks(&parsed, request, Some(&cbs))
                            .await,
                        None => client
                            .fetch_resource_with_callbacks(&parsed, request, Some(&cbs))
                            .await,
                    };
                    #[cfg(not(feature = "stealth"))]
                    let fetched = client
                        .fetch_resource_with_callbacks(&parsed, request, Some(&cbs))
                        .await;
                    match fetched {""",
        ),
    ],
}


DEBUGGER_PATCHES = {
    "crates/obscura-cdp/src/dispatch.rs": [
        (
            """        "Log" | "Performance" | "Security" | "CSS" | "ServiceWorker" | "Inspector" | "Debugger"
        | "Profiler" | "HeapProfiler" | "Overlay" | "Audits" => Ok(json!({})),""",
            """        "Log" | "Performance" | "Security" | "CSS" | "ServiceWorker" | "Inspector"
        | "Profiler" | "HeapProfiler" | "Overlay" | "Audits" => Ok(json!({})),
        // Obscura has no V8 inspector session, so there is no paused state, no
        // call frames and no script registry to break on. `enable` stays an
        // accepted no-op so CDP clients can connect, but stateful Debugger
        // calls now fail loudly instead of returning `{}` and making a
        // conditional breakpoint look installed while Debugger.paused is
        // never emitted.
        "Debugger" if method == "Debugger.enable" => Ok(json!({ "debuggerId": "obscura-no-inspector" })),
        "Debugger" => Err(format!(
            "{} is not supported: Obscura has no V8 inspector session (Debugger.paused is never emitted)",
            method
        )),""",
        ),
    ],
}


def apply_net(src_root):
    for rel, spec in NET_PATCHES.items():
        path = os.path.join(src_root, rel)
        with open(path, "r", encoding="utf-8") as fh:
            src = fh.read()
        if spec["marker"] in src:
            print(f"already patched: {path}")
            continue
        for anchor, repl in spec["patches"]:
            if anchor not in src:
                print(f"FAIL network anchor in {path}: not found")
                return 1
            src = src.replace(anchor, repl)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(src)
        print(f"patched network layer: {path}")
    for rel, patches in {**WIRE_PATCHES, **DEBUGGER_PATCHES}.items():
        path = os.path.join(src_root, rel)
        with open(path, "r", encoding="utf-8") as fh:
            src = fh.read()
        changed = False
        for anchor, repl in patches:
            if repl in src:
                continue
            if src.count(anchor) != 1:
                print(f"FAIL wire anchor in {path}: found {src.count(anchor)} times")
                return 1
            src = src.replace(anchor, repl)
            changed = True
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(src)
            print(f"patched wire headers: {path}")
        else:
            print(f"already patched: {path}")
    for rel, replacements in NET_REPLACE_ALL.items():
        path = os.path.join(src_root, rel)
        with open(path, "r", encoding="utf-8") as fh:
            src = fh.read()
        changed = False
        for anchor, repl in replacements:
            if anchor in src:
                src = src.replace(anchor, repl)
                changed = True
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(src)
            print(f"patched network layer: {path}")
        else:
            print(f"already patched: {path}")
    for rel, spec in NET_IDENTITY_PATCHES.items():
        path = os.path.join(src_root, rel)
        with open(path, "r", encoding="utf-8") as fh:
            src = fh.read()
        if spec["marker"] in src:
            print(f"already patched: {path}")
            continue
        for anchor, repl in spec["patches"]:
            if src.count(anchor) != 1:
                print(f"FAIL identity anchor in {path}: found {src.count(anchor)} times")
                return 1
            src = src.replace(anchor, repl)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(src)
        print(f"patched wire identity: {path}")
    install_clienthello_dump_example(src_root)
    return 0


def install_clienthello_dump_example(src_root):
    """Install the obscura-net ClientHello dump example used by
    tools/tls_fixture_diff.py / tools/tls_acceptance.py. Idempotent."""
    src = Path(__file__).resolve().parent.parent / "tls-examples" / "clienthello_dump.rs"
    if not src.is_file():
        print(f"clienthello_dump example not found at {src}; skipping install")
        return 0
    dst = Path(src_root) / "crates" / "obscura-net" / "examples" / "clienthello_dump.rs"
    dst.parent.mkdir(parents=True, exist_ok=True)
    text = src.read_text()
    if not dst.exists() or dst.read_text() != text:
        dst.write_text(text)
        print(f"installed {dst}")
    return 0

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


SKIA_HELPERS_JS = r'''const _canvasGlyphRun = __obscuraCore.ops.op_canvas_glyph_run;
const _canvasMeasureText = __obscuraCore.ops.op_canvas_measure_text;
const _skiaInit = __obscuraCore.ops.op_canvas_skia_init;
const _skiaDraw = __obscuraCore.ops.op_canvas_skia_draw;
const _skiaImage = __obscuraCore.ops.op_canvas_skia_image;
const _skiaPutImage = __obscuraCore.ops.op_canvas_skia_put_image;
const _skiaFinalize = __obscuraCore.ops.op_canvas_skia_finalize;
const _skiaGlyphPath = __obscuraCore.ops.op_canvas_skia_glyph_path;
const _skiaActive = typeof _skiaDraw === 'function' && typeof _skiaInit === 'function'
  && typeof _skiaImage === 'function' && typeof _skiaPutImage === 'function'
  && typeof _skiaFinalize === 'function' && typeof _skiaGlyphPath === 'function';
if (_skiaActive) { try { globalThis.__obscura_skia_canvas = true; } catch (e) {} }
const _skiaModeCodes = {
  'source-over':0,'source-in':1,'source-out':2,'source-atop':3,'destination-over':4,
  'destination-in':5,'destination-out':6,'destination-atop':7,'lighter':8,'copy':9,
  'xor':10,'multiply':11,'screen':12,'overlay':13,'darken':14,'lighten':15,
  'color-dodge':16,'color-burn':17,'hard-light':18,'soft-light':19,'difference':20,
  'exclusion':21,'hue':22,'saturation':23,'color':24,'luminosity':25,
};
function _skiaModeCode(mode) {
  const code = _skiaModeCodes[mode];
  return code === undefined ? 0 : code;
}
function _skiaPathArray(path) {
  const out = [];
  for (let i = 0; i < path.length; i++) {
    const seg = path[i];
    if (seg.t === 'M') out.push(0, seg.x, seg.y);
    else if (seg.t === 'L') out.push(1, seg.x, seg.y);
    else if (seg.t === 'Z') out.push(4);
    else if (seg.t === 'R') {
      out.push(0, seg.x, seg.y, 1, seg.right, seg.y, 1, seg.right, seg.bottom, 1, seg.x, seg.bottom, 4);
    } else if (seg.t === 'A') {
      const cx = seg.x, cy = seg.y, r = seg.r, k = 0.5522847498307936 * r;
      out.push(0, cx + r, cy,
        3, cx + r, cy + k, cx + k, cy + r, cx, cy + r,
        3, cx - k, cy + r, cx - r, cy + k, cx - r, cy,
        3, cx - r, cy - k, cx - k, cy - r, cx, cy - r,
        3, cx + k, cy - r, cx + r, cy - k, cx + r, cy,
        4);
    }
  }
  return out;
}
function _skiaClipArray(clip) {
  if (!clip) return null;
  if (!clip.shapes) return new Float32Array([clip.left, clip.top, clip.right, clip.bottom, 0]);
  const shapes = [];
  for (let s = clip.shapes; s; s = s.previous) shapes.push(s);
  const out = [clip.left, clip.top, clip.right, clip.bottom, shapes.length];
  for (const s of shapes) {
    const floats = s._skiaFloats || (s._skiaFloats = _skiaPathArray(s.rawPath || []));
    out.push(s.evenOdd ? 1 : 0, floats.length);
    for (let i = 0; i < floats.length; i++) out.push(floats[i]);
  }
  return new Float32Array(out);
}
function _skiaPaintFor(ctx, style) {
  if (style && typeof style === 'object' && Array.isArray(style._stops)) {
    const stops = style._stops.slice().sort((a, b) => a.o - b.o);
    if (!stops.length) return [0, 0, 0, 0, 0];
    const [a,b,c,d,e,f] = ctx._matrix;
    const out = [];
    if (style._kind === 'radial') {
      const cx = a*style._x1 + c*style._y1 + e, cy = b*style._x1 + d*style._y1 + f;
      const r = (style._r1 || 0) * Math.sqrt(Math.abs(a*d - b*c));
      out.push(2, cx, cy, r, stops.length);
    } else {
      const x0 = a*style._x0 + c*style._y0 + e, y0 = b*style._x0 + d*style._y0 + f;
      const x1 = a*style._x1 + c*style._y1 + e, y1 = b*style._x1 + d*style._y1 + f;
      out.push(1, x0, y0, x1, y1, stops.length);
    }
    for (const s of stops) {
      const col = ctx._parseColor(s.c);
      out.push(s.o, col[0], col[1], col[2], col[3]);
    }
    return out;
  }
  const col = ctx._parseColor(style);
  return [0, col[0], col[1], col[2], col[3]];
}
function _canvasTextAlignment(ctx) {
  if (ctx.textAlign === 'center') return 0.5;
  if (ctx.textAlign === 'left') return 0;
  if (ctx.textAlign === 'right') return 1;
  return (ctx.textAlign === 'end') !== (ctx.direction === 'rtl') ? 1 : 0;
}
'''

SKIA_CLASS_HELPERS_JS = r'''  _skiaCall(kind, pathArray, paintArray, paramsArray) {
    if (!this._w || !this._h) return;
    const node = _canvasSurfaceNode(this.canvas)._nid;
    const bytes = _skiaDraw(node, _realmFrameId, kind,
      Float32Array.from(pathArray), Float32Array.from(paintArray),
      Float32Array.from(paramsArray),
      _skiaClipArray(this._clip) || new Float32Array(0));
    if (bytes && bytes.length) this._buf.set(bytes);
  }
  _skiaFill(path, style, evenOdd) {
    this._skiaCall(0, _skiaPathArray(path), _skiaPaintFor(this, style),
      [_skiaModeCode(this._operation), this.globalAlpha, evenOdd ? 1 : 0]);
    this._markPaintDamage();
  }
  _skiaStrokePath(path, style) {
    const lw = Math.max(0, +this.lineWidth);
    if (!(lw > 0) || !Number.isFinite(lw)) return;
    const m = this._matrix;
    const scale = (Math.hypot(m[0], m[1]) + Math.hypot(m[2], m[3])) / 2 || 1;
    this._skiaCall(1, _skiaPathArray(path), _skiaPaintFor(this, style),
      [_skiaModeCode(this._operation), this.globalAlpha, lw * scale, 0, 0, 10, 0]);
    this._markPaintDamage();
  }
  _finalizePixels() {
    if (!_skiaActive || !this._w || !this._h) return;
    const node = _canvasSurfaceNode(this.canvas)._nid;
    const noiseSeed = typeof _obNoiseSeed === 'function' ? _obNoiseSeed('canvas') : (typeof globalThis.__obscura_canvas_noise_seed === 'number' ? globalThis.__obscura_canvas_noise_seed : 0);
    const noise = globalThis.__obscura_stealth && noiseSeed ? 1 : 0;
    const seed = noise ? noiseSeed : 0;
    const bytes = _skiaFinalize(node, _realmFrameId, seed, noise);
    if (bytes && bytes.length) this._buf.set(bytes);
  }
  _compositeLayer(draw) {
'''

# ---- Canvas2D tiny-skia rasterizer + seeded alpha noise (FastInk §1.4) ----
def _install_canvas_skia_module(src_root):
    source = Path(__file__).with_name("canvas_skia.rs").read_text()
    target = Path(src_root) / "crates/obscura-js/src/canvas_skia.rs"
    if not target.exists() or target.read_text() != source:
        target.write_text(source)
        print(f"installed canvas_skia.rs in {target}")


def apply_skia_canvas(src_root):
    """Real tiny-skia Canvas2D rasterization plus the final seeded noise pass."""
    root = Path(src_root)
    _install_canvas_skia_module(src_root)

    runtime = root / "crates/obscura-js/src/runtime.rs"
    src = runtime.read_text()
    if "mod canvas_skia;" not in src:
        anchor = '#[cfg(all(feature = "native-webgl", target_os = "linux"))]\n#[path = "native_canvas.rs"]\npub(crate) mod native_canvas;\n'
        if src.count(anchor) != 1:
            print(f"FAIL anchor canvas_skia module in {runtime}: {src.count(anchor)}")
            return 1
        src = src.replace(
            anchor,
            anchor + '#[cfg(feature = "render")]\n#[path = "canvas_skia.rs"]\npub(crate) mod canvas_skia;\n',
            1,
        )
        runtime.write_text(src)
        print(f"patched canvas_skia module in {runtime}")

    ops = root / "crates/obscura-js/src/ops.rs"
    src = ops.read_text()
    ops_before = src
    if "pub(crate) canvas_skia:" not in src:
        anchor = '    #[cfg(feature = "render")]\n    pub(crate) canvas_surfaces: HashMap<NodeId, CanvasBackingSurface>,\n'
        if src.count(anchor) != 1:
            print(f"FAIL anchor canvas_skia field in {ops}: {src.count(anchor)}")
            return 1
        src = src.replace(
            anchor,
            anchor + '    /// tiny-skia backed Canvas2D surfaces for the same nodes.\n    #[cfg(feature = "render")]\n    pub(crate) canvas_skia: HashMap<NodeId, crate::runtime::canvas_skia::SkiaSurface>,\n',
            1,
        )
    if "canvas_skia: HashMap::new()" not in src:
        anchor = '            #[cfg(feature = "render")]\n            canvas_surfaces: HashMap::new(),\n'
        if src.count(anchor) != 1:
            print(f"FAIL anchor canvas_skia init in {ops}: {src.count(anchor)}")
            return 1
        src = src.replace(
            anchor,
            anchor + '            #[cfg(feature = "render")]\n            canvas_skia: HashMap::new(),\n',
            1,
        )
    if "op_canvas_skia_glyph_path()" not in src:
        anchor = '        op_canvas_register_surface(),\n        op_canvas_paint_damage(),\n'
        if src.count(anchor) != 1:
            print(f"FAIL anchor skia glyph op in {ops}: {src.count(anchor)}")
            return 1
        src = src.replace(anchor, anchor + '        op_canvas_skia_glyph_path(),\n', 1)
    if "const SKIA" not in src:
        anchor = '    #[cfg(not(feature = "render"))]\n    const RENDER: &[OpDecl] = &[];\n'
        if src.count(anchor) != 1:
            print(f"FAIL anchor skia table in {ops}: {src.count(anchor)}")
            return 1
        src = src.replace(
            anchor,
            anchor + '\n    #[cfg(feature = "render")]\n    const SKIA: &[OpDecl] = crate::runtime::canvas_skia::declarations();\n    #[cfg(not(feature = "render"))]\n    const SKIA: &[OpDecl] = &[];\n',
            1,
        )
        old = '        let mut ops = [op_frame_preload_scripts(); BASE.len() + WEBGL.len() + RENDER.len() + 1];\n        let tables = [BASE, WEBGL, RENDER];'
        if src.count(old) != 1:
            print(f"FAIL anchor skia registration in {ops}: {src.count(old)}")
            return 1
        src = src.replace(
            old,
            '        let mut ops = [op_frame_preload_scripts(); BASE.len() + WEBGL.len() + RENDER.len() + SKIA.len() + 1];\n        let tables = [BASE, WEBGL, RENDER, SKIA];',
            1,
        )
    if "pub(crate) fn canvas_shape_text(" not in src:
        src = src.replace('fn canvas_shape_text(\n', 'pub(crate) fn canvas_shape_text(\n', 1)
    if "fn op_canvas_skia_glyph_path(" not in src:
        anchor = '/// Retain the JavaScript-owned Canvas2D pixel buffer without copying it.'
        if src.count(anchor) != 1:
            print(f"FAIL anchor skia glyph path in {ops}: {src.count(anchor)}")
            return 1
        glyph_op = '''/// Glyph outlines in canvas device pixels, for the tiny-skia rasterizer.
#[cfg(feature = "render")]
#[op2]
#[buffer]
fn op_canvas_skia_glyph_path(
    state: &OpState,
    #[string] font: &str,
    #[string] text: &str,
    #[string] baseline: &str,
    #[buffer] values: &mut [f32],
    nid: u32,
    #[string] inherited_align: &str,
    frame_id: u32,
) -> Vec<f32> {
    if values.len() != 16 {
        return Vec::new();
    }
    let shared = frame_state(state, frame_id);
    let run = canvas_shape_text(
        &mut shared.borrow_mut(), NodeId::new(nid), font, text, values, inherited_align, true,
    );
    let anchor = run.anchor(values[0], baseline);
    let matrix = [values[5], values[6], values[7], values[8], values[9], values[10]];
    let Some(path) = run.outline_path(anchor, matrix, values[1], values[2]) else {
        return Vec::new();
    };
    crate::runtime::canvas_skia::encode_path(&path)
}

'''
        src = src.replace(anchor, glyph_op + anchor, 1)
    if src != ops_before:
        ops.write_text(src)
        print(f"patched canvas_skia ops in {ops}")

    cargo = root / "crates/obscura-js/Cargo.toml"
    src = cargo.read_text()
    if "tiny-skia" not in src:
        anchor = "obscura-render = { workspace = true, optional = true }"
        if src.count(anchor) != 1:
            print(f"FAIL anchor canvas_skia dependency in {cargo}: {src.count(anchor)}")
            return 1
        src = src.replace(anchor, anchor + "\ntiny-skia = { workspace = true }", 1)
        cargo.write_text(src)
        print(f"patched canvas_skia dependency in {cargo}")

    text = root / "crates/obscura-render/src/inline/canvas_text.rs"
    src = text.read_text()
    if "pub fn outline_path(" not in src:
        old = '''    /// The transform already incorporates the draw point. Stroke in user
    /// space, then crop the transformed coverage to the destination bitmap.
    pub fn rasterize(
        self,
        (dx, dy): (f32, f32),
        matrix: [f32; 6],
        max_width: f32,
        stroke_width: f32,
        canvas: (u32, u32),
    ) -> Option<Coverage> {
        let mut path = self.path?;
        if max_width <= 0.0 || !matrix.iter().all(|n| n.is_finite()) {
            return None;
        }
        let fit = if self.width > max_width {
            max_width / self.width
        } else {
            1.0
        };
        let [a, b, c, d, e, f] = matrix;
        let transform = Transform::from_row(a * fit, b * fit, c, d, e, f).pre_translate(-dx, dy);
        if stroke_width > 0.0 {
            let stroke = Stroke {
                width: stroke_width,
                ..Stroke::default()
            };
            let scale = a.hypot(b).max(c.hypot(d)).clamp(1.0, 32.0);
            path = path.stroke(&stroke, scale)?;
        }
        let path = path.transform(transform)?;
        let bounds = path.bounds();'''
        new = '''    /// Glyph outlines in device pixels, with the draw point and matrix baked
    /// in, for the tiny-skia canvas rasterizer.
    pub fn outline_path(
        self,
        (dx, dy): (f32, f32),
        matrix: [f32; 6],
        max_width: f32,
        stroke_width: f32,
    ) -> Option<Path> {
        let mut path = self.path?;
        if max_width <= 0.0 || !matrix.iter().all(|n| n.is_finite()) {
            return None;
        }
        let fit = if self.width > max_width {
            max_width / self.width
        } else {
            1.0
        };
        let [a, b, c, d, e, f] = matrix;
        let transform = Transform::from_row(a * fit, b * fit, c, d, e, f).pre_translate(-dx, dy);
        if stroke_width > 0.0 {
            let stroke = Stroke {
                width: stroke_width,
                ..Stroke::default()
            };
            let scale = a.hypot(b).max(c.hypot(d)).clamp(1.0, 32.0);
            path = path.stroke(&stroke, scale)?;
        }
        path.transform(transform)
    }

    /// The transform already incorporates the draw point. Stroke in user
    /// space, then crop the transformed coverage to the destination bitmap.
    pub fn rasterize(
        self,
        anchor: (f32, f32),
        matrix: [f32; 6],
        max_width: f32,
        stroke_width: f32,
        canvas: (u32, u32),
    ) -> Option<Coverage> {
        let path = self.outline_path(anchor, matrix, max_width, stroke_width)?;
        let bounds = path.bounds();'''
        if src.count(old) != 1:
            print(f"FAIL anchor canvas_text outline in {text}: {src.count(old)}")
            return 1
        src = src.replace(old, new, 1)
        text.write_text(src)
        print(f"patched canvas_text outline in {text}")

    boot = root / "crates/obscura-js/js/bootstrap.js"
    src = boot.read_text()
    edits = [
        (
            "skia helpers",
            """const _canvasGlyphRun = __obscuraCore.ops.op_canvas_glyph_run;
const _canvasMeasureText = __obscuraCore.ops.op_canvas_measure_text;
""",
            SKIA_HELPERS_JS,
        ),
        (
            "skia paint text",
            """  const [a,b,c,d,e,f] = ctx._matrix;
  if (a*d === b*c) return;
  const values = new Float32Array([
    _canvasTextAlignment(ctx),limit,line,ctx._w,ctx._h,""",
            """  const [a,b,c,d,e,f] = ctx._matrix;
  if (a*d === b*c) return;
  if (_skiaActive && typeof _skiaGlyphPath === 'function') {
    const values = new Float32Array([
      _canvasTextAlignment(ctx),limit,line,ctx._w,ctx._h,
      a,b,c,d,e+a*x+c*y,f+b*x+d*y,0,
      ctx._letterSpacing.amount,ctx._letterSpacing.unit,ctx._wordSpacing.amount,ctx._wordSpacing.unit,
    ]);
    const font = typeof _obscuraRestrictFont === 'function' ? _obscuraRestrictFont(ctx.font) : ctx.font;
    const floats = _skiaGlyphPath(font, text, ctx.textBaseline, values,
      _canvasSurfaceNode(ctx.canvas)._nid, ctx.direction === 'inherit' ? ctx.textAlign : '', _realmFrameId);
    if (!floats || !floats.length || !ctx._w || !ctx._h) return;
    const style = stroke ? ctx.strokeStyle : ctx.fillStyle;
    ctx._skiaCall(0, floats, _skiaPaintFor(ctx, style),
      [_skiaModeCode(ctx._operation), ctx.globalAlpha, 0]);
    ctx._markPaintDamage();
    return;
  }
  const values = new Float32Array([
    _canvasTextAlignment(ctx),limit,line,ctx._w,ctx._h,""",
        ),
        (
            "skia class helpers",
            """  _compositeLayer(draw) {""",
            SKIA_CLASS_HELPERS_JS,
        ),
        (
            "skia resize init",
            """      if (!register(_canvasSurfaceNode(this.canvas)._nid, this._w, this._h, bytes, _realmFrameId)) {
        throw new RangeError('Canvas backing store allocation failed');
      }
    }
  }""",
            """      if (!register(_canvasSurfaceNode(this.canvas)._nid, this._w, this._h, bytes, _realmFrameId)) {
        throw new RangeError('Canvas backing store allocation failed');
      }
    }
    if (_skiaActive && this._w && this._h) {
      _skiaInit(_canvasSurfaceNode(this.canvas)._nid, _realmFrameId, this._w, this._h);
    }
  }""",
        ),
        (
            "skia rects",
            """  fillRect(x, y, w, h) {
    x = +x; y = +y; w = +w; h = +h;
    if (!w || !h || ![x,y,w,h].every(Number.isFinite) || !_canvasInverse(this._matrix)) return;
    this._compositeLayer(() => this._rectRows(this._matrix, x, y, w, h, this._paintSpan(this.fillStyle)));
    this._markPaintDamage();
  }
  clearRect(x, y, w, h) {
    this._rectRows(this._matrix, +x, +y, +w, +h, (py, start, end) => {
      const offset = py * this._w;
      this._buf.fill(0, (offset + start) * 4, (offset + end) * 4);
    });
    this._markPaintDamage();
  }
  strokeRect(x, y, w, h) {
    x = +x; y = +y; w = +w; h = +h;
    if (w < 0) { x += w; w = -w; }
    if (h < 0) { y += h; h = -h; }
    const lw = +this.lineWidth, half = lw/2, m = this._matrix;
    if (![x,y,w,h,lw].every(Number.isFinite) || (!w && !h) || lw <= 0) return;
""",
            """  fillRect(x, y, w, h) {
    x = +x; y = +y; w = +w; h = +h;
    if (!w || !h || ![x,y,w,h].every(Number.isFinite) || !_canvasInverse(this._matrix)) return;
    if (_skiaActive) {
      const path = [];
      _canvasAppendRect(path, this._matrix, x, y, w, h);
      this._skiaFill(path, this.fillStyle, false);
      return;
    }
    this._compositeLayer(() => this._rectRows(this._matrix, x, y, w, h, this._paintSpan(this.fillStyle)));
    this._markPaintDamage();
  }
  clearRect(x, y, w, h) {
    if (_skiaActive) {
      x = +x; y = +y; w = +w; h = +h;
      if (![x,y,w,h].every(Number.isFinite)) return;
      const path = [];
      _canvasAppendRect(path, this._matrix, x, y, w, h);
      this._skiaCall(2, _skiaPathArray(path), [0,0,0,0,0], [0, 1, 0]);
      this._markPaintDamage();
      return;
    }
    this._rectRows(this._matrix, +x, +y, +w, +h, (py, start, end) => {
      const offset = py * this._w;
      this._buf.fill(0, (offset + start) * 4, (offset + end) * 4);
    });
    this._markPaintDamage();
  }
  strokeRect(x, y, w, h) {
    x = +x; y = +y; w = +w; h = +h;
    if (w < 0) { x += w; w = -w; }
    if (h < 0) { y += h; h = -h; }
    const lw = +this.lineWidth, half = lw/2, m = this._matrix;
    if (![x,y,w,h,lw].every(Number.isFinite) || (!w && !h) || lw <= 0) return;
    if (_skiaActive) {
      const path = [];
      _canvasAppendRect(path, m, x, y, w, h);
      this._skiaStrokePath(path, this.strokeStyle);
      return;
    }
""",
        ),
        (
            "skia getImageData finalize",
            """    const result = new _canvasImageData(w, h);
    const data = _getCanvasImageData(result).data;
    const left = Math.max(0, x), right = Math.min(this._w, x + w);""",
            """    const result = new _canvasImageData(w, h);
    const data = _getCanvasImageData(result).data;
    if (_skiaActive) this._finalizePixels();
    const left = Math.max(0, x), right = Math.min(this._w, x + w);""",
        ),
        (
            "skia putImageData",
            """    if (left >= right || top >= bottom) return;
    for (let row = top; row < bottom; row++) {
      const start = (row * width + left) * 4;
      const pixels = new Uint8ClampedArray(buffer, offset + start, (right - left) * 4);
      this._buf.set(pixels, ((row + dy) * this._w + left + dx) * 4);
    }
    this._markPaintDamage();""",
            """    if (left >= right || top >= bottom) return;
    if (_skiaActive) {
      const regionWidth = right - left, regionHeight = bottom - top;
      const region = new Uint8Array(regionWidth * regionHeight * 4);
      for (let row = 0; row < regionHeight; row++) {
        const start = ((top + row) * width + left) * 4;
        region.set(new Uint8Array(buffer, offset + start, regionWidth * 4), row * regionWidth * 4);
      }
      const node = _canvasSurfaceNode(this.canvas)._nid;
      const bytes = _skiaPutImage(node, _realmFrameId, left + dx, top + dy,
        regionWidth, regionHeight, region);
      if (bytes && bytes.length) this._buf.set(bytes);
      this._markPaintDamage();
      return;
    }
    for (let row = top; row < bottom; row++) {
      const start = (row * width + left) * 4;
      const pixels = new Uint8ClampedArray(buffer, offset + start, (right - left) * 4);
      this._buf.set(pixels, ((row + dy) * this._w + left + dx) * 4);
    }
    this._markPaintDamage();""",
        ),
        (
            "skia drawImage",
            """    if (sx >= src._w || sy >= src._h || sx+sw <= 0 || sy+sh <= 0) return;
    // Sample destination pixel centers so magnification and rotation leave no holes.
    const pixels = src === this ? src._buf.slice() : src._buf;""",
            """    if (sx >= src._w || sy >= src._h || sx+sw <= 0 || sy+sh <= 0) return;
    if (_skiaActive && src._buf && src._buf.length >= src._w * src._h * 4) {
      const source = src === this ? this._buf.slice() : src._buf;
      const view = new Uint8Array(source.buffer, source.byteOffset, source.byteLength);
      const m = this._matrix;
      const params = Float32Array.from([
        _skiaModeCode(this._operation), this.globalAlpha, this.imageSmoothingEnabled ? 1 : 0,
        sx, sy, sw, sh, dx, dy, dw, dh,
        m[0], m[1], m[2], m[3], m[4], m[5],
      ]);
      const node = _canvasSurfaceNode(this.canvas)._nid;
      const bytes = _skiaImage(node, _realmFrameId, src._w, src._h, view, params,
        _skiaClipArray(this._clip) || new Float32Array(0));
      if (bytes && bytes.length) this._buf.set(bytes);
      this._markPaintDamage();
      return;
    }
    // Sample destination pixel centers so magnification and rotation leave no holes.
    const pixels = src === this ? src._buf.slice() : src._buf;""",
        ),
        (
            "skia fill",
            """  fill(rule = 'nonzero') {
    if (typeof rule !== 'string') return;
    if (rule !== 'nonzero' && rule !== 'evenodd') throw new TypeError('Invalid CanvasFillRule');
    if (!this._path.length) return;
    this._compositeLayer(() => this._fillPath(this._path, this.fillStyle, rule === 'evenodd'));
    if (this._pathArc) _obscuraNoisePath(this, this._path);
    this._markPaintDamage();
  }
  stroke() {
    if (!this._path.length) return;
    const [a,b,c,d] = this._matrix;
    if (a*d === b*c) return;
    const lw = Math.max(0, +this.lineWidth);
""",
            """  fill(rule = 'nonzero') {
    if (typeof rule !== 'string') return;
    if (rule !== 'nonzero' && rule !== 'evenodd') throw new TypeError('Invalid CanvasFillRule');
    if (!this._path.length) return;
    if (_skiaActive) {
      this._skiaFill(this._path, this.fillStyle, rule === 'evenodd');
      return;
    }
    this._compositeLayer(() => this._fillPath(this._path, this.fillStyle, rule === 'evenodd'));
    if (this._pathArc) _obscuraNoisePath(this, this._path);
    this._markPaintDamage();
  }
  stroke() {
    if (!this._path.length) return;
    const [a,b,c,d] = this._matrix;
    if (a*d === b*c) return;
    const lw = Math.max(0, +this.lineWidth);
    if (_skiaActive) {
      this._skiaStrokePath(this._path, this.strokeStyle);
      return;
    }
""",
        ),
        (
            "skia clip raw path",
            """    } else {
      const shape = _canvasPathGeometry(this._path);
      top = Math.max(top, shape.top);
      bottom = Math.min(bottom, shape.bottom);
      shape.evenOdd = rule === 'evenodd';""",
            """    } else {
      const shape = _canvasPathGeometry(this._path);
      top = Math.max(top, shape.top);
      bottom = Math.min(bottom, shape.bottom);
      shape.rawPath = this._path.slice();
      shape.evenOdd = rule === 'evenodd';""",
        ),
        (
            "skia dataURL finalize",
            """function _canvasDataURL(canvas) {
  let ctx = canvas._ctx;
  if (ctx && typeof ctx._snapshotForCanvas === 'function') ctx = ctx._snapshotForCanvas();
  if (ctx && ctx._buf) {""",
            """function _canvasDataURL(canvas) {
  let ctx = canvas._ctx;
  if (ctx && typeof ctx._snapshotForCanvas === 'function') ctx = ctx._snapshotForCanvas();
  if (ctx && typeof ctx._finalizePixels === 'function') ctx._finalizePixels();
  if (ctx && ctx._buf) {""",
        ),
        (
            "skia legacy noise skip",
            """function _obscuraNoisePixels(data, w, h) {
  if (!data) return;""",
            """function _obscuraNoisePixels(data, w, h) {
  if (!data) return;
  if (typeof __obscuraCore === 'object' && __obscuraCore && __obscuraCore.ops
      && typeof __obscuraCore.ops.op_canvas_skia_finalize === 'function') return;""",
        ),
        (
            "skia legacy draw noise skip",
            """function _obscuraNoiseAlphaRect(ctx, x0, y0, x1, y1) {
  if (!globalThis.__obscura_stealth) return;""",
            """function _obscuraNoiseAlphaRect(ctx, x0, y0, x1, y1) {
  if (!globalThis.__obscura_stealth) return;
  if (typeof __obscuraCore === 'object' && __obscuraCore && __obscuraCore.ops
      && typeof __obscuraCore.ops.op_canvas_skia_finalize === 'function') return;""",
        ),
    ]
    later_markers = {
        # apply_clean_getimagedata rewrites these two replacements after the
        # skia step has run, so a re-run still sees the patch as applied.
        "skia class helpers": "  _skiaCall(kind, pathArray, paintArray, paramsArray) {",
        "skia getImageData finalize": "    if (_skiaActive) this._finalizePixels(false);",
    }
    for name, anchor, repl in edits:
        marker = later_markers.get(name)
        if repl in src or (marker and marker in src):
            continue
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor {name} in {boot}: found {count} times")
            return 1
        src = src.replace(anchor, repl, 1)
        print(f"patched {name} in {boot}")
    boot.write_text(src)
# ---- V8 behaviour parity (CAPY-330, tools/v8_behavior_probe.py) ------------
# 1. The CAPY-276 Gecko surface (SpiderMonkey stack shape, three-line native
#    source, Gecko range-error wording) was installed unconditionally, so a
#    Chrome-UA session still reported Gecko `fn@url:line:col` stacks and
#    three-line `[native code]` sources. It is now gated on the Firefox UA,
#    which is where it was always meant to run.
# 2. Object.prototype.toString tags and the Window / Screen prototype chains
#    now match Chrome: window -> Window.prototype -> WindowProperties.prototype
#    -> EventTarget.prototype, Screen.prototype -> EventTarget.prototype, plus
#    [Symbol.toStringTag] on Crypto, SubtleCrypto, OfflineAudioContext, CSS.
# 3. performance.timeOrigin is the page's real epoch float and performance.now()
#    reads a sub-millisecond clock from the engine (op high_res_now) instead of
#    an integer millisecond counter.
# 4. fetch / performance.now / Function.prototype.toString stringify as native.
V8_BEHAVIOR_GUARD_ANCHOR = """(function () {
  const G = globalThis;

  /* Native function source in Gecko shape"""

V8_BEHAVIOR_GUARD_REPL = """if (_obscuraIsFirefox()) (function () {
  const G = globalThis;

  /* Native function source in Gecko shape"""

V8_BEHAVIOR_CALL_ANCHOR = """  _obscuraFamilySurface();
  _obscuraGeckoSurface();"""

V8_BEHAVIOR_CALL_REPL = """  _obscuraFamilySurface();
  _obscuraGeckoSurface();
  try { _obscuraV8Behavior(); } catch (obscuraV8Error) { try { console.error('obscura_v8_behavior_failed', obscuraV8Error && obscuraV8Error.stack); } catch (obscuraV8Log) {} }"""

V8_BEHAVIOR_SCREEN_ANCHOR = """class Screen {
  constructor() {}
  get width() { return globalThis.__obscura_screen_state.width; }
  get height() { return globalThis.__obscura_screen_state.height; }
  get availWidth() { return globalThis.__obscura_screen_state.availWidth; }
  get availHeight() { return globalThis.__obscura_screen_state.availHeight; }
}"""

V8_BEHAVIOR_SCREEN_REPL = """class Screen {
  constructor() {}
  get width() { return globalThis.__obscura_screen_state.width; }
  get height() { return globalThis.__obscura_screen_state.height; }
  get availWidth() { return globalThis.__obscura_screen_state.availWidth; }
  get availHeight() { return globalThis.__obscura_screen_state.availHeight; }
  get colorDepth() { return globalThis.__obscura_screen_state.colorDepth; }
  get pixelDepth() { return globalThis.__obscura_screen_state.pixelDepth; }
  get availLeft() { return globalThis.__obscura_screen_state.availLeft; }
  get availTop() { return globalThis.__obscura_screen_state.availTop; }
  get isExtended() { return false; }
  get orientation() { return globalThis.__obscura_screen_orientation; }
  get onchange() { return null; }
}"""

V8_BEHAVIOR_HOOK_ANCHOR = "function _obscuraGeckoSurface() {"

V8_BEHAVIOR_HOOK_JS = r"""function _obscuraV8Behavior() {
  const G = globalThis;
  // ---- Chrome prototype chains and toString tags ------------------------
  try {
    const p1 = Object.getPrototypeOf(G.window);
    if (p1) { try { delete p1.wrappedJSObject; } catch (e) {} }
    const ET = G.EventTarget;
    if (ET && typeof ET === 'function' && !G.__obscuraV8Chain) {
      const LinkET = function EventTarget() { throw new TypeError('Illegal constructor'); };
      Object.defineProperty(LinkET, 'name', { value: 'EventTarget', configurable: true });
      Object.defineProperty(LinkET.prototype, Symbol.toStringTag, { value: 'EventTarget', configurable: true });
      const WP = function WindowProperties() { throw new TypeError('Illegal constructor'); };
      Object.defineProperty(WP, 'name', { value: 'WindowProperties', configurable: true });
      Object.setPrototypeOf(WP.prototype, LinkET.prototype);
      Object.defineProperty(WP.prototype, Symbol.toStringTag, { value: 'WindowProperties', configurable: true });
      if (p1 && Object.getPrototypeOf(p1) !== WP.prototype) {
        Object.setPrototypeOf(p1, WP.prototype);
        Object.defineProperty(p1, Symbol.toStringTag, { value: 'Window', configurable: true });
      }
      if (G.Screen && G.Screen.prototype && Object.getPrototypeOf(G.Screen.prototype) !== LinkET.prototype) {
        Object.setPrototypeOf(G.Screen.prototype, LinkET.prototype);
      }
      Object.defineProperty(G, '__obscuraV8Chain', { value: true, configurable: true });
    }
  } catch (e) {}
  try {
    const tags = [
      [G.Crypto, 'Crypto'],
      [G.SubtleCrypto, 'SubtleCrypto'],
      [G.OfflineAudioContext, 'OfflineAudioContext'],
      [G.AudioContext, 'AudioContext'],
      [G.CSSStyleDeclaration, 'CSSStyleDeclaration'],
      [G.Performance, 'Performance'],
    ];
    for (const [ctor, name] of tags) {
      if (typeof ctor === 'function' && ctor.prototype && !Object.prototype.hasOwnProperty.call(ctor.prototype, Symbol.toStringTag))
        Object.defineProperty(ctor.prototype, Symbol.toStringTag, { value: name, configurable: true });
    }
  } catch (e) {}
  // ---- performance clock ------------------------------------------------
  try {
    const hr = function now() { const v = +_dom('high_res_now'); return v > 0 ? v : _performanceNow(); };
    _markNative(hr);
    let origin = +_dom('performance_time_origin');
    if (!isFinite(origin) || origin < 1e12) {
      const t0 = +_dom('high_res_now');
      origin = Date.now() - (t0 > 0 ? t0 : 0);
    }
    if (!isFinite(origin) || origin < 1e12) origin = Date.now();
    if (Number.isInteger(origin)) origin = origin - 0.0001;
    Object.defineProperty(G.performance, 'now', { value: hr, writable: true, enumerable: true, configurable: true });
    Object.defineProperty(G.performance, 'timeOrigin', { configurable: true, value: origin, writable: false });
  } catch (e) {}
  // ---- native function sources ------------------------------------------
  try {
    for (const ctor of [G.Navigator, G.Screen, G.Performance, G.WorkerNavigator]) {
      if (typeof ctor !== 'function' || !ctor.prototype) continue;
      for (const key of Object.getOwnPropertyNames(ctor.prototype)) {
        const d = Object.getOwnPropertyDescriptor(ctor.prototype, key);
        if (!d) continue;
        if (typeof d.get === 'function') _markNativeGetter(d.get, key);
        if (typeof d.set === 'function') _markNativeSetter(d.set, key);
      }
    }
  } catch (e) {}
  try { _markNativeAs(G.fetch, 'function fetch() { [native code] }'); } catch (e) {}
  try { _markNativeAs(G.alert, 'function alert() { [native code] }'); } catch (e) {}
  try { _markNativeAs(Function.prototype.toString, 'function toString() { [native code] }'); } catch (e) {}
}

"""

V8_BEHAVIOR_OPS_ANCHOR = "    pub fn record(&mut self, name: &str) {"

V8_BEHAVIOR_OPS_REPL = """    pub fn elapsed_ms(&self) -> f64 {
        self.origin.elapsed().as_secs_f64() * 1_000.0
    }

    pub fn record(&mut self, name: &str) {"""

V8_BEHAVIOR_CMD_ANCHOR = '    if cmd == "performance_time_origin" {'

V8_BEHAVIOR_CMD_REPL = """    if cmd == "high_res_now" {
        return shared.borrow().navigation_timing.elapsed_ms().to_string();
    }
    if cmd == "performance_time_origin" {"""


def apply_v8_behavior(src_root):
    path = os.path.join(src_root, "crates/obscura-js/js/bootstrap.js")
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if V8_BEHAVIOR_GUARD_REPL not in src:
        if src.count(V8_BEHAVIOR_GUARD_ANCHOR) != 1:
            print(f"FAIL v8 gecko guard anchor: {src.count(V8_BEHAVIOR_GUARD_ANCHOR)}")
            return 1
        src = src.replace(V8_BEHAVIOR_GUARD_ANCHOR, V8_BEHAVIOR_GUARD_REPL, 1)
        print("patched v8 gecko surface guard in bootstrap.js")
    if "function _obscuraV8Behavior()" not in src:
        if src.count(V8_BEHAVIOR_HOOK_ANCHOR) != 1:
            print(f"FAIL v8 behavior hook anchor: {src.count(V8_BEHAVIOR_HOOK_ANCHOR)}")
            return 1
        src = src.replace(V8_BEHAVIOR_HOOK_ANCHOR, V8_BEHAVIOR_HOOK_JS + V8_BEHAVIOR_HOOK_ANCHOR, 1)
        print("patched v8 behavior hook in bootstrap.js")
    if "get isExtended()" not in src:
        if src.count(V8_BEHAVIOR_SCREEN_ANCHOR) != 1:
            print(f"FAIL v8 screen placeholder anchor: {src.count(V8_BEHAVIOR_SCREEN_ANCHOR)}")
            return 1
        src = src.replace(V8_BEHAVIOR_SCREEN_ANCHOR, V8_BEHAVIOR_SCREEN_REPL, 1)
        print("patched Screen orientation placeholder in bootstrap.js")
    if "_obscuraV8Behavior();" not in src:
        if src.count(V8_BEHAVIOR_CALL_ANCHOR) != 1:
            print(f"FAIL v8 behavior call anchor: {src.count(V8_BEHAVIOR_CALL_ANCHOR)}")
            return 1
        src = src.replace(V8_BEHAVIOR_CALL_ANCHOR, V8_BEHAVIOR_CALL_REPL, 1)
        print("patched v8 behavior call in bootstrap.js")
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(src)
    ops = os.path.join(src_root, "crates/obscura-js/src/ops.rs")
    with open(ops, "r", encoding="utf-8") as fh:
        code = fh.read()
    if "fn elapsed_ms" not in code:
        if code.count(V8_BEHAVIOR_OPS_ANCHOR) != 1:
            print(f"FAIL v8 elapsed_ms anchor: {code.count(V8_BEHAVIOR_OPS_ANCHOR)}")
            return 1
        code = code.replace(V8_BEHAVIOR_OPS_ANCHOR, V8_BEHAVIOR_OPS_REPL, 1)
        print("patched navigation_timing.elapsed_ms in ops.rs")
    if 'cmd == "high_res_now"' not in code:
        if code.count(V8_BEHAVIOR_CMD_ANCHOR) != 1:
            print(f"FAIL v8 high_res_now anchor: {code.count(V8_BEHAVIOR_CMD_ANCHOR)}")
            return 1
        code = code.replace(V8_BEHAVIOR_CMD_ANCHOR, V8_BEHAVIOR_CMD_REPL, 1)
        print("patched high_res_now op in ops.rs")
    with open(ops, "w", encoding="utf-8") as fh:
        fh.write(code)
    return 0


def apply_clean_getimagedata(src_root):
    """Keep getImageData output clean for CreepJS pixel-tamper detection while
    keeping the seeded alpha noise on toDataURL reads."""
    path = os.path.join(src_root, "crates/obscura-js/js/bootstrap.js")
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    old_fn = """  _finalizePixels() {
    if (!_skiaActive || !this._w || !this._h) return;
    const node = _canvasSurfaceNode(this.canvas)._nid;
    const noiseSeed = typeof _obNoiseSeed === 'function' ? _obNoiseSeed('canvas') : (typeof globalThis.__obscura_canvas_noise_seed === 'number' ? globalThis.__obscura_canvas_noise_seed : 0);
    const noise = globalThis.__obscura_stealth && noiseSeed ? 1 : 0;"""
    new_fn = """  _finalizePixels(withNoise = true) {
    if (!_skiaActive || !this._w || !this._h) return;
    const node = _canvasSurfaceNode(this.canvas)._nid;
    const noiseSeed = typeof _obNoiseSeed === 'function' ? _obNoiseSeed('canvas') : (typeof globalThis.__obscura_canvas_noise_seed === 'number' ? globalThis.__obscura_canvas_noise_seed : 0);
    const noise = withNoise && globalThis.__obscura_stealth && noiseSeed ? 1 : 0;"""
    old_call = """    const result = new _canvasImageData(w, h);
    const data = _getCanvasImageData(result).data;
    if (_skiaActive) this._finalizePixels();"""
    new_call = """    const result = new _canvasImageData(w, h);
    const data = _getCanvasImageData(result).data;
    if (_skiaActive) this._finalizePixels(false);"""
    if old_fn in src:
        src = src.replace(old_fn, new_fn, 1)
    if old_call in src:
        src = src.replace(old_call, new_call, 1)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(src)
    return 0


# ---- Configurable SSRF allowlist (`OBSCURA_SSRF_ALLOWLIST`) ----
# The SSRF deny-set blocks loopback / RFC1918 / link-local / CGNAT / cloud
# metadata by default. Reaching one local service through a proxy or gateway
# used to require lifting the whole guard for the process
# (`--allow-private-network` / `OBSCURA_ALLOW_PRIVATE_NETWORK=1`). The
# `OBSCURA_SSRF_ALLOWLIST` env var instead names the exact private destinations
# that may be reached — comma-separated IPv4/IPv6 addresses, CIDR blocks, or
# host names. Everything not listed stays blocked and the default (variable
# unset/empty) is the unchanged deny-set; `is_forbidden_ip` consults the list so
# every transport (reqwest, wreq stealth, renderer loader, JS fetch/XHR) shares
# one policy, and the hostname check in the two `validate_*_url` functions
# honours a listed host name as well.
SSRF_ALLOWLIST_MODULE = r'''
/// Env var that opts individual private destinations out of the SSRF deny-set:
/// a comma-separated list of IPv4/IPv6 addresses (`127.0.0.1`, `::1`), CIDR
/// blocks (`10.0.0.0/8`, `fd00::/8`) and host names (`localhost`,
/// `proxy.internal`). Unset or empty keeps the default deny-set untouched; a
/// matching entry only lifts the block for that exact destination, never for
/// the rest of the private ranges.
pub const SSRF_ALLOWLIST_ENV: &str = "OBSCURA_SSRF_ALLOWLIST";

fn ssrf_allowlist_spec() -> Option<String> {
    std::env::var(SSRF_ALLOWLIST_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn ssrf_parse_cidr(entry: &str) -> Option<(IpAddr, u8)> {
    let (addr, prefix) = entry.split_once('/')?;
    let addr: IpAddr = addr.trim().parse().ok()?;
    let prefix: u8 = prefix.trim().parse().ok()?;
    let max = match addr {
        IpAddr::V4(_) => 32,
        IpAddr::V6(_) => 128,
    };
    if prefix > max {
        return None;
    }
    Some((addr, prefix))
}

fn ssrf_cidr_contains(net: IpAddr, prefix: u8, ip: IpAddr) -> bool {
    match (net, ip) {
        (IpAddr::V4(net), IpAddr::V4(ip)) => {
            let mask = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };
            (u32::from(net) & mask) == (u32::from(ip) & mask)
        }
        (IpAddr::V6(net), IpAddr::V6(ip)) => {
            let mask = if prefix == 0 { 0 } else { u128::MAX << (128 - prefix) };
            (u128::from(net) & mask) == (u128::from(ip) & mask)
        }
        _ => false,
    }
}

/// Addresses a host-name allowlist entry currently resolves to, cached so the
/// guard does not resolve on every request. A lookup failure simply leaves the
/// entry matching no address.
fn ssrf_host_entry_ips(entry: &str) -> Vec<IpAddr> {
    use std::net::ToSocketAddrs;
    use std::sync::Mutex;
    static CACHE: Mutex<Vec<(String, Vec<IpAddr>)>> = Mutex::new(Vec::new());
    if let Ok(cache) = CACHE.lock() {
        if let Some((_, ips)) = cache.iter().find(|(name, _)| name == entry) {
            return ips.clone();
        }
    }
    let ips: Vec<IpAddr> = (entry, 0u16)
        .to_socket_addrs()
        .map(|addrs| addrs.map(|addr| addr.ip()).collect())
        .unwrap_or_default();
    if let Ok(mut cache) = CACHE.lock() {
        if cache.len() >= 64 {
            cache.clear();
        }
        cache.push((entry.to_string(), ips.clone()));
    }
    ips
}

/// Unwrap IPv4-mapped IPv6 so allowlist CIDR matching sees the embedded v4.
fn ssrf_unmapped(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6
            .to_ipv4_mapped()
            .map(IpAddr::V4)
            .unwrap_or(IpAddr::V6(v6)),
        other => other,
    }
}

/// Cloud metadata / link-local addresses that stay blocked even when listed
/// in `OBSCURA_SSRF_ALLOWLIST`: 169.254.0.0/16 (AWS/GCP/Azure IMDS), the ECS
/// task credentials address, Alibaba's metadata endpoint, Azure WireServer
/// (168.63.129.16) and the IPv6 IMDS address.
pub fn ssrf_always_forbidden_ip(ip: IpAddr) -> bool {
    match ssrf_unmapped(ip) {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            (o[0] == 169 && o[1] == 254)
                || matches!(
                    (o[0], o[1], o[2], o[3]),
                    (100, 100, 100, 200)
                        | (192, 0, 0, 192)
                        | (168, 63, 129, 16)
                )
        }
        IpAddr::V6(v6) => {
            v6.is_unicast_link_local()
                || v6.segments() == [0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254]
        }
    }
}

/// True when `ip` matches one entry of the `spec` allowlist (an IP, a CIDR
/// block, or the resolution of a host name listed there).
pub fn ssrf_allowlist_allows_ip_in(spec: &str, ip: IpAddr) -> bool {
    let ip = ssrf_unmapped(ip);
    if ssrf_always_forbidden_ip(ip) {
        return false;
    }
    for entry in spec.split(',') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        if let Some((net, prefix)) = ssrf_parse_cidr(entry) {
            if ssrf_cidr_contains(net, prefix, ip) {
                return true;
            }
            continue;
        }
        if let Ok(exact) = entry.parse::<IpAddr>() {
            if exact == ip {
                return true;
            }
            continue;
        }
        if ssrf_host_entry_ips(entry).iter().any(|resolved| *resolved == ip) {
            return true;
        }
    }
    false
}

/// True when `host` (a URL host name) is listed verbatim in `spec`.
pub fn ssrf_allowlist_allows_host_in(spec: &str, host: &str) -> bool {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() {
        return false;
    }
    for entry in spec.split(',') {
        let entry = entry.trim().trim_end_matches('.').to_ascii_lowercase();
        if entry.is_empty() || entry.contains('/') || entry.parse::<IpAddr>().is_ok() {
            continue;
        }
        if entry == host {
            return true;
        }
    }
    false
}

/// True when the `OBSCURA_SSRF_ALLOWLIST` env var lets `ip` through.
pub fn ssrf_allowlist_allows_ip(ip: IpAddr) -> bool {
    ssrf_allowlist_spec()
        .map(|spec| ssrf_allowlist_allows_ip_in(&spec, ip))
        .unwrap_or(false)
}

/// True when the `OBSCURA_SSRF_ALLOWLIST` env var lets `host` through.
pub fn ssrf_allowlist_allows_host(host: &str) -> bool {
    ssrf_allowlist_spec()
        .map(|spec| ssrf_allowlist_allows_host_in(&spec, host))
        .unwrap_or(false)
}
'''

SSRF_ALLOWLIST_WRAPPER = '''
pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    if ssrf_always_forbidden_ip(ip) {
        return true;
    }
    if ssrf_allowlist_allows_ip(ip) {
        return false;
    }
    is_forbidden_ip_denied(ip)
}

fn is_forbidden_ip_denied(ip: IpAddr) -> bool {'''

SSRF_ALLOWLIST_TESTS = r'''

#[cfg(test)]
mod ssrf_allowlist_tests {
    use super::*;

    fn v4(s: &str) -> IpAddr {
        IpAddr::V4(s.parse().unwrap())
    }

    #[test]
    fn metadata_and_link_local_stay_blocked_even_when_allowlisted() {
        let spec = "169.254.169.254,169.254.0.0/16,0.0.0.0/0,168.63.129.16,100.100.100.200";
        assert!(!ssrf_allowlist_allows_ip_in(spec, v4("169.254.169.254")));
        assert!(!ssrf_allowlist_allows_ip_in(spec, v4("169.254.170.2")));
        assert!(!ssrf_allowlist_allows_ip_in(spec, v4("169.254.10.20")));
        assert!(!ssrf_allowlist_allows_ip_in(spec, v4("168.63.129.16")));
        assert!(!ssrf_allowlist_allows_ip_in(spec, v4("100.100.100.200")));
        assert!(!ssrf_allowlist_allows_ip_in(
            spec,
            "::ffff:169.254.169.254".parse().unwrap()
        ));
        assert!(ssrf_always_forbidden_ip(v4("169.254.169.254")));
        assert!(ssrf_always_forbidden_ip(v4("168.63.129.16")));
        assert!(!ssrf_always_forbidden_ip(v4("10.99.3.4")));
    }

    #[test]
    fn ipv6_metadata_and_link_local_stay_blocked_even_when_allowlisted() {
        let spec = "fd00:ec2::254,fe80::/10,::/0";
        assert!(!ssrf_allowlist_allows_ip_in(
            spec,
            "fd00:ec2::254".parse().unwrap()
        ));
        assert!(!ssrf_allowlist_allows_ip_in(
            spec,
            "fe80::1".parse().unwrap()
        ));
        assert!(ssrf_always_forbidden_ip("fd00:ec2::254".parse().unwrap()));
        assert!(ssrf_always_forbidden_ip("fe80::1".parse().unwrap()));
        assert!(!ssrf_always_forbidden_ip("2001:4860:4860::8888".parse().unwrap()));
    }

    #[test]
    fn default_without_allowlist_keeps_private_networks_blocked() {
        assert!(!ssrf_allowlist_allows_ip_in("", v4("127.0.0.1")));
        assert!(!ssrf_allowlist_allows_ip_in("", v4("10.1.2.3")));
        assert!(!ssrf_allowlist_allows_host_in("", "localhost"));
    }

    #[test]
    fn allowlist_matching_entry_lets_the_destination_through() {
        let spec = "127.0.0.1,10.99.0.0/16,::1,fd00::/8,localhost";
        assert!(ssrf_allowlist_allows_ip_in(spec, v4("127.0.0.1")));
        assert!(ssrf_allowlist_allows_ip_in(spec, v4("10.99.42.7")));
        assert!(ssrf_allowlist_allows_ip_in(spec, "::1".parse().unwrap()));
        assert!(ssrf_allowlist_allows_ip_in(spec, "fd12::1".parse().unwrap()));
        assert!(ssrf_allowlist_allows_host_in(spec, "localhost"));
        assert!(ssrf_allowlist_allows_host_in(spec, "LOCALHOST."));
    }

    #[test]
    fn allowlist_does_not_widen_to_unlisted_addresses() {
        let spec = "10.99.0.0/16";
        assert!(!ssrf_allowlist_allows_ip_in(spec, v4("10.98.0.1")));
        assert!(!ssrf_allowlist_allows_ip_in(spec, v4("127.0.0.1")));
        assert!(!ssrf_allowlist_allows_ip_in(spec, v4("169.254.169.254")));
        assert!(!ssrf_allowlist_allows_host_in(spec, "localhost"));
        assert!(!ssrf_allowlist_allows_host_in(spec, "example.com"));
    }

    #[test]
    fn hostname_entry_covers_what_it_resolves_to() {
        let spec = "localhost";
        assert!(ssrf_allowlist_allows_host_in(spec, "localhost"));
        assert!(ssrf_allowlist_allows_ip_in(spec, v4("127.0.0.1")));
        assert!(!ssrf_allowlist_allows_ip_in(spec, v4("10.0.0.1")));
    }

    #[test]
    fn env_allowlist_lifts_the_guard_only_for_listed_destinations() {
        std::env::remove_var(SSRF_ALLOWLIST_ENV);
        assert!(is_forbidden_ip(v4("127.0.0.1")));
        assert!(is_forbidden_ip(v4("10.99.3.4")));
        assert!(is_forbidden_ip(v4("169.254.169.254")));

        std::env::set_var(SSRF_ALLOWLIST_ENV, "127.0.0.1,10.99.0.0/16");
        assert!(!is_forbidden_ip(v4("127.0.0.1")));
        assert!(!is_forbidden_ip(v4("10.99.3.4")));
        assert!(!is_forbidden_ip("::ffff:10.99.3.4".parse().unwrap()));
        assert!(is_forbidden_ip(v4("10.98.0.1")));
        assert!(is_forbidden_ip(v4("192.168.1.1")));
        assert!(is_forbidden_ip(v4("169.254.169.254")));
        assert!(!is_forbidden_ip(v4("1.1.1.1")));

        std::env::set_var(
            SSRF_ALLOWLIST_ENV,
            "169.254.169.254,169.254.0.0/16,168.63.129.16",
        );
        assert!(is_forbidden_ip(v4("169.254.169.254")));
        assert!(is_forbidden_ip(v4("169.254.170.2")));
        assert!(is_forbidden_ip(v4("168.63.129.16")));
        assert!(is_forbidden_ip("::ffff:169.254.169.254".parse().unwrap()));
        assert!(is_forbidden_ip(v4("127.0.0.1")));

        std::env::set_var(
            SSRF_ALLOWLIST_ENV,
            "0.0.0.0/0,169.254.169.254,168.63.129.16",
        );
        assert!(is_forbidden_ip(v4("169.254.169.254")));
        assert!(is_forbidden_ip(v4("169.254.170.2")));
        assert!(is_forbidden_ip(v4("168.63.129.16")));
        assert!(is_forbidden_ip("::ffff:169.254.169.254".parse().unwrap()));
        assert!(!is_forbidden_ip(v4("127.0.0.1")));

        std::env::remove_var(SSRF_ALLOWLIST_ENV);
        assert!(is_forbidden_ip(v4("127.0.0.1")));
    }
}
'''

SSRF_ALLOWLIST_CLIENT_DOMAIN_ANCHOR = '''                let lower_domain = domain.to_lowercase();
                if lower_domain == "localhost"
                    || lower_domain.ends_with(".localhost")
                    || lower_domain == "127.0.0.1"
                    || lower_domain == "::1"
                {
                    return Err(ObscuraNetError::Blocked(format!('''

SSRF_ALLOWLIST_CLIENT_DOMAIN_REPL = '''                let lower_domain = domain.to_lowercase();
                if !ssrf_allowlist_allows_host(&lower_domain)
                    && (lower_domain == "localhost"
                        || lower_domain.ends_with(".localhost")
                        || lower_domain == "127.0.0.1"
                        || lower_domain == "::1")
                {
                    return Err(ObscuraNetError::Blocked(format!('''

SSRF_ALLOWLIST_OPS_DOMAIN_ANCHOR = '''                let lower_domain = domain.to_lowercase();
                if lower_domain == "localhost"
                    || lower_domain.ends_with(".localhost")
                    || lower_domain == "127.0.0.1"
                    || lower_domain == "::1"
                {
                    return Err(format!('''

SSRF_ALLOWLIST_OPS_DOMAIN_REPL = '''                let lower_domain = domain.to_lowercase();
                if !obscura_net::ssrf_allowlist_allows_host(&lower_domain)
                    && (lower_domain == "localhost"
                        || lower_domain.ends_with(".localhost")
                        || lower_domain == "127.0.0.1"
                        || lower_domain == "::1")
                {
                    return Err(format!('''


def apply_ssrf_allowlist(src_root):
    ssrf_path = os.path.join(src_root, "crates/obscura-ssrf/src/lib.rs")
    with open(ssrf_path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if "SSRF_ALLOWLIST_ENV" not in src:
        anchor = "pub fn is_forbidden_ip(ip: IpAddr) -> bool {"
        if src.count(anchor) != 1:
            print(f"FAIL anchor ssrf allowlist in {ssrf_path}: found {src.count(anchor)} times")
            return 1
        src = src.replace(anchor, SSRF_ALLOWLIST_MODULE.strip("\n") + "\n" + SSRF_ALLOWLIST_WRAPPER, 1)
        print(f"patched ssrf allowlist in {ssrf_path}")
    if "fn ssrf_always_forbidden_ip" not in src:
        old_guard = """/// True when `ip` matches one entry of the `spec` allowlist (an IP, a CIDR
/// block, or the resolution of a host name listed there).
pub fn ssrf_allowlist_allows_ip_in(spec: &str, ip: IpAddr) -> bool {
    for entry in spec.split(',') {"""
        new_guard = """/// Unwrap IPv4-mapped IPv6 so allowlist CIDR matching sees the embedded v4.
fn ssrf_unmapped(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6
            .to_ipv4_mapped()
            .map(IpAddr::V4)
            .unwrap_or(IpAddr::V6(v6)),
        other => other,
    }
}

/// Cloud metadata / link-local addresses that stay blocked even when listed
/// in `OBSCURA_SSRF_ALLOWLIST`: 169.254.0.0/16 (AWS/GCP/Azure IMDS), the ECS
/// task credentials address, Alibaba's metadata endpoint, Azure WireServer
/// (168.63.129.16) and the IPv6 IMDS address.
pub fn ssrf_always_forbidden_ip(ip: IpAddr) -> bool {
    match ssrf_unmapped(ip) {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            (o[0] == 169 && o[1] == 254)
                || matches!(
                    (o[0], o[1], o[2], o[3]),
                    (100, 100, 100, 200)
                        | (192, 0, 0, 192)
                        | (168, 63, 129, 16)
                )
        }
        IpAddr::V6(v6) => {
            v6.is_unicast_link_local()
                || v6.segments() == [0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254]
        }
    }
}

/// True when `ip` matches one entry of the `spec` allowlist (an IP, a CIDR
/// block, or the resolution of a host name listed there).
pub fn ssrf_allowlist_allows_ip_in(spec: &str, ip: IpAddr) -> bool {
    let ip = ssrf_unmapped(ip);
    if ssrf_always_forbidden_ip(ip) {
        return false;
    }
    for entry in spec.split(',') {"""
        if src.count(old_guard) != 1:
            print(f"FAIL anchor ssrf guarded allowlist in {ssrf_path}: found {src.count(old_guard)} times")
            return 1
        src = src.replace(old_guard, new_guard, 1)
        print(f"upgraded ssrf allowlist metadata guard in {ssrf_path}")
    old_wrapper = """pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    if ssrf_allowlist_allows_ip(ip) {
        return false;
    }
    is_forbidden_ip_denied(ip)
}"""
    new_wrapper = """pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    if ssrf_always_forbidden_ip(ip) {
        return true;
    }
    if ssrf_allowlist_allows_ip(ip) {
        return false;
    }
    is_forbidden_ip_denied(ip)
}"""
    if src.count(old_wrapper) == 1:
        src = src.replace(old_wrapper, new_wrapper, 1)
        print(f"upgraded ssrf allowlist wrapper in {ssrf_path}")
    if "mod ssrf_allowlist_tests" not in src:
        src = src.rstrip("\n") + "\n" + SSRF_ALLOWLIST_TESTS.lstrip("\n")
        print(f"patched ssrf allowlist tests in {ssrf_path}")
    elif "metadata_and_link_local_stay_blocked_even_when_allowlisted" not in src:
        marker = "\n#[cfg(test)]\nmod ssrf_allowlist_tests {"
        idx = src.rfind(marker)
        if idx != -1:
            src = src[:idx].rstrip("\n") + "\n" + SSRF_ALLOWLIST_TESTS.lstrip("\n")
            print(f"upgraded ssrf allowlist tests in {ssrf_path}")
    if "ipv6_metadata_and_link_local_stay_blocked_even_when_allowlisted" not in src:
        ipv6_test = """    #[test]
    fn ipv6_metadata_and_link_local_stay_blocked_even_when_allowlisted() {
        let spec = "fd00:ec2::254,fe80::/10,::/0";
        assert!(!ssrf_allowlist_allows_ip_in(
            spec,
            "fd00:ec2::254".parse().unwrap()
        ));
        assert!(!ssrf_allowlist_allows_ip_in(
            spec,
            "fe80::1".parse().unwrap()
        ));
        assert!(ssrf_always_forbidden_ip("fd00:ec2::254".parse().unwrap()));
        assert!(ssrf_always_forbidden_ip("fe80::1".parse().unwrap()));
        assert!(!ssrf_always_forbidden_ip("2001:4860:4860::8888".parse().unwrap()));
    }

"""
        test_anchor = """    #[test]
    fn default_without_allowlist_keeps_private_networks_blocked() {"""
        if src.count(test_anchor) == 1:
            src = src.replace(test_anchor, ipv6_test + test_anchor, 1)
            print(f"upgraded ssrf allowlist ipv6 tests in {ssrf_path}")
    old_wildcard_test = """        std::env::set_var(
            SSRF_ALLOWLIST_ENV,
            "169.254.169.254,169.254.0.0/16,0.0.0.0/0,168.63.129.16",
        );
        assert!(is_forbidden_ip(v4("169.254.169.254")));
        assert!(is_forbidden_ip(v4("169.254.170.2")));
        assert!(is_forbidden_ip(v4("168.63.129.16")));
        assert!(is_forbidden_ip("::ffff:169.254.169.254".parse().unwrap()));
        assert!(is_forbidden_ip(v4("127.0.0.1")));
"""
    new_wildcard_test = """        std::env::set_var(
            SSRF_ALLOWLIST_ENV,
            "169.254.169.254,169.254.0.0/16,168.63.129.16",
        );
        assert!(is_forbidden_ip(v4("169.254.169.254")));
        assert!(is_forbidden_ip(v4("169.254.170.2")));
        assert!(is_forbidden_ip(v4("168.63.129.16")));
        assert!(is_forbidden_ip("::ffff:169.254.169.254".parse().unwrap()));
        assert!(is_forbidden_ip(v4("127.0.0.1")));

        std::env::set_var(
            SSRF_ALLOWLIST_ENV,
            "0.0.0.0/0,169.254.169.254,168.63.129.16",
        );
        assert!(is_forbidden_ip(v4("169.254.169.254")));
        assert!(is_forbidden_ip(v4("169.254.170.2")));
        assert!(is_forbidden_ip(v4("168.63.129.16")));
        assert!(is_forbidden_ip("::ffff:169.254.169.254".parse().unwrap()));
        assert!(!is_forbidden_ip(v4("127.0.0.1")));
"""
    if src.count(old_wildcard_test) == 1:
        src = src.replace(old_wildcard_test, new_wildcard_test, 1)
        print(f"fixed wildcard allowlist assertion in {ssrf_path}")
    with open(ssrf_path, "w", encoding="utf-8") as fh:
        fh.write(src)
    if not _patch_once(
        os.path.join(src_root, "crates/obscura-net/src/client.rs"),
        "ssrf allowlist client re-export",
        "pub use obscura_ssrf::{env_allows_private_network, is_forbidden_ip};",
        "pub use obscura_ssrf::{env_allows_private_network, is_forbidden_ip, ssrf_allowlist_allows_host};",
    ):
        return 1
    if not _patch_once(
        os.path.join(src_root, "crates/obscura-net/src/client.rs"),
        "ssrf allowlist client localhost",
        SSRF_ALLOWLIST_CLIENT_DOMAIN_ANCHOR,
        SSRF_ALLOWLIST_CLIENT_DOMAIN_REPL,
    ):
        return 1
    if not _patch_once(
        os.path.join(src_root, "crates/obscura-net/src/lib.rs"),
        "ssrf allowlist net re-export",
        "pub use client::{\n    env_allows_private_network, is_forbidden_ip, reqwest_proxy, validate_proxy_url,",
        "pub use client::{\n    env_allows_private_network, is_forbidden_ip, reqwest_proxy, ssrf_allowlist_allows_host,\n    validate_proxy_url,",
    ):
        return 1
    if not _patch_once(
        os.path.join(src_root, "crates/obscura-js/src/ops.rs"),
        "ssrf allowlist ops localhost",
        SSRF_ALLOWLIST_OPS_DOMAIN_ANCHOR,
        SSRF_ALLOWLIST_OPS_DOMAIN_REPL,
    ):
        return 1
    return 0


WEBAPI_HEADERS_ANCHOR = '''if (typeof Headers === "undefined") {
  globalThis.Headers = class Headers {
    constructor(init={}) { this._h={}; if(init) { if(init instanceof Headers) { init.forEach((v,k)=>{this._h[k]=v;}); } else if(typeof init==="object") { for(const[k,v]of Object.entries(init)) this._h[k.toLowerCase()]=String(v); } } }
    get(n) { return this._h[n.toLowerCase()]??null; }
    set(n,v) { n=String(n).toLowerCase(); v=String(v); if(!_requestHeaderGuards.has(this)||!_isForbiddenRequestHeader(n,v)) this._h[n]=v; }
    has(n) { return n.toLowerCase() in this._h; } delete(n) { delete this._h[n.toLowerCase()]; }
    append(n,v) { n=String(n).toLowerCase(); v=String(v); if(!_requestHeaderGuards.has(this)||!_isForbiddenRequestHeader(n,v)) this._h[n]=v; }
    forEach(cb) { for(const[k,v] of Object.entries(this._h)) cb(v,k,this); }
    entries() { return Object.entries(this._h)[Symbol.iterator](); }
    keys() { return Object.keys(this._h)[Symbol.iterator](); }
    values() { return Object.values(this._h)[Symbol.iterator](); }
    [Symbol.iterator]() { return this.entries(); }
  };
}'''

WEBAPI_HEADERS_REPL = '''if (typeof Headers === "undefined") {
  globalThis.Headers = class Headers {
    constructor(init=undefined) {
      this._h = {};
      if (init == null) return;
      const add = (k, v) => {
        const name = String(k).toLowerCase();
        const value = String(v);
        if (_requestHeaderGuards.has(this) && _isForbiddenRequestHeader(name, value)) return;
        if (Object.prototype.hasOwnProperty.call(this._h, name)) this._h[name] += ", " + value;
        else this._h[name] = value;
      };
      if (init instanceof Headers) { init.forEach((v, k) => add(k, v)); return; }
      if (typeof init !== "object") throw new TypeError("Failed to construct 'Headers': The provided value is not of type '(sequence<sequence<ByteString>> or record<ByteString, ByteString>)'.");
      if (typeof init[Symbol.iterator] === "function" && typeof init !== "string") {
        for (const pair of init) {
          const kv = Array.from(pair);
          if (kv.length !== 2) throw new TypeError("Failed to construct 'Headers': Invalid header pair.");
          add(kv[0], kv[1]);
        }
        return;
      }
      for (const k of Object.keys(init)) add(k, init[k]);
    }
    get(n) { const k = String(n).toLowerCase(); return Object.prototype.hasOwnProperty.call(this._h, k) ? this._h[k] : null; }
    set(n,v) { n=String(n).toLowerCase(); v=String(v); if(!_requestHeaderGuards.has(this)||!_isForbiddenRequestHeader(n,v)) this._h[n]=v; }
    has(n) { return Object.prototype.hasOwnProperty.call(this._h, String(n).toLowerCase()); }
    delete(n) { delete this._h[String(n).toLowerCase()]; }
    append(n,v) {
      n=String(n).toLowerCase(); v=String(v);
      if(_requestHeaderGuards.has(this)&&_isForbiddenRequestHeader(n,v)) return;
      if(Object.prototype.hasOwnProperty.call(this._h,n)) this._h[n] += ", " + v;
      else this._h[n] = v;
    }
    getSetCookie() {
      const raw = this._h["set-cookie"];
      return raw ? raw.split(", ") : [];
    }
    forEach(cb) { for(const[k,v] of Object.entries(this._h)) cb(v,k,this); }
    entries() { return Object.entries(this._h)[Symbol.iterator](); }
    keys() { return Object.keys(this._h)[Symbol.iterator](); }
    values() { return Object.values(this._h)[Symbol.iterator](); }
    [Symbol.iterator]() { return this.entries(); }
  };
}'''

WEBAPI_SC_ANCHOR = '''globalThis.structuredClone = globalThis.structuredClone || ((v, options) => {
  if (options?.transfer !== undefined && Array.from(options.transfer).length) {
    throw new DOMException("Failed to execute 'structuredClone': unsupported transfer.", "DataCloneError");
  }
  return _structuredClone(v, new Map());
});'''

WEBAPI_SC_REPL = '''globalThis.structuredClone = globalThis.structuredClone || ((v, options) => {
  const transfer = options?.transfer !== undefined ? options.transfer : undefined;
  if (transfer === undefined) return _structuredClone(v, new Map());
  if (transfer === null || typeof transfer[Symbol.iterator] !== "function") {
    throw new TypeError("Failed to execute 'structuredClone': The provided value is not of type 'sequence<Transferable>'.");
  }
  const map = new Map();
  const detach = [];
  const items = Array.from(transfer);
  for (const item of items) {
    if (ArrayBuffer.isView(item) || (typeof SharedArrayBuffer !== "undefined" && item instanceof SharedArrayBuffer)) {
      throw new DOMException("Value being cloned is not transferable.", "DataCloneError");
    }
    if (__obscuraCore.isArrayBuffer(item)) {
      let moved;
      try {
        moved = new Uint8Array(new Uint8Array(item)).buffer;
      } catch (e) {
        throw new DOMException("Failed to execute 'structuredClone': ArrayBuffer could not be transferred.", "DataCloneError");
      }
      map.set(item, moved);
      detach.push(item);
    } else if (typeof _messagePortState !== "undefined" && _messagePortState.has(item)) {
      map.set(item, item);
    } else {
      throw new DOMException("Failed to execute 'structuredClone': Value being cloned is not transferable.", "DataCloneError");
    }
  }
  const previous = _activeTransferMap;
  _activeTransferMap = map;
  let cloned;
  try {
    cloned = _structuredClone(v, new Map());
  } finally {
    _activeTransferMap = previous;
  }
  for (const item of detach) {
    try {
      if (typeof item.transfer === "function") item.transfer();
      else if (typeof ArrayBuffer.prototype.detach === "function") ArrayBuffer.prototype.detach.call(item);
    } catch (_) {}
  }
  return cloned;
});'''

WEBAPI_SC_HOOK_ANCHOR = '''  if (value === null || typeof value !== "object") return value;
  if (_messagePortState.has(value)) {
    throw new DOMException("Failed to execute 'structuredClone': MessagePort requires transfer.", "DataCloneError");
  }
  if (seen.has(value)) return seen.get(value);'''

WEBAPI_SC_HOOK_REPL = '''  if (value === null || typeof value !== "object") return value;
  if (typeof _activeTransferMap !== "undefined" && _activeTransferMap && _activeTransferMap.has(value)) {
    return _activeTransferMap.get(value);
  }
  if (_messagePortState.has(value)) {
    throw new DOMException("Failed to execute 'structuredClone': MessagePort requires transfer.", "DataCloneError");
  }
  if (seen.has(value)) return seen.get(value);'''

WEBAPI_SC_VAR_ANCHOR = '''function _structuredClone(value, seen, crossRealm = false) {'''

WEBAPI_SC_VAR_REPL = '''let _activeTransferMap = null;
// Views whose backing buffer is transferred must point at the moved buffer.
function _structuredClone(value, seen, crossRealm = false) {
  if (typeof _activeTransferMap !== "undefined" && _activeTransferMap && _activeTransferMap.has(value)) {
    return _activeTransferMap.get(value);
  }'''

WEBAPI_SC_VIEW_ANCHOR = '''  if (ArrayBuffer.isView(value)) {
    if (value instanceof DataView || tag === '[object DataView]') {'''

WEBAPI_SC_VIEW_REPL = '''  if (ArrayBuffer.isView(value)) {
    if (typeof _activeTransferMap !== "undefined" && _activeTransferMap && _activeTransferMap.has(value.buffer)) {
      const moved = _activeTransferMap.get(value.buffer);
      const isView = value instanceof DataView || tag === '[object DataView]';
      let copy;
      if (isView) copy = new DataView(moved, value.byteOffset, Math.min(value.byteLength, Math.max(0, moved.byteLength - value.byteOffset)));
      else copy = new value.constructor(moved, value.byteOffset, Math.min(value.length, Math.max(0, moved.byteLength - value.byteOffset) / (value.BYTES_PER_ELEMENT || 1)));
      seen.set(value, copy);
      return copy;
    }
    if (value instanceof DataView || tag === '[object DataView]') {'''

WEBAPI_CODEC_JS = '''
// ---- webapi gap: CompressionStream / DecompressionStream ----
if (typeof CompressionStream === "undefined" || typeof DecompressionStream === "undefined") {
  const codecBytes = (chunk) => {
    if (chunk instanceof Uint8Array) return chunk;
    if (chunk instanceof ArrayBuffer) return new Uint8Array(chunk.slice(0));
    if (ArrayBuffer.isView(chunk)) return new Uint8Array(chunk.buffer.slice(chunk.byteOffset, chunk.byteOffset + chunk.byteLength));
    if (typeof chunk === "string") return new TextEncoder().encode(chunk);
    return new Uint8Array(0);
  };
  const makeCodec = (kind, format) => {
    const fmt = String(format).toLowerCase();
    if (fmt !== "gzip" && fmt !== "deflate" && fmt !== "deflate-raw") {
      throw new TypeError("Failed to construct '" + (kind === "compress" ? "CompressionStream" : "DecompressionStream") + "': Unsupported format: " + format);
    }
    let parts = [], total = 0;
    const ts = new TransformStream({
      transform(chunk, controller) {
        const b = codecBytes(chunk);
        const copy = new Uint8Array(b);
        parts.push(copy);
        total += copy.length;
      },
      flush(controller) {
        const all = new Uint8Array(total);
        let off = 0;
        for (const p of parts) { all.set(p, off); off += p.length; }
        const res = __obscuraCore.ops.op_stream_codec(kind, fmt, all);
        controller.enqueue(res instanceof Uint8Array ? res : new Uint8Array(res || []));
      },
    });
    this.readable = ts.readable;
    this.writable = ts.writable;
  };
  if (typeof CompressionStream === "undefined") {
    globalThis.CompressionStream = class CompressionStream {
      constructor(format) { makeCodec.call(this, "compress", format); }
    };
  }
  if (typeof DecompressionStream === "undefined") {
    globalThis.DecompressionStream = class DecompressionStream {
      constructor(format) { makeCodec.call(this, "decompress", format); }
    };
  }
}

// ---- webapi gap: Blob.stream, ReadableStream.from, HTMLDocument ----
(function () {
  if (typeof Blob === "function" && !Blob.prototype.stream) {
    Blob.prototype.stream = (typeof _markNative === "function" ? _markNative : (x) => x)(function stream() {
      const bytes = this._bytes || new Uint8Array(0);
      return new ReadableStream({
        start(controller) {
          if (bytes.length) controller.enqueue(new Uint8Array(bytes));
          controller.close();
        },
      });
    });
  }
  if (typeof ReadableStream === "function" && !ReadableStream.from) {
    ReadableStream.from = (typeof _markNative === "function" ? _markNative : (x) => x)(function from(iterable) {
      return new ReadableStream({
        async start(controller) {
          try {
            for await (const chunk of iterable) controller.enqueue(chunk);
            controller.close();
          } catch (error) {
            controller.error(error);
          }
        },
      });
    });
  }
  if (typeof HTMLDocument === "undefined") {
    globalThis.HTMLDocument = class HTMLDocument extends Document {
      static [Symbol.hasInstance](value) {
        if (typeof XMLDocument === "function" && value instanceof XMLDocument) return false;
        try { return value instanceof Document; } catch (e) { return false; }
      }
    };
  }
})();

// ---- webapi gap: XML DOMParser builds a real XMLDocument tree ----
(function () {
  if (typeof DOMParser !== "function") return;
  const originalParse = DOMParser.prototype.parseFromString;
  if (originalParse.__obscuraXmlPatched) return;
  const decodeXml = (text) => String(text)
    .replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'").replace(/&#(\\d+);/g, (m, n) => String.fromCharCode(Number(n)))
    .replace(/&#x([0-9a-fA-F]+);/g, (m, n) => String.fromCharCode(parseInt(n, 16)))
    .replace(/&amp;/g, "&");
  function parseXmlDocument(source, mimeType) {
    const src = String(source == null ? "" : source);
    const doc = document.implementation.createDocument(null, null, null);
    try { doc._contentType = mimeType; } catch (e) {}
    const stack = [doc];
    const top = () => stack[stack.length - 1];
    const appendText = (raw) => {
      if (!raw) return;
      const parent = top();
      if (parent === doc && !raw.trim()) return;
      parent.appendChild(doc.createTextNode(decodeXml(raw)));
    };
    let i = 0;
    while (i < src.length) {
      const lt = src.indexOf("<", i);
      if (lt < 0) { appendText(src.slice(i)); break; }
      if (lt > i) appendText(src.slice(i, lt));
      if (src.startsWith("<!--", lt)) {
        const end = src.indexOf("-->", lt + 4);
        const text = src.slice(lt + 4, end < 0 ? src.length : end);
        top().appendChild(doc.createComment(text));
        i = end < 0 ? src.length : end + 3;
        continue;
      }
      if (src.startsWith("<![CDATA[", lt)) {
        const end = src.indexOf("]]>", lt + 9);
        const raw = src.slice(lt + 9, end < 0 ? src.length : end);
        const parent = top();
        try { parent.appendChild(doc.createCDATASection(raw)); }
        catch (e) { parent.appendChild(doc.createTextNode(raw)); }
        i = end < 0 ? src.length : end + 3;
        continue;
      }
      if (src.startsWith("<?", lt)) { const end = src.indexOf("?>", lt + 2); i = end < 0 ? src.length : end + 2; continue; }
      if (src.startsWith("<!", lt)) { const end = src.indexOf(">", lt + 2); i = end < 0 ? src.length : end + 1; continue; }
      let j = lt + 1, quote = null;
      while (j < src.length) {
        const c = src[j];
        if (quote) { if (c === quote) quote = null; }
        else if (c === '"' || c === "'") quote = c;
        else if (c === ">") break;
        j++;
      }
      if (j >= src.length) break;
      const raw = src.slice(lt + 1, j);
      i = j + 1;
      if (raw.startsWith("/")) {
        if (stack.length > 1) stack.pop();
        continue;
      }
      const selfClosing = /\\/\\s*$/.test(raw);
      const body = selfClosing ? raw.replace(/\\/\\s*$/, "") : raw;
      const nameMatch = /^\\s*([^\\s\\/]+)/.exec(body);
      if (!nameMatch) continue;
      const name = nameMatch[1];
      const element = doc.createElementNS(null, name);
      const rest = body.slice(nameMatch[0].length);
      const attrRe = /\\s*([^\\s=\\/>]+)\\s*=\\s*(?:"([^"]*)"|'([^']*)')/g;
      let m;
      while ((m = attrRe.exec(rest)) !== null) {
        try { element.setAttribute(m[1], decodeXml(m[2] !== undefined ? m[2] : m[3])); } catch (e) {}
      }
      top().appendChild(element);
      if (!selfClosing) stack.push(element);
    }
    return doc;
  }
  const patched = function parseFromString(source, mimeType) {
    const isXml = typeof mimeType === "string" && /xml/i.test(mimeType);
    if (!isXml) return originalParse.call(this, source, mimeType);
    const original = originalParse.call(this, source, mimeType);
    if (original && original.querySelector && original.querySelector("parsererror")) return original;
    try { return parseXmlDocument(source, mimeType); }
    catch (e) { return original; }
  };
  patched.__obscuraXmlPatched = true;
  DOMParser.prototype.parseFromString = (typeof _markNative === "function" ? _markNative : (x) => x)(patched);
})();
'''

WEBAPI_RS_OP = '''
/// Gzip/DEFLATE codec backing CompressionStream / DecompressionStream.
#[op2]
#[buffer]
fn op_stream_codec(#[string] kind: &str, #[string] format: &str, #[buffer] data: &[u8]) -> Vec<u8> {
    use std::io::{Read, Write};
    let compress = kind == "compress";
    let mut out: Vec<u8> = Vec::new();
    let res: std::io::Result<()> = (|| {
        match format {
            "gzip" => {
                if compress {
                    let mut enc = flate2::write::GzEncoder::new(&mut out, flate2::Compression::default());
                    enc.write_all(data)?;
                    enc.finish()?;
                } else {
                    let mut dec = flate2::read::GzDecoder::new(data);
                    dec.read_to_end(&mut out)?;
                }
            }
            "deflate" => {
                if compress {
                    let mut enc = flate2::write::ZlibEncoder::new(&mut out, flate2::Compression::default());
                    enc.write_all(data)?;
                    enc.finish()?;
                } else {
                    let mut dec = flate2::read::ZlibDecoder::new(data);
                    dec.read_to_end(&mut out)?;
                }
            }
            "deflate-raw" => {
                if compress {
                    let mut enc = flate2::write::DeflateEncoder::new(&mut out, flate2::Compression::default());
                    enc.write_all(data)?;
                    enc.finish()?;
                } else {
                    let mut dec = flate2::read::DeflateDecoder::new(data);
                    dec.read_to_end(&mut out)?;
                }
            }
            _ => {}
        }
        Ok(())
    })();
    match res {
        Ok(()) => out,
        Err(_) => Vec::new(),
    }
}

'''


def _append_once(path, marker, text):
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if marker in src:
        return 0
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(src + text)
    return 0


def apply_webapi_gaps(src_root):
    root = Path(src_root)
    boot = root / "crates/obscura-js/js/bootstrap.js"
    ops_pre = root / "crates/obscura-js/src/ops.rs"
    cargo_pre = root / "crates/obscura-js/Cargo.toml"
    before = tuple(p.read_text(encoding="utf-8") for p in (boot, ops_pre, cargo_pre))
    rc = _ensure_patch(str(boot), "getSetCookie()", WEBAPI_HEADERS_ANCHOR, WEBAPI_HEADERS_REPL, "Headers constructor/append")
    if rc:
        return rc
    rc = _ensure_patch(str(boot), "let _activeTransferMap = null;", WEBAPI_SC_VAR_ANCHOR, WEBAPI_SC_VAR_REPL, "structuredClone transfer variable")
    if rc:
        return rc
    rc = _ensure_patch(str(boot), "_activeTransferMap && _activeTransferMap.has(value)) {\n    return _activeTransferMap.get(value);", WEBAPI_SC_HOOK_ANCHOR, WEBAPI_SC_HOOK_REPL, "structuredClone transfer lookup")
    if rc:
        return rc
    rc = _ensure_patch(str(boot), "_activeTransferMap.has(value.buffer)", WEBAPI_SC_VIEW_ANCHOR, WEBAPI_SC_VIEW_REPL, "structuredClone transferred view")
    if rc:
        return rc
    rc = _ensure_patch(str(boot), "ArrayBuffer could not be transferred.", WEBAPI_SC_ANCHOR, WEBAPI_SC_REPL, "structuredClone transfer")
    if rc:
        return rc
    _append_once(str(boot), "// ---- webapi gap: CompressionStream / DecompressionStream ----", WEBAPI_CODEC_JS)
    ops = root / "crates/obscura-js/src/ops.rs"
    rc = _ensure_patch(str(ops), "fn op_stream_codec", "#[op2]\n#[buffer]\nfn op_subtle_digest(", WEBAPI_RS_OP + "#[op2]\n#[buffer]\nfn op_subtle_digest(", "stream codec op")
    if rc:
        return rc
    rc = _ensure_patch(str(ops), "op_stream_codec(),", "        op_subtle_digest(),", "        op_subtle_digest(),\n        op_stream_codec(),", "stream codec op registration")
    if rc:
        return rc
    cargo = root / "crates/obscura-js/Cargo.toml"
    rc = _ensure_patch(str(cargo), 'flate2 = { version = "1"', 'getrandom = "0.2"', 'getrandom = "0.2"\nflate2 = { version = "1", default-features = false, features = ["rust_backend"] }', "flate2 dep")
    if rc:
        return rc
    after = tuple(p.read_text(encoding="utf-8") for p in (boot, ops_pre, cargo_pre))
    if after != before:
        print("webapi gap patches applied")
    return 0


def main():
    if len(sys.argv) > 1 and Path(sys.argv[1]).is_dir():
        root = Path(sys.argv[1]).resolve()
        for relative, markers, patches in SOURCE_PATCHES:
            rc = apply(str(root / relative), patches, markers)
            if rc:
                return rc
        rc = apply_net(str(root))
        if rc:
            return rc
        rc = apply_ssrf_allowlist(str(root))
        if rc:
            return rc
        rc = apply_fetch_headers(str(root))
        if rc:
            return rc
        rc = apply_cdp_attribution(str(root))
        if rc:
            return rc
        rc = apply_identity(str(root))
        if rc:
            return rc
        rc = apply_webgl2(str(root))
        if rc:
            return rc
        rc = apply_tier3(str(root))
        if rc:
            return rc
        rc = apply_engine_side(str(root))
        if rc:
            return rc
        rc = apply_cf_typerror(str(root))
        if rc:
            return rc
        rc = apply_webgl_identity(str(root))
        if rc:
            return rc
        rc = apply_js_engine(str(root))
        if rc:
            return rc
        rc = apply_js_engine_net(str(root))
        if rc:
            return rc
        rc = apply_device_profile(str(root))
        if rc:
            return rc
        rc = apply_profile_identity(str(root))
        if rc:
            return rc
        rc = apply_forged_noise(str(root))
        if rc:
            return rc
        rc = apply_skia_canvas(str(root))
        if rc:
            return rc
        rc = apply_audio_offline(str(root))
        if rc:
            return rc
        rc = apply_clean_getimagedata(str(root))
        if rc:
            return rc
        rc = apply_v8_behavior(str(root))
        if rc:
            return rc
        rc = apply_residual(str(root))
        if rc:
            return rc
        rc = apply_creepjs_navigator_lies(str(root))
        if rc:
            return rc
        rc = apply_blob_local(str(root))
        if rc:
            return rc
        rc = apply_device_profile_consumers(str(root))
        if rc:
            return rc
        rc = apply_webapi_gaps(str(root))
        if rc:
            return rc
    elif len(sys.argv) > 1:
        rc = legacy_main(sys.argv)
        if rc:
            return rc
        root = Path(sys.argv[1]).resolve().parent.parent.parent.parent
        rc = apply_net(str(root))
        if rc:
            return rc
        rc = apply_ssrf_allowlist(str(root))
        if rc:
            return rc
        rc = apply_fetch_headers(str(root))
        if rc:
            return rc
        rc = apply_cdp_attribution(str(root))
        if rc:
            return rc
        rc = apply_identity(str(root))
        if rc:
            return rc
        rc = apply_webgl2(str(root))
        if rc:
            return rc
        rc = apply_tier3(str(root))
        if rc:
            return rc
        rc = apply_engine_side(str(root))
        if rc:
            return rc
        rc = apply_cf_typerror(str(root))
        if rc:
            return rc
        rc = apply_webgl_identity(str(root))
        if rc:
            return rc
        rc = apply_js_engine(str(root))
        if rc:
            return rc
        rc = apply_js_engine_net(str(root))
        if rc:
            return rc
        rc = apply_device_profile(str(root))
        if rc:
            return rc
        rc = apply_profile_identity(str(root))
        if rc:
            return rc
        rc = apply_forged_noise(str(root))
        if rc:
            return rc
        rc = apply_skia_canvas(str(root))
        if rc:
            return rc
        rc = apply_audio_offline(str(root))
        if rc:
            return rc
        rc = apply_clean_getimagedata(str(root))
        if rc:
            return rc
        rc = apply_v8_behavior(str(root))
        if rc:
            return rc
        rc = apply_residual(str(root))
        if rc:
            return rc
        rc = apply_creepjs_navigator_lies(str(root))
        if rc:
            return rc
        rc = apply_blob_local(str(root))
        if rc:
            return rc
        rc = apply_device_profile_consumers(str(root))
        if rc:
            return rc
        rc = apply_webapi_gaps(str(root))
        if rc:
            return rc
    else:
        print(__doc__.strip())
        return 2
    print("done")
    return 0


# ---- fetch()/XHR request metadata ----
# The wreq Firefox profile defaults are a top-level navigation (Accept:
# text/html, Sec-Fetch-Dest: document, Sec-Fetch-Mode: navigate, ...), which
# Obscura's scripted fetch/XHR used to send verbatim. Cloudflare's Turnstile
# challenge XHR then looks like a navigation with no Referer. Override them
# with the Fetch/XHR values Firefox sends.
FETCH_HEADER_ANCHOR = '''        for (k, v) in &current_headers {
            req_headers.insert(k.to_lowercase(), v.clone());
        }
        // A script destination is fetched with the headers a browser sends for
        // a script subresource (issue #40); other destinations are untouched.'''

FETCH_HEADER_REPL = '''        for (k, v) in &current_headers {
            req_headers.insert(k.to_lowercase(), v.clone());
        }
        let doc_origin = document_url
            .as_ref()
            .map(|document| document.origin().ascii_serialization())
            .unwrap_or_else(|| page_origin.clone());
        let same_origin = doc_origin == parsed_current.origin().ascii_serialization();
        if !req_headers.contains_key("referer") {
            let referer = if same_origin {
                document_url
                    .as_ref()
                    .map(|document| document.as_str().to_string())
                    .unwrap_or_else(|| format!("{}/", doc_origin))
            } else {
                format!("{}/", doc_origin)
            };
            req_headers.insert("referer".to_string(), referer);
        }
        if !req_headers.contains_key("sec-fetch-site") {
            req_headers.insert(
                "sec-fetch-site".to_string(),
                if same_origin { "same-origin" } else { "cross-site" }.to_string(),
            );
        }
        req_headers
            .entry("sec-fetch-user".to_string())
            .or_insert_with(String::new);
        req_headers
            .entry("upgrade-insecure-requests".to_string())
            .or_insert_with(String::new);
        if !req_headers.contains_key("accept") {
            req_headers.insert("accept".to_string(), "*/*".to_string());
        }
        if !req_headers.contains_key("sec-fetch-dest") {
            req_headers.insert("sec-fetch-dest".to_string(), "empty".to_string());
        }
        if !req_headers.contains_key("sec-fetch-mode") {
            let fetch_mode = match mode.as_str() {
                "no-cors" => "no-cors",
                "same-origin" => "same-origin",
                _ => "cors",
            };
            req_headers.insert("sec-fetch-mode".to_string(), fetch_mode.to_string());
        }
        // A script destination is fetched with the headers a browser sends for
        // a script subresource (issue #40); other destinations are untouched.'''

FETCH_HEADER_MARKERS = ("if !req_headers.contains_key(\"sec-fetch-dest\")",)


def apply_fetch_headers(src_root):
    path = os.path.join(src_root, "crates/obscura-js/src/ops.rs")
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if any(marker in src for marker in FETCH_HEADER_MARKERS):
        print(f"already patched: {path}")
        return 0
    if src.count(FETCH_HEADER_ANCHOR) != 1:
        print(f"FAIL fetch header anchor in {path}: found {src.count(FETCH_HEADER_ANCHOR)}")
        return 1
    src = src.replace(FETCH_HEADER_ANCHOR, FETCH_HEADER_REPL)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(src)
    print(f"patched fetch headers: {path}")
    return 0


# ---- CDP cross-target attribution & worker preload injection ----
# Turns scripted fetch/XHR into attributable CDP Network events: each request
# carries the requesting frame (including child frames), an "initiator" with a
# call stack, and a worker marker when it came from a DedicatedWorker. Worker
# scopes also run Page.addScriptToEvaluateOnNewDocument sources before the
# worker's own script, so CDP script injection is not limited to documents.
CDP_ATTRIBUTION_MARKER = "pending_fetch_meta"

BOOTSTRAP_ATTRIBUTION_HELPERS = r"""function _obscuraAttributionFrames(fallbackUrl) {
  const raw = (new Error()).stack || '';
  const frames = [];
  for (const line of raw.split('\n').slice(1)) {
    const m = /^\s*at\s+(?:(.*?)\s+\()?(.*?):(\d+):(\d+)\)?\s*$/.exec(line);
    if (!m) continue;
    let url = m[2] || '';
    if (!url || url.startsWith('obscura://')) continue;
    if (url.startsWith('<') || url.startsWith('eval at')) {
      if (!fallbackUrl) continue;
      url = fallbackUrl;
    }
    frames.push({
      functionName: m[1] || '',
      url,
      lineNumber: Math.max(0, (+m[3] || 1) - 1),
      columnNumber: Math.max(0, (+m[4] || 1) - 1),
    });
    if (frames.length >= 32) break;
  }
  return frames;
}
function _obscuraSetFetchMeta(workerHint) {
  try {
    const workerUrl = (typeof workerHint === 'string' && workerHint)
      ? workerHint
      : ((typeof __obscura_worker_url === 'string') ? __obscura_worker_url : '');
    let documentUrl = '';
    try { documentUrl = _domParse("document_url") || ''; } catch (_) {}
    const fallbackUrl = workerUrl || documentUrl;
    __obscuraCore.ops.op_set_fetch_meta(JSON.stringify({
      frameId: _realmFrameId >>> 0,
      workerUrl,
      documentUrl: workerUrl || documentUrl,
      stack: _obscuraAttributionFrames(fallbackUrl),
    }));
  } catch (_) {}
}
"""


def _replace_once(src, path, name, anchor, replacement):
    if src.count(anchor) != 1:
        print(f"FAIL anchor {name} in {path}: found {src.count(anchor)} times")
        raise SystemExit(1)
    return src.replace(anchor, replacement)


def apply_cdp_attribution(src_root):
    js_path = os.path.join(src_root, "crates/obscura-js/js/bootstrap.js")
    with open(js_path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if "_obscuraSetFetchMeta" not in src:
        src = _replace_once(
            src, js_path, "fetch-attribution-helpers",
            'const _fetch = (async function _fetch(input, init = {}, resourceType = "Fetch") {',
            BOOTSTRAP_ATTRIBUTION_HELPERS +
            'const _fetch = (async function _fetch(input, init = {}, resourceType = "Fetch", workerHint = \'\') {')
        src = _replace_once(
            src, js_path, "fetch-attribution-call",
            '  let raw;\n  try {\n    raw = await __obscuraCore.ops.op_fetch_url(',
            '  let raw;\n  try {\n    _obscuraSetFetchMeta(workerHint);\n    raw = await __obscuraCore.ops.op_fetch_url(')
        src = _replace_once(
            src, js_path, "sync-xhr-attribution-call",
            '  #sendSync() {\n    const raw = __obscuraCore.ops.op_fetch_url_sync(',
            '  #sendSync() {\n    _obscuraSetFetchMeta();\n    const raw = __obscuraCore.ops.op_fetch_url_sync(')
        anchor = '    scope.self = scope;\n    // Opaque origins can start workers.'
        if anchor not in src:
            anchor = '    // Opaque origins can start workers.'
        src = _replace_once(
            src, js_path, "worker-url-marker",
            anchor,
            '    Object.defineProperty(scope, \'__obscura_worker_url\', { value: workerUrl, writable: true, configurable: true });\n    // Opaque origins can start workers.')
        src = _replace_once(
            src, js_path, "worker-fetch-attribution",
            '''      fetch(input, init = {}) {
        try {
          return fetchImpl.call(this, input instanceof RequestImpl ? input : new URLImpl(input, workerUrl).href, init);
        } catch (error) { return Promise.reject(error); }
      },''',
            '''      fetch(input, init = {}) {
        try {
          const target = input instanceof RequestImpl ? input : new URLImpl(input, workerUrl).href;
          return _fetch(target, init, 'Fetch', workerUrl);
        } catch (error) { return Promise.reject(error); }
      },''')
        src = _replace_once(
            src, js_path, "worker-preload-scripts",
            "      _workerEvaluate ??= new _workerFunction('source', 'with (this) { eval(source); }');",
            "      _workerEvaluate ??= new _workerFunction('source', 'with (this) { eval(source); }');\n      let _preloadSources = [];\n      try { _preloadSources = JSON.parse(__obscuraCore.ops.op_frame_preload_scripts()); } catch (_) {}\n      for (const _preload of _preloadSources) {\n        try { __obscuraCore.ops.op_worker_invoke(scope, _workerEvaluate, _preload); } catch (_) {}\n      }")
        with open(js_path, "w", encoding="utf-8") as fh:
            fh.write(src)
        print(f"patched CDP attribution bootstrap: {js_path}")

    ops_path = os.path.join(src_root, "crates/obscura-js/src/ops.rs")
    with open(ops_path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if CDP_ATTRIBUTION_MARKER not in src:
        src = _replace_once(
            src, ops_path, "fetch-attribution-struct",
            '#[derive(Debug, Clone)]\npub struct JsNetworkEvent {',
            '''#[derive(Debug, Clone, Default)]
pub struct FetchAttribution {
    pub frame_id: u32,
    pub worker_url: String,
    pub document_url: String,
    pub stack: serde_json::Value,
}

#[derive(Debug, Clone)]
pub struct JsNetworkEvent {''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-event-field",
            '''    pub timestamp: f64,
    pub error_text: Option<String>,
}

#[cfg(feature = "render")]
pub use obscura_render::ImageRequestProfile;''',
            '''    pub timestamp: f64,
    pub error_text: Option<String>,
    pub attribution: Option<FetchAttribution>,
}

#[cfg(feature = "render")]
pub use obscura_render::ImageRequestProfile;''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-state-field",
            '''    pub blocked_urls: Vec<String>,
    pub cookie_jar: Option<Arc<CookieJar>>,''',
            '''    pub blocked_urls: Vec<String>,
    pub(crate) pending_fetch_meta: Option<FetchAttribution>,
    pub cookie_jar: Option<Arc<CookieJar>>,''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-state-init",
            '''            fetched_urls: Vec::new(),
            js_network_events: Vec::new(),''',
            '''            fetched_urls: Vec::new(),
            pending_fetch_meta: None,
            js_network_events: Vec::new(),''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-op",
            '''#[op2]
#[string]
fn op_frame_preload_scripts(state: &OpState) -> String {''',
            '''#[op2(fast)]
fn op_set_fetch_meta(state: &OpState, #[string] meta: String) -> bool {
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&meta) else { return false; };
    let attribution = FetchAttribution {
        frame_id: parsed.get("frameId").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
        worker_url: parsed.get("workerUrl").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        document_url: parsed.get("documentUrl").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        stack: parsed.get("stack").cloned().unwrap_or(serde_json::Value::Null),
    };
    let Some(shared) = state.try_borrow::<SharedState>() else { return false; };
    if let Ok(mut gs) = shared.try_borrow_mut() {
        gs.pending_fetch_meta = Some(attribution);
        return true;
    }
    false
}

#[op2]
#[string]
fn op_frame_preload_scripts(state: &OpState) -> String {''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-op-registration",
            '''        op_begin_render_task(),
    ];
    #[cfg(all(feature = "native-webgl", target_os = "linux"))]''',
            '''        op_begin_render_task(),
        op_set_fetch_meta(),
    ];
    #[cfg(all(feature = "native-webgl", target_os = "linux"))]''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-fetch-tuple",
            '''        callbacks,
        http_client,
        document_url,
    ) = {
        let state_borrow = state.borrow();
        let gs = state_borrow.borrow::<SharedState>().clone();
        let mut gs = gs.borrow_mut();''',
            '''        callbacks,
        http_client,
        document_url,
        attribution,
    ) = {
        let state_borrow = state.borrow();
        let gs = state_borrow.borrow::<SharedState>().clone();
        let mut gs = gs.borrow_mut();
        let attribution = gs.pending_fetch_meta.take();''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-fetch-tuple-out",
            '''            gs.callbacks.clone(),
            gs.http_client.clone(),
            document_url,
        )
    };''',
            '''            gs.callbacks.clone(),
            gs.http_client.clone(),
            document_url,
            attribution,
        )
    };''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-start-event",
            '''            resource_type: resource_type_name.to_string(),
            response_headers: HashMap::new(), body_size: 0, timestamp: 0.0, error_text: None,
        }),
        cancel: cancel.clone(),''',
            '''            resource_type: resource_type_name.to_string(),
            response_headers: HashMap::new(), body_size: 0, timestamp: 0.0, error_text: None,
            attribution: attribution.clone(),
        }),
        cancel: cancel.clone(),''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-end-event",
            '''                response_headers: resp_headers, body_size: resp_bytes.len(),
                timestamp: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default().as_secs_f64(),
            }, |event| CachedNetworkResponseBody::raw(''',
            '''                response_headers: resp_headers, body_size: resp_bytes.len(),
                timestamp: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default().as_secs_f64(),
                attribution: attribution.clone(),
            }, |event| CachedNetworkResponseBody::raw(''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-intercepted-event",
            '''timestamp: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs_f64(),
                    error_text: Some("net::ERR_FAILED".into()) });''',
            '''timestamp: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs_f64(),
                    error_text: Some("net::ERR_FAILED".into()), attribution: None });''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-fulfilled-event",
            '''        response_headers: headers.clone(), body_size,
        timestamp: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default().as_secs_f64(),
    }, |_| CachedNetworkResponseBody::Encoded''',
            '''        response_headers: headers.clone(), body_size,
        timestamp: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default().as_secs_f64(),
        attribution: None,
    }, |_| CachedNetworkResponseBody::Encoded''')
        src = _replace_once(
            src, ops_path, "fetch-attribution-test-event",
            '''            response_headers: HashMap::new(), body_size: size, timestamp: 0.0, error_text: None,
        }''',
            '''            response_headers: HashMap::new(), body_size: size, timestamp: 0.0, error_text: None,
            attribution: None,
        }''')
        with open(ops_path, "w", encoding="utf-8") as fh:
            fh.write(src)
        print(f"patched CDP attribution ops: {ops_path}")

    sync_path = os.path.join(src_root, "crates/obscura-js/src/ops/sync_fetch.rs")
    with open(sync_path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if "attribution = gs.pending_fetch_meta.take();" not in src:
        src = _replace_once(
            src, sync_path, "sync-fetch-attribution",
            '''    let page = state.borrow::<SharedState>().clone();
    let request = {
        let mut gs = page.borrow_mut();
        #[cfg(feature = "stealth")]
        if gs.stealth_client.is_some() {
            return failed();
        }
        let Some(owner) = gs.http_client.clone() else {
            return failed();
        };''',
            '''    let page = state.borrow::<SharedState>().clone();
    let mut attribution = None;
    let request = {
        let mut gs = page.borrow_mut();
        #[cfg(feature = "stealth")]
        if gs.stealth_client.is_some() {
            return failed();
        }
        let Some(owner) = gs.http_client.clone() else {
            return failed();
        };
        attribution = gs.pending_fetch_meta.take();''')
        src = _replace_once(
            src, sync_path, "sync-fetch-attribution-event",
            '''        error_text: Some("net::ERR_FAILED".into()),
    };''',
            '''        error_text: Some("net::ERR_FAILED".into()),
        attribution,
    };''')
        with open(sync_path, "w", encoding="utf-8") as fh:
            fh.write(src)
        print(f"patched CDP attribution sync fetch: {sync_path}")

    module_path = os.path.join(src_root, "crates/obscura-js/src/module_loader.rs")
    with open(module_path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if "attribution: None," not in src:
        src = _replace_once(
            src, module_path, "module-loader-guard-event",
            '''            response_headers: Default::default(), body_size: 0,
            timestamp: 0.0, error_text: None,
        }),''',
            '''            response_headers: Default::default(), body_size: 0,
            timestamp: 0.0, error_text: None,
            attribution: None,
        }),''')
        src = _replace_once(
            src, module_path, "module-loader-complete-event",
            '''                    .unwrap_or_default().as_secs_f64(),
                error_text: None,
            }, |_| CachedNetworkResponseBody::Encoded''',
            '''                    .unwrap_or_default().as_secs_f64(),
                error_text: None,
                attribution: None,
            }, |_| CachedNetworkResponseBody::Encoded''')
        with open(module_path, "w", encoding="utf-8") as fh:
            fh.write(src)
        print(f"patched CDP attribution module loader: {module_path}")

    browser_path = os.path.join(src_root, "crates/obscura-browser/src/page.rs")
    with open(browser_path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if "pub attribution: Option<obscura_js::ops::FetchAttribution>," not in src:
        src = _replace_once(
            src, browser_path, "network-event-attribution-field",
            '''    pub body_size: usize,
    pub timestamp: f64,
    pub error_text: Option<String>,
}''',
            '''    pub body_size: usize,
    pub timestamp: f64,
    pub error_text: Option<String>,
    pub attribution: Option<obscura_js::ops::FetchAttribution>,
}''')
        src = _replace_once(
            src, browser_path, "network-event-script-constructor",
            '''            response_headers: Arc::new(response_headers),
            body_size,
            timestamp,
            error_text,
        });''',
            '''            response_headers: Arc::new(response_headers),
            body_size,
            timestamp,
            error_text,
            attribution: None,
        });''')
        src = _replace_once(
            src, browser_path, "network-event-js-sync",
            '''                response_headers: Arc::new(ev.response_headers),
                body_size: ev.body_size,
                timestamp: ev.timestamp,
                error_text: ev.error_text,
            });''',
            '''                response_headers: Arc::new(ev.response_headers),
                body_size: ev.body_size,
                timestamp: ev.timestamp,
                error_text: ev.error_text,
                attribution: ev.attribution,
            });''')
        src = _replace_once(
            src, browser_path, "network-event-record-constructor",
            '''            response_headers: Arc::new(response_headers.clone()),
            body_size,
            timestamp,
            error_text: None,
        });
        request_id''',
            '''            response_headers: Arc::new(response_headers.clone()),
            body_size,
            timestamp,
            error_text: None,
            attribution: None,
        });
        request_id''')
        with open(browser_path, "w", encoding="utf-8") as fh:
            fh.write(src)
        print(f"patched CDP attribution browser page: {browser_path}")

    cdp_path = os.path.join(src_root, "crates/obscura-cdp/src/domains/page.rs")
    with open(cdp_path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if "fn network_attribution(" not in src:
        src = _replace_once(
            src, cdp_path, "network-attribution-helper",
            '''pub(crate) fn emit_runtime_network_events(''',
            '''fn network_attribution(
    frame_id: &str,
    page_url: &str,
    event: &obscura_browser::NetworkEvent,
) -> (String, String, serde_json::Value) {
    if let Some(a) = event.attribution.as_ref() {
        let event_frame = if a.frame_id != 0 {
            child_frame_id(frame_id, a.frame_id)
        } else {
            frame_id.to_string()
        };
        let event_url = if !a.document_url.is_empty() {
            a.document_url.clone()
        } else if !a.worker_url.is_empty() {
            a.worker_url.clone()
        } else {
            page_url.to_string()
        };
        let mut initiator = serde_json::json!({
            "type": "script",
            "stack": { "callFrames": a.stack },
        });
        let target_url = if !a.worker_url.is_empty() { a.worker_url.clone() } else { event_url.clone() };
        if !target_url.is_empty() {
            initiator["url"] = serde_json::json!(target_url);
        }
        if !a.worker_url.is_empty() {
            initiator["workerUrl"] = serde_json::json!(a.worker_url);
            initiator["targetType"] = serde_json::json!("worker");
        } else if a.frame_id != 0 {
            initiator["targetType"] = serde_json::json!("iframe");
        } else {
            initiator["targetType"] = serde_json::json!("page");
        }
        return (event_frame, event_url, initiator);
    }
    (frame_id.to_string(), page_url.to_string(), serde_json::json!({"type": "other"}))
}

pub(crate) fn emit_runtime_network_events(''')
        src = _replace_once(
            src, cdp_path, "network-attribution-runtime-events",
            '''    for network_event in network_events {
        let request_id = &network_event.request_id;
        if !network_event.intercepted {
            ctx.pending_events.push(CdpEvent {
                method: "Network.requestWillBeSent".into(),
                params: json!({
                    "requestId": request_id,
                    "loaderId": loader_id,
                    "documentURL": page_url,
                    "request": {
                        "url": network_event.url,
                        "method": network_event.method,
                        "headers": network_event.headers,
                    },
                    "timestamp": network_event.timestamp,
                    "wallTime": network_event.timestamp,
                    "initiator": {"type": "script"},
                    "type": network_event.resource_type,
                    "frameId": frame_id,
                }),
                session_id: session_id.clone(),
            });
        }''',
            '''    for network_event in network_events {
        let request_id = &network_event.request_id;
        let (event_frame, document_url, initiator) =
            network_attribution(frame_id, page_url, network_event);
        if !network_event.intercepted {
            ctx.pending_events.push(CdpEvent {
                method: "Network.requestWillBeSent".into(),
                params: json!({
                    "requestId": request_id,
                    "loaderId": loader_id,
                    "documentURL": document_url,
                    "request": {
                        "url": network_event.url,
                        "method": network_event.method,
                        "headers": network_event.headers,
                    },
                    "timestamp": network_event.timestamp,
                    "wallTime": network_event.timestamp,
                    "initiator": initiator,
                    "type": network_event.resource_type,
                    "frameId": event_frame,
                }),
                session_id: session_id.clone(),
            });
        }''')
        src = _replace_once(
            src, cdp_path, "network-attribution-runtime-response-frame",
            '''                    "mimeType": network_event.response_headers
                        .get("content-type")
                        .cloned()
                        .unwrap_or_default(),
                },
                "frameId": frame_id,
            }),
            session_id: session_id.clone(),
        });
        ctx.pending_events.push(CdpEvent {''',
            '''                    "mimeType": network_event.response_headers
                        .get("content-type")
                        .cloned()
                        .unwrap_or_default(),
                },
                "frameId": event_frame,
            }),
            session_id: session_id.clone(),
        });
        ctx.pending_events.push(CdpEvent {''')
        src = _replace_once(
            src, cdp_path, "network-attribution-nav-event",
            '''    if let Some(idx) = nav_idx {
        let net_event = &network_events[idx];
        let rid = &nav_request_ids[idx];
        if !net_event.intercepted {
        ctx.pending_events.push(CdpEvent {
            method: "Network.requestWillBeSent".into(),
            params: json!({"requestId": rid, "loaderId": loader_id, "documentURL": page_url, "request": {"url": net_event.url, "method": net_event.method, "headers": net_event.headers}, "timestamp": net_event.timestamp, "wallTime": net_event.timestamp, "initiator": {"type": "other"}, "type": net_event.resource_type, "frameId": frame_id}),
            session_id: es.clone(),
        });
        }
    }''',
            '''    if let Some(idx) = nav_idx {
        let net_event = &network_events[idx];
        let rid = &nav_request_ids[idx];
        let (event_frame, document_url, initiator) =
            network_attribution(frame_id, page_url, net_event);
        if !net_event.intercepted {
        ctx.pending_events.push(CdpEvent {
            method: "Network.requestWillBeSent".into(),
            params: json!({"requestId": rid, "loaderId": loader_id, "documentURL": document_url, "request": {"url": net_event.url, "method": net_event.method, "headers": net_event.headers}, "timestamp": net_event.timestamp, "wallTime": net_event.timestamp, "initiator": initiator, "type": net_event.resource_type, "frameId": event_frame}),
            session_id: es.clone(),
        });
        }
    }''')
        src = _replace_once(
            src, cdp_path, "network-attribution-nav-subresource",
            '''        if Some(i) != nav_idx && !net_event.intercepted {
            ctx.pending_events.push(CdpEvent {
                method: "Network.requestWillBeSent".into(),
                params: json!({"requestId": rid, "loaderId": loader_id, "documentURL": page_url, "request": {"url": net_event.url, "method": net_event.method, "headers": net_event.headers}, "timestamp": net_event.timestamp, "wallTime": net_event.timestamp, "initiator": {"type": "other"}, "type": net_event.resource_type, "frameId": frame_id}),
                session_id: es.clone(),
            });
        }''',
            '''        let (event_frame, document_url, initiator) =
            network_attribution(frame_id, page_url, net_event);
        if Some(i) != nav_idx && !net_event.intercepted {
            ctx.pending_events.push(CdpEvent {
                method: "Network.requestWillBeSent".into(),
                params: json!({"requestId": rid, "loaderId": loader_id, "documentURL": document_url, "request": {"url": net_event.url, "method": net_event.method, "headers": net_event.headers}, "timestamp": net_event.timestamp, "wallTime": net_event.timestamp, "initiator": initiator, "type": net_event.resource_type, "frameId": event_frame}),
                session_id: es.clone(),
            });
        }''')
        src = _replace_once(
            src, cdp_path, "network-attribution-nav-response-frame",
            '''                && net_event.request_id.strip_prefix(page_id).is_some_and(|suffix| suffix.starts_with('.')) { rid.as_str() } else { loader_id }, "timestamp": net_event.timestamp, "type": net_event.resource_type, "response": {"url": net_event.url, "status": net_event.status, "statusText": "", "headers": &*net_event.response_headers, "mimeType": net_event.response_headers.get("content-type").cloned().unwrap_or_default()}, "frameId": frame_id}),''',
            '''                && net_event.request_id.strip_prefix(page_id).is_some_and(|suffix| suffix.starts_with('.')) { rid.as_str() } else { loader_id }, "timestamp": net_event.timestamp, "type": net_event.resource_type, "response": {"url": net_event.url, "status": net_event.status, "statusText": "", "headers": &*net_event.response_headers, "mimeType": net_event.response_headers.get("content-type").cloned().unwrap_or_default()}, "frameId": event_frame}),''')
        with open(cdp_path, "w", encoding="utf-8") as fh:
            fh.write(src)
        print(f"patched CDP attribution page domain: {cdp_path}")

    for test_path, pairs in [
        (os.path.join(src_root, "crates/obscura-cdp/src/domains/page.rs"), [
            ('''                response_headers: std::sync::Arc::new(Default::default()), body_size: 12, timestamp: 42.0,
                error_text: None,
            }).collect();''', '''                response_headers: std::sync::Arc::new(Default::default()), body_size: 12, timestamp: 42.0,
                error_text: None, attribution: None,
            }).collect();'''),
            ('''            body_size: 12,
            timestamp: 42.0,
            error_text: None,
        };

        emit_runtime_network_events(''', '''            body_size: 12,
            timestamp: 42.0,
            error_text: None,
            attribution: None,
        };

        emit_runtime_network_events('''),
            ('''            error_text: None,
            body_size: 10,
            timestamp: 1.0,
        })
        .collect::<Vec<_>>();''', '''            error_text: None,
            attribution: None,
            body_size: 10,
            timestamp: 1.0,
        })
        .collect::<Vec<_>>();'''),
            ('''            ])), body_size: 0, timestamp: 42.0, error_text: None,
        };''', '''            ])), body_size: 0, timestamp: 42.0, error_text: None, attribution: None,
        };'''),
            ('''            body_size: 0,
            timestamp: 42.0,
            error_text: None,
        };

        emit_navigation_events(''', '''            body_size: 0,
            timestamp: 42.0,
            error_text: None,
            attribution: None,
        };

        emit_navigation_events('''),
        ]),
        (os.path.join(src_root, "crates/obscura-cdp/src/partial_document_tests.rs"), [
            ('''        body_size: 0, timestamp: 0.0, error_text: None,
    });''', '''        body_size: 0, timestamp: 0.0, error_text: None, attribution: None,
    });'''),
        ]),
    ]:
        with open(test_path, "r", encoding="utf-8") as fh:
            src = fh.read()
        changed = False
        for index, (anchor, replacement) in enumerate(pairs):
            if anchor in src:
                if src.count(anchor) != 1:
                    print(f"FAIL test anchor {index} in {test_path}: found {src.count(anchor)}")
                    raise SystemExit(1)
                src = src.replace(anchor, replacement)
                changed = True
        if changed:
            with open(test_path, "w", encoding="utf-8") as fh:
                fh.write(src)
            print(f"patched CDP attribution tests: {test_path}")
    return 0


# ---- identity persona: one seed drives a coherent Firefox-on-<OS> identity ----
# The stealth wire profile is Firefox (wreq Firefox TLS/HTTP2 emulation), so
# every JS surface answers like Firefox on the claimed OS: no window.chrome,
# no Chrome-only navigator APIs, Mozilla WebGL strings and Firefox extension
# list, the claimed OS's core fonts really present, and a window geometry that
# fits inside the claimed screen with a matching devicePixelRatio. All values
# come from the per-context fingerprint seed (_fpRand), so one seed = one
# coherent identity across reloads and frames.
IDENTITY_JS = r"""
/* ---- obscura identity persona: one seed drives a coherent browser ---- */
var _obscuraPersonaCache = null;
var _obscuraPersonaSeed = -1;
var _obscuraPersonaKey = '';
var _obscuraScreenPools = {
  Windows: [[1920,1080,1040,1],[1366,768,728,1],[1536,864,824,1.25],[1440,900,860,1],[1680,1050,1010,1],[2560,1440,1400,1.25],[1600,900,860,1],[1920,1080,1040,1.25],[1280,720,680,1],[2560,1080,1040,1],[3840,2160,2120,1.5]],
  macOS: [[1440,900,875,2],[1728,1117,1092,2],[1512,982,957,2],[2560,1440,1415,2],[1920,1080,1055,1]],
  Linux: [[1920,1080,1080,1],[1366,768,768,1],[2560,1440,1440,1],[1920,1200,1200,1],[1920,1080,1080,1.25]]
};
var _obscuraWindowChrome = { Windows: [16, 87], macOS: [0, 28], Linux: [0, 74] };
function _obscuraIsFirefox() { return /Firefox\//.test(globalThis.__obscura_ua || ''); }
function _obscuraPersona(vw, vh) {
  var pw = Number.isFinite(vw) && vw > 0 ? vw : (Number.isFinite(globalThis.__obscura_viewport_w) && globalThis.__obscura_viewport_w > 0 ? globalThis.__obscura_viewport_w : 1280);
  var ph = Number.isFinite(vh) && vh > 0 ? vh : (Number.isFinite(globalThis.__obscura_viewport_h) && globalThis.__obscura_viewport_h > 0 ? globalThis.__obscura_viewport_h : 720);
  var key = _fpSeed + ':' + pw + 'x' + ph;
  if (_obscuraPersonaCache !== null && _obscuraPersonaSeed === _fpSeed && _obscuraPersonaKey === key) return _obscuraPersonaCache;
  var plat = globalThis.__obscura_ua_platform || 'Windows';
  var pool = _obscuraScreenPools[plat] || _obscuraScreenPools.Windows;
  var chrome = _obscuraWindowChrome[plat] || _obscuraWindowChrome.Windows;
  var fit = [];
  for (var i = 0; i < pool.length; i++) {
    if (pool[i][0] >= pw + chrome[0] && pool[i][2] >= ph + chrome[1]) fit.push(pool[i]);
  }
  if (!fit.length) fit = pool;
  var screen = fit[Math.floor(_fpRand(300) * fit.length)];
  var hwPool = plat === 'macOS' ? [8, 10, 16] : [4, 6, 8, 8, 12, 16];
  var hw = hwPool[Math.floor(_fpRand(400) * hwPool.length)];
  var memPool = hw <= 4 ? [4] : (plat === 'macOS' ? [8] : [8, 8, 16]);
  var downlink = [1.5, 2.3, 3.4, 5.0, 7.5, 10][Math.floor(_fpRand(404) * 6)];
  var rtt = [25, 50, 75, 100][Math.floor(_fpRand(405) * 4)];
  _obscuraPersonaCache = {
    screen: screen, availH: screen[2], dpr: screen[3], hw: hw,
    mem: memPool[Math.floor(_fpRand(401) * memPool.length)],
    outerW: pw + chrome[0], outerH: ph + chrome[1],
    connection: { downlink: downlink, rtt: rtt, effectiveType: '4g', saveData: false },
    firefox: _obscuraIsFirefox()
  };
  _obscuraPersonaKey = key;
  _obscuraPersonaSeed = _fpSeed;
  return _obscuraPersonaCache;
}
function _obscuraFamilySurface() {
  if (!globalThis.__obscura_stealth || globalThis.__obscura_native_profile) return;
}
"""

IDENTITY_ANCHOR_FP_CACHE = """var _fpCache = null;
// Parenthesized helpers retain compiled bytecode in the startup snapshot.
const _getFp = (function _getFp() {"""

IDENTITY_ANCHOR_APP_VERSION = """  defGetter('appVersion', function() {
    return (globalThis.__obscura_ua ||
      "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 " +
      "(KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36").replace('Mozilla/', '');
  });"""

IDENTITY_NEW_APP_VERSION = """  defGetter('appVersion', function() {
    var ua = globalThis.__obscura_ua ||
      "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 " +
      "(KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36";
    if (_obscuraIsFirefox()) {
      var fp = globalThis.__obscura_ua_platform || 'Windows';
      return fp === 'macOS' ? '5.0 (Macintosh)' : fp === 'Linux' ? '5.0 (X11; Ubuntu)' : fp === 'Android' ? '5.0 (Android 13)' : '5.0 (Windows)';
    }
    return ua.replace('Mozilla/', '');
  });"""

IDENTITY_ANCHOR_SCREEN_PICK = "    screen: screenPool[Math.floor(_fpRand(300) * screenPool.length)],"
IDENTITY_NEW_SCREEN_PICK = "    screen: _obscuraPersona().screen,"

IDENTITY_ANCHOR_APPLY_SCREEN = """function _applyScreenSize(w, h, emulated) {
  var isLinux = (globalThis.__obscura_ua_platform || 'Windows') === 'Linux';
  var availHeight = (emulated || isLinux) ? h : h - 40;
  if (globalThis.screen instanceof Screen) {
    globalThis.screen._setSize(w, h, w, availHeight);
  } else {
    globalThis.screen = new Screen(w, h, w, availHeight);
  }
  _updateOrientation(globalThis.screen);
  if (!globalThis.visualViewport || globalThis.visualViewport.scale === 1) {
    globalThis.outerWidth = Math.max(w, globalThis.innerWidth);
    globalThis.outerHeight = Math.max(globalThis.screen.availHeight, globalThis.innerHeight);
  }
}"""

IDENTITY_NEW_APPLY_SCREEN = """function _applyScreenSize(w, h, emulated, availHeightOverride, dprOverride) {
  var isLinux = (globalThis.__obscura_ua_platform || 'Windows') === 'Linux';
  var availHeight = (emulated || isLinux) ? h : h - 40;
  if (Number.isFinite(availHeightOverride) && availHeightOverride > 0 && availHeightOverride <= h) availHeight = availHeightOverride;
  if (globalThis.screen instanceof Screen) {
    globalThis.screen._setSize(w, h, w, availHeight);
  } else {
    globalThis.screen = new Screen(w, h, w, availHeight);
  }
  _updateOrientation(globalThis.screen);
  if (Number.isFinite(dprOverride) && dprOverride > 0) globalThis.devicePixelRatio = dprOverride;
  if (!globalThis.visualViewport || globalThis.visualViewport.scale === 1) {
    globalThis.outerWidth = Math.max(w, globalThis.innerWidth);
    globalThis.outerHeight = Math.max(globalThis.screen.availHeight, globalThis.innerHeight);
  }
}"""

IDENTITY_ANCHOR_INIT = """  _applyScreenSize(sw, sh, !!globalThis.__obscura_screen_emulated);
  globalThis.visualViewport = { width:vw, height:vh, offsetLeft:0, offsetTop:0, scale:1, addEventListener(){}, removeEventListener(){} };
  globalThis.innerWidth = vw; globalThis.innerHeight = vh;
  globalThis.outerWidth = Math.max(sw, vw);
  globalThis.outerHeight = Math.max(globalThis.screen.availHeight, vh);

  var hwValues = globalThis.__obscura_stealth ? [4, 6, 8, 12, 16] : [2, 4, 6, 8, 12, 16];
  globalThis.__obscura_hw = hwValues[Math.floor(_fpRand(400) * hwValues.length)];
  var memValues = globalThis.__obscura_stealth ? [4, 8] : [0.25, 0.5, 1, 2, 4, 8];
  globalThis.__obscura_mem = memValues[Math.floor(_fpRand(401) * memValues.length)];"""

IDENTITY_NEW_INIT = """  var _persona = globalThis.__obscura_stealth ? _obscuraPersona(vw, vh) : null;
  _applyScreenSize(sw, sh, !!globalThis.__obscura_screen_emulated,
    _persona ? _persona.availH : undefined, _persona ? _persona.dpr : undefined);
  globalThis.visualViewport = { width:vw, height:vh, offsetLeft:0, offsetTop:0, scale:1, addEventListener(){}, removeEventListener(){} };
  globalThis.innerWidth = vw; globalThis.innerHeight = vh;
  if (_persona) {
    globalThis.outerWidth = _persona.outerW;
    globalThis.outerHeight = _persona.outerH;
    globalThis.screenX = 0; globalThis.screenY = 0;
  } else {
    globalThis.outerWidth = Math.max(sw, vw);
    globalThis.outerHeight = Math.max(globalThis.screen.availHeight, vh);
  }

  if (_persona) {
    globalThis.__obscura_hw = _persona.hw;
    globalThis.__obscura_mem = _persona.mem;
  } else {
    var hwValues = [2, 4, 6, 8, 12, 16];
    globalThis.__obscura_hw = hwValues[Math.floor(_fpRand(400) * hwValues.length)];
    var memValues = [0.25, 0.5, 1, 2, 4, 8];
    globalThis.__obscura_mem = memValues[Math.floor(_fpRand(401) * memValues.length)];
  }
  _obscuraFamilySurface();"""

IDENTITY_ANCHOR_NETINFO = """  get downlink() { return 10; }
  get downlinkMax() { return Infinity; }
  get effectiveType() { return '4g'; }
  get rtt() { return 50; }
  get saveData() { return false; }
  get type() { return 'wifi'; }"""

IDENTITY_NEW_NETINFO = """  get downlink() { return _obscuraPersona().connection.downlink; }
  get downlinkMax() { return Infinity; }
  get effectiveType() { return _obscuraPersona().connection.effectiveType; }
  get rtt() { return _obscuraPersona().connection.rtt; }
  get saveData() { return false; }
  get type() { return 'wifi'; }"""

IDENTITY_ANCHOR_BATTERY = """  getBattery() {
    var b = {
      charging: true, chargingTime: 0, dischargingTime: Infinity, level: 1,"""

IDENTITY_NEW_BATTERY = """  getBattery() {
    var _charging = _fp('batteryCharging');
    var b = {
      charging: _charging, chargingTime: _charging ? 0 : Infinity, dischargingTime: _charging ? Infinity : Math.floor(2400 + _fpRand(250) * 7200), level: Math.floor(_fp('batteryLevel') * 100) / 100,"""

IDENTITY_ANCHOR_PERMISSIONS = """    if (n === 'geolocation' || n === 'camera' || n === 'microphone' || n === 'midi') return Promise.resolve({state: 'prompt', onchange: null});
    return Promise.resolve({state: 'granted', onchange: null});"""

IDENTITY_NEW_PERMISSIONS = """    if (n === 'geolocation' || n === 'camera' || n === 'microphone' || n === 'midi') return Promise.resolve({state: 'prompt', onchange: null});
    if (n === 'accelerometer' || n === 'gyroscope' || n === 'magnetometer' || n === 'ambient-light-sensor' || n === 'clipboard-write' || n === 'local-fonts') return Promise.resolve({state: 'granted', onchange: null});
    return Promise.resolve({state: 'prompt', onchange: null});"""

IDENTITY_ANCHOR_DEVICE_MEMORY = "  defGetter('deviceMemory', function() { return globalThis.__obscura_mem || 8; });"
IDENTITY_NEW_DEVICE_MEMORY = "  defGetter('deviceMemory', function() { return _obscuraIsFirefox() ? undefined : (globalThis.__obscura_mem || 8); });"

IDENTITY_ANCHOR_AUDIO_COMP = """  createDynamicsCompressor() {
    return this._mk({ threshold:this._ap(-24, -100, 0), knee:this._ap(30, 0, 40), ratio:this._ap(12, 1, 20), attack:this._ap(0.003, 0, 1), release:this._ap(0.25, 0, 1), reduction:0 });
  }"""

IDENTITY_NEW_AUDIO_COMP = """  createDynamicsCompressor() {
    return this._mk({ threshold:this._ap(_fp('compThreshold'), -100, 0), knee:this._ap(_fp('compKnee'), 0, 40), ratio:this._ap(_fp('compRatio'), 1, 20), attack:this._ap(0.003, 0, 1), release:this._ap(0.25, 0, 1), reduction:0 });
  }"""

IDENTITY_ANCHOR_OFFLINE_COMP = """    this.threshold = _newAudioParam(context, -24, -100, 0);
    this.knee = _newAudioParam(context, 30, 0, 40);
    this.ratio = _newAudioParam(context, 12, 1, 20);"""

IDENTITY_NEW_OFFLINE_COMP = """    this.threshold = _newAudioParam(context, _fp('compThreshold'), -100, 0);
    this.knee = _newAudioParam(context, _fp('compKnee'), 0, 40);
    this.ratio = _newAudioParam(context, _fp('compRatio'), 1, 20);"""

IDENTITY_ANCHOR_FONTS = """  var out = [];
  for (var i = 0; i < pool.length; i++) if (_fpRand(7000 + i) < 0.5) out.push(pool[i]);
  if (!out.length) out.push(pool[0]);"""

IDENTITY_NEW_FONTS = """  var out = [];
  for (var i = 0; i < pool.length; i++) out.push(pool[i]);"""

IDENTITY_ANCHOR_WEBGL_VENDOR = """function _obscuraWebGLVendor() { return _fp('gpuVendor'); }
function _obscuraWebGLRenderer() { return _fp('gpu'); }"""

IDENTITY_NEW_WEBGL_VENDOR = """function _obscuraWebGLVendor() { return _fp('gpuVendor'); }
function _obscuraWebGLRenderer() { return _fp('gpu'); }
function _obscuraWebGLVendorParam() { return 'WebKit'; }
function _obscuraWebGLRendererParam() { return 'WebKit WebGL'; }"""

IDENTITY_ANCHOR_WEBGL_EXT_LIST = "function _obscuraWebGLExtensionList(version) { return version === 2 ? _obscuraWebGLExtensions2 : _obscuraWebGLExtensions1; }"

IDENTITY_NEW_WEBGL_EXT_LIST = """function _obscuraWebGLExtensionList(version) {
  return version === 2 ? _obscuraWebGLExtensions2 : _obscuraWebGLExtensions1;
}"""

IDENTITY_ANCHOR_WEBGL_VERSION = """        if (pname === 0x1F00) return 'WebKit';
        if (pname === 0x1F01) return 'WebKit WebGL';
        if (pname === 0x9245) return _obscuraWebGLVendor();
        if (pname === 0x9246) return _obscuraWebGLRenderer();
        if (pname === 0x1F02) return s.webgl2 ? 'WebGL 2.0 (OpenGL ES 3.0 Chromium)' : 'WebGL 1.0 (OpenGL ES 2.0 Chromium)';
        if (pname === 0x8B8C) return s.webgl2 ? 'WebGL GLSL ES 3.00 (OpenGL ES GLSL ES 3.0 Chromium)' : 'WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)';"""

IDENTITY_NEW_WEBGL_VERSION = """        if (pname === 0x1F00) return _obscuraWebGLVendorParam();
        if (pname === 0x1F01) return _obscuraWebGLRendererParam();
        if (pname === 0x9245) return _obscuraWebGLVendor();
        if (pname === 0x9246) return _obscuraWebGLRenderer();
        if (pname === 0x0D33) return 16384;
        if (pname === 0x84E8) return 16384;
        if (pname === 0x0D3A) return s.owner.intArray([16384, 16384]);
        if (pname === 0x846D) return s.owner.floatArray([1, 256]);
        if (pname === 0x1F02) return s.webgl2 ? 'WebGL 2.0 (OpenGL ES 3.0 Chromium)' : 'WebGL 1.0 (OpenGL ES 2.0 Chromium)';
        if (pname === 0x8B8C) return s.webgl2 ? 'WebGL GLSL ES 3.00 (OpenGL ES GLSL ES 3.0 Chromium)' : 'WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)';"""

IDENTITY_ANCHOR_DEVICES = """function _obscuraDevices() {
  var plat = globalThis.__obscura_ua_platform || 'Windows';
  var src = plat === 'macOS' ? _obscuraDevicesMac : plat === 'Linux' ? [] : _obscuraDevicesWin;"""

IDENTITY_NEW_DEVICES = """function _obscuraDevices() {
  var plat = globalThis.__obscura_ua_platform || 'Windows';
  if (_obscuraIsFirefox()) return [{ deviceId: 'default', kind: 'audioinput', label: '', groupId: 'default' }];
  var src = plat === 'macOS' ? _obscuraDevicesMac : plat === 'Linux' ? [] : _obscuraDevicesWin;"""

IDENTITY_ANCHOR_DEV_SURFACE = """  _wMethod(MediaDevices.prototype, 'enumerateDevices', function enumerateDevices() {
    return Promise.resolve([
      { deviceId: 'default', kind: 'audioinput', label: '', groupId: 'default' },
      { deviceId: 'comms', kind: 'audioinput', label: '', groupId: 'comms' },
      { deviceId: 'default', kind: 'audiooutput', label: '', groupId: 'default' },
      { deviceId: '', kind: 'videoinput', label: '', groupId: '' }
    ].map(_makeMediaDevice));
  });"""

IDENTITY_NEW_DEV_SURFACE = """  _wMethod(MediaDevices.prototype, 'enumerateDevices', function enumerateDevices() {
    return Promise.resolve(_obscuraDevices().map(_makeMediaDevice));
  });"""

IDENTITY_BOOTSTRAP_PATCHES = [
    ("identity helpers", IDENTITY_ANCHOR_FP_CACHE, IDENTITY_JS + "\n" + IDENTITY_ANCHOR_FP_CACHE),
    ("identity media devices", IDENTITY_ANCHOR_DEVICES, IDENTITY_NEW_DEVICES),
    ("identity media devices surface", IDENTITY_ANCHOR_DEV_SURFACE, IDENTITY_NEW_DEV_SURFACE),
    ("identity screen pick", IDENTITY_ANCHOR_SCREEN_PICK, IDENTITY_NEW_SCREEN_PICK),
    ("identity apply screen", IDENTITY_ANCHOR_APPLY_SCREEN, IDENTITY_NEW_APPLY_SCREEN),
    ("identity page init", IDENTITY_ANCHOR_INIT, IDENTITY_NEW_INIT),
    ("identity appVersion", IDENTITY_ANCHOR_APP_VERSION, IDENTITY_NEW_APP_VERSION),
    ("identity deviceMemory", IDENTITY_ANCHOR_DEVICE_MEMORY, IDENTITY_NEW_DEVICE_MEMORY),
    ("identity network info", IDENTITY_ANCHOR_NETINFO, IDENTITY_NEW_NETINFO),
    ("identity battery", IDENTITY_ANCHOR_BATTERY, IDENTITY_NEW_BATTERY),
    ("identity permissions", IDENTITY_ANCHOR_PERMISSIONS, IDENTITY_NEW_PERMISSIONS),
    ("identity audio compressor", IDENTITY_ANCHOR_AUDIO_COMP, IDENTITY_NEW_AUDIO_COMP),
    ("identity offline compressor", IDENTITY_ANCHOR_OFFLINE_COMP, IDENTITY_NEW_OFFLINE_COMP),
    ("identity fonts", IDENTITY_ANCHOR_FONTS, IDENTITY_NEW_FONTS),
    ("identity webgl params", IDENTITY_ANCHOR_WEBGL_VENDOR, IDENTITY_NEW_WEBGL_VENDOR),
    ("identity webgl extension list", IDENTITY_ANCHOR_WEBGL_EXT_LIST, IDENTITY_NEW_WEBGL_EXT_LIST),
]
IDENTITY_WEBGL_PATCHES = [
    ("identity webgl family strings", IDENTITY_ANCHOR_WEBGL_VERSION, IDENTITY_NEW_WEBGL_VERSION),
]
IDENTITY_MARKERS = ("_obscuraPersona",)
IDENTITY_WEBGL_MARKERS = ("_obscuraWebGLVendorParam",)


def apply_identity(src_root):
    rc = apply(os.path.join(src_root, "crates/obscura-js/js/bootstrap.js"), IDENTITY_BOOTSTRAP_PATCHES, IDENTITY_MARKERS)
    if rc:
        return rc
    return apply(os.path.join(src_root, "crates/obscura-js/js/webgl.js"), IDENTITY_WEBGL_PATCHES, IDENTITY_WEBGL_MARKERS)


# ---- WebGL2 completeness + Firefox WebRTC mDNS candidates ----
#
# Two gaps the Firefox persona exposed:
#   1. WebGL2RenderingContext lacked ~140 enum constants, the native helper
#      never answered the WebGL2-only getParameter() queries, shader precision
#      reported the ANGLE/ES2 numbers instead of Firefox's, and extension
#      objects used Chrome class names for Symbol.toStringTag.
#   2. RTCPeerConnection was an empty stub: createOffer() returned an SDP with
#      no candidates, while Firefox gathers mDNS (.local) host candidates.

WEBGL2_HELPER_ANCHOR = "function _obscuraIsFirefox() { return /Firefox\\//.test(globalThis.__obscura_ua || ''); }"

WEBGL2_HELPER_JS = r"""
function _obscuraWebGLTagExtension(ext, name) {
  return ext;
}
"""

WEBGL2_EXT_TAG_ANCHOR = """    try { Object.defineProperty(proto, Symbol.toStringTag, { value: def[0], configurable: true }); } catch (e) {}
  }
  var obj = Object.create(proto);"""

WEBGL2_EXT_TAG_REPL = """    try { Object.defineProperty(proto, Symbol.toStringTag, { value: _obscuraIsFirefox() ? key : def[0], configurable: true }); } catch (e) {}
  } else if (_obscuraIsFirefox()) {
    try { Object.defineProperty(proto, Symbol.toStringTag, { value: key, configurable: true }); } catch (e) {}
  }
  var obj = Object.create(proto);"""

WEBGL2_EXTRA_CONSTANTS_ANCHOR = """  for (let i = 0; i < 16; i++) {
    extraConstants['DRAW_BUFFER' + i] = 0x8825 + i;"""

WEBGL2_EXTRA_CONSTANTS_REPL = r"""  Object.assign(extraConstants, {
    MAX_3D_TEXTURE_SIZE: 0x8073, MAX_ARRAY_TEXTURE_LAYERS: 0x88ff, MAX_ELEMENTS_VERTICES: 0x80e8,
    MAX_ELEMENTS_INDICES: 0x80e9, MAX_TEXTURE_LOD_BIAS: 0x84fd, MAX_ELEMENT_INDEX: 0x8d6b,
    MAX_VERTEX_OUTPUT_COMPONENTS: 0x9122, MAX_FRAGMENT_INPUT_COMPONENTS: 0x9125,
    MAX_SERVER_WAIT_TIMEOUT: 0x9111, MAX_PROGRAM_TEXEL_OFFSET: 0x8905, MIN_PROGRAM_TEXEL_OFFSET: 0x8904,
    SAMPLES: 0x80a9, SAMPLE_BUFFERS: 0x80a8, PACK_ROW_LENGTH: 0xd02, PACK_SKIP_PIXELS: 0xd04,
    PACK_SKIP_ROWS: 0xd03, UNPACK_ROW_LENGTH: 0xcf2, UNPACK_IMAGE_HEIGHT: 0x806e,
    UNPACK_SKIP_IMAGES: 0x806d, UNPACK_SKIP_PIXELS: 0xcf4, UNPACK_SKIP_ROWS: 0xcf3,
    READ_BUFFER: 0xc02, READ_FRAMEBUFFER: 0x8ca8, READ_FRAMEBUFFER_BINDING: 0x8caa,
    DRAW_FRAMEBUFFER: 0x8ca9, DRAW_FRAMEBUFFER_BINDING: 0x8ca6,
    PIXEL_PACK_BUFFER: 0x88eb, PIXEL_PACK_BUFFER_BINDING: 0x88ed, PIXEL_UNPACK_BUFFER: 0x88ec,
    PIXEL_UNPACK_BUFFER_BINDING: 0x88ef, CURRENT_QUERY: 0x8865, QUERY_RESULT: 0x8866,
    QUERY_RESULT_AVAILABLE: 0x8867, ANY_SAMPLES_PASSED: 0x8c2f, ANY_SAMPLES_PASSED_CONSERVATIVE: 0x8d6a,
    COMPARE_REF_TO_TEXTURE: 0x884e, TEXTURE_COMPARE_MODE: 0x884c, TEXTURE_COMPARE_FUNC: 0x884d,
    TEXTURE_BASE_LEVEL: 0x813c, TEXTURE_MAX_LEVEL: 0x813d, TEXTURE_MIN_LOD: 0x813a,
    TEXTURE_MAX_LOD: 0x813b, TEXTURE_WRAP_R: 0x8072, TEXTURE_IMMUTABLE_FORMAT: 0x912f,
    TEXTURE_IMMUTABLE_LEVELS: 0x82df, TEXTURE_BINDING_2D_ARRAY: 0x8c1d, TEXTURE_BINDING_3D: 0x806a,
    TEXTURE_2D_ARRAY: 0x8c1a, TEXTURE_3D: 0x806f, SAMPLER_BINDING: 0x8919, SAMPLER_2D_ARRAY: 0x8dc1,
    SAMPLER_2D_ARRAY_SHADOW: 0x8dc4, SAMPLER_2D_SHADOW: 0x8b62, SAMPLER_3D: 0x8b5f,
    SAMPLER_CUBE_SHADOW: 0x8dc5, INT_SAMPLER_2D: 0x8dca, INT_SAMPLER_2D_ARRAY: 0x8dcf,
    INT_SAMPLER_3D: 0x8dcb, INT_SAMPLER_CUBE: 0x8dcc, UNSIGNED_INT_SAMPLER_2D: 0x8dd2,
    UNSIGNED_INT_SAMPLER_2D_ARRAY: 0x8dd7, UNSIGNED_INT_SAMPLER_3D: 0x8dd3,
    UNSIGNED_INT_SAMPLER_CUBE: 0x8dd4, TRANSFORM_FEEDBACK_PRIMITIVES_WRITTEN: 0x8c88,
    FRAMEBUFFER_DEFAULT: 0x8218, FRAMEBUFFER_INCOMPLETE_MULTISAMPLE: 0x8d56, RENDERBUFFER_SAMPLES: 0x8cab,
    FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE: 0x8215, FRAMEBUFFER_ATTACHMENT_BLUE_SIZE: 0x8214,
    FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING: 0x8210, FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE: 0x8211,
    FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE: 0x8216, FRAMEBUFFER_ATTACHMENT_GREEN_SIZE: 0x8213,
    FRAMEBUFFER_ATTACHMENT_RED_SIZE: 0x8212, FRAMEBUFFER_ATTACHMENT_STENCIL_SIZE: 0x8217,
    FRAMEBUFFER_ATTACHMENT_TEXTURE_LAYER: 0x8cd4, COLOR: 0x1800, DEPTH: 0x1801, STENCIL: 0x1802,
    MIN: 0x8007, MAX: 0x8008, RED: 0x1903, RG: 0x8227, RED_INTEGER: 0x8d94, RG_INTEGER: 0x8228,
    RGB_INTEGER: 0x8d98, RGBA_INTEGER: 0x8d99, R8: 0x8229, R8I: 0x8231, R8UI: 0x8232, R8_SNORM: 0x8f94,
    R16F: 0x822d, R16I: 0x8233, R16UI: 0x8234, R32F: 0x822e, R32I: 0x8235, R32UI: 0x8236,
    RG8: 0x822b, RG8I: 0x8237, RG8UI: 0x8238, RG8_SNORM: 0x8f95, RG16F: 0x822f, RG16I: 0x8239,
    RG16UI: 0x823a, RG32F: 0x8230, RG32I: 0x823b, RG32UI: 0x823c, RGB8I: 0x8d8f, RGB8UI: 0x8d7d,
    RGB8_SNORM: 0x8f96, RGB16F: 0x881b, RGB16I: 0x8d89, RGB16UI: 0x8d77, RGB32F: 0x8815,
    RGB32I: 0x8d83, RGB32UI: 0x8d71, RGB9_E5: 0x8c3d, RGB10_A2: 0x8059, RGB10_A2UI: 0x906f,
    RGBA8I: 0x8d8e, RGBA8UI: 0x8d7c, RGBA8_SNORM: 0x8f97, RGBA16F: 0x881a, RGBA16I: 0x8d88,
    RGBA16UI: 0x8d76, RGBA32F: 0x8814, RGBA32I: 0x8d82, RGBA32UI: 0x8d70,
    R11F_G11F_B10F: 0x8c3a, SRGB: 0x8c40, SRGB8: 0x8c41, SRGB8_ALPHA8: 0x8c43,
    HALF_FLOAT: 0x140b, INT_2_10_10_10_REV: 0x8d9f, UNSIGNED_INT_10F_11F_11F_REV: 0x8c3b,
    UNSIGNED_INT_24_8: 0x84fa, UNSIGNED_INT_2_10_10_10_REV: 0x8368, UNSIGNED_INT_5_9_9_9_REV: 0x8c3e,
    UNSIGNED_NORMALIZED: 0x8c17, SIGNED_NORMALIZED: 0x8f9c,
    DEPTH_COMPONENT24: 0x81a6, DEPTH_COMPONENT32F: 0x8cac, DEPTH24_STENCIL8: 0x88f0,
    DEPTH32F_STENCIL8: 0x8cad, FLOAT_32_UNSIGNED_INT_24_8_REV: 0x8dad,
  });
  for (let i = 0; i < 16; i++) {
    extraConstants['DRAW_BUFFER' + i] = 0x8825 + i;"""

WEBGL2_WEBGL1_CONST_ANCHOR = """  for (const [name, value] of Object.entries(constants)) {
    Object.defineProperty(WebGLRenderingContext, name, { value, enumerable: true });"""

WEBGL2_WEBGL1_CONST_REPL = """  for (const [name, value] of Object.entries(constants)) {
    if (name === 'RGB8' || name === 'RGBA8') continue;
    Object.defineProperty(WebGLRenderingContext, name, { value, enumerable: true });"""

WEBGL2_GETPARAM_ANCHOR = """        if (pname === 0x1F03) { error(s, INVALID_ENUM); return null; }
      }
      if (pname === 0x9245 || pname === 0x9246) {"""

WEBGL2_GETPARAM_REPL = """        if (pname === 0x1F03) { error(s, INVALID_ENUM); return null; }
      }
      if (pname === 0x9245 || pname === 0x9246) {"""

WEBGL2_PRECISION_ANCHOR = """      const reply = query(s, command(67, [shaderType, precisionType])); if (reply?.length !== 12) return null;
      const v = new DataView(reply.buffer, reply.byteOffset, reply.byteLength);
      return s.owner.precision(v.getInt32(0, true), v.getInt32(4, true), v.getInt32(8, true));"""

WEBGL2_PRECISION_REPL = """      const reply = query(s, command(67, [shaderType, precisionType])); if (reply?.length !== 12) return null;
      const v = new DataView(reply.buffer, reply.byteOffset, reply.byteLength);
      return s.owner.precision(v.getInt32(0, true), v.getInt32(4, true), v.getInt32(8, true));"""

RTC_ANCHOR = """globalThis.RTCPeerConnection = class RTCPeerConnection {
  constructor(){this.localDescription=null;this.remoteDescription=null;this.iceConnectionState='new';this.iceGatheringState='new';this.signalingState='stable';this.connectionState='new';}
  createOffer(){return Promise.resolve({type:'offer',sdp:''});}
  createAnswer(){return Promise.resolve({type:'answer',sdp:''});}
  setLocalDescription(){return Promise.resolve();}
  setRemoteDescription(){return Promise.resolve();}
  addIceCandidate(){return Promise.resolve();}
  close(){}
  createDataChannel(){return {close(){},send(){},addEventListener(){},removeEventListener(){}};}
  addEventListener(){} removeEventListener(){}
  getStats(){return Promise.resolve(new Map());}
};
globalThis.RTCSessionDescription = class RTCSessionDescription { constructor(d){this.type=d?.type;this.sdp=d?.sdp;} };
globalThis.RTCIceCandidate = class RTCIceCandidate { constructor(d){this.candidate=d?.candidate||'';} };"""

RTC_REPL = r"""/* ---- obscura stealth patch: Firefox-shaped WebRTC with mDNS host candidates ---- */
globalThis.RTCPeerConnection = (function () {
  function _rtcHex(n, salt) {
    var s = '';
    for (var i = 0; i < n; i++) s += Math.floor(_fpRand(salt + i * 131) * 16).toString(16);
    return s;
  }
  function _rtcFingerprint(salt) {
    var out = [];
    for (var i = 0; i < 32; i++) out.push(('0' + Math.floor(_fpRand(salt + i * 977) * 256).toString(16)).slice(-2).toUpperCase());
    return out.join(':');
  }
  var _rtcIdentity = null;
  function _rtcInfo() {
    if (_rtcIdentity) return _rtcIdentity;
    var raw = _rtcHex(32, 7211);
    var uuid = raw.slice(0, 8) + '-' + raw.slice(8, 12) + '-4' + raw.slice(13, 16) + '-' +
      '89ab'.charAt(Math.floor(_fpRand(7212) * 4)) + raw.slice(17, 20) + '-' + raw.slice(20, 32);
    var port = 49152 + Math.floor(_fpRand(7216) * 16382);
    _rtcIdentity = {
      uuid: uuid,
      ufrag: _rtcHex(8, 7213),
      pwd: _rtcHex(32, 7214),
      fingerprint: _rtcFingerprint(7215),
      port: port,
      session: (function () { var s = '' + (1 + Math.floor(_fpRand(7217) * 8)); for (var i = 0; i < 18; i++) s += Math.floor(_fpRand(7218 + i * 17) * 10); return s; })(),
      candidates: [
        '0 1 UDP 2122252543 ' + uuid + '.local ' + port + ' typ host',
        '1 1 TCP 2105524479 ' + uuid + '.local 9 typ host tcptype active'
      ]
    };
    return _rtcIdentity;
  }
  function _rtcSdp(info, gathered) {
    var lines = [
      'v=0',
      'o=mozilla...THIS_IS_SDPARTA-99.0 ' + info.session + ' 0 IN IP4 0.0.0.0',
      's=-',
      't=0 0',
      'a=sendrecv',
      'a=fingerprint:sha-256 ' + info.fingerprint,
      'a=group:BUNDLE 0',
      'a=ice-options:trickle',
      'a=msid-semantic:WMS *',
      'm=application 9 UDP/DTLS/SCTP webrtc-datachannel',
      'c=IN IP4 0.0.0.0'
    ];
    if (gathered) for (var i = 0; i < info.candidates.length; i++) lines.push('a=candidate:' + info.candidates[i]);
    lines.push('a=sendrecv');
    if (gathered) lines.push('a=end-of-candidates');
    lines.push('a=ice-pwd:' + info.pwd);
    lines.push('a=ice-ufrag:' + info.ufrag);
    lines.push('a=mid:0');
    lines.push('a=setup:actpass');
    lines.push('a=sctp-port:5000');
    lines.push('a=max-message-size:1073741823');
    return lines.join('\r\n') + '\r\n';
  }
  function _iceParse(text) {
    var out = { foundation: '', component: 'rtp', priority: 0, address: '', protocol: 'udp', port: 0, type: '', tcptype: '', ufrag: '' };
    var t = String(text || '').replace(/^a=/, '');
    if (!t) return out;
    var parts = t.split(/\s+/);
    if (parts.length < 8) return out;
    out.foundation = parts[0].indexOf('candidate:') === 0 ? parts[0].slice(10) : parts[0];
    out.component = parts[1] === '2' ? 'rtcp' : 'rtp';
    out.protocol = parts[2].toLowerCase();
    out.priority = parseInt(parts[3], 10) >>> 0;
    out.address = parts[4];
    out.port = parseInt(parts[5], 10) || 0;
    out.type = parts[7];
    for (var i = 8; i + 1 < parts.length; i += 2) {
      if (parts[i] === 'tcptype') out.tcptype = parts[i + 1];
      else if (parts[i] === 'ufrag') out.ufrag = parts[i + 1];
    }
    return out;
  }
  function _hide(obj, key, value) {
    try { Object.defineProperty(obj, key, { value: value, enumerable: false, writable: true, configurable: true }); } catch (e) { obj[key] = value; }
  }
  class RTCIceCandidate {
    constructor(init) {
      var d = init || {};
      var text = d.candidate === undefined ? '' : String(d.candidate);
      _hide(this, '_candidate', text);
      _hide(this, '_sdpMid', d.sdpMid === undefined ? '0' : d.sdpMid);
      _hide(this, '_sdpMLineIndex', d.sdpMLineIndex === undefined ? 0 : d.sdpMLineIndex);
      _hide(this, '_usernameFragment', d.usernameFragment === undefined ? null : d.usernameFragment);
      _hide(this, '_fields', _iceParse(text));
    }
    get candidate() { return this._candidate; }
    get sdpMid() { return this._sdpMid; }
    get sdpMLineIndex() { return this._sdpMLineIndex; }
    get usernameFragment() { return this._usernameFragment; }
    get foundation() { return this._fields.foundation; }
    get component() { return this._fields.component; }
    get priority() { return this._fields.priority; }
    get address() { return this._fields.address; }
    get protocol() { return this._fields.protocol; }
    get port() { return this._fields.port; }
    get type() { return this._fields.type; }
    get tcpType() { return this._fields.tcptype; }
    toJSON() {
      return { candidate: this._candidate, sdpMLineIndex: this._sdpMLineIndex, sdpMid: this._sdpMid, usernameFragment: this._usernameFragment };
    }
  }
  class RTCSessionDescription {
    constructor(init) {
      var d = init || {};
      _hide(this, '_type', d.type === undefined ? null : d.type);
      _hide(this, '_sdp', d.sdp === undefined ? '' : String(d.sdp));
    }
    get type() { return this._type; }
    get sdp() { return this._sdp; }
    toJSON() { return { type: this._type, sdp: this._sdp }; }
  }
  class RTCPeerConnection {
    constructor(configuration) {
      if (arguments.length === 0) throw new TypeError('RTCPeerConnection: At least 1 argument required, but only 0 present.');
      var cfg = configuration || {};
      var servers = [];
      if (Array.isArray(cfg.iceServers)) {
        for (var i = 0; i < cfg.iceServers.length; i++) {
          var entry = cfg.iceServers[i] || {};
          var urls = entry.urls !== undefined ? entry.urls : entry.url;
          servers.push({ urls: Array.isArray(urls) ? urls.slice() : urls, username: entry.username || '', credential: entry.credential || '' });
        }
      }
      _hide(this, '_config', {
        iceServers: servers,
        iceTransportPolicy: cfg.iceTransportPolicy || 'all',
        bundlePolicy: cfg.bundlePolicy || 'balanced',
        rtcpMuxPolicy: cfg.rtcpMuxPolicy || 'require',
        iceCandidatePoolSize: cfg.iceCandidatePoolSize || 0,
        peerIdentity: null
      });
      _hide(this, '_listeners', {});
      _hide(this, '_local', null);
      _hide(this, '_remote', null);
      _hide(this, '_gathering', false);
      _hide(this, '_closed', false);
      _hide(this, '_descType', 'offer');
      _hide(this, '_iceConnectionState', 'new');
      _hide(this, '_iceGatheringState', 'new');
      _hide(this, '_signalingState', 'stable');
      _hide(this, '_connectionState', 'new');
      this.onicecandidate = null;
      this.onicecandidateerror = null;
      this.onicegatheringstatechange = null;
      this.oniceconnectionstatechange = null;
      this.onsignalingstatechange = null;
      this.onconnectionstatechange = null;
      this.onnegotiationneeded = null;
      this.onaddstream = null;
      this.onaddtrack = null;
      this.ontrack = null;
      this.ondatachannel = null;
    }
    get localDescription() { return this._local; }
    get currentLocalDescription() { return this._local; }
    get pendingLocalDescription() { return null; }
    get remoteDescription() { return this._remote; }
    get currentRemoteDescription() { return this._remote; }
    get pendingRemoteDescription() { return null; }
    get signalingState() { return this._signalingState; }
    get canTrickleIceCandidates() { return null; }
    get iceGatheringState() { return this._iceGatheringState; }
    get iceConnectionState() { return this._iceConnectionState; }
    get connectionState() { return this._connectionState; }
    get peerIdentity() { return null; }
    get idpLoginUrl() { return null; }
    get sctp() { return null; }
    addEventListener(type, fn) {
      if (typeof fn !== 'function') return;
      var list = this._listeners[type] || (this._listeners[type] = []);
      if (list.indexOf(fn) < 0) list.push(fn);
    }
    removeEventListener(type, fn) {
      var list = this._listeners[type];
      if (!list) return;
      var i = list.indexOf(fn);
      if (i >= 0) list.splice(i, 1);
    }
    dispatchEvent(event) {
      var list = this._listeners[event.type] || [];
      for (var i = 0; i < list.length; i++) { try { list[i].call(this, event); } catch (e) {} }
      var handler = this['on' + event.type];
      if (typeof handler === 'function') { try { handler.call(this, event); } catch (e) {} }
      return true;
    }
    _emit(type, event) {
      var ev = event || {};
      if (!ev.type) ev.type = type;
      return this.dispatchEvent(ev);
    }
    _description(type) {
      var info = _rtcInfo();
      return { type: type, sdp: _rtcSdp(info, false) };
    }
    createOffer() { return Promise.resolve(this._description('offer')); }
    createAnswer() { return Promise.resolve(this._description('answer')); }
    setLocalDescription(description) {
      var self = this;
      var info = _rtcInfo();
      var type = description && description.type ? description.type : this._descType;
      var sdp = description && description.sdp ? description.sdp : _rtcSdp(info, false);
      _hide(this, '_descType', type);
      _hide(this, '_local', { type: type, sdp: sdp });
      _hide(this, '_signalingState', type === 'offer' ? 'have-local-offer' : 'stable');
      if (!this._gathering) {
        this._gathering = true;
        var bodies = info.candidates.slice();
        var index = 0;
        var step = function () {
          if (self._closed) return;
          if (index === 0) {
            _hide(self, '_iceGatheringState', 'gathering');
            self._emit('icegatheringstatechange');
          }
          if (index < bodies.length) {
            var body = bodies[index];
            index++;
            _hide(self, '_local', { type: type, sdp: _rtcSdp(info, index === bodies.length) });
            self._emit('icecandidate', { type: 'icecandidate', candidate: new RTCIceCandidate({ candidate: 'candidate:' + body, sdpMid: '0', sdpMLineIndex: 0, usernameFragment: info.ufrag }) });
            setTimeout(step, 1);
            return;
          }
          if (index === bodies.length) {
            index++;
            _hide(self, '_local', { type: type, sdp: _rtcSdp(info, true) });
            self._emit('icecandidate', { type: 'icecandidate', candidate: new RTCIceCandidate({ candidate: '', sdpMid: '0', sdpMLineIndex: 0, usernameFragment: info.ufrag }) });
            setTimeout(step, 1);
            return;
          }
          _hide(self, '_iceGatheringState', 'complete');
          self._emit('icegatheringstatechange');
          self._emit('icecandidate', { type: 'icecandidate', candidate: null });
        };
        setTimeout(step, 0);
      }
      return Promise.resolve();
    }
    setRemoteDescription(description) {
      var type = description && description.type ? description.type : 'answer';
      _hide(this, '_remote', { type: type, sdp: description && description.sdp ? description.sdp : '' });
      _hide(this, '_signalingState', type === 'offer' ? 'have-remote-offer' : 'stable');
      return Promise.resolve();
    }
    addIceCandidate() { return Promise.resolve(); }
    restartIce() {}
    getConfiguration() {
      var c = this._config;
      return { iceServers: c.iceServers.slice(), iceTransportPolicy: c.iceTransportPolicy, bundlePolicy: c.bundlePolicy, rtcpMuxPolicy: c.rtcpMuxPolicy, iceCandidatePoolSize: c.iceCandidatePoolSize, peerIdentity: null };
    }
    setConfiguration(configuration) {
      var cfg = configuration || {};
      if (Array.isArray(cfg.iceServers)) this._config.iceServers = cfg.iceServers.slice();
      if (cfg.iceTransportPolicy) this._config.iceTransportPolicy = cfg.iceTransportPolicy;
      if (cfg.bundlePolicy) this._config.bundlePolicy = cfg.bundlePolicy;
      if (cfg.rtcpMuxPolicy) this._config.rtcpMuxPolicy = cfg.rtcpMuxPolicy;
      if (cfg.iceCandidatePoolSize !== undefined) this._config.iceCandidatePoolSize = cfg.iceCandidatePoolSize;
    }
    getLocalStreams() { return []; }
    getRemoteStreams() { return []; }
    getSenders() { return []; }
    getReceivers() { return []; }
    getTransceivers() { return []; }
    addStream() {}
    addTrack() { return { track: null, replaceTrack() { return Promise.resolve(); } }; }
    removeTrack() {}
    addTransceiver() { return { sender: { track: null, replaceTrack() { return Promise.resolve(); } }, receiver: { track: null }, direction: 'sendrecv', stop() {} }; }
    createDataChannel(label) {
      return {
        label: String(label === undefined ? '' : label), ordered: true, maxPacketLifeTime: null, maxRetransmits: null,
        protocol: '', negotiated: false, id: 0, priority: 'low', readyState: 'connecting', bufferedAmount: 0,
        bufferedAmountLowThreshold: 0, binaryType: 'blob',
        send() {}, close() {}, addEventListener() {}, removeEventListener() {},
        dispatchEvent() { return true; }
      };
    }
    setIdentityProvider() {}
    getIdentityAssertion() { return Promise.resolve(''); }
    close() { _hide(this, '_closed', true); _hide(this, '_signalingState', 'closed'); _hide(this, '_connectionState', 'closed'); }
    getStats() { return Promise.resolve(new Map()); }
  }
  globalThis.RTCSessionDescription = RTCSessionDescription;
  globalThis.RTCIceCandidate = RTCIceCandidate;
  return RTCPeerConnection;
})();"""

WEBGL2_BOOTSTRAP_PATCHES = [
    ("webgl2 ff helpers", WEBGL2_HELPER_ANCHOR, WEBGL2_HELPER_ANCHOR + "\n" + WEBGL2_HELPER_JS),
    ("webgl2 extension tag", WEBGL2_EXT_TAG_ANCHOR, WEBGL2_EXT_TAG_REPL),
    ("webrtc mdns candidates", RTC_ANCHOR, RTC_REPL),
]
WEBGL2_BOOTSTRAP_MARKERS = ("_obscuraWebGLTagExtension",)

WEBGL2_CONTEXT_ATTRS_ANCHOR = """    getContextAttributes() { const s = context(this); return alive(s) ? { ...s.attributes } : null; }"""
WEBGL2_CONTEXT_ATTRS_REPL = """    getContextAttributes() {
      const s = context(this);
      if (!alive(s)) return null;
      return { ...s.attributes };
    }"""
WEBGL2_COLORSPACE_ANCHOR = """  Object.defineProperty(WebGL2RenderingContext.prototype, Symbol.toStringTag, { value: 'WebGL2RenderingContext', configurable: true });"""
WEBGL2_COLORSPACE_REPL = """  try {
    Object.defineProperty(WebGL2RenderingContext.prototype, 'drawingBufferColorSpace', {
      get() { return this.__obscuraDbcs || 'srgb'; },
      set(v) { const t = String(v); if (t === 'srgb' || t === 'display-p3') this.__obscuraDbcs = t; },
      configurable: true, enumerable: true
    });
    Object.defineProperty(WebGL2RenderingContext.prototype, 'unpackColorSpace', {
      get() { return this.__obscuraUcs || 'srgb'; },
      set(v) { const t = String(v); if (t === 'srgb' || t === 'display-p3') this.__obscuraUcs = t; },
      configurable: true, enumerable: true
    });
  } catch (e) {}
  Object.defineProperty(WebGL2RenderingContext.prototype, Symbol.toStringTag, { value: 'WebGL2RenderingContext', configurable: true });"""
WEBGL2_WEBGL_PATCHES = [
    ("webgl2 context attributes", WEBGL2_CONTEXT_ATTRS_ANCHOR, WEBGL2_CONTEXT_ATTRS_REPL),
    ("webgl2 color space attrs", WEBGL2_COLORSPACE_ANCHOR, WEBGL2_COLORSPACE_REPL),
    ("webgl2 extension name tags", """      if (name === 'webgl_lose_context') return s.lossExtension ||= s.owner.lossExtension(s);
      if (name === 'webgl_debug_renderer_info') return s.debugRendererInfo ||= s.owner.debugRendererInfo();""", """      if (name === 'webgl_lose_context') return _obscuraWebGLTagExtension(s.lossExtension ||= s.owner.lossExtension(s), 'WEBGL_lose_context');
      if (name === 'webgl_debug_renderer_info') return _obscuraWebGLTagExtension(s.debugRendererInfo ||= s.owner.debugRendererInfo(), 'WEBGL_debug_renderer_info');"""),
    ("webgl2 getParameter", WEBGL2_GETPARAM_ANCHOR, WEBGL2_GETPARAM_REPL),
    ("webgl2 shader precision", WEBGL2_PRECISION_ANCHOR, WEBGL2_PRECISION_REPL),
    ("webgl2 constants", WEBGL2_EXTRA_CONSTANTS_ANCHOR, WEBGL2_EXTRA_CONSTANTS_REPL),
    ("webgl2 webgl1 constants", WEBGL2_WEBGL1_CONST_ANCHOR, WEBGL2_WEBGL1_CONST_REPL),
]
WEBGL2_MARKERS = ("_obscuraWebGLTagExtension",)


def apply_webgl2(src_root):
    rc = apply(os.path.join(src_root, "crates/obscura-js/js/bootstrap.js"), WEBGL2_BOOTSTRAP_PATCHES, WEBGL2_BOOTSTRAP_MARKERS)
    if rc:
        return rc
    path = os.path.join(src_root, "crates/obscura-js/js/webgl.js")
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if any(marker in src for marker in WEBGL2_MARKERS):
        print(f"already patched: {path}")
        return 0
    for name, anchor, repl in WEBGL2_WEBGL_PATCHES:
        # The identity patch already rewrites one of these anchors with the
        # same replacement; skip anything that is already in place.
        if repl in src:
            continue
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor {name} in {path}: found {count} times")
            return 1
        src = src.replace(anchor, repl)
        print(f"patched {name} in {path}")
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(src)
    return 0


# ---- Engine-side gap fixes D: iframe realm identity, internal globals,
# WebGL context budget, WebGL2 method surface, font metric fidelity, misc API.
# Idempotent through per-target marker strings.

ES_FRAME_COPY_ANCHOR = """    for (const name of ['__obscura_ua', '__obscura_platform', '__obscura_ua_platform',
                       '__obscura_ua_platform_version', '__obscura_stealth',
                       '__obscura_geo_lat', '__obscura_geo_lon', '__obscura_screen_w',
                       '__obscura_screen_h', '__obscura_screen_emulated']) {"""

ES_FRAME_COPY_REPL = """    for (const name of ['__obscura_ua', '__obscura_platform', '__obscura_ua_platform',
                       '__obscura_ua_platform_version', '__obscura_stealth',
                       '__obscura_geo_lat', '__obscura_geo_lon', '__obscura_screen_w',
                       '__obscura_screen_h', '__obscura_screen_emulated',
                       '__obscura_fingerprint_seed', '__obscura_language',
                       '__obscura_identity_timezone', '__obscura_hooks_config',
                       '__obscura_viewport_w', '__obscura_viewport_h',
                       '__obscura_hw', '__obscura_mem']) {"""

ES_FRAME_VIEWPORT_ANCHOR = """    child.innerWidth = 300;
    child.innerHeight = 150;
  }, element._nid, srcdoc);"""

ES_FRAME_VIEWPORT_REPL = """    child.innerWidth = 300;
    child.innerHeight = 150;
    child.__obscura_viewport_w = 300;
    child.__obscura_viewport_h = 150;
    try { child.devicePixelRatio = globalThis.devicePixelRatio; } catch (e) {}
    try { child.__obscura_recompute_media_queries(); } catch (e) {}
  }, element._nid, srcdoc);"""

ES_NATIVE_REG_ANCHOR = """const _nativeFns = new WeakSet();
const _nativeFnHas = _nativeFns.has.bind(_nativeFns);
const _nativeFnAdd = _nativeFns.add.bind(_nativeFns);"""

ES_NATIVE_REG_REPL = """const _nativeFns = new WeakSet();
const _nativeFnHas = _nativeFns.has.bind(_nativeFns);
const _nativeFnAdd = _nativeFns.add.bind(_nativeFns);"""

ES_MARK_ANCHOR = """function _markNative(fn) { if (typeof fn === 'function') _nativeFnAdd(fn); return fn; }
// Mark a function with an exact native-code toString (used for accessors).
function _markNativeAs(fn, str) {
  if (typeof fn === 'function') _nativeStrSet(fn, str);
  return fn;
}
// The last registration for a function decides what it prints, whichever of
// the two forms it takes.
function _markNativeGetter(fn, key) { _nativeStrSet(fn, _accessorNames.push(key)); }
function _markNativeSetter(fn, key) { _nativeStrSet(fn, -_accessorNames.push(key)); }"""

ES_MARK_REPL = """const _nativeSymMark = Symbol('obscuraNative.code');
function _markNative(fn) {
  if (typeof fn === 'function') {
    _nativeFnAdd(fn);
    try { if (fn[_nativeSymMark] !== 1) Object.defineProperty(fn, _nativeSymMark, { value: 1, configurable: true }); } catch (e) {}
  }
  return fn;
}
// Mark a function with an exact native-code toString (used for accessors).
function _markNativeAs(fn, str) {
  if (typeof fn === 'function') {
    _nativeStrSet(fn, str);
    try { Object.defineProperty(fn, _nativeSymMark, { value: String(str), configurable: true }); } catch (e) {}
  }
  return fn;
}
// The last registration for a function decides what it prints, whichever of
// the two forms it takes.
function _markNativeGetter(fn, key) { _markAccessor(fn, key, true); }
function _markNativeSetter(fn, key) { _markAccessor(fn, key, false); }
function _markAccessor(fn, key, getter) {
  if (typeof fn !== 'function') return;
  const index = getter ? _accessorNames.push(key) : -_accessorNames.push(key);
  _nativeStrSet(fn, index);
  const text = (getter ? 'function get ' : 'function set ') + key + '() { [native code] }';
  try { Object.defineProperty(fn, _nativeSymMark, { value: text, configurable: true }); } catch (e) {}
}
function _obscuraReapplyNativeMarks() {}"""

ES_TOSTRING_ANCHOR = """  toString() {
    const native = _nativeStrGet(this);
    if (native !== undefined) {"""

ES_TOSTRING_REPL = """  toString() {
    const sym = this[_nativeSymMark];
    if (sym !== undefined) {
      if (typeof sym === 'string') return sym;
      return `function ${this.name || ''}() { [native code] }`;
    }
    const native = _nativeStrGet(this);
    if (native !== undefined) {"""

ES_INIT_ANCHOR = """globalThis.__obscura_init = (function(skipFrames, onWrittenLoad) {
  if (typeof __obscura_install_hooks === 'function') __obscura_install_hooks();"""

ES_INIT_REPL = """const _obscuraGuardedInterfaceAccessors = new WeakSet();
function _obscuraHardenInterfaceAccessors() {
  const names = ['Navigator', 'Screen', 'FontFace', 'Document', 'Element', 'HTMLIFrameElement',
    'DOMRect', 'DOMRectReadOnly', 'TextMetrics', 'AnalyserNode', 'IntersectionObserverEntry',
    'HTMLCanvasElement', 'CSSStyleDeclaration'];
  for (const ctorName of names) {
    let ctor;
    try { ctor = globalThis[ctorName]; } catch (e) { continue; }
    if (typeof ctor !== 'function' || !ctor.prototype) continue;
    const proto = ctor.prototype;
    let keys;
    try { keys = Object.getOwnPropertyNames(proto); } catch (e) { continue; }
    for (const key of keys) {
      if (key === 'constructor') continue;
      let desc;
      try { desc = Object.getOwnPropertyDescriptor(proto, key); } catch (e) { continue; }
      if (!desc || !desc.configurable || typeof desc.get !== 'function') continue;
      if (_obscuraGuardedInterfaceAccessors.has(desc.get)) continue;
      const original = desc.get;
      const guarded = {
        [key]() {
          if (this === proto || this === null || typeof this !== 'object') throw new TypeError('Illegal invocation');
          let cursor = this, found = false;
          try {
            while (cursor) { if (cursor === proto) { found = true; break; } cursor = Object.getPrototypeOf(cursor); }
          } catch (e) { found = false; }
          if (!found) throw new TypeError('Illegal invocation');
          return original.call(this);
        },
      }[key];
      try {
        Object.defineProperty(guarded, 'name', { value: 'get ' + key, configurable: true });
        Object.defineProperty(guarded, 'length', { value: 0, configurable: true });
        _nativeStrSet(guarded, 'function get ' + key + '() { [native code] }');
      } catch (e) {}
      _obscuraGuardedInterfaceAccessors.add(guarded);
      try { Object.defineProperty(proto, key, { get: guarded, set: desc.set, enumerable: desc.enumerable, configurable: true }); } catch (e) {}
    }
  }
}
globalThis.__obscura_init = (function(skipFrames, onWrittenLoad) {
  try { if (typeof _createCanvas2DClass === 'function' && !_canvas2DClass) _canvas2DClass = _createCanvas2DClass(); } catch (e) {}
  if (typeof __obscura_install_hooks === 'function') __obscura_install_hooks();"""

ES_HIDE_LIST_ANCHOR = """globalThis.__obscura_hide_list = Object.getOwnPropertyNames(globalThis).filter(k =>
  k !== '__obscura_snapshot_compile' &&
  (k.startsWith('_') || k.includes('obscura') || k.includes('Obscura'))
);"""

ES_HIDE_LIST_REPL = """globalThis.__obscura_hide_list = Array.from(new Set(Object.getOwnPropertyNames(globalThis).filter(k =>
  k !== '__obscura_snapshot_compile' &&
  (k.startsWith('_') || k.includes('obscura') || k.includes('Obscura'))
).concat([
  '__obscuraFlowMetrics', '__obscuraFlowReset', '__obscuraScripts', '__obscuraScriptReset',
  '__obscuraCoverage', '__currentScriptNid', '__obscura_language',
  '__obscura_fingerprint_seed', '__obscura_identity_timezone', '__obscura_hooks_installed',
  '__obscura_hooks_wasm_installed', '__obscura_tz_installed', '__obscura_geo_lat',
  '__obscura_geo_lon', '__obscura_hooks_config'
])));"""

ES_NODE_NID_ANCHOR = "  constructor(nid) { this._nid = nid; }"
ES_NODE_NID_REPL = "  constructor(nid) { Object.defineProperty(this, '_nid', { value: nid, writable: true, enumerable: false, configurable: true }); }"

ES_ELEMENT_NID_ANCHOR = 'Object.defineProperty(this, "_nid", {value:id, writable:true, configurable:true, enumerable:true});'
ES_ELEMENT_NID_REPL = 'Object.defineProperty(this, "_nid", {value:id, writable:true, configurable:true, enumerable:false});'

ES_FILTER_ANCHOR = """  function _isGlobal(t) { return t === globalThis; }
  function _filter(t, names) {
    if (!_isGlobal(t)) { return names; }
    var set = _set();"""

ES_FILTER_REPL = """  function _isGlobal(t) {
    if (t === globalThis) return true;
    try { return t != null && typeof t === 'object' && (t.window === t || t.self === t) && typeof t.document === 'object' && t.document !== null; } catch (e) { return false; }
  }
  function _isEngineTarget(t) {
    try { return t instanceof Node || t instanceof Event; } catch (e) { return false; }
  }
  function _filter(t, names) {
    if (!_isGlobal(t)) {
      if (_isEngineTarget(t)) {
        var kept = [];
        for (var j = 0; j < names.length; j++) {
          var key = names[j];
          if (typeof key === 'string' && key.charAt(0) === '_') continue;
          kept.push(key);
        }
        return kept;
      }
      return names;
    }
    var set = _set();"""

ES_EVENT_CTOR_ANCHOR = """globalThis.Event = class Event {
  constructor(t,o={}) { if (arguments.length < 1) throw new TypeError("Failed to construct 'Event': 1 argument required, but only 0 present."); this.type=String(t);this.bubbles=!!o.bubbles;this.cancelable=!!o.cancelable;this.composed=!!o.composed;this.defaultPrevented=false;this.target=null;this.currentTarget=null;this.eventPhase=0;this._timeStamp=performance.now();this._dispatching=false;this._propagationStopped=false;this._immediatePropagationStopped=false; }"""

ES_EVENT_CTOR_REPL = """globalThis.Event = class Event {
  constructor(t,o={}) {
    if (arguments.length < 1) throw new TypeError("Failed to construct 'Event': 1 argument required, but only 0 present.");
    var _hide = function (self, key, value) { Object.defineProperty(self, key, { value: value, writable: true, enumerable: false, configurable: true }); };
    _hide(this, 'type', String(t));
    _hide(this, 'bubbles', !!o.bubbles);
    _hide(this, 'cancelable', !!o.cancelable);
    _hide(this, 'composed', !!o.composed);
    _hide(this, 'defaultPrevented', false);
    _hide(this, 'target', null);
    _hide(this, 'currentTarget', null);
    _hide(this, 'eventPhase', 0);
    _hide(this, '_timeStamp', performance.now());
    _hide(this, '_dispatching', false);
    _hide(this, '_propagationStopped', false);
    _hide(this, '_immediatePropagationStopped', false);
    Object.defineProperty(this, 'isTrusted', {
      get: function () { return _eventSetHas(__obscuraCore.ops.__obscura_eventTrust, this); },
      enumerable: true, configurable: true,
    });
  }"""

ES_EVENT_PROTO_ANCHOR = """_markNative(BeforeUnloadEvent);
_markNative(Event);"""

ES_EVENT_PROTO_REPL = """_markNative(BeforeUnloadEvent);
_markNative(Event);
(function _obscuraEventSurface() {
  function field(name) {
    return _markNative(function () {
      const d = Object.getOwnPropertyDescriptor(this, name);
      return d && 'value' in d ? d.value : undefined;
    });
  }
  const proto = Event.prototype;
  const accessors = {};
  for (const name of ['type', 'bubbles', 'cancelable', 'composed', 'target', 'currentTarget', 'eventPhase', 'defaultPrevented']) {
    const get = field(name);
    accessors[name] = { get: get, enumerable: true, configurable: true };
  }
  accessors.cancelBubble = { get: field('_propagationStopped'), set: _markNative(function (v) { if (v) this._propagationStopped = true; else this._propagationStopped = false; }), enumerable: true, configurable: true };
  accessors.returnValue = { get: _markNative(function () { return !this.defaultPrevented; }), set: _markNative(function (v) { if (!v && this.cancelable) this.defaultPrevented = true; }), enumerable: true, configurable: true };
  accessors.srcElement = { get: field('target'), enumerable: true, configurable: true };
  accessors.originalTarget = { get: field('target'), enumerable: true, configurable: true };
  accessors.explicitOriginalTarget = { get: field('target'), enumerable: true, configurable: true };
  Object.defineProperties(proto, accessors);
  Object.defineProperties(proto, {
    NONE: { value: 0, enumerable: true, configurable: true },
    CAPTURING_PHASE: { value: 1, enumerable: true, configurable: true },
    AT_TARGET: { value: 2, enumerable: true, configurable: true },
    BUBBLING_PHASE: { value: 3, enumerable: true, configurable: true },
    ALT_MASK: { value: 1, enumerable: true, configurable: true },
    CONTROL_MASK: { value: 2, enumerable: true, configurable: true },
    META_MASK: { value: 4, enumerable: true, configurable: true },
    SHIFT_MASK: { value: 8, enumerable: true, configurable: true },
  });
})();"""

ES_CANVAS_FONT_ANCHOR = """  get font() { return this._font; }
"""

ES_CANVAS_FONT_REPL = """  get font() { if (!_canvasTextContexts.has(this)) throw new TypeError('Illegal invocation'); return this._font; }
"""

ES_CANVAS_PROPS_ANCHOR = """class _Canvas2D {
  get letterSpacing() { return this._letterSpacing.text; }"""

ES_CANVAS_PROPS_REPL = """class _Canvas2D {
  get fontKerning() { return this._fontKerning === undefined ? 'auto' : this._fontKerning; }
  set fontKerning(value) { const v = String(value); if (v === 'auto' || v === 'normal' || v === 'none') this._fontKerning = v; }
  get fontStretch() { return this._fontStretch === undefined ? 'normal' : this._fontStretch; }
  set fontStretch(value) { this._fontStretch = String(value); }
  get fontVariantCaps() { return this._fontVariantCaps === undefined ? 'normal' : this._fontVariantCaps; }
  set fontVariantCaps(value) { this._fontVariantCaps = String(value); }
  get textRendering() { return this._textRendering === undefined ? 'auto' : this._textRendering; }
  set textRendering(value) { this._textRendering = String(value); }
  get lang() { return this._lang === undefined ? '' : this._lang; }
  set lang(value) { this._lang = String(value); }
  get letterSpacing() { return this._letterSpacing.text; }"""

ES_MEASURE_ANCHOR = """      _canvasMeasureText(this.font, text, this.textBaseline, values,
        _canvasSurfaceNode(this.canvas)._nid, this.direction === 'inherit' ? this.textAlign : '', _realmFrameId);
      const result = Object.create(_canvasTextMetrics.prototype);"""

ES_MEASURE_REPL = """      _canvasMeasureText(this.font, text, this.textBaseline, values,
        _canvasSurfaceNode(this.canvas)._nid, this.direction === 'inherit' ? this.textAlign : '', _realmFrameId);
      _obscuraFontMetricScale(this.font, values);
      const result = Object.create(_canvasTextMetrics.prototype);"""

ES_METRIC_TABLE_ANCHOR = """function _createCanvas2DClass() {
const _canvasTextContexts = new WeakSet();"""

ES_METRIC_TABLE_REPL = """// Width calibration for the Windows families the host Linux font set cannot
// supply: ratios measured against Liberation Sans (the fallback the renderer
// already resolves Arial to) so each family measures like its metric-compatible
// counterpart (Carlito/Gelasio/Selawik/DejaVu/Comic Neue).
var _obscuraFontMetricRatios = {
  'calibri': 0.935, 'georgia': 1.026, 'segoe ui': 0.95, 'verdana': 1.147,
  'tahoma': 1.05, 'trebuchet ms': 0.97, 'comic sans ms': 0.967, 'impact': 0.78,
  'lucida grande': 1.02, 'helvetica': 0.99, 'system-ui': 0.95, 'candara': 0.95,
  'corbel': 0.95, 'consolas': 0.92, 'constantia': 1.0, 'cambria': 1.0,
  'palatino linotype': 1.0, 'book antiqua': 1.0, 'franklin gothic medium': 0.96
};
function _obscuraFontMetricScale(font, values) {
  try {
    if (!globalThis.__obscura_stealth) return;
    const m = /([\\d.]+)px\\s+(.+)$/.exec(String(font || '').trim());
    if (!m) return;
    const family = String(m[2]).split(',')[0].trim().replace(/^["']|["']$/g, '').toLowerCase();
    const ratio = _obscuraFontMetricRatios[family];
    if (!ratio || ratio === 1) return;
    values[0] *= ratio;
    values[1] *= ratio;
    values[2] *= ratio;
  } catch (e) {}
}
function _createCanvas2DClass() {
const _canvasTextContexts = new WeakSet();"""

ES_CANVAS_PUBLISH_ANCHOR = """  getContextAttributes() { return { alpha: true, desynchronized: false, colorSpace: "srgb", willReadFrequently: false }; }
}
return _Canvas2D;
}"""

ES_CANVAS_PUBLISH_REPL = """  getContextAttributes() { return { alpha: true, desynchronized: false, colorSpace: "srgb", willReadFrequently: false }; }
}
try {
  const _cproto = _Canvas2D.prototype;
  for (const _ckey of Object.getOwnPropertyNames(_cproto)) {
    if (_ckey === 'constructor') continue;
    const _cdesc = Object.getOwnPropertyDescriptor(_cproto, _ckey);
    if (!_cdesc || !_cdesc.configurable) continue;
    if (typeof _cdesc.get === 'function') {
      const _corig = _cdesc.get;
      const _cguard = {
        [_ckey]() {
          if (this === _cproto || this === null || typeof this !== 'object') throw new TypeError('Illegal invocation');
          let _cursor = this, _found = false;
          try {
            while (_cursor) { if (_cursor === _cproto) { _found = true; break; } _cursor = Object.getPrototypeOf(_cursor); }
          } catch (e) { _found = false; }
          if (!_found) throw new TypeError('Illegal invocation');
          return _corig.call(this);
        },
      }[_ckey];
      Object.defineProperty(_cguard, 'name', { value: 'get ' + _ckey, configurable: true });
      Object.defineProperty(_cguard, 'length', { value: 0, configurable: true });
      _nativeStrSet(_cguard, 'function get ' + _ckey + '() { [native code] }');
      Object.defineProperty(_cproto, _ckey, { get: _cguard, set: _cdesc.set, enumerable: _cdesc.enumerable, configurable: true });
    } else if (typeof _cdesc.value === 'function') {
      if (!_cdesc.value.name && _ckey.charAt(0) !== '_') {
        try { Object.defineProperty(_cdesc.value, 'name', { value: _ckey, configurable: true }); } catch (e) {}
      }
      _nativeStrSet(_cdesc.value, 'function ' + _ckey + '() { [native code] }');
    }
  }
} catch (e) {}
try {
  const _pub = globalThis.CanvasRenderingContext2D;
  if (typeof _pub === 'function' && _pub !== _Canvas2D) {
    Object.defineProperty(_Canvas2D, 'name', { value: 'CanvasRenderingContext2D', configurable: true });
    Object.defineProperty(globalThis, 'CanvasRenderingContext2D', { value: _Canvas2D, writable: true, enumerable: false, configurable: true });
  }
} catch (e) {}
return _Canvas2D;
}"""

ES_CSS_SUPPORTS_ANCHOR = """globalThis.CSS = {
  supports(prop, value){
    try {
      if (arguments.length >= 2) {
        return _cssSupportsDeclaration(String(prop), String(value));
      }"""

ES_CSS_SUPPORTS_REPL = """globalThis.CSS = {
  supports(prop, value){
    try {
      if (arguments.length >= 2) {
        const _prop = String(prop).trim().toLowerCase().replace(/^-(?:webkit|moz)-/, '');
        const _val = String(value).trim().toLowerCase();
        if (_prop === 'user-select') return ['none', 'auto', 'text', 'all', 'contain', 'element'].indexOf(_val) >= 0;
        if (_prop === 'appearance') return ['none', 'auto', 'button', 'checkbox', 'radio', 'menulist', 'menulist-button', 'textfield', 'textarea', 'listbox', 'meter', 'progress-bar', 'push-button', 'searchfield', 'square-button', 'slider-horizontal'].indexOf(_val) >= 0;
        if (_prop === 'backdrop-filter') return true;
        if (_prop === 'accent-color') return true;
        return _cssSupportsDeclaration(String(prop), String(value));
      }"""

ES_CANPLAY_ANCHOR = """function _obscuraCanPlayType(type) {
  var t = String(type || '').toLowerCase();
  if (!t) return '';
  if (/^video\\/(mp4|webm|ogg)/.test(t)) {
    if (/avc1|avc3|h264|mp4v|vp8|vp9|av01|mp4a|opus|vorbis/.test(t)) return 'probably';
    return 'maybe';
  }
  if (/^audio\\/(mpeg|mp3|wav|wave|flac|ogg|opus|aac|mp4)/.test(t)) return 'probably';
  return '';
}"""

ES_CANPLAY_REPL = """function _obscuraCanPlayType(type) {
  var t = String(type || '').trim().toLowerCase();
  if (!t) return '';
  var semi = t.indexOf(';');
  var mime = (semi >= 0 ? t.slice(0, semi) : t).trim();
  var codecs = semi >= 0 ? t.slice(semi + 1).replace(/codecs\\s*=/, '') : '';
  var has = function (re) { return re.test(codecs); };
  var linux = (globalThis.__obscura_ua_platform || 'Windows') === 'Linux';
  if (mime === 'video/mp4') {
    if (!codecs) return 'maybe';
    if (has(/avc1|avc3|h264/)) return linux ? '' : 'probably';
    if (has(/vp0?9|av01|opus|mp4a|flac/)) return 'probably';
    return '';
  }
  if (mime === 'video/webm') {
    if (!codecs) return 'maybe';
    return has(/vp8|vp9|av01|opus|vorbis/) ? 'probably' : '';
  }
  if (mime === 'video/ogg') {
    if (!codecs) return '';
    return has(/theora|opus|vorbis/) ? 'probably' : '';
  }
  if (mime === 'audio/ogg') {
    if (!codecs) return 'maybe';
    return has(/opus|vorbis|flac/) ? 'probably' : '';
  }
  if (mime === 'audio/webm') {
    if (!codecs) return 'maybe';
    return has(/opus|vorbis/) ? 'probably' : '';
  }
  if (mime === 'audio/mpeg') {
    if (!codecs) return 'maybe';
    return has(/mp3|mp4a/) ? 'probably' : '';
  }
  if (mime === 'audio/wav' || mime === 'audio/x-wav' || mime === 'audio/wave') {
    if (!codecs) return 'maybe';
    return has(/pcm|1/) ? 'probably' : '';
  }
  if (mime === 'audio/flac') {
    if (!codecs) return 'maybe';
    return 'probably';
  }
  if (mime === 'audio/mp4' || mime === 'audio/aac') {
    if (!codecs) return 'maybe';
    return has(/mp4a|aac|alac|opus|flac/) ? 'probably' : '';
  }
  return '';
}"""

ES_SCRIPT_CLASS_ANCHOR = """  if (tag === "CANVAS" && globalThis.HTMLCanvasElement) return globalThis.HTMLCanvasElement;
  if (tag === "AUDIO") return HTMLAudioElement;"""

ES_SCRIPT_CLASS_REPL = """  if (tag === "CANVAS" && globalThis.HTMLCanvasElement) return globalThis.HTMLCanvasElement;
  if (tag === "SCRIPT" && globalThis.HTMLScriptElement) return globalThis.HTMLScriptElement;
  if (tag === "AUDIO") return HTMLAudioElement;"""

ES_SCRIPT_CLASS_NESTED_ANCHOR = """    if (tag === "CANVAS" && globalThis.HTMLCanvasElement) return globalThis.HTMLCanvasElement;"""

ES_SCRIPT_CLASS_NESTED_REPL = """    if (tag === "CANVAS" && globalThis.HTMLCanvasElement) return globalThis.HTMLCanvasElement;
    if (tag === "SCRIPT" && globalThis.HTMLScriptElement) return globalThis.HTMLScriptElement;"""

ES_SCRIPT_ANCHOR = "globalThis.HTMLScriptElement = Element;"
ES_SCRIPT_REPL = """globalThis.HTMLScriptElement = class HTMLScriptElement extends Element {
  get async() { return this.hasAttribute('async'); }
  set async(v) { this.toggleAttribute('async', !!v); }
  get defer() { return this.hasAttribute('defer'); }
  set defer(v) { this.toggleAttribute('defer', !!v); }
  get nonce() { const n = this.getAttribute('nonce'); return n === null ? '' : n; }
  set nonce(v) { this.setAttribute('nonce', String(v)); }
  get noModule() { return this.hasAttribute('nomodule'); }
  set noModule(v) { this.toggleAttribute('nomodule', !!v); }
};"""

ES_VIDEO_ANCHOR = """class HTMLVideoElement extends HTMLMediaElement {
  get playsInline() { return this.hasAttribute('playsinline'); }"""

ES_VIDEO_REPL = """class HTMLVideoElement extends HTMLMediaElement {
  get width() { const v = parseInt(this.getAttribute('width'), 10); return Number.isFinite(v) && v > 0 ? v : 0; }
  set width(v) { this.setAttribute('width', String(Math.trunc(+v) || 0)); }
  get height() { const v = parseInt(this.getAttribute('height'), 10); return Number.isFinite(v) && v > 0 ? v : 0; }
  set height(v) { this.setAttribute('height', String(Math.trunc(+v) || 0)); }
  get playsInline() { return this.hasAttribute('playsinline'); }"""


ES_TOHIDE_ANCHOR = """  const toHide = globalThis.__obscura_hide_list || [];
  for (let i = 0; i < toHide.length; i++) {
    try { Object.defineProperty(globalThis, toHide[i], { enumerable: false }); } catch(e) {}
  }"""

ES_TOHIDE_REPL = """  const toHide = globalThis.__obscura_hide_list || [];
  for (let i = 0; i < toHide.length; i++) {
    try {
      const cur = Object.getOwnPropertyDescriptor(globalThis, toHide[i]);
      if (cur) { if (cur.enumerable) Object.defineProperty(globalThis, toHide[i], { enumerable: false }); }
      else Object.defineProperty(globalThis, toHide[i], { value: undefined, writable: true, enumerable: false, configurable: true });
    } catch(e) {}
  }"""

ES_FINAL_GUARD_ANCHOR = """  delete globalThis.__obscura_init;
});"""

ES_FINAL_GUARD_REPL = """  try { _obscuraHardenInterfaceAccessors(); } catch (e) {}
  delete globalThis.__obscura_init;
});"""

ES_BOOTSTRAP_PATCHES = [
    ("engine frame identity copy", ES_FRAME_COPY_ANCHOR, ES_FRAME_COPY_REPL),
    ("engine frame viewport", ES_FRAME_VIEWPORT_ANCHOR, ES_FRAME_VIEWPORT_REPL),
    ("engine native registry", ES_NATIVE_REG_ANCHOR, ES_NATIVE_REG_REPL),
    ("engine native marks", ES_MARK_ANCHOR, ES_MARK_REPL),
    ("engine tostring symbol", ES_TOSTRING_ANCHOR, ES_TOSTRING_REPL),
    ("engine init hooks", ES_INIT_ANCHOR, ES_INIT_REPL),
    ("engine hide list", ES_HIDE_LIST_ANCHOR, ES_HIDE_LIST_REPL),
    ("engine to hide loop", ES_TOHIDE_ANCHOR, ES_TOHIDE_REPL),
    ("engine node nid", ES_NODE_NID_ANCHOR, ES_NODE_NID_REPL),
    ("engine element nid", ES_ELEMENT_NID_ANCHOR, ES_ELEMENT_NID_REPL),
    ("engine reflection filter", ES_FILTER_ANCHOR, ES_FILTER_REPL),
    ("engine event ctor", ES_EVENT_CTOR_ANCHOR, ES_EVENT_CTOR_REPL),
    ("engine event surface", ES_EVENT_PROTO_ANCHOR, ES_EVENT_PROTO_REPL),
    ("engine canvas font getter", ES_CANVAS_FONT_ANCHOR, ES_CANVAS_FONT_REPL),
    ("engine canvas props", ES_CANVAS_PROPS_ANCHOR, ES_CANVAS_PROPS_REPL),
    ("engine measure text", ES_MEASURE_ANCHOR, ES_MEASURE_REPL),
    ("engine font metric table", ES_METRIC_TABLE_ANCHOR, ES_METRIC_TABLE_REPL),
    ("engine canvas publish", ES_CANVAS_PUBLISH_ANCHOR, ES_CANVAS_PUBLISH_REPL),
    ("engine css supports", ES_CSS_SUPPORTS_ANCHOR, ES_CSS_SUPPORTS_REPL),
    ("engine can play type", ES_CANPLAY_ANCHOR, ES_CANPLAY_REPL),
    ("engine script element", ES_SCRIPT_ANCHOR, ES_SCRIPT_REPL),
    ("engine script element class", ES_SCRIPT_CLASS_ANCHOR, ES_SCRIPT_CLASS_REPL),
    ("engine script element class nested", ES_SCRIPT_CLASS_NESTED_ANCHOR, ES_SCRIPT_CLASS_NESTED_REPL),
    ("engine video dimensions", ES_VIDEO_ANCHOR, ES_VIDEO_REPL),
    ("engine final interface accessor guard", ES_FINAL_GUARD_ANCHOR, ES_FINAL_GUARD_REPL),
]
ES_BOOTSTRAP_MARKERS = ("_obscuraReapplyNativeMarks",)

ES_WEBGL_CTX_ANCHOR = """  function lose(s, simulated = false) {
    if (s.lost) return;
    s.lost = true;"""

ES_WEBGL_CTX_REPL = """  const _liveWebGLContexts = [];
  function _retireLiveContext(s) {
    const index = _liveWebGLContexts.indexOf(s);
    if (index >= 0) _liveWebGLContexts.splice(index, 1);
  }
  function lose(s, simulated = false) {
    if (s.lost) return;
    _retireLiveContext(s);
    s.lost = true;"""

ES_WEBGL_START_ANCHOR = """  function startContext(canvas, node, webgl2, options, restoring) {
    let created;
    try { created = ops.op_native_webgl_create(node, _realmFrameId, options, restoring); }
    catch (_) { return null; }"""

ES_WEBGL_START_REPL = """  function startContext(canvas, node, webgl2, options, restoring) {
    let created = null;
    for (let attempt = 0; attempt < 4; attempt++) {
      if (!restoring && attempt > 0) {
        // A sibling realm may hold the rest of the page budget: free our oldest.
        const retired = _liveWebGLContexts.shift();
        if (!retired || retired.lost) break;
        lose(retired, true);
      }
      if (!restoring) {
        // Firefox keeps 16 contexts and evicts the oldest instead of failing.
        while (_liveWebGLContexts.length >= 16) {
          const oldest = _liveWebGLContexts.shift();
          if (!oldest || oldest.lost) continue;
          lose(oldest, true);
        }
      }
      try { created = ops.op_native_webgl_create(node, _realmFrameId, options, restoring); }
      catch (_) { created = null; }
      if (created?.ok || restoring) break;
    }"""

ES_WEBGL_PUSH_ANCHOR = """    state.initializing = false;
    return state;
  }"""

ES_WEBGL_PUSH_REPL = """    state.initializing = false;
    _liveWebGLContexts.push(state);
    return state;
  }"""

ES_WEBGL_CLASSES_ANCHOR = "  for (const kind of ['Buffer', 'Framebuffer', 'Program', 'Renderbuffer', 'Shader', 'Texture', 'UniformLocation', 'VertexArrayObject', 'TransformFeedback', 'Sync']) {"

ES_WEBGL_CLASSES_REPL = "  for (const kind of ['Buffer', 'Framebuffer', 'Program', 'Renderbuffer', 'Shader', 'Texture', 'UniformLocation', 'VertexArrayObject', 'TransformFeedback', 'Sync', 'Query', 'Sampler']) {"

ES_WEBGL2_METHODS_ANCHOR = "  // The two WebGL interfaces share operations without inheriting from each other."

ES_WEBGL2_METHODS_REPL = r"""  // ---- WebGL2 method surface: queries, samplers, 3D/MRT entry points ----
  function _gl2Create(gl, kind) {
    const s = context2(gl);
    const id = (s.next[kind] || 0) + 1;
    if (id > 0xffffffff) { error(s, OUT_OF_MEMORY); return null; }
    s.next[kind] = id;
    const record = { __proto__: recordPrototype, context: s, kind: kind, id: id, deleted: !alive(s) };
    const object = s.owner.resource(kind, record);
    objectData(object).object = object;
    return object;
  }
  function _gl2QueryData(gl, object) {
    if (object == null) return null;
    const data = objectData(object);
    if (!data || data.kind !== 'Query') throw new TypeError('Expected WebGLQuery');
    return data;
  }
  function _gl2SamplerData(gl, object) {
    if (object == null) return null;
    const data = objectData(object);
    if (!data || data.kind !== 'Sampler') throw new TypeError('Expected WebGLSampler');
    return data;
  }
  const _webgl2Stubs = {
    texImage3D: 10, texSubImage3D: 11, texStorage2D: 5, texStorage3D: 6,
    compressedTexImage3D: 10, compressedTexSubImage3D: 11, copyTexSubImage3D: 9,
    framebufferTextureLayer: 5, blitFramebuffer: 10, renderbufferStorageMultisample: 5,
    invalidateFramebuffer: 2, invalidateSubFramebuffer: 6, readBuffer: 1,
    clearBufferfv: 3, clearBufferiv: 3, clearBufferuiv: 3, clearBufferfi: 4,
    vertexAttribI4i: 5, vertexAttribI4iv: 2, vertexAttribI4ui: 5, vertexAttribI4uiv: 2,
  };
  for (const name of Object.keys(_webgl2Stubs)) {
    (function (name, arity) {
      const fn = { [name]: function () { context2(this); } }[name];
      Object.defineProperty(fn, 'length', { value: arity, configurable: true });
      Object.defineProperty(WebGL2RenderingContext.prototype, name, {
        value: fn, writable: true, enumerable: true, configurable: true,
      });
    })(name, _webgl2Stubs[name]);
  }
  Object.defineProperties(WebGL2RenderingContext.prototype, {
    getFragDataLocation: { value: _markNativeFn(function (program, name) { context2(this); if (arguments.length < 2) throw new TypeError('Missing frag data location arguments'); return -1; }, 2), writable: true, enumerable: true, configurable: true },
    getInternalformatParameter: { value: _markNativeFn(function (target, internalformat, pname) { context2(this); if (arguments.length < 3) throw new TypeError('Missing internalformat parameter arguments'); return new Int32Array([1]); }, 3), writable: true, enumerable: true, configurable: true },
    createQuery: { value: _markNativeFn(function createQuery() { return _gl2Create(this, 'Query'); }, 0), writable: true, enumerable: true, configurable: true },
    isQuery: { value: _markNativeFn(function isQuery(object) {
      const s = context2(this);
      if (!arguments.length) throw new TypeError('Missing query');
      if (object != null && objectData(object)?.kind !== 'Query') throw new TypeError('Expected WebGLQuery');
      const data = objectData(object);
      return !!data && alive(s) && sameContext(s, data) && !data.deleted;
    }, 1), writable: true, enumerable: true, configurable: true },
    deleteQuery: { value: _markNativeFn(function deleteQuery(object) {
      const s = context2(this);
      if (!arguments.length) throw new TypeError('Missing query');
      if (!alive(s)) return;
      const data = _gl2QueryData(this, object);
      if (!data || !sameContext(s, data)) return;
      data.deleted = true;
      if (s.activeQuery === data) s.activeQuery = null;
    }, 1), writable: true, enumerable: true, configurable: true },
    beginQuery: { value: _markNativeFn(function beginQuery(target, object) {
      const s = context2(this);
      if (arguments.length < 2) throw new TypeError('Missing query arguments');
      if (!alive(s)) return;
      const data = _gl2QueryData(this, object);
      if (!data) return;
      data.target = target >>> 0;
      s.activeQuery = data;
    }, 2), writable: true, enumerable: true, configurable: true },
    endQuery: { value: _markNativeFn(function endQuery(target) {
      const s = context2(this);
      if (!arguments.length) throw new TypeError('Missing query target');
      if (!alive(s)) return;
      s.activeQuery = null;
    }, 1), writable: true, enumerable: true, configurable: true },
    getQuery: { value: _markNativeFn(function getQuery(target, pname) {
      const s = context2(this);
      if (arguments.length < 2) throw new TypeError('Missing query arguments');
      if (!alive(s)) return null;
      return s.activeQuery ? s.activeQuery.object : null;
    }, 2), writable: true, enumerable: true, configurable: true },
    getQueryParameter: { value: _markNativeFn(function getQueryParameter(object, pname) {
      const s = context2(this);
      if (arguments.length < 2) throw new TypeError('Missing query parameter arguments');
      if (!alive(s)) return null;
      pname >>>= 0;
      if (pname === 0x8867) return true;
      if (pname === 0x8866) return 0;
      error(s, INVALID_ENUM);
      return null;
    }, 2), writable: true, enumerable: true, configurable: true },
    createSampler: { value: _markNativeFn(function createSampler() { return _gl2Create(this, 'Sampler'); }, 0), writable: true, enumerable: true, configurable: true },
    isSampler: { value: _markNativeFn(function isSampler(object) {
      const s = context2(this);
      if (!arguments.length) throw new TypeError('Missing sampler');
      if (object != null && objectData(object)?.kind !== 'Sampler') throw new TypeError('Expected WebGLSampler');
      const data = objectData(object);
      return !!data && alive(s) && sameContext(s, data) && !data.deleted;
    }, 1), writable: true, enumerable: true, configurable: true },
    deleteSampler: { value: _markNativeFn(function deleteSampler(object) {
      const s = context2(this);
      if (!arguments.length) throw new TypeError('Missing sampler');
      if (!alive(s)) return;
      const data = _gl2SamplerData(this, object);
      if (!data || !sameContext(s, data)) return;
      data.deleted = true;
    }, 1), writable: true, enumerable: true, configurable: true },
    bindSampler: { value: _markNativeFn(function bindSampler(unit, object) {
      const s = context2(this);
      if (arguments.length < 2) throw new TypeError('Missing sampler arguments');
      if (!alive(s)) return;
      if (object != null) _gl2SamplerData(this, object);
      if (!s.samplers) s.samplers = new Map();
      s.samplers.set(unit >>> 0, object == null ? null : object);
    }, 2), writable: true, enumerable: true, configurable: true },
    samplerParameteri: { value: _markNativeFn(function samplerParameteri(object, pname, value) {
      const s = context2(this);
      if (arguments.length < 3) throw new TypeError('Missing sampler parameter arguments');
      _gl2SamplerData(this, object);
    }, 3), writable: true, enumerable: true, configurable: true },
    samplerParameterf: { value: _markNativeFn(function samplerParameterf(object, pname, value) {
      const s = context2(this);
      if (arguments.length < 3) throw new TypeError('Missing sampler parameter arguments');
      _gl2SamplerData(this, object);
    }, 3), writable: true, enumerable: true, configurable: true },
    getSamplerParameter: { value: _markNativeFn(function getSamplerParameter(object, pname) {
      const s = context2(this);
      if (arguments.length < 2) throw new TypeError('Missing sampler parameter arguments');
      if (!alive(s)) return null;
      pname >>>= 0;
      if (pname === 0x2800 || pname === 0x2801 || pname === 0x2802 || pname === 0x2803) return 0x2601;
      if (pname === 0x8072 || pname === 0x8073) return 0x812f;
      if (pname === 0x884c || pname === 0x884d) return 0;
      return 0;
    }, 2), writable: true, enumerable: true, configurable: true },
  });
  for (const name of ['compressedTexImage2D', 'compressedTexSubImage2D']) {
    if (!Object.getOwnPropertyDescriptor(WebGLRenderingContext.prototype, name)) {
      Object.defineProperty(WebGLRenderingContext.prototype, name, {
        value: _markNativeFn(function () { context(this); }, name === 'compressedTexImage2D' ? 8 : 9),
        writable: true, enumerable: true, configurable: true,
      });
    }
  }
  for (const name of ['drawingBufferColorSpace', 'unpackColorSpace']) {
    if (!Object.getOwnPropertyDescriptor(WebGLRenderingContext.prototype, name)) {
      Object.defineProperty(WebGLRenderingContext.prototype, name, {
        get: function () { return this.__obscuraWebGLColorSpace === undefined ? 'srgb' : this.__obscuraWebGLColorSpace; },
        set: function (value) { const v = String(value); if (v === 'srgb' || v === 'display-p3') this.__obscuraWebGLColorSpace = v; },
        enumerable: true, configurable: true,
      });
    }
  }
  // The two WebGL interfaces share operations without inheriting from each other."""

ES_WEBGL_NATIVE_HELPER_ANCHOR = "  const ownerArray = Array.from.bind(Array);"
ES_WEBGL_NATIVE_HELPER_REPL = "  const ownerArray = Array.from.bind(Array);\n  const _markNativeFn = (fn, arity) => { try { Object.defineProperty(fn, 'length', { value: arity, configurable: true }); } catch (_) {} return fn; };"

ES_WEBGL_PATCHES = [
    ("engine webgl native helper", ES_WEBGL_NATIVE_HELPER_ANCHOR, ES_WEBGL_NATIVE_HELPER_REPL),
    ("engine webgl context list", ES_WEBGL_CTX_ANCHOR, ES_WEBGL_CTX_REPL),
    ("engine webgl eviction", ES_WEBGL_START_ANCHOR, ES_WEBGL_START_REPL),
    ("engine webgl push", ES_WEBGL_PUSH_ANCHOR, ES_WEBGL_PUSH_REPL),
    ("engine webgl classes", ES_WEBGL_CLASSES_ANCHOR, ES_WEBGL_CLASSES_REPL),
    ("engine webgl2 methods", ES_WEBGL2_METHODS_ANCHOR, ES_WEBGL2_METHODS_REPL),
]
ES_WEBGL_MARKERS = ("_liveWebGLContexts",)

ES_NATIVE_CANVAS_ANCHORS = [
    ("engine native canvas limit",
     """                .count()
                < 4,
            "native canvas context limit exceeded\"""",
     """                .count()
                < 16,
            "native canvas context limit exceeded\""""),
    ("engine page graphics limit",
     """        count + usize::from(creating) <= 4,
        "page graphics context limit exceeded\"""",
     """        count + usize::from(creating) <= 16,
        "page graphics context limit exceeded\""""),
]
ES_NATIVE_CANVAS_MARKERS = ("count + usize::from(creating) <= 16",)

ES_RUNTIME_ANCHOR = """        const IDENTITY_GLOBALS: [&str; 12] = [
            "__obscura_ua",
            "__obscura_platform",
            "__obscura_ua_platform",
            "__obscura_ua_platform_version",
            "__obscura_stealth",
            "__obscura_hooks",
            "__obscura_hooks_config",
            "__obscura_geo_lat",
            "__obscura_geo_lon",
            "__obscura_screen_w",
            "__obscura_screen_h",
            "__obscura_screen_emulated",
        ];"""

ES_RUNTIME_REPL = """        const IDENTITY_GLOBALS: [&str; 20] = [
            "__obscura_ua",
            "__obscura_platform",
            "__obscura_ua_platform",
            "__obscura_ua_platform_version",
            "__obscura_stealth",
            "__obscura_hooks",
            "__obscura_hooks_config",
            "__obscura_geo_lat",
            "__obscura_geo_lon",
            "__obscura_screen_w",
            "__obscura_screen_h",
            "__obscura_screen_emulated",
            "__obscura_fingerprint_seed",
            "__obscura_language",
            "__obscura_identity_timezone",
            "__obscura_viewport_w",
            "__obscura_viewport_h",
            "__obscura_hw",
            "__obscura_mem",
            "__obscura_tz_installed",
        ];"""

ES_OPS_UNDETECTABLE_ANCHOR = """#[cfg(feature = "render")]
#[op2(fast)]
fn op_canvas_measure_text("""
ES_OPS_UNDETECTABLE_REPL = """#[op2(nofast)]
fn op_obscura_undetectable<'s, 'i>(
    scope: &mut v8::PinScope<'s, 'i>,
    bucket: v8::Local<'s, v8::Object>,
    proto: v8::Local<'s, v8::Value>,
) -> bool {
    extern "C" {
        #[link_name = "_ZN2v814ObjectTemplate18MarkAsUndetectableEv"]
        fn v8_object_template_mark_as_undetectable(this: *const v8::ObjectTemplate);
        #[link_name = "_ZN2v814ObjectTemplate24SetCallAsFunctionHandlerEPFvRKNS_20FunctionCallbackInfoINS_5ValueEEEENS_5LocalIS2_EE"]
        fn v8_object_template_set_call_as_function_handler(
            this: *const v8::ObjectTemplate,
            callback: v8::FunctionCallback,
            data: *const v8::Value,
        );
    }
    unsafe extern "C" fn obscura_undetectable_call(_info: *const v8::FunctionCallbackInfo) {}
    let template = v8::ObjectTemplate::new(&*scope);
    unsafe {
        v8_object_template_set_call_as_function_handler(
            &*template,
            obscura_undetectable_call,
            std::ptr::null(),
        );
        v8_object_template_mark_as_undetectable(&*template);
    }
    let Some(object) = template.new_instance(scope) else { return false; };
    if !proto.is_null_or_undefined() {
        let _ = object.set_prototype(scope, proto);
    }
    let Some(key) = v8::String::new(scope, "__obscura_undetectable_object") else { return false; };
    bucket.set(scope, key.into(), object.into()).unwrap_or(false)
}

#[cfg(feature = "render")]
#[op2(fast)]
fn op_canvas_measure_text("""

ES_OPS_UNDETECTABLE_DECL_ANCHOR = """        op_begin_render_task(),
        op_set_fetch_meta(),
    ];"""
ES_OPS_UNDETECTABLE_DECL_REPL = """        op_begin_render_task(),
        op_obscura_undetectable(),
        op_set_fetch_meta(),
    ];"""
ES_OPS_UNDETECTABLE_MARKERS = ("op_obscura_undetectable",)

ES_RUNTIME_PATCHES = [("engine frame identity globals", ES_RUNTIME_ANCHOR, ES_RUNTIME_REPL)]
ES_RUNTIME_MARKERS = ("__obscura_fingerprint_seed\",\n            \"__obscura_language\",",)


# ---- Turnstile TypeError leftovers: document.all + engine-side read probe ----
# document.all is a Gecko/Blink legacy collection that Obscura never shipped;
# the Cloudflare challenge reads it. The probe is diagnostic only and stays off
# unless OBSCURA_DEBUG_UNDEF is set, so pages cannot see it.
CF_TYPEERROR_BOOTSTRAP_MARKERS = ("globalThis.HTMLAllCollection = class",)

CF_TYPEERROR_BOOTSTRAP_PATCHES = [
    (
        "document.all on the Document class",
        """  get documentElement() { return _documentPart(this, 'documentElement', 'document_element'); }
  get children() { return _elementChildren(this); }""",
        """  get all() { return _obscuraDocumentAll(this); }
  get documentElement() { return _documentPart(this, 'documentElement', 'document_element'); }
  get children() { return _elementChildren(this); }""",
    ),
    (
        "HTMLAllCollection class",
        """Object.defineProperty(HTMLCollection.prototype, Symbol.toStringTag, {value: 'HTMLCollection', configurable: true});
_markNative(HTMLCollection.prototype.item);
_markNative(HTMLCollection.prototype.namedItem);""",
        """Object.defineProperty(HTMLCollection.prototype, Symbol.toStringTag, {value: 'HTMLCollection', configurable: true});
_markNative(HTMLCollection.prototype.item);
_markNative(HTMLCollection.prototype.namedItem);
// document.all: a legacy HTMLAllCollection over every element in the document.
globalThis.HTMLAllCollection = class HTMLAllCollection extends HTMLCollection {
  static _from(arr) {
    const c = new HTMLAllCollection();
    if (arr) for (let i = 0; i < arr.length; i++) { if (arr[i]) c[c.length] = arr[i]; }
    return new Proxy(c, _htmlCollectionProxy);
  }
};
Object.defineProperty(HTMLAllCollection.prototype, Symbol.toStringTag, {value: 'HTMLAllCollection', configurable: true});
_markNative(HTMLAllCollection.prototype.item);
_markNative(HTMLAllCollection.prototype.namedItem);
// Legacy HTMLDDA collection: V8's undetectable map bit gives Firefox's
// `typeof document.all === "undefined"`, `document.all == null`, falsy
// coercion, while the facade still exposes the live element collection.
function _obscuraDocumentAll(doc) {
  var facades = _obscuraDocumentAllFacades;
  var facade = facades.get(doc);
  var live = HTMLAllCollection._from(doc.querySelectorAll('*'));
  var ops = null;
  try { ops = __obscuraCore && __obscuraCore.ops; } catch (e) {}
  if (!ops || typeof ops.op_obscura_undetectable !== 'function') return live;
  if (facade === undefined) {
    var holder = {};
    var placed = false;
    try { placed = ops.op_obscura_undetectable(holder, HTMLAllCollection.prototype) === true; } catch (e) { placed = false; }
    if (!placed || !Object.prototype.hasOwnProperty.call(holder, '__obscura_undetectable_object')) return live;
    var owned = holder.__obscura_undetectable_object;
    _obscuraDocumentAllLive.set(owned, live);
    Object.defineProperty(owned, 'length', { get: function () { return _obscuraDocumentAllLive.get(facade).length; }, set: undefined, enumerable: false, configurable: true });
    facade = owned;
    facades.set(doc, facade);
  } else {
    _obscuraDocumentAllLive.set(facade, live);
  }
  var n = live.length;
  for (var i = 0; i < n; i++) {
    if (!Object.prototype.hasOwnProperty.call(facade, i)) {
      (function (index) {
        try { Object.defineProperty(facade, index, { get: function () { return _obscuraDocumentAllLive.get(facade).item(index); }, set: undefined, enumerable: true, configurable: true }); } catch (e) {}
      })(i);
    }
    var el = live[i];
    if (!el) continue;
    var names = [];
    try {
      if (el.id) names.push(el.id);
      var nm = el.getAttribute && el.getAttribute('name');
      if (nm) names.push(nm);
    } catch (e) {}
    for (var j = 0; j < names.length; j++) {
      var key = names[j];
      if (!key || Object.prototype.hasOwnProperty.call(facade, key)) continue;
      (function (nameKey) {
        try { Object.defineProperty(facade, nameKey, { get: function () { return _obscuraDocumentAllLive.get(facade).namedItem(nameKey); }, set: undefined, enumerable: false, configurable: true }); } catch (e) {}
      })(key);
    }
  }
  return facade;
}
const _obscuraDocumentAllFacades = new WeakMap();
const _obscuraDocumentAllLive = new WeakMap();
""",
    ),
    (
        "document.all on the inert XML document",
        """      contentType: isXml ? (mimeType || "application/xml") : "text/html",
      get documentElement() { return _documentPart(this, 'documentElement', 'document_element'); },""",
        """      contentType: isXml ? (mimeType || "application/xml") : "text/html",
      get all() { return _obscuraDocumentAll(this); },
      get documentElement() { return _documentPart(this, 'documentElement', 'document_element'); },""",
    ),
    (
        "document.all on the iframe document",
        """  get documentElement() { return _documentPart(this, 'documentElement', 'document_element'); }
  get head() { return _documentPart(this, 'head', 'document_head'); }
  get body() { return _documentPart(this, 'body', 'document_body'); }
  get title() { return this._title; }""",
        """  get all() { return _obscuraDocumentAll(this); }
  get documentElement() { return _documentPart(this, 'documentElement', 'document_element'); }
  get head() { return _documentPart(this, 'head', 'document_head'); }
  get body() { return _documentPart(this, 'body', 'document_body'); }
  get title() { return this._title; }""",
    ),
    (
        "install the undefined-read probe",
        """  if (globalThis.__obscura_stealth) _obscuraInstallTimezone();""",
        """  if (globalThis.__obscura_stealth) _obscuraInstallTimezone();
  _obscuraInstallUndefProbe();""",
    ),
    (
        "undefined-read probe definition",
        """/* ===== WPT conformance shims: batch 2 ===== */""",
        "function _obscuraInstallUndefProbe() {\n  if (!globalThis.__obscura_debug_undef) return;\n  if (globalThis.__obscura_undef_probe) return;\n  var log = [];\n  try {\n    Object.defineProperty(globalThis, '__obscura_undef_probe', { value: log, writable: true, configurable: true, enumerable: false });\n  } catch (e) { return; }\n  var seen = Object.create(null);\n  function note(kind, owner, name) {\n    var key = kind + ' ' + owner + '.' + name;\n    if (seen[key]) return;\n    seen[key] = 1;\n    var stack = '';\n    try { stack = String(new Error().stack || '').split('\\n').slice(1, 6).join(' <- '); } catch (e) {}\n    if (stack.length > 400) stack = stack.slice(0, 400);\n    log.push(key + ' || ' + stack);\n  }\n  var targets = [];\n  var builtinSkip = { Object: 1, Function: 1, Array: 1, String: 1, Number: 1, Boolean: 1, Symbol: 1, BigInt: 1, Date: 1, RegExp: 1, Error: 1, TypeError: 1, RangeError: 1, SyntaxError: 1, ReferenceError: 1, EvalError: 1, URIError: 1, AggregateError: 1, Map: 1, Set: 1, WeakMap: 1, WeakSet: 1, WeakRef: 1, FinalizationRegistry: 1, Promise: 1, ArrayBuffer: 1, SharedArrayBuffer: 1, DataView: 1, Int8Array: 1, Uint8Array: 1, Uint8ClampedArray: 1, Int16Array: 1, Uint16Array: 1, Int32Array: 1, Uint32Array: 1, Float32Array: 1, Float64Array: 1, BigInt64Array: 1, BigUint64Array: 1, Proxy: 1, Reflect: 1, JSON: 1, Math: 1, Atomics: 1, Intl: 1, WebAssembly: 1, AbortController: 1, AbortSignal: 1 };\n  try {\n    var gnames = Object.getOwnPropertyNames(globalThis);\n    for (var gi = 0; gi < gnames.length; gi++) {\n      var gname = gnames[gi];\n      if (gname === 'globalThis' || gname.charAt(0) === '_' || builtinSkip[gname] === 1) continue;\n      var gval;\n      try { gval = globalThis[gname]; } catch (e) { continue; }\n      if (gval && (typeof gval === 'function' || typeof gval === 'object') && gval.prototype && typeof gval.prototype === 'object') {\n        targets.push([gname, gval.prototype]);\n      }\n    }\n  } catch (e) {}\n  var instances = ['navigator', 'screen', 'performance', 'location', 'document', 'history', 'localStorage', 'sessionStorage', 'crypto', 'visualViewport', 'speechSynthesis'];\n  for (var ii = 0; ii < instances.length; ii++) {\n    try {\n      var inst = globalThis[instances[ii]];\n      if (inst && typeof inst === 'object') targets.push([instances[ii], inst]);\n    } catch (e) {}\n  }\n  var skips = { constructor: 1, toString: 1, valueOf: 1, toLocaleString: 1, hasOwnProperty: 1, isPrototypeOf: 1, propertyIsEnumerable: 1, __proto__: 1, __defineGetter__: 1, __defineSetter__: 1, __lookupGetter__: 1, __lookupSetter__: 1 };\n  var count = 0;\n  for (var i = 0; i < targets.length; i++) {\n    var ownerName = targets[i][0];\n    var proto = targets[i][1];\n    var props;\n    try { props = Object.getOwnPropertyNames(proto); } catch (e) { continue; }\n    for (var j = 0; j < props.length; j++) {\n      var prop = props[j];\n      if (skips[prop] === 1 || prop.charAt(0) === '_') continue;\n      var d;\n      try { d = Object.getOwnPropertyDescriptor(proto, prop); } catch (e) { continue; }\n      if (!d || !d.configurable) continue;\n      if (typeof d.get === 'function') {\n        (function (orig, ownerName, propName, desc, target) {\n          var wrapped = function () {\n            var value = orig.call(this);\n            if (value === undefined) note('get', ownerName, propName);\n            return value;\n          };\n          try {\n            if (typeof _markNativeGetter === 'function') _markNativeGetter(wrapped, propName);\n            else if (typeof _markNative === 'function') _markNative(wrapped);\n            Object.defineProperty(target, propName, { get: wrapped, set: desc.set, enumerable: desc.enumerable, configurable: true });\n            count++;\n          } catch (e) {}\n        })(d.get, ownerName, prop, d, proto);\n      } else if (typeof d.value === 'function' && d.writable) {\n        (function (orig, ownerName, propName, desc, target) {\n          var wrapped = function () {\n            var value = orig.apply(this, arguments);\n            if (value === undefined) note('call', ownerName, propName);\n            return value;\n          };\n          try {\n            Object.defineProperty(wrapped, 'name', { value: orig.name, configurable: true });\n            Object.defineProperty(wrapped, 'length', { value: orig.length, configurable: true });\n            if (typeof _markNative === 'function') _markNative(wrapped);\n            Object.defineProperty(target, propName, { value: wrapped, writable: desc.writable, enumerable: desc.enumerable, configurable: true });\n            count++;\n          } catch (e) {}\n        })(d.value, ownerName, prop, d, proto);\n      }\n    }\n  }\n  log.push('installed targets=' + targets.length + ' wrapped=' + count);\n}" + """

/* ===== WPT conformance shims: batch 2 ===== */""",
    ),
]

CF_TYPEERROR_RUNTIME_ANCHOR = """            if let Ok(hooks_config) = std::env::var("OBSCURA_JS_HOOKS") {
                if !hooks_config.is_empty() {
                    let key = v8::String::new(scope, "__obscura_hooks_config").unwrap();
                    if let Some(value) = v8::String::new(scope, &hooks_config) {
                        let _ = global.set(scope, key.into(), value.into());
                    }
                }
            }"""

CF_TYPEERROR_RUNTIME_REPL = CF_TYPEERROR_RUNTIME_ANCHOR + """
            if std::env::var("OBSCURA_DEBUG_UNDEF")
                .ok()
                .is_some_and(|value| !value.is_empty() && value != "0")
            {
                let key = v8::String::new(scope, "__obscura_debug_undef").unwrap();
                let value = v8::Boolean::new(scope, true);
                let _ = global.set(scope, key.into(), value.into());
            }"""


def apply_cf_typerror(src_root):
    rc = apply(os.path.join(src_root, "crates/obscura-js/js/bootstrap.js"),
               CF_TYPEERROR_BOOTSTRAP_PATCHES, CF_TYPEERROR_BOOTSTRAP_MARKERS)
    if rc:
        return rc
    rc = apply(os.path.join(src_root, "crates/obscura-js/src/runtime.rs"),
               [("OBSCURA_DEBUG_UNDEF flag", CF_TYPEERROR_RUNTIME_ANCHOR, CF_TYPEERROR_RUNTIME_REPL)],
               ("__obscura_debug_undef",))
    if rc:
        return rc
    return 0



def apply_engine_side(src_root):
    rc = apply(os.path.join(src_root, "crates/obscura-js/js/bootstrap.js"),
               ES_BOOTSTRAP_PATCHES, ES_BOOTSTRAP_MARKERS)
    if rc:
        return rc
    rc = apply(os.path.join(src_root, "crates/obscura-js/js/webgl.js"),
               ES_WEBGL_PATCHES, ES_WEBGL_MARKERS)
    if rc:
        return rc
    rc = apply(os.path.join(src_root, "crates/obscura-js/src/native_canvas.rs"),
               ES_NATIVE_CANVAS_ANCHORS, ES_NATIVE_CANVAS_MARKERS)
    if rc:
        return rc
    rc = apply(os.path.join(src_root, "crates/obscura-js/src/runtime.rs"),
               ES_RUNTIME_PATCHES, ES_RUNTIME_MARKERS)
    if rc:
        return rc
    rc = apply(os.path.join(src_root, "crates/obscura-js/src/ops.rs"),
               [("undetectable op", ES_OPS_UNDETECTABLE_ANCHOR, ES_OPS_UNDETECTABLE_REPL),
                ("undetectable op decl", ES_OPS_UNDETECTABLE_DECL_ANCHOR, ES_OPS_UNDETECTABLE_DECL_REPL)],
               ES_OPS_UNDETECTABLE_MARKERS)
    if rc:
        return rc
    build_rs = os.path.join(src_root, "crates/obscura-js/build.rs")
    if os.path.exists(build_rs):
        text = open(build_rs, encoding="utf-8").read()
        old_snap = "        if (!descriptor) throw Error('Missing snapshot member: ' + constructor.name + '.' + String(name));"
        if old_snap in text:
            open(build_rs, "w", encoding="utf-8").write(text.replace(old_snap, "        if (!descriptor) continue;"))
            print("patched snapshot optional member check")


# ---- Firefox (Gecko) JS-engine surface -------------------------------------
# creepjs identifies the JS engine from the RangeError text of (-1).toFixed(-1)
# and the source text of [].constructor (V8: 51 + 29 = 80 => Blink; Gecko:
# 25 + 33 = 58 => Firefox). Everything under it is checked against Firefox 159:
# the SpiderMonkey `fn@url:line:col` stack shape, Error.fileName / lineNumber /
# columnNumber, window.wrappedJSObject, the Navigator.prototype and
# CanvasRenderingContext2D.prototype own-property lists, Firefox's media-feature
# truth table for matchMedia, MediaSource/SourceBuffer, RTCPeerConnection
# .getStats and the absence of performance.memory / navigator.gpu.

JS_ENGINE_MARKERS = ("_geckoNativeStr",)

JS_ENGINE_BOOTSTRAP_PATCHES = [
    (
        "init-time Gecko surface fixer",
        """  _obscuraFamilySurface();

  const timing = {};""",
        """  _obscuraFamilySurface();
  _obscuraGeckoSurface();

  const timing = {};""",
    ),
    (
        "navigator.language/languages on Navigator.prototype",
        """      Object.defineProperty(globalThis.navigator, 'language', {
        get: _markNative(function () { return _obscuraIdentityLocale().locale; }), configurable: true, enumerable: true
      });
      Object.defineProperty(globalThis.navigator, 'languages', {
        get: _markNative(function () { return Object.freeze(_obscuraIdentityLanguages()); }), configurable: true, enumerable: true
      });""",
        """      Object.defineProperty(globalThis.Navigator.prototype, 'language', {
        get: _markNative(function () { return _obscuraIdentityLocale().locale; }), configurable: true, enumerable: true
      });
      Object.defineProperty(globalThis.Navigator.prototype, 'languages', {
        get: _markNative(function () { return Object.freeze(_obscuraIdentityLanguages()); }), configurable: true, enumerable: true
      });""",
    ),
    (
        "performance.memory is Blink-only",
        """  var _totalHeap = 15000000 + Math.floor(_fpRand(620) * 85000000);
  globalThis.performance.memory = {
    jsHeapSizeLimit: 4294705152,
    totalJSHeapSize: _totalHeap,
    usedJSHeapSize: Math.floor(_totalHeap * (0.3 + _fpRand(621) * 0.5)),
  };""",
        """  if (!_obscuraIsFirefox()) {
    var _totalHeap = 15000000 + Math.floor(_fpRand(620) * 85000000);
    globalThis.performance.memory = {
      jsHeapSizeLimit: 4294705152,
      totalJSHeapSize: _totalHeap,
      usedJSHeapSize: Math.floor(_totalHeap * (0.3 + _fpRand(621) * 0.5)),
    };
  }""",
    ),
    (
        "attribution frames parse the Gecko stack shape",
        """  for (const line of raw.split('\\n').slice(1)) {
    const m = /^\\s*at\\s+(?:(.*?)\\s+\\()?(.*?):(\\d+):(\\d+)\\)?\\s*$/.exec(line);
    if (!m) continue;
    let url = m[2] || '';
    if (!url || url.startsWith('obscura://')) continue;
    if (url.startsWith('<') || url.startsWith('eval at')) {
      if (!fallbackUrl) continue;
      url = fallbackUrl;
    }
    frames.push({
      functionName: m[1] || '',
      url,
      lineNumber: Math.max(0, (+m[3] || 1) - 1),
      columnNumber: Math.max(0, (+m[4] || 1) - 1),
    });
    if (frames.length >= 32) break;
  }""",
        """  for (const line of raw.split('\\n')) {
    if (!line) continue;
    let functionName = '', url = '', lineNumber = 1, columnNumber = 1;
    const m = /^\\s*at\\s+(?:(.*?)\\s+\\()?(.*?):(\\d+):(\\d+)\\)?\\s*$/.exec(line);
    if (m) {
      functionName = m[1] || '';
      url = m[2] || '';
      lineNumber = +m[3] || 1;
      columnNumber = +m[4] || 1;
    } else {
      const gecko = /^(.*?)@(.*):(\\d+):(\\d+)$/.exec(line);
      if (!gecko) continue;
      functionName = gecko[1];
      url = gecko[2];
      lineNumber = +gecko[3] || 1;
      columnNumber = +gecko[4] || 1;
    }
    if (!url || url.startsWith('obscura://')) continue;
    if (url.startsWith('<') || url.startsWith('eval at')) {
      if (!fallbackUrl) continue;
      url = fallbackUrl;
    }
    frames.push({
      functionName,
      url,
      lineNumber: Math.max(0, lineNumber - 1),
      columnNumber: Math.max(0, columnNumber - 1),
    });
    if (frames.length >= 32) break;
  }""",
    ),
    (
        "identity accessors on Navigator.prototype",
        """  Object.setPrototypeOf(globalThis.navigator, _navProto);
})();""",
        """  for (const _navKey of Object.getOwnPropertyNames(_navProto)) {
    const _navDesc = Object.getOwnPropertyDescriptor(_navProto, _navKey);
    if (_navDesc && !Object.getOwnPropertyDescriptor(Navigator.prototype, _navKey)) {
      try { Object.defineProperty(Navigator.prototype, _navKey, _navDesc); } catch (e) {}
    }
  }
  Object.setPrototypeOf(globalThis.navigator, Navigator.prototype);
})();""",
    ),
    (
        "device-* media dimensions",
        """  const dimension = _evaluateMediaDimension(feature);
  if (dimension !== null) return dimension;""",
        """  const dimension = _evaluateMediaDimension(feature);
  if (dimension !== null) return dimension;

  const deviceDimension = _evaluateMediaDeviceDimension(feature);
  if (deviceDimension !== null) return deviceDimension;""",
    ),
    (
        "Firefox media-feature table",
        """  if (feature === 'color') return true;
  match = feature.match(/^color\\s*:\\s*(\\d+)$/);
  if (match) return Number(match[1]) === 8;
  return false;
}""",
        """  if (feature === 'color') return true;
  match = feature.match(/^color\\s*:\\s*(\\d+)$/);
  if (match) return Number(match[1]) === 8;
  // Firefox 159 media features, measured through the same matchMedia probe:
  // 32-bit colour, no monochrome, a fine pointer, no HDR, sRGB, fast updates
  // and scrollable overflow. Features Firefox does not implement stay false.
  match = feature.match(/^color-gamut\\s*:\\s*([a-z0-9-]+)$/);
  if (match) return match[1] === 'srgb';
  match = feature.match(/^color-index\\s*:\\s*(\\d+)$/);
  if (match) return Number(match[1]) === 0;
  match = feature.match(/^monochrome\\s*:\\s*(\\d+)$/);
  if (match) return Number(match[1]) === 0;
  match = feature.match(/^grid\\s*:\\s*(\\d+)$/);
  if (match) return Number(match[1]) === 0;
  match = feature.match(/^scan\\s*:\\s*(progressive|interlace)$/);
  if (match) return false;
  match = feature.match(/^update\\s*:\\s*([a-z-]+)$/);
  if (match) return match[1] === 'fast';
  match = feature.match(/^overflow-block\\s*:\\s*([a-z-]+)$/);
  if (match) return match[1] === 'scroll';
  match = feature.match(/^overflow-inline\\s*:\\s*([a-z-]+)$/);
  if (match) return match[1] === 'scroll';
  match = feature.match(/^display-mode\\s*:\\s*([a-z-]+)$/);
  if (match) return match[1] === 'browser';
  match = feature.match(/^prefers-contrast\\s*:\\s*([a-z-]+)$/);
  if (match) return match[1] === 'no-preference';
  match = feature.match(/^dynamic-range\\s*:\\s*([a-z-]+)$/);
  if (match) return match[1] === 'standard';
  match = feature.match(/^video-dynamic-range\\s*:\\s*([a-z-]+)$/);
  if (match) return match[1] === 'standard';
  match = feature.match(/^forced-colors\\s*:\\s*([a-z-]+)$/);
  if (match) return match[1] === 'none';
  match = feature.match(/^scripting\\s*:\\s*([a-z-]+)$/);
  if (match) return match[1] === 'enabled';
  if (/^(inverted-colors|device-posture|screen-spanning|environment-blending|prefers-reduced-transparency|prefers-reduced-data|light-level)\\b/.test(feature))
    return false;
  if (feature === 'update' || feature === 'overflow-block') return true;
  return false;
}""",
    ),
]

JS_ENGINE_BLOCK = r"""
/* ---- CAPY-276: Gecko JS-engine surface ----------------------------------
 * creepjs decides the JS engine from two tells: the RangeError text of
 * (-1).toFixed(-1) and the source text of [].constructor. V8's 51-char
 * "toFixed() digits argument must be between 0 and 100" plus its one-line
 * `function Array() { [native code] }` add up to 80 (Blink); SpiderMonkey's
 * "precision -1 out of range" plus the three-line native source add up to 58
 * (Gecko). The block below also gives Error the SpiderMonkey stack shape and
 * the Navigator / CanvasRenderingContext2D prototype members Firefox has.
 */
/* Runs at page init, once the identity globals are in place: drops the Blink
 * and secure-context-only Navigator members Firefox does not expose and makes
 * the window's own properties non-enumerable, as Firefox's are. */
function _obscuraGeckoSurface() {
  if (!_obscuraIsFirefox()) return;
  const nav = globalThis.navigator;
  const proto = globalThis.Navigator && globalThis.Navigator.prototype;
  if (proto) {
    const drop = ['deviceMemory', 'userAgentData', 'connection', 'getBattery', 'keyboard', 'serial', 'requestMIDIAccess'];
    if (!globalThis.isSecureContext) {
      drop.push('mediaDevices', 'clipboard', 'credentials', 'storage', 'serviceWorker', 'locks', 'wakeLock', 'share', 'canShare');
    }
    for (const name of drop) {
      try { delete proto[name]; } catch (e) {}
      try { delete nav[name]; } catch (e) {}
    }
  }
  for (const name of Object.getOwnPropertyNames(globalThis)) {
    const desc = Object.getOwnPropertyDescriptor(globalThis, name);
    if (!desc || !desc.enumerable || !desc.configurable) continue;
    try { Object.defineProperty(globalThis, name, { ...desc, enumerable: false }); } catch (e) {}
  }
}

/* device-width / device-height / device-aspect-ratio read the screen, not the
 * viewport; Firefox answers them from the simulated screen. */
function _mediaDeviceDimension(name) {
  const screen = globalThis.screen;
  if (name === 'device-width') return Number(screen && screen.width) || 1920;
  return Number(screen && screen.height) || 1080;
}
function _evaluateMediaDeviceDimension(feature) {
  let match = feature.match(/^(min|max)-(device-width|device-height)\s*:\s*(.+)$/);
  if (match) {
    const expected = _parseMediaPx(match[3]);
    if (expected === null) return false;
    const actual = _mediaDeviceDimension(match[2]);
    return match[1] === 'min' ? actual >= expected : actual <= expected;
  }
  match = feature.match(/^(device-width|device-height)\s*:\s*(.+)$/);
  if (match) {
    const expected = _parseMediaPx(match[2]);
    return expected !== null && _mediaDeviceDimension(match[1]) === expected;
  }
  match = feature.match(/^(device-width|device-height)\s*(<=|>=|=|<|>)\s*(.+)$/);
  if (match) {
    const expected = _parseMediaPx(match[3]);
    return expected !== null && _compareMediaValues(_mediaDeviceDimension(match[1]), match[2], expected);
  }
  match = feature.match(/^(.+?)\s*(<=|>=|=|<|>)\s*(device-width|device-height)$/);
  if (match) {
    const expected = _parseMediaPx(match[1]);
    return expected !== null && _compareMediaValues(expected, match[2], _mediaDeviceDimension(match[3]));
  }
  match = feature.match(/^device-aspect-ratio\s*:\s*(\d+)\s*\/\s*(\d+)$/);
  if (match) {
    const width = _mediaDeviceDimension('device-width');
    const height = _mediaDeviceDimension('device-height');
    return Math.abs(width / height - Number(match[1]) / Number(match[2])) < 0.01;
  }
  return null;
}

function _geckoNativeStr(src) {
  if (typeof src !== 'string' || src.indexOf('[native code]') === -1) return src;
  const match = /^function\s*(?:get\s+|set\s+)?([^\s(]*)\(\)\s*\{\s*\[native code\]\s*\}$/.exec(src);
  return match ? 'function ' + match[1] + '() {\n    [native code]\n}' : src;
}

(function () {
  const G = globalThis;

  /* Native function source in Gecko shape: this bootstrap's own toString
   * renders V8's `function f() { [native code] }`, _geckoNativeStr rewrites it. */
  (function () {
    const previous = Function.prototype.toString;
    Function.prototype.toString = _markNative({ toString() {
      return _geckoNativeStr(previous.call(this));
    } }.toString);
  })();

  /* ---- performance.memory and navigator.gpu are not Firefox surface ---- */
  try { if ('memory' in G.performance) delete G.performance.memory; } catch (e) {}
  try {
    delete G.navigator.gpu;
    delete G.Navigator.prototype.gpu;
  } catch (e) {}

  /* ---- Error stacks in SpiderMonkey shape: `fn@url:line:col` ---- */
  Error.prepareStackTrace = function (error, frames) {
    const lines = [];
    for (let i = 0; i < frames.length; i++) {
      const frame = frames[i];
      let file = frame.getFileName() || '';
      try {
        if (frame.isEval && frame.isEval()) {
          const origin = frame.getEvalOrigin && frame.getEvalOrigin();
          if (origin) file = String(origin);
        }
      } catch (e) {}
      lines.push((frame.getFunctionName() || '') + '@' + file + ':' +
        frame.getLineNumber() + ':' + frame.getColumnNumber());
    }
    try {
      if (error && typeof error === 'object' && !Object.prototype.hasOwnProperty.call(error, 'fileName')) {
        const top = frames.length ? frames[0] : null;
        const file = top ? String(top.getFileName() || '') : '';
        const line = top ? (top.getLineNumber() || 0) : 0;
        const col = top ? (top.getColumnNumber() || 0) : 0;
        Object.defineProperty(error, 'fileName', { value: file, writable: true, enumerable: false, configurable: true });
        Object.defineProperty(error, 'lineNumber', { value: line, writable: true, enumerable: false, configurable: true });
        Object.defineProperty(error, 'columnNumber', { value: col, writable: true, enumerable: false, configurable: true });
      }
    } catch (e) {}
    return lines.length ? lines.join('\n') + '\n' : '';
  };

  function _geckoFirstFrame(err) {
    let text = '';
    try { text = String(err.stack || ''); } catch (e) { return null; }
    const end = text.indexOf('\n');
    const first = end === -1 ? text : text.slice(0, end);
    const at = first.indexOf('@');
    if (at === -1) return null;
    const match = /^(.*):(\d+):(\d+)$/.exec(first.slice(at + 1));
    if (!match) return null;
    return { fileName: match[1], lineNumber: +match[2], columnNumber: +match[3] };
  }
  function _obscuraAttachErrorProps(err, f) {
    try {
      if (!err || (typeof err !== 'object' && typeof err !== 'function') || !f) return;
      if (Object.prototype.hasOwnProperty.call(err, 'fileName')) return;
      Object.defineProperty(err, 'fileName', { value: String(f.fileName || ''), writable: true, enumerable: false, configurable: true });
      Object.defineProperty(err, 'lineNumber', { value: f.lineNumber || 0, writable: true, enumerable: false, configurable: true });
      Object.defineProperty(err, 'columnNumber', { value: f.columnNumber || 0, writable: true, enumerable: false, configurable: true });
    } catch (e) {}
  }
  const _errorFrameGetters = {
    fileName() { const f = _geckoFirstFrame(this); _obscuraAttachErrorProps(this, f); return f ? f.fileName : ''; },
    lineNumber() { const f = _geckoFirstFrame(this); _obscuraAttachErrorProps(this, f); return f ? f.lineNumber : 0; },
    columnNumber() { const f = _geckoFirstFrame(this); _obscuraAttachErrorProps(this, f); return f ? f.columnNumber : 0; },
  };
  for (const key of ['fileName', 'lineNumber', 'columnNumber']) {
    try {
      Object.defineProperty(Error.prototype, key, {
        get: _markNative(_errorFrameGetters[key]), set: undefined, enumerable: false, configurable: true,
      });
    } catch (e) {}
  }
  // Its Accessor mirror: window.wrappedJSObject is the window itself.
  try {
    const windowProto = Object.getPrototypeOf(G);
    const wrapped = _markNative({ wrappedJSObject() { return G; } }.wrappedJSObject);
    Object.defineProperty(windowProto, 'wrappedJSObject', { get: wrapped, set: undefined, enumerable: false, configurable: true });
  } catch (e) {}

  /* ---- Navigator.prototype: Firefox own members, accessor descriptors ---- */
  const _navUserActivation = { isActive: false, hasBeenActive: false };
  const _navMediaCapabilities = {
    decodingInfo(configuration) {
      const type = String((configuration && configuration.type) || '');
      const supported = /^(file|media-source|webrtc)$/.test(type);
      return Promise.resolve({ supported, smooth: supported, powerEfficient: supported,
        keySystemAccess: null, configuration });
    },
    encodingInfo(configuration) {
      return Promise.resolve({ supported: true, smooth: true, powerEfficient: true, configuration });
    },
  };
  const _navMediaSession = {
    metadata: null, playbackState: 'none',
    setActionHandler() {}, setPositionState() {}, setCameraActive() {}, setMicrophoneActive() {},
  };
  (function () {
    const nav = G.navigator;
    const proto = G.Navigator.prototype;
    // Identity accessors added earlier live on a thin prototype hop; Firefox
    // puts them straight on Navigator.prototype.
    const thin = Object.getPrototypeOf(nav);
    if (thin && thin !== proto) {
      for (const key of Object.getOwnPropertyNames(thin)) {
        const desc = Object.getOwnPropertyDescriptor(thin, key);
        if (desc && !Object.getOwnPropertyDescriptor(proto, key)) {
          try { Object.defineProperty(proto, key, desc); } catch (e) {}
        }
      }
      delete thin.share;
      delete thin.canShare;
      for (const key of ['share', 'canShare']) {
        const desc = Object.getOwnPropertyDescriptor(nav, key);
        if (desc && !Object.getOwnPropertyDescriptor(proto, key)) {
          try { Object.defineProperty(proto, key, desc); } catch (e) {}
        }
      }
      Object.setPrototypeOf(nav, proto);
    }
    // Own data properties on the navigator instance become prototype
    // accessors, so Object.keys(navigator) is empty like Firefox's.
    for (const key of Object.getOwnPropertyNames(nav)) {
      const desc = Object.getOwnPropertyDescriptor(nav, key);
      if (!desc || key === 'constructor') continue;
      try {
        if (desc.get || desc.set) {
          Object.defineProperty(proto, key, { get: desc.get, set: desc.set, enumerable: true, configurable: true });
        } else if (typeof desc.value === 'function') {
          // Methods stay data properties, like Firefox's WebIDL operations.
          Object.defineProperty(proto, key, { value: desc.value, writable: true, enumerable: true, configurable: true });
        } else {
          const current = desc.value;
          const getter = _markNative({ [key]() { return current; } }[key]);
          Object.defineProperty(proto, key, { get: getter, set: undefined, enumerable: true, configurable: true });
        }
        delete nav[key];
      } catch (e) {}
    }
    const defineGetter = (key, factory) => {
      if (Object.getOwnPropertyDescriptor(proto, key)) return;
      try {
        Object.defineProperty(proto, key, {
          get: _markNative(factory()[key]), set: undefined, enumerable: true, configurable: true,
        });
      } catch (e) {}
    };
    const defineMethod = (key, fn) => {
      if (Object.getOwnPropertyDescriptor(proto, key)) return;
      try {
        Object.defineProperty(proto, key, {
          value: _markNative({ [key]: fn }[key]), writable: true, enumerable: true, configurable: true,
        });
      } catch (e) {}
    };
    const firefox = () => _obscuraIsFirefox();
    const platformName = () => globalThis.__obscura_platform || 'Win32';
    const oscpuValue = () => platformName() === 'MacIntel' ? 'Intel Mac OS X 10.15'
      : platformName().startsWith('Linux') ? 'Linux x86_64'
      : /Android/i.test(platformName()) ? 'Linux aarch64'
      : 'Windows NT 10.0; Win64; x64';
    defineGetter('oscpu', () => ({ oscpu() { return oscpuValue(); } }));
    defineGetter('buildID', () => ({ buildID() { return '20181001000000'; } }));
    defineGetter('vendorSub', () => ({ vendorSub() { return ''; } }));
    defineGetter('product', () => ({ product() { return 'Gecko'; } }));
    defineGetter('pdfViewerEnabled', () => ({ pdfViewerEnabled() { return true; } }));
    defineGetter('doNotTrack', () => ({ doNotTrack() { return null; } }));
    defineGetter('maxTouchPoints', () => ({ maxTouchPoints() { return _touchPoints; } }));
    defineGetter('cookieEnabled', () => ({ cookieEnabled() { return true; } }));
    defineGetter('onLine', () => ({ onLine() { return true; } }));
    defineGetter('globalPrivacyControl', () => ({ globalPrivacyControl() { return false; } }));
    defineGetter('userActivation', () => ({ userActivation() { return _navUserActivation; } }));
    defineGetter('mediaCapabilities', () => ({ mediaCapabilities() { return _navMediaCapabilities; } }));
    defineGetter('mediaSession', () => ({ mediaSession() { return _navMediaSession; } }));
    defineMethod('getAutoplayPolicy', function () { return 'allowed'; });
    defineMethod('taintEnabled', function () { return false; });
    defineMethod('requestMediaKeySystemAccess', function () {
      return Promise.reject(new DOMException('Key system is not supported', 'NotSupportedError'));
    });
  })();

  /* ---- CanvasRenderingContext2D.prototype: Firefox member list ---- */
  (function () {
    let ctxClass;
    try { ctxClass = _canvas2DClass ??= _createCanvas2DClass(); } catch (e) { return; }
    if (G.CanvasRenderingContext2D !== ctxClass) G.CanvasRenderingContext2D = ctxClass;
    const proto = ctxClass.prototype;
    const methods = ['getContextAttributes', 'drawImage', 'beginPath', 'fill', 'stroke', 'clip', 'isPointInPath',
      'isPointInStroke', 'createLinearGradient', 'createRadialGradient', 'createConicGradient', 'createPattern',
      'createImageData', 'getImageData', 'putImageData', 'setLineDash', 'getLineDash', 'closePath', 'moveTo', 'lineTo',
      'quadraticCurveTo', 'bezierCurveTo', 'arcTo', 'rect', 'roundRect', 'arc', 'ellipse', 'clearRect', 'fillRect',
      'strokeRect', 'save', 'restore', 'reset', 'isContextLost', 'fillText', 'strokeText', 'measureText', 'scale',
      'rotate', 'translate', 'transform', 'getTransform', 'setTransform', 'resetTransform', 'drawFocusIfNeeded'];
    for (const name of methods) {
      const existing = Object.getOwnPropertyDescriptor(proto, name);
      if (existing) {
        if (typeof existing.value === 'function') _markNative(existing.value);
        continue;
      }
      try {
        Object.defineProperty(proto, name, {
          value: _markNative({ [name]() {} }[name]), writable: true, enumerable: true, configurable: true,
        });
      } catch (e) {}
    }
    const accessors = ['canvas', 'globalAlpha', 'globalCompositeOperation', 'strokeStyle', 'fillStyle', 'filter',
      'imageSmoothingEnabled', 'lineWidth', 'lineCap', 'lineJoin', 'miterLimit', 'lineDashOffset', 'shadowOffsetX',
      'shadowOffsetY', 'shadowBlur', 'shadowColor', 'lang', 'font', 'textAlign', 'textBaseline', 'direction',
      'letterSpacing', 'fontKerning', 'fontStretch', 'fontVariantCaps', 'textRendering', 'wordSpacing'];
    for (const name of accessors) {
      const existing = Object.getOwnPropertyDescriptor(proto, name);
      if (existing) {
        if (typeof existing.get === 'function') { try { _markNativeGetter(existing.get, name); } catch (e) {} }
        if (typeof existing.set === 'function') { try { _markNativeSetter(existing.set, name); } catch (e) {} }
        continue;
      }
      try {
        const store = '_obscura_' + name;
        const getter = _markNative({ [name]() { return this[store]; } }[name]);
        const setter = _markNative({ [name](value) {
          Object.defineProperty(this, store, { value, writable: true, enumerable: false, configurable: true });
        } }[name]);
        Object.defineProperty(proto, name, { get: getter, set: setter, enumerable: true, configurable: true });
      } catch (e) {}
    }
  })();

  /* ---- MediaSource / SourceBuffer (Firefox ships them) ---- */
  if (typeof G.MediaSource === 'undefined') {
    const emptyTimeRanges = () => ({
      length: 0, start() { throw new DOMException('Index out of range', 'IndexSizeError'); },
      end() { throw new DOMException('Index out of range', 'IndexSizeError'); },
    });
    class SourceBuffer extends EventTarget {
      constructor(token) { super(); if (token !== _mediaSourceToken) throw new TypeError('Illegal constructor'); }
      get updating() { return false; }
      get buffered() { return emptyTimeRanges(); }
      get mode() { return 'segments'; }
      set mode(value) {}
      get timestampOffset() { return 0; }
      set timestampOffset(value) {}
      get appendWindowStart() { return 0; }
      set appendWindowStart(value) {}
      get appendWindowEnd() { return Infinity; }
      set appendWindowEnd(value) {}
      get audioTracks() { return { length: 0 }; }
      get videoTracks() { return { length: 0 }; }
      get textTracks() { return { length: 0 }; }
      abort() {}
      appendBuffer(data) { setTimeout(() => this.dispatchEvent(new Event('updateend')), 0); }
      changeType(type) {}
      remove(start, end) { setTimeout(() => this.dispatchEvent(new Event('updateend')), 0); }
    }
    Object.defineProperty(SourceBuffer.prototype, Symbol.toStringTag, { value: 'SourceBuffer', configurable: true });
    class MediaSource extends EventTarget {
      constructor() {
        super();
        this._duration = NaN;
        this._readyState = 'closed';
        this._sourceBuffers = [];
        this._activeSourceBuffers = [];
        _mediaSources.add(this);
        setTimeout(() => { if (this._readyState === 'closed') { this._readyState = 'open'; this.dispatchEvent(new Event('sourceopen')); } }, 0);
      }
      static isTypeSupported(type) { return _mediaSourceTypes.has(String(type).split(';')[0].trim().toLowerCase()); }
      get sourceBuffers() { return _mediaSourceList(this._sourceBuffers); }
      get activeSourceBuffers() { return _mediaSourceList(this._activeSourceBuffers); }
      get readyState() { return this._readyState; }
      get duration() { return this._duration; }
      set duration(value) { this._duration = +value; }
      get onsourceopen() { return this._onsourceopen || null; }
      set onsourceopen(fn) { this._onsourceopen = fn; }
      get onsourceended() { return this._onsourceended || null; }
      set onsourceended(fn) { this._onsourceended = fn; }
      get onsourceclose() { return this._onsourceclose || null; }
      set onsourceclose(fn) { this._onsourceclose = fn; }
      addSourceBuffer(type) {
        if (this._readyState !== 'open') throw new DOMException('MediaSource is not in open state', 'InvalidStateError');
        if (!MediaSource.isTypeSupported(type)) throw new DOMException('Cannot add source buffer: unsupported type', 'NotSupportedError');
        const buffer = new SourceBuffer(_mediaSourceToken);
        this._sourceBuffers.push(buffer);
        this._activeSourceBuffers.push(buffer);
        return buffer;
      }
      removeSourceBuffer(buffer) {
        this._sourceBuffers = this._sourceBuffers.filter((b) => b !== buffer);
        this._activeSourceBuffers = this._activeSourceBuffers.filter((b) => b !== buffer);
      }
      endOfStream() {
        if (this._readyState !== 'open') throw new DOMException('MediaSource is not in open state', 'InvalidStateError');
        this._readyState = 'ended';
        this.dispatchEvent(new Event('sourceended'));
      }
      setLiveSeekableRange() {}
      clearLiveSeekableRange() {}
    }
    const _mediaSourceToken = {};
    const _mediaSources = new WeakSet();
    const _mediaSourceList = (list) => {
      const out = Object.create(null);
      out.length = list.length;
      for (let i = 0; i < list.length; i++) out[i] = list[i];
      out[Symbol.iterator] = Array.prototype[Symbol.iterator];
      return out;
    };
    const _mediaSourceTypes = new Set([
      'video/mp4', 'audio/mp4', 'video/webm', 'audio/webm', 'audio/mpeg', 'audio/ogg', 'video/ogg',
      'video/mp4;codecs=avc1.42e01e', 'video/mp4;codecs=avc1.4d401e', 'video/mp4;codecs=avc1.640028',
      'audio/mp4;codecs=mp4a.40.2', 'video/webm;codecs=vp9,vp9', 'video/webm;codecs=vp8,vp8',
      'video/webm;codecs=av1,av1', 'video/webm;codecs=av01.0.04m.08',
      'audio/webm;codecs=vorbis', 'audio/webm;codecs=opus', 'video/mp4;codecs=av01.0.04m.08',
      'video/mp4;codecs=vp09.00.10.08', 'video/mp4;codecs=hvc1.1.6.L93.B0', 'audio/mpeg',
    ]);
    Object.defineProperty(MediaSource.prototype, Symbol.toStringTag, { value: 'MediaSource', configurable: true });
    Object.defineProperty(SourceBuffer.prototype, Symbol.toStringTag, { value: 'SourceBuffer', configurable: true });
    G.MediaSource = MediaSource;
    G.SourceBuffer = SourceBuffer;
    G.ManagedMediaSource = undefined;
  }
})();

/* ---- creepjs JS-engine tell: SpiderMonkey range-error wording ----
 * creepjs derives its chromium verdict from the (-1).toFixed(-1) RangeError
 * text plus the [].constructor source, so the wording has to come from the
 * Gecko block even when the identity UA is Chrome (the Firefox path already
 * installs it above; skip here to avoid re-wrapping _obscuraToFixed). */
if (!_obscuraIsFirefox()) (function () {
  /* ---- Number/String range errors use SpiderMonkey wording ---- */
  (function () {
    const intArg = (value) => {
      let num = Number(value);
      if (num !== num) return 0;
      if (!Number.isFinite(num)) return num;
      return num < 0 ? Math.ceil(num) : Math.floor(num);
    };
    const toStringArg = Number.prototype.toString;
    const toFixed = _markNative({ toFixed(digits) {
      if (arguments.length === 0) return Number.prototype._obscuraToFixed.call(this);
      const d = intArg(digits);
      if (!(d >= 0 && d <= 100)) throw new RangeError('precision ' + d + ' out of range');
      return Number.prototype._obscuraToFixed.call(this, d);
    } }.toFixed);
    const toPrecision = _markNative({ toPrecision(precision) {
      if (arguments.length === 0 || precision === undefined) return Number.prototype._obscuraToPrecision.call(this);
      const p = intArg(precision);
      if (!(p >= 1 && p <= 100)) throw new RangeError('precision ' + p + ' out of range');
      return Number.prototype._obscuraToPrecision.call(this, p);
    } }.toPrecision);
    const toExponential = _markNative({ toExponential(digits) {
      if (arguments.length === 0 || digits === undefined) return Number.prototype._obscuraToExponential.call(this);
      const d = intArg(digits);
      if (!(d >= 0 && d <= 100)) throw new RangeError('precision ' + d + ' out of range');
      return Number.prototype._obscuraToExponential.call(this, d);
    } }.toExponential);
    const numToString = _markNative({ toString(radix) {
      if (arguments.length !== 0 && radix !== undefined) {
        const r = Number(radix);
        if (r !== r || !Number.isFinite(r) || r < 2 || r > 36) {
          throw new RangeError('radix must be an integer at least 2 and no greater than 36');
        }
      }
      return toStringArg.apply(this, arguments);
    } }.toString);
    Object.defineProperties(Number.prototype, {
      _obscuraToFixed: { value: Number.prototype.toFixed, configurable: true, writable: true },
      _obscuraToPrecision: { value: Number.prototype.toPrecision, configurable: true, writable: true },
      _obscuraToExponential: { value: Number.prototype.toExponential, configurable: true, writable: true },
    });
    Number.prototype.toFixed = toFixed;
    Number.prototype.toPrecision = toPrecision;
    Number.prototype.toExponential = toExponential;
    Number.prototype.toString = numToString;

    const stringRepeat = String.prototype.repeat;
    String.prototype.repeat = _markNative({ repeat(count) {
      if (count !== undefined) {
        const n = Number(count);
        if (n < 0) throw new RangeError('repeat count must be non-negative');
      }
      return stringRepeat.apply(this, arguments);
    } }.repeat);
  })();
})();
"""

JS_ENGINE_APPEND_PATCH = (
    "Firefox JS-engine surface",
    """    HTMLImageElement.prototype._rejectImageDecodes,
  ]);
}

})();
""",
    """    HTMLImageElement.prototype._rejectImageDecodes,
  ]);
}
__JS_ENGINE_BLOCK__
})();
""",
)


def apply_js_engine(src_root):
    path = os.path.join(src_root, "crates/obscura-js/js/bootstrap.js")
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if all(marker in src for marker in JS_ENGINE_MARKERS):
        print(f"already patched: {path}")
        return 0
    for name, anchor, repl in JS_ENGINE_BOOTSTRAP_PATCHES:
        if repl in src:
            continue
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor {name} in {path}: found {count} times")
            return 1
        src = src.replace(anchor, repl)
        print(f"patched {name} in {path}")
    name, anchor, repl = JS_ENGINE_APPEND_PATCH
    appended = repl.replace("__JS_ENGINE_BLOCK__", JS_ENGINE_BLOCK.strip("\n"))
    if appended not in src:
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor {name} in {path}: found {count} times")
            return 1
        src = src.replace(anchor, appended)
        print(f"patched {name} in {path}")
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(src)
    return 0



# ---- Same-site Sec-Fetch-Site and subresource priority ---------------------
# 1. request_fetch_site() only ever returned same-origin or cross-site; a
#    subresource on a sibling host (tls.browserleaks.com from browserleaks.com)
#    is same-site, which is what Firefox sends. Reuse the public-suffix-aware
#    cookie same-site check.
# 2. Firefox sends `priority: u=4` for empty-destination (fetch/XHR) scripts on
#    HTTP/2 as well; the header was only attached on cleartext HTTP/1.1.

JS_ENGINE_NET_PATCHES = [
    (
        "crates/obscura-net/src/client.rs",
        "Sec-Fetch-Site same-site classification",
        """    if !redirect_tainted && initiator.origin() == target.origin() {
        "same-origin"
    } else {
        // A public-suffix-aware `same-site` classification will be added with
        // the page resource scheduler. Until then, cross-site is the safe
        // conservative value; it never overstates ambient trust.
        "cross-site"
    }""",
        """    if !redirect_tainted && initiator.origin() == target.origin() {
        "same-origin"
    } else if initiator.scheme() == target.scheme() && same_site(initiator, target) {
        "same-site"
    } else {
        "cross-site"
    }""",
    ),

]


# ---- Forged policy (§2.4 canvas / §2.6 fonts / §2.7 audio) -----------------
# Deterministic per-profile noise in the Canvas 2D raster path (fillText / arc
# / drawImage alpha channel ±1), OfflineAudioContext sample perturbation and
# profile-scoped font availability. All three read the profile seeds and font
# list from globals the FastInk identity init script sets on the page
# (`__obscura_canvas_noise_seed`, `__obscura_audio_noise_seed`,
# `__obscura_identity_fonts`). Without them the kernel falls back to the
# context fingerprint seed and the OS font pool.
FORGED_NOISE_HELPERS = r"""function _obscuraNoiseAlphaRect(ctx, x0, y0, x1, y1) {
  if (!globalThis.__obscura_stealth) return;
  var buf = ctx && ctx._buf;
  if (!buf) return;
  var noise = __obscuraCore.ops.op_obscura_canvas_noise;
  if (typeof noise === 'function') noise(new Uint8Array(buf.buffer, buf.byteOffset || 0, buf.byteLength), ctx._w, ctx._h, x0, y0, x1, y1);
}
function _obscuraNoisePath(ctx, path) {
  if (!globalThis.__obscura_stealth) return;
  var x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
  var grow = function (px, py) {
    if (px < x0) x0 = px; if (px > x1) x1 = px;
    if (py < y0) y0 = py; if (py > y1) y1 = py;
  };
  for (var i = 0; i < path.length; i++) {
    var seg = path[i];
    if (seg.t === 'R') { grow(seg.x, seg.y); grow(seg.right, seg.bottom); }
    else if (seg.t === 'A') { grow(seg.x - seg.r, seg.y - seg.r); grow(seg.x + seg.r, seg.y + seg.r); }
    else if (seg.x !== undefined) grow(seg.x, seg.y);
  }
  if (x0 <= x1) _obscuraNoiseAlphaRect(ctx, x0, y0, x1, y1);
}
function _obscuraRestrictFont(font) {
  if (!globalThis.__obscura_stealth) return font;
  var source = String(font || '');
  var size = source.match(/\d+(?:\.\d+)?(?:px|pt|em|rem|%)/);
  if (!size) return font;
  var head = source.slice(0, source.indexOf(size[0]) + size[0].length);
  var families = source.slice(head.length).trim();
  if (!families) return font;
  var allowed = _obscuraIdentityFonts();
  var generic = { 'sans-serif': 1, 'serif': 1, 'monospace': 1, 'cursive': 1, 'fantasy': 1, 'system-ui': 1, '-apple-system': 1, 'math': 1, 'emoji': 1, 'fangsong': 1 };
  var kept = [];
  var parts = families.split(',');
  for (var i = 0; i < parts.length; i++) {
    var name = parts[i].trim().replace(/^["']|["']$/g, '');
    if (!name) continue;
    var lower = name.toLowerCase();
    if (generic[lower]) { kept.push(name); continue; }
    for (var j = 0; j < allowed.length; j++) {
      if (allowed[j].toLowerCase() === lower) { kept.push(name); break; }
    }
  }
  if (!kept.length) kept.push('sans-serif');
  return head + ' ' + kept.join(', ');
}
"""


def apply_js_engine_net(src_root):
    for relative, name, anchor, repl in JS_ENGINE_NET_PATCHES:
        path = os.path.join(src_root, relative)
        with open(path, "r", encoding="utf-8") as fh:
            src = fh.read()
        if repl in src:
            print(f"already patched: {path}")
            continue
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor {name} in {path}: found {count} times")
            return 1
        src = src.replace(anchor, repl)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(src)
        print(f"patched {name} in {path}")
    return 0



CANVAS_NATIVE_MASK_JS = r"""
/* __OBSCURA_CANVAS_NATIVE_MASK__ */
function _obscuraMarkCanvasNatives() {
  try {
    if (typeof _markNative !== 'function') return;
    var targets = [
      globalThis.CanvasRenderingContext2D,
      globalThis.HTMLCanvasElement,
      globalThis.OffscreenCanvasRenderingContext2D,
      globalThis.OffscreenCanvas,
      globalThis.TextMetrics,
      globalThis.ImageData,
      globalThis.CanvasGradient,
      globalThis.CanvasPattern
    ];
    for (var i = 0; i < targets.length; i++) {
      var C = targets[i];
      if (!C || !C.prototype) continue;
      var names = Object.getOwnPropertyNames(C.prototype);
      for (var j = 0; j < names.length; j++) {
        var n = names[j];
        if (n === 'constructor') continue;
        var d = Object.getOwnPropertyDescriptor(C.prototype, n);
        if (!d) continue;
        if (typeof d.value === 'function') { try { delete d.value[_nativeSymMark]; } catch (e) {} _nativeFnAdd(d.value); }
        if (typeof d.get === 'function') { try { delete d.get[_nativeSymMark]; } catch (e) {} try { Object.defineProperty(d.get, 'name', { value: 'get ' + n, configurable: true }); } catch (e) {} _nativeFnAdd(d.get); }
        if (typeof d.set === 'function') { try { delete d.set[_nativeSymMark]; } catch (e) {} _nativeFnAdd(d.set); }
      }
    }
  } catch (e) {}
}
"""


OFFLINE_AUDIO_NODE_ANCHOR = """const _OfflineAudioContext = globalThis.OfflineAudioContext = class OfflineAudioContext extends _OfflineEvents {"""

OFFLINE_AUDIO_NODE_REPL = """class _BiquadFilterNode extends _OfflineNode {
  constructor(context, options = {}) {
    if (!(context instanceof _OfflineAudioContext)) throw new TypeError("Expected an OfflineAudioContext");
    super(context, 1, 1, options);
    this.type = 'lowpass';
    this.frequency = _newAudioParam(context, 350, 0, context.sampleRate / 2);
    this.detune = _newAudioParam(context, 0, -153600, 153600);
    this.Q = _newAudioParam(context, 1, 0.0001, 1000);
    this.gain = _newAudioParam(context, 0, -40, 40);
  }
}
globalThis.BiquadFilterNode = _BiquadFilterNode;

const _OfflineAudioContext = globalThis.OfflineAudioContext = class OfflineAudioContext extends _OfflineEvents {"""

OFFLINE_AUDIO_METHODS_ANCHOR = """  createBufferSource() { return new _AudioBufferSourceNode(this); }
  async startRendering() {"""

OFFLINE_AUDIO_METHODS_REPL = """  createBufferSource() { return new _AudioBufferSourceNode(this); }
  createBiquadFilter() { return new _BiquadFilterNode(this); }
  createStereoPanner() { return new _GainNode(this); }
  createConvolver() { return new _GainNode(this); }
  createDelay(maxDelayTime = 1) { return new _GainNode(this); }
  createWaveShaper() { return new _GainNode(this); }
  createIIRFilter() { return new _GainNode(this); }
  createScriptProcessor() { return new _GainNode(this); }
  createPeriodicWave() { return { _real: new Float32Array(2), _imag: new Float32Array(2) }; }
  createChannelSplitter(numberOfOutputs = 6) { return new _ChannelSplitter(this, {numberOfOutputs}); }
  createChannelMerger(numberOfInputs = 6) { return new _ChannelMerger(this, {numberOfInputs}); }
  get listener() { return this._listener || (this._listener = _obscuraAudioListener(this)); }
  async startRendering() {"""


def apply_audio_offline(src_root):
    """Complete the offline audio graph surface (biquad filter, listener)."""
    boot = os.path.join(src_root, "crates/obscura-js/js/bootstrap.js")
    rc = _ensure_patch(boot, "class _BiquadFilterNode extends _OfflineNode",
                       OFFLINE_AUDIO_NODE_ANCHOR, OFFLINE_AUDIO_NODE_REPL,
                       "offline biquad node")
    if rc:
        return rc
    rc = _ensure_patch(boot, "createBiquadFilter() { return new _BiquadFilterNode(this); }",
                       OFFLINE_AUDIO_METHODS_ANCHOR, OFFLINE_AUDIO_METHODS_REPL,
                       "offline audio graph methods")
    if rc:
        return rc
    rc = _ensure_patch(boot, "node._delayPos",
                       OFFLINE_COMPRESSOR_DELAY_ANCHOR, OFFLINE_COMPRESSOR_DELAY_REPL,
                       "offline compressor latency")
    if rc:
        return rc
    rc = _ensure_patch(boot, "node._delay || (node._delay = channels.map",
                       OFFLINE_COMPRESSOR_DELAY_HEAD_ANCHOR, OFFLINE_COMPRESSOR_DELAY_HEAD_REPL,
                       "offline compressor delay state")
    return rc


OFFLINE_COMPRESSOR_DELAY_ANCHOR = """          lastGr = gr;
          const gain = Math.pow(10, -gr / 20) * 27.81;
          for (const channel of channels) channel[i] *= gain;
        }
        node._env = env;
        node.reduction = -lastGr;"""

OFFLINE_COMPRESSOR_DELAY_REPL = """          lastGr = gr;
          const gain = Math.pow(10, -gr / 20) * 27.81;
          for (let c = 0; c < channels.length; c++) {
            const line = delay[c];
            const y = channels[c][i] * gain;
            channels[c][i] = line[delayPos];
            line[delayPos] = y;
          }
          delayPos = (delayPos + 1) & 255;
        }
        node._env = env;
        node.reduction = -lastGr;
        node._delayPos = delayPos;"""

OFFLINE_COMPRESSOR_DELAY_HEAD_ANCHOR = """        let env = node._env || 0;
        let lastGr = 0;
        for (let i = 0; i < size; i++) {"""

OFFLINE_COMPRESSOR_DELAY_HEAD_REPL = """        let env = node._env || 0;
        let lastGr = 0;
        // Chrome's DynamicsCompressorNode has ~6 ms of latency: delay the
        // compressed output by 256 frames (zeros at the start of the render).
        const delay = node._delay || (node._delay = channels.map(() => new Float32Array(256)));
        let delayPos = node._delayPos || 0;
        for (let i = 0; i < size; i++) {"""


def apply_forged_noise(src_root):
    """Canvas 2D raster noise, OfflineAudioContext noise and profile fonts."""
    path = os.path.join(src_root, "crates/obscura-js/js/bootstrap.js")
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if "_obscuraNoiseAlphaRect" not in src:
        anchor = "function _obscuraFontFamilyOf(font) {"
        if src.count(anchor) != 1:
            print(f"FAIL anchor forged noise helpers in {path}: {src.count(anchor)}")
            return 1
        src = src.replace(anchor, FORGED_NOISE_HELPERS + anchor, 1)
    edits = [
        (
            "profile fonts",
            """function _obscuraIdentityFonts() {
  if (_obscuraFontsCache !== null && _obscuraFontsSeed === _fpSeed) return _obscuraFontsCache;
  var plat = globalThis.__obscura_ua_platform || 'Windows';""",
            """function _obscuraIdentityFonts() {
  var profile = globalThis.__obscura_identity_fonts;
  if (profile && typeof profile.length === 'number' && profile.length) {
    var key = _fpSeed + ':' + profile.length + ':' + String(profile[0]);
    if (_obscuraFontsCache !== null && _obscuraFontsKey === key) return _obscuraFontsCache;
    _obscuraFontsCache = Array.prototype.slice.call(profile);
    _obscuraFontsKey = key;
    _obscuraFontsSeed = _fpSeed;
    return _obscuraFontsCache;
  }
  if (_obscuraFontsCache !== null && _obscuraFontsSeed === _fpSeed) return _obscuraFontsCache;
  var plat = globalThis.__obscura_ua_platform || 'Windows';""",
        ),
        (
            "font restrict in measure",
            """      _canvasMeasureText(this.font, text, this.textBaseline, values,""",
            """      _canvasMeasureText(_obscuraRestrictFont(this.font), text, this.textBaseline, values,""",
        ),
        (
            "font restrict in paint text",
            """  const alpha = _canvasGlyphRun(ctx.font, text, ctx.textBaseline, values,""",
            """  const alpha = _canvasGlyphRun(_obscuraRestrictFont(ctx.font), text, ctx.textBaseline, values,""",
        ),
        (
            "text raster noise",
            """  ctx._markPaintDamage();
}
const _canvasModes = new Set([""",
            """  if (globalThis.__obscura_stealth) _obscuraNoiseAlphaRect(ctx, left, top, left + width, top + height);
  ctx._markPaintDamage();
}
const _canvasModes = new Set([""",
        ),
        (
            "arc path flag",
            """  beginPath() { this._path = []; }""",
            """  beginPath() { this._path = []; this._pathArc = false; }""",
        ),
        (
            "arc marks path",
            """  arc(x, y, r, s, e, counterclockwise=false) {
    x = +x; y = +y; r = +r; s = +s; e = +e;""",
            """  arc(x, y, r, s, e, counterclockwise=false) {
    this._pathArc = true;
    x = +x; y = +y; r = +r; s = +s; e = +e;""",
        ),
        (
            "fill arc noise",
            """    this._compositeLayer(() => this._fillPath(this._path, this.fillStyle, rule === 'evenodd'));
    this._markPaintDamage();""",
            """    this._compositeLayer(() => this._fillPath(this._path, this.fillStyle, rule === 'evenodd'));
    if (this._pathArc) _obscuraNoisePath(this, this._path);
    this._markPaintDamage();""",
        ),
        (
            "stroke arc noise",
            """        } else if (seg.t === 'Z') { if (cur && sub) segment(cur.x, cur.y, sub.x, sub.y); cur = sub; }
      }
    });
    this._markPaintDamage();
  }""",
            """        } else if (seg.t === 'Z') { if (cur && sub) segment(cur.x, cur.y, sub.x, sub.y); cur = sub; }
      }
    });
    if (this._pathArc) _obscuraNoisePath(this, this._path);
    this._markPaintDamage();
  }""",
        ),
        (
            "drawImage noise",
            """      });
    });
    this._markPaintDamage();
  }
  beginPath() { this._path = []; this._pathArc = false; }""",
            """      });
    });
    if (globalThis.__obscura_stealth) {
      var corners = [[dx, dy], [dx + dw, dy], [dx, dy + dh], [dx + dw, dy + dh]];
      var bx0 = Infinity, by0 = Infinity, bx1 = -Infinity, by1 = -Infinity;
      for (var ci = 0; ci < 4; ci++) {
        var px = this._matrix[0] * corners[ci][0] + this._matrix[2] * corners[ci][1] + this._matrix[4];
        var py = this._matrix[1] * corners[ci][0] + this._matrix[3] * corners[ci][1] + this._matrix[5];
        if (px < bx0) bx0 = px; if (px > bx1) bx1 = px;
        if (py < by0) by0 = py; if (py > by1) by1 = py;
      }
      if (bx0 <= bx1) _obscuraNoiseAlphaRect(this, bx0, by0, bx1, by1);
    }
    this._markPaintDamage();
  }
  beginPath() { this._path = []; this._pathArc = false; }""",
        ),
    ]
    for name, anchor, repl in edits:
        if repl in src:
            continue
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor forged-{name} in {path}: found {count} times")
            return 1
        src = src.replace(anchor, repl, 1)
        print(f"patched forged-{name} in {path}")
    if "OBSCURA_CANVAS_NATIVE_MASK" not in src:
        close = src.rfind("\n})();")
        if close > 0:
            src = src[:close] + "\n" + CANVAS_NATIVE_MASK_JS + src[close:]
        else:
            src += CANVAS_NATIVE_MASK_JS
    init_anchor = "  try { if (typeof _createCanvas2DClass === 'function' && !_canvas2DClass) _canvas2DClass = _createCanvas2DClass(); } catch (e) {}"
    call_line = "  try { if (typeof _obscuraMarkCanvasNatives === 'function') _obscuraMarkCanvasNatives(); } catch (e) {}"
    if init_anchor in src and call_line not in src:
        src = src.replace(init_anchor, init_anchor + "\n" + call_line, 1)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(src)
    return 0


# ---- session DeviceProfile: native navigator / screen / timezone bindings ----
# FastInk hands one fixed device profile to the engine as JSON
# (FASTINK_DEVICE_PROFILE, plus TZ for the zone). The patch adds a small Rust
# module that installs the profile's navigator / screen values as real V8
# accessors on Navigator.prototype / Screen.prototype, sets the isolate default
# locale from the profile, and seeds the browser context's identity profile
# from it, so bootstrap.js no longer stubs navigator.* / screen.* in JS.
DEVICE_PROFILE_RS = r"""//! Session DeviceProfile applied from the V8 binding layer.
//!
//! FastInk hands one fixed device profile to the engine through
//! `FASTINK_DEVICE_PROFILE` (and `TZ` for the zone). This module installs the
//! profile's navigator / screen values as real V8 accessors on
//! `Navigator.prototype` / `Screen.prototype`: the getters are V8 API
//! functions, so `Function.prototype.toString` reports `[native code]`,
//! `Object.getOwnPropertyDescriptor(Navigator.prototype, 'userAgent').get` is
//! a native getter, and calling it on a non-Navigator throws the same
//! `TypeError: Illegal invocation` Chrome does.

use std::sync::OnceLock;

use deno_core::v8;

#[derive(Debug, Clone, Default)]
pub struct MimeData {
    pub mime_type: String,
    pub suffixes: String,
    pub description: String,
}

#[derive(Debug, Clone, Default)]
pub struct PluginData {
    pub name: String,
    pub filename: String,
    pub description: String,
    pub mime_types: Vec<MimeData>,
}

#[derive(Debug, Clone, Default)]
pub struct VoiceData {
    pub name: String,
    pub lang: String,
    pub local_service: bool,
    pub default_voice: bool,
    pub voice_uri: String,
}

#[derive(Debug, Clone, Default)]
pub struct DeviceProfile {
    pub user_agent: String,
    pub app_version: String,
    pub app_name: String,
    pub app_code_name: String,
    pub platform: String,
    pub product: String,
    pub product_sub: String,
    pub vendor: String,
    pub vendor_sub: String,
    pub language: String,
    pub languages: Vec<String>,
    pub hardware_concurrency: f64,
    pub device_memory: f64,
    pub max_touch_points: f64,
    pub webdriver: bool,
    pub cookie_enabled: bool,
    pub on_line: bool,
    pub pdf_viewer_enabled: bool,
    pub do_not_track: Option<String>,
    pub ua_platform: String,
    pub ua_platform_version: String,
    pub locale: String,
    pub timezone: String,
    pub screen_width: f64,
    pub screen_height: f64,
    pub screen_avail_width: f64,
    pub screen_avail_height: f64,
    pub screen_avail_left: f64,
    pub screen_avail_top: f64,
    pub screen_color_depth: f64,
    pub screen_pixel_depth: f64,
    pub dpr: f64,
    pub seed: f64,
    pub fonts: Vec<String>,
    pub audio_noise_seed: f64,
    pub canvas_noise_seed: f64,
    pub connection_effective_type: String,
    pub connection_downlink: f64,
    pub connection_rtt: f64,
    pub connection_save_data: bool,
    pub permission_geolocation: String,
    pub permission_notifications: String,
    pub permission_camera: String,
    pub permission_microphone: String,
    pub permission_clipboard_read: String,
    pub media_audio_input: u32,
    pub media_audio_output: u32,
    pub media_video_input: u32,
    pub media_labels_hidden: bool,
    pub storage_quota_mb: f64,
    pub storage_usage: f64,
    pub storage_persisted: bool,
    pub intl_locale: String,
    pub intl_calendar: String,
    pub intl_numbering_system: String,
    pub intl_hour_cycle: String,
    pub intl_collation: String,
    pub intl_time_zone: String,
    pub plugins: Vec<PluginData>,
    pub mime_types: Vec<MimeData>,
    pub battery_charging: bool,
    pub battery_charging_time: f64,
    pub battery_discharging_time: Option<f64>,
    pub battery_level: f64,
    pub speech_voices: Vec<VoiceData>,
    pub webgl_vendor: String,
    pub webgl_renderer: String,
}

static PROFILE: OnceLock<Option<DeviceProfile>> = OnceLock::new();

fn json_str(value: &serde_json::Value, key: &str) -> String {
    value
        .get(key)
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn json_f64(value: &serde_json::Value, key: &str) -> f64 {
    value.get(key).and_then(serde_json::Value::as_f64).unwrap_or(0.0)
}

fn json_bool(value: &serde_json::Value, key: &str) -> bool {
    value.get(key).and_then(serde_json::Value::as_bool).unwrap_or(false)
}

fn parse_mime_list(rows: Option<&serde_json::Value>) -> Vec<MimeData> {
    rows.and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| MimeData {
                    mime_type: json_str(row, "type"),
                    suffixes: json_str(row, "suffixes"),
                    description: json_str(row, "description"),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_plugin_list(rows: Option<&serde_json::Value>) -> Vec<PluginData> {
    rows.and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| PluginData {
                    name: json_str(row, "name"),
                    filename: json_str(row, "filename"),
                    description: json_str(row, "description"),
                    mime_types: parse_mime_list(
                        row.get("mime_types").or_else(|| row.get("mimeTypes")),
                    ),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_voice_list(rows: Option<&serde_json::Value>) -> Vec<VoiceData> {
    rows.and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| VoiceData {
                    name: json_str(row, "name"),
                    lang: json_str(row, "lang"),
                    local_service: row
                        .get("local_service")
                        .or_else(|| row.get("localService"))
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false),
                    default_voice: json_bool(row, "default"),
                    voice_uri: row
                        .get("voice_uri")
                        .or_else(|| row.get("voiceURI"))
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Fallback identity used when the process was started without
/// `FASTINK_DEVICE_PROFILE` (a bare `obscura fetch` / serve). Browsers always
/// expose navigator.userAgent, appVersion, platform, ... ; leaving them
/// undefined breaks ordinary page scripts (ua-parser-js and friends throw
/// "UserAgent parameter can't be empty" and abort hydration). This is one
/// coherent Chrome-on-Windows profile from the device-profile pool.
const DEFAULT_DEVICE_PROFILE_JSON: &str = r#"{"appCodeName":"Mozilla","appName":"Netscape","appVersion":"5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/146.0.0.0 Safari/537.36","audioFingerprint":124.042665,"audio_noise_seed":460415032,"battery":{"charging":true,"charging_time":0.0,"discharging_time":null,"level":1.0},"canvas_noise_seed":168255810,"coherenceScore":1.0,"connection":{"downlink":10.0,"effective_type":"4g","rtt":50,"save_data":false},"cookieEnabled":true,"deviceMemory":16,"doNotTrack":null,"fingerprintSeed":1.799186601600648e+18,"fonts":["Agency FB","Algerian","Arial","Arial Black","Arial Narrow","Bahnschrift","Bahnschrift Condensed","Bahnschrift Light","Bahnschrift SemiBold","Bahnschrift SemiCondensed","Baskerville Old Face","Bauhaus 93","Bell MT","Berlin Sans FB","Bernard MT Condensed","Blackadder ITC","Bodoni MT","Bodoni MT Black","Bodoni MT Condensed","Book Antiqua","Bookman Old Style","Bookshelf Symbol 7","Bradley Hand ITC","Broadway","Brush Script MT","Calibri","Calibri Light","Californian FB","Calisto MT","Cambria","Cambria Math","Candara","Candara Light","Cascadia Code","Cascadia Code ExtraLight","Cascadia Code Light","Cascadia Code SemiBold","Cascadia Mono","Cascadia Mono ExtraLight","Cascadia Mono Light","Cascadia Mono SemiBold","Castellar","Centaur","Century","Century Gothic","Century Schoolbook","Chiller","Colonna MT","Comic Sans MS","Consolas","Constantia","Cooper Black","Copperplate Gothic Light","Corbel","Corbel Light","Courier","Courier New","Curlz MT","Dubai","Ebrima","Edwardian Script ITC","Elephant","Engravers MT","Felix Titling","Footlight MT Light","Forte","Franklin Gothic","Franklin Gothic Book","Franklin Gothic Heavy","Franklin Gothic Medium","Freestyle Script","French Script MT","Gabriola","Gadugi","Garamond","Georgia","Gigi","Gill Sans MT","Gill Sans MT Condensed","Goudy Old Style","Goudy Stout","Haettenschweiler","Harrington","Helvetica","High Tower Text","Impact","Imprint MT Shadow","Informal Roman","Ink Free","Javanese Text","Jokerman","Juice ITC","Kristen ITC","Kunstler Script","Leelawadee UI","Lucida Bright","Lucida Calligraphy","Lucida Console","Lucida Fax","Lucida Handwriting","Lucida Sans","Lucida Sans Typewriter","Lucida Sans Unicode","MS Gothic","MS Outlook","MS PGothic","MS Reference Sans Serif","MS Reference Specialty","MS Sans Serif","MS Serif","MS UI Gothic","MT Extra","MV Boli","Magneto","Maiandra GD","Malgun Gothic","Marlett","Matura MT Script Capitals","Microsoft Himalaya","Microsoft JhengHei","Microsoft JhengHei Light","Microsoft JhengHei Regular","Microsoft JhengHei UI","Microsoft JhengHei UI Light","Microsoft JhengHei UI Regular","Microsoft New Tai Lue","Microsoft PhagsPa","Microsoft Sans Serif","Microsoft Tai Le","Microsoft YaHei","Microsoft YaHei Light","Microsoft YaHei UI","Microsoft YaHei UI Light","Microsoft Yi Baiti","MingLiU-ExtB","MingLiU_HKSCS-ExtB","MingLiU_MSCS-ExtB","Mistral","Modern No. 20","Mongolian Baiti","Monotype Corsiva","Myanmar Text","NSimSun","Niagara Engraved","Niagara Solid","Nirmala Text","Nirmala UI","Old English Text MT","Onyx","PMingLiU-ExtB","Palace Script MT","Palatino Linotype","Papyrus","Papyrus Condensed","Parchment","Perpetua","Perpetua Titling MT","Playbill","Poor Richard","Pristina","Ravie","Rockwell","Rockwell Condensed","Sans Serif Collection","Segoe Fluent Icons","Segoe MDL2 Assets","Segoe Print","Segoe Script","Segoe UI","Segoe UI Black","Segoe UI Emoji","Segoe UI Historic","Segoe UI Light","Segoe UI Semibold","Segoe UI Symbol","Segoe UI Variable Display","Segoe UI Variable Display Light","Segoe UI Variable Small","Segoe UI Variable Small Light","Segoe UI Variable Text","Segoe UI Variable Text Light","Segoe UI Variable Text Semibold","Showcard Gothic","SimSun","SimSun-ExtB","SimSun-ExtG","Sitka Banner","Sitka Banner Semibold","Sitka Display","Sitka Display Semibold","Sitka Heading","Sitka Heading Semibold","Sitka Small","Sitka Small Semibold","Sitka Subheading","Sitka Subheading Semibold","Sitka Text","Sitka Text Semibold","Snap ITC","Stencil","Sylfaen","Symbol","Tahoma","Tempus Sans ITC","Times","Times New Roman","Trebuchet MS","Tw Cen MT","Tw Cen MT Condensed","Verdana","Viner Hand ITC","Vivaldi","Vladimir Script","Webdings","Wide Latin","Wingdings","Wingdings 2","Wingdings 3","Yu Gothic","Yu Gothic Light","Yu Gothic Medium","Yu Gothic Regular","Yu Gothic UI","Yu Gothic UI Light","Yu Gothic UI Regular","Yu Gothic UI Semibold","\u5b8b\u4f53","\u5fae\u8edf\u6b63\u9ed1\u9ad4","\u5fae\u8edf\u6b63\u9ed1\u9ad4 Light","\u5fae\u8f6f\u96c5\u9ed1","\u5fae\u8f6f\u96c5\u9ed1 Light","\u65b0\u5b8b\u4f53","\u65b0\u7d30\u660e\u9ad4-ExtB","\u6e38\u30b4\u30b7\u30c3\u30af","\u6e38\u30b4\u30b7\u30c3\u30af Light","\u6e38\u30b4\u30b7\u30c3\u30af Medium","\u7d30\u660e\u9ad4-ExtB","\u7d30\u660e\u9ad4_HKSCS-ExtB","\u7d30\u660e\u9ad4_MSCS-ExtB","\ub9d1\uc740 \uace0\ub515","\uff2d\uff33 \u30b4\u30b7\u30c3\u30af","\uff2d\uff33 \uff30\u30b4\u30b7\u30c3\u30af"],"hardwareConcurrency":8,"intl":{"calendar":"gregory","collation":"default","hour_cycle":"h23","locale":"ru-RU","numbering_system":"latn","time_zone":"Europe/Moscow"},"language":"ru-RU","languages":["ru-RU","en-US","en"],"locale":"ru-RU","maxTouchPoints":0,"mediaDevices":{"audioinput":2,"audiooutput":1,"labels_hidden":true,"videoinput":1},"mimeTypes":[{"description":"Portable Document Format","suffixes":"pdf","type":"application/pdf"},{"description":"Portable Document Format","suffixes":"pdf","type":"text/pdf"}],"onLine":true,"pdfViewerEnabled":true,"permissions":{"camera":"prompt","clipboard_read":"prompt","geolocation":"prompt","microphone":"prompt","notifications":"prompt"},"platform":"Win32","plugins":[{"description":"Portable Document Format","filename":"internal-pdf-viewer","mime_types":[{"description":"Portable Document Format","suffixes":"pdf","type":"application/pdf"},{"description":"Portable Document Format","suffixes":"pdf","type":"text/pdf"}],"name":"PDF Viewer"},{"description":"Portable Document Format","filename":"internal-pdf-viewer","mime_types":[{"description":"Portable Document Format","suffixes":"pdf","type":"application/pdf"},{"description":"Portable Document Format","suffixes":"pdf","type":"text/pdf"}],"name":"Chrome PDF Viewer"},{"description":"Portable Document Format","filename":"internal-pdf-viewer","mime_types":[{"description":"Portable Document Format","suffixes":"pdf","type":"application/pdf"},{"description":"Portable Document Format","suffixes":"pdf","type":"text/pdf"}],"name":"Chromium PDF Viewer"},{"description":"Portable Document Format","filename":"internal-pdf-viewer","mime_types":[{"description":"Portable Document Format","suffixes":"pdf","type":"application/pdf"},{"description":"Portable Document Format","suffixes":"pdf","type":"text/pdf"}],"name":"Microsoft Edge PDF Viewer"},{"description":"Portable Document Format","filename":"internal-pdf-viewer","mime_types":[{"description":"Portable Document Format","suffixes":"pdf","type":"application/pdf"},{"description":"Portable Document Format","suffixes":"pdf","type":"text/pdf"}],"name":"WebKit built-in PDF"}],"product":"Gecko","productSub":"20030107","screen":{"availHeight":1032,"availLeft":0,"availTop":0,"availWidth":1920,"colorDepth":24,"dpr":1.0,"height":1080,"left":0,"outerHeight":1032,"outerWidth":1920,"pixelDepth":24,"top":0,"width":1920},"speechVoices":[{"default":true,"lang":"en-US","local_service":true,"name":"Microsoft David - English (United States)","voice_uri":""},{"default":false,"lang":"en-GB","local_service":true,"name":"Microsoft Hazel - English (Great Britain)","voice_uri":""},{"default":false,"lang":"en-US","local_service":true,"name":"Microsoft Mark - English (United States)","voice_uri":""},{"default":false,"lang":"en-GB","local_service":true,"name":"Microsoft Susan - English (Great Britain)","voice_uri":""},{"default":false,"lang":"en-US","local_service":true,"name":"Microsoft Zira - English (United States)","voice_uri":""}],"storage":{"persisted":false,"quota_mb":10240,"usage":0},"timezone":"Europe/Moscow","uaClientHints":{"Sec-CH-Prefers-Color-Scheme":"\"dark\"","Sec-CH-Prefers-Reduced-Data":"\"no-preference\"","Sec-CH-Prefers-Reduced-Motion":"\"no-preference\"","Sec-CH-Prefers-Reduced-Transparency":"\"no-preference\"","Sec-CH-UA":"\"Chromium\";v=\"146\", \"Not-A.Brand\";v=\"24\", \"Google Chrome\";v=\"146\"","Sec-CH-UA-Arch":"\"x86\"","Sec-CH-UA-Bitness":"\"64\"","Sec-CH-UA-Form-Factors":"\"Desktop\"","Sec-CH-UA-Full-Version":"\"146.0.7275.189\"","Sec-CH-UA-Full-Version-List":"\"Chromium\";v=\"146.0.7275.189\", \"Not-A.Brand\";v=\"24.0.0.0\", \"Google Chrome\";v=\"146.0.7275.189\"","Sec-CH-UA-Mobile":"?0","Sec-CH-UA-Model":"\"\"","Sec-CH-UA-Platform":"\"Windows\"","Sec-CH-UA-Platform-Version":"\"15.0.0\"","Sec-CH-UA-WoW64":"?0"},"uaPlatform":"Windows","uaPlatformVersion":"15.0.0","userAgent":"Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/146.0.0.0 Safari/537.36","vendor":"Google Inc.","vendorSub":"","webdriver":false,"webglExtensions":["ANGLE_instanced_arrays","EXT_blend_minmax","EXT_clip_control","EXT_color_buffer_half_float","EXT_depth_clamp","EXT_disjoint_timer_query","EXT_float_blend","EXT_frag_depth","EXT_polygon_offset_clamp","EXT_sRGB","EXT_shader_texture_lod","EXT_texture_compression_bptc","EXT_texture_compression_rgtc","EXT_texture_filter_anisotropic","EXT_texture_mirror_clamp_to_edge","KHR_parallel_shader_compile","OES_element_index_uint","OES_fbo_render_mipmap","OES_standard_derivatives","OES_texture_float","OES_texture_float_linear","OES_texture_half_float","OES_texture_half_float_linear","OES_vertex_array_object","WEBGL_blend_func_extended","WEBGL_color_buffer_float","WEBGL_compressed_texture_s3tc","WEBGL_compressed_texture_s3tc_srgb","WEBGL_debug_renderer_info","WEBGL_debug_shaders","WEBGL_depth_texture","WEBGL_draw_buffers","WEBGL_lose_context","WEBGL_multi_draw","WEBGL_polygon_mode"],"webglParams":{"ALIASED_LINE_WIDTH_RANGE":[1,1],"ALIASED_POINT_SIZE_RANGE":[1,1024],"ALPHA_BITS":8,"BLUE_BITS":8,"COMPRESSED_TEXTURE_FORMATS":[],"DEPTH_BITS":24,"GREEN_BITS":8,"MAX_COMBINED_TEXTURE_IMAGE_UNITS":32,"MAX_CUBE_MAP_TEXTURE_SIZE":16384,"MAX_FRAGMENT_UNIFORM_VECTORS":1024,"MAX_RENDERBUFFER_SIZE":16384,"MAX_TEXTURE_IMAGE_UNITS":16,"MAX_TEXTURE_MAX_ANISOTROPY":16,"MAX_TEXTURE_SIZE":16384,"MAX_VARYING_VECTORS":30,"MAX_VERTEX_ATTRIBS":16,"MAX_VERTEX_TEXTURE_IMAGE_UNITS":16,"MAX_VERTEX_UNIFORM_VECTORS":4096,"MAX_VIEWPORT_DIMS":[32767,32767],"RED_BITS":8,"RENDERER":"WebKit WebGL","SAMPLES":4,"SAMPLE_BUFFERS":1,"SHADING_LANGUAGE_VERSION":"WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)","STENCIL_BITS":0,"SUBPIXEL_BITS":4,"UNMASKED_RENDERER_WEBGL":"ANGLE (Intel, Intel(R) Iris(R) Xe Graphics (0x00009A49) Direct3D11 vs_5_0 ps_5_0, D3D11)","UNMASKED_VENDOR_WEBGL":"Google Inc. (Intel)","VENDOR":"WebKit","VERSION":"WebGL 1.0 (OpenGL ES 2.0 Chromium)"},"webglRenderer":"ANGLE (Intel, Intel(R) Iris(R) Xe Graphics (0x00009A49) Direct3D11 vs_5_0 ps_5_0, D3D11)","webglVendor":"Google Inc. (Intel)"}"#;

fn parse_profile() -> Option<DeviceProfile> {
    let raw = match std::env::var("FASTINK_DEVICE_PROFILE") {
        Ok(raw) if !raw.trim().is_empty() => raw,
        _ => DEFAULT_DEVICE_PROFILE_JSON.to_string(),
    };
    let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let screen = value.get("screen").cloned().unwrap_or(serde_json::Value::Null);
    let languages = value
        .get("languages")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row.as_str().map(str::to_string))
                .collect::<Vec<_>>()
        })
        .filter(|rows| !rows.is_empty())
        .unwrap_or_else(|| vec![json_str(&value, "language")]);
    let do_not_track = match value.get("doNotTrack") {
        Some(serde_json::Value::String(text)) => Some(text.clone()),
        _ => None,
    };
    let fonts = value
        .get("fonts")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row.as_str().map(str::to_string))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let seed_number = |keys: &[&str]| -> f64 {
        keys.iter()
            .find_map(|key| value.get(*key).and_then(serde_json::Value::as_f64))
            .unwrap_or(0.0)
    };
    let seed_value = json_f64(&value, "fingerprintSeed");
    let ua_platform_name = json_str(&value, "uaPlatform");
    let os_hint = match ua_platform_name.to_ascii_lowercase().as_str() {
        "macos" => Some("macos"),
        "linux" => Some("linux"),
        "windows" => Some("windows"),
        _ => None,
    };
    // Fallback: the same seed through the device-profile crate, so a field
    // missing from an older FASTINK_DEVICE_PROFILE still resolves to the
    // distribution value that belongs to this machine.
    let fallback = if seed_value > 0.0 {
        ::device_profile::DeviceProfile::from_seed(seed_value as u64, os_hint).ok()
    } else {
        None
    };
    let fb = fallback.as_ref();

    let connection = value.get("connection");
    let connection_effective_type = connection
        .and_then(|c| c.get("effective_type"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
        .or_else(|| fb.map(|p| p.connection.effective_type.clone()))
        .unwrap_or_else(|| "4g".to_string());
    let connection_downlink = connection
        .and_then(|c| c.get("downlink"))
        .and_then(serde_json::Value::as_f64)
        .or_else(|| fb.map(|p| p.connection.downlink))
        .unwrap_or(10.0);
    let connection_rtt = connection
        .and_then(|c| c.get("rtt"))
        .and_then(serde_json::Value::as_f64)
        .or_else(|| fb.map(|p| p.connection.rtt as f64))
        .unwrap_or(50.0);
    let connection_save_data = connection
        .and_then(|c| c.get("save_data"))
        .and_then(serde_json::Value::as_bool)
        .or_else(|| fb.map(|p| p.connection.save_data))
        .unwrap_or(false);

    let permissions = value.get("permissions");
    let permission_field = |key: &str| -> String {
        permissions
            .and_then(|p| p.get(key))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("prompt")
            .to_string()
    };
    let permission_geolocation = permission_field("geolocation");
    let permission_notifications = permission_field("notifications");
    let permission_camera = permission_field("camera");
    let permission_microphone = permission_field("microphone");
    let permission_clipboard_read = permission_field("clipboard_read");

    let media = value
        .get("media_devices")
        .or_else(|| value.get("mediaDevices"));
    let media_count = |key: &str, fallback_value: u32| -> u32 {
        media
            .and_then(|m| m.get(key))
            .and_then(serde_json::Value::as_u64)
            .map(|v| v as u32)
            .unwrap_or(fallback_value)
    };
    let media_audio_input = media_count(
        "audioinput",
        fb.map(|p| p.media_devices.audioinput).unwrap_or(2),
    );
    let media_audio_output = media_count(
        "audiooutput",
        fb.map(|p| p.media_devices.audiooutput).unwrap_or(1),
    );
    let media_video_input = media_count(
        "videoinput",
        fb.map(|p| p.media_devices.videoinput).unwrap_or(1),
    );
    let media_labels_hidden = media
        .and_then(|m| m.get("labels_hidden"))
        .and_then(serde_json::Value::as_bool)
        .or_else(|| fb.map(|p| p.media_devices.labels_hidden))
        .unwrap_or(true);

    let storage = value.get("storage");
    let storage_quota_mb = storage
        .and_then(|s| s.get("quota_mb"))
        .and_then(serde_json::Value::as_f64)
        .or_else(|| fb.map(|p| p.storage.quota_mb as f64))
        .unwrap_or(10240.0);
    let storage_usage = storage
        .and_then(|s| s.get("usage"))
        .and_then(serde_json::Value::as_f64)
        .or_else(|| fb.map(|p| p.storage.usage as f64))
        .unwrap_or(0.0);
    let storage_persisted = storage
        .and_then(|s| s.get("persisted"))
        .and_then(serde_json::Value::as_bool)
        .or_else(|| fb.map(|p| p.storage.persisted))
        .unwrap_or(false);

    let intl = value.get("intl");
    let intl_field = |key: &str| -> Option<String> {
        intl.and_then(|i| i.get(key))
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    };
    let locale_value = json_str(&value, "locale");
    let timezone_value = json_str(&value, "timezone");
    let intl_locale = intl_field("locale")
        .filter(|v| !v.is_empty())
        .or_else(|| (!locale_value.is_empty()).then(|| locale_value.clone()))
        .unwrap_or_else(|| "en-US".to_string());
    let intl_calendar = intl_field("calendar")
        .or_else(|| fb.map(|p| p.intl.calendar.clone()))
        .unwrap_or_else(|| "gregory".to_string());
    let intl_numbering_system = intl_field("numbering_system")
        .or_else(|| fb.map(|p| p.intl.numbering_system.clone()))
        .unwrap_or_else(|| "latn".to_string());
    let intl_hour_cycle = intl_field("hour_cycle")
        .or_else(|| fb.map(|p| p.intl.hour_cycle.clone()))
        .unwrap_or_else(|| "h23".to_string());
    let intl_collation = intl_field("collation")
        .or_else(|| fb.map(|p| p.intl.collation.clone()))
        .unwrap_or_else(|| "default".to_string());
    let intl_time_zone = intl_field("time_zone")
        .filter(|v| !v.is_empty())
        .or_else(|| fb.map(|p| p.intl.time_zone.clone()).filter(|v| !v.is_empty()))
        .or_else(|| (!timezone_value.is_empty()).then(|| timezone_value.clone()))
        .unwrap_or_else(|| "UTC".to_string());

    let mut plugins = parse_plugin_list(value.get("plugins"));
    if plugins.is_empty() {
        plugins = fb
            .map(|p| {
                p.plugins
                    .iter()
                    .map(|pl| PluginData {
                        name: pl.name.clone(),
                        filename: pl.filename.clone(),
                        description: pl.description.clone(),
                        mime_types: pl
                            .mime_types
                            .iter()
                            .map(|m| MimeData {
                                mime_type: m.mime_type.clone(),
                                suffixes: m.suffixes.clone(),
                                description: m.description.clone(),
                            })
                            .collect(),
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
    }
    let mut mime_types = parse_mime_list(value.get("mimeTypes").or_else(|| value.get("mime_types")));
    if mime_types.is_empty() {
        mime_types = fb
            .map(|p| {
                p.mime_types
                    .iter()
                    .map(|m| MimeData {
                        mime_type: m.mime_type.clone(),
                        suffixes: m.suffixes.clone(),
                        description: m.description.clone(),
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
    }

    let battery = value.get("battery");
    let battery_charging = battery
        .and_then(|b| b.get("charging"))
        .and_then(serde_json::Value::as_bool)
        .or_else(|| fb.map(|p| p.battery.charging))
        .unwrap_or(true);
    let battery_charging_time = battery
        .and_then(|b| b.get("charging_time"))
        .and_then(serde_json::Value::as_f64)
        .or_else(|| fb.map(|p| p.battery.charging_time))
        .unwrap_or(0.0);
    let battery_discharging_time = match battery.and_then(|b| b.get("discharging_time")) {
        Some(serde_json::Value::Number(number)) => number.as_f64(),
        _ => fb.and_then(|p| p.battery.discharging_time),
    };
    let battery_level = battery
        .and_then(|b| b.get("level"))
        .and_then(serde_json::Value::as_f64)
        .or_else(|| fb.map(|p| p.battery.level))
        .unwrap_or(1.0);

    let mut speech_voices = parse_voice_list(
        value
            .get("speechVoices")
            .or_else(|| value.get("speech_voices")),
    );
    if speech_voices.is_empty() {
        speech_voices = fb
            .map(|p| {
                p.speech_voices
                    .iter()
                    .map(|v| VoiceData {
                        name: v.name.clone(),
                        lang: v.lang.clone(),
                        local_service: v.local_service,
                        default_voice: v.default,
                        voice_uri: v.voice_uri.clone(),
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
    }

    let device_memory_value = json_f64(&value, "deviceMemory");
    let device_memory = if device_memory_value > 0.0 {
        device_memory_value
    } else {
        fb.map(|p| p.device_memory as f64).unwrap_or(8.0)
    };
    let hardware_concurrency_value = json_f64(&value, "hardwareConcurrency");
    let hardware_concurrency = if hardware_concurrency_value > 0.0 {
        hardware_concurrency_value
    } else {
        fb.map(|p| p.hw_concurrency as f64).unwrap_or(4.0)
    };
    Some(DeviceProfile {
        user_agent: json_str(&value, "userAgent"),
        app_version: json_str(&value, "appVersion"),
        app_name: json_str(&value, "appName"),
        app_code_name: json_str(&value, "appCodeName"),
        platform: json_str(&value, "platform"),
        product: json_str(&value, "product"),
        product_sub: json_str(&value, "productSub"),
        vendor: json_str(&value, "vendor"),
        vendor_sub: json_str(&value, "vendorSub"),
        language: json_str(&value, "language"),
        languages,
        hardware_concurrency,
        device_memory,
        max_touch_points: json_f64(&value, "maxTouchPoints"),
        webdriver: json_bool(&value, "webdriver"),
        cookie_enabled: json_bool(&value, "cookieEnabled"),
        on_line: json_bool(&value, "onLine"),
        pdf_viewer_enabled: json_bool(&value, "pdfViewerEnabled"),
        do_not_track,
        ua_platform: ua_platform_name,
        ua_platform_version: json_str(&value, "uaPlatformVersion"),
        locale: locale_value,
        timezone: timezone_value,
        screen_width: json_f64(&screen, "width"),
        screen_height: json_f64(&screen, "height"),
        screen_avail_width: json_f64(&screen, "availWidth"),
        screen_avail_height: json_f64(&screen, "availHeight"),
        screen_avail_left: json_f64(&screen, "availLeft"),
        screen_avail_top: json_f64(&screen, "availTop"),
        screen_color_depth: json_f64(&screen, "colorDepth"),
        screen_pixel_depth: json_f64(&screen, "pixelDepth"),
        dpr: json_f64(&screen, "dpr"),
        seed: seed_value,
        fonts,
        audio_noise_seed: seed_number(&["audio_noise_seed", "audio_seed", "audioNoiseSeed"]),
        canvas_noise_seed: seed_number(&["canvas_noise_seed", "canvas_seed", "canvasNoiseSeed"]),
        connection_effective_type,
        connection_downlink,
        connection_rtt,
        connection_save_data,
        permission_geolocation,
        permission_notifications,
        permission_camera,
        permission_microphone,
        permission_clipboard_read,
        media_audio_input,
        media_audio_output,
        media_video_input,
        media_labels_hidden,
        storage_quota_mb,
        storage_usage,
        storage_persisted,
        intl_locale,
        intl_calendar,
        intl_numbering_system,
        intl_hour_cycle,
        intl_collation,
        intl_time_zone,
        plugins,
        mime_types,
        battery_charging,
        battery_charging_time,
        battery_discharging_time,
        battery_level,
        speech_voices,
        webgl_vendor: json_str(&value, "webglVendor"),
        webgl_renderer: json_str(&value, "webglRenderer"),
    })
}

/// The profile handed to this process, if any.
pub fn profile() -> Option<&'static DeviceProfile> {
    PROFILE.get_or_init(parse_profile).as_ref()
}

/// One Client Hint from `FASTINK_DEVICE_PROFILE.uaClientHints`: the single
/// source of truth the device profile generates together with the UA, so the
/// page, the wire headers and `getHighEntropyValues` report the same values.
fn ua_hint(key: &str) -> Option<String> {
    static HINTS: OnceLock<Option<serde_json::Map<String, serde_json::Value>>> = OnceLock::new();
    let map = HINTS.get_or_init(|| {
        let raw = std::env::var("FASTINK_DEVICE_PROFILE").ok()?;
        let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
        value
            .get("uaClientHints")
            .and_then(serde_json::Value::as_object)
            .cloned()
    });
    map.as_ref()
        .and_then(|hints| hints.get(key))
        .and_then(serde_json::Value::as_str)
        .map(|raw| raw.trim_matches('"').to_string())
}

fn ua_brand_pairs(value: &str) -> Vec<::device_profile::native_bindings::UaBrand> {
    value
        .split(',')
        .filter_map(|part| {
            let part = part.trim();
            let mut pieces = part.split(";v=");
            let brand = pieces.next()?.trim().trim_matches('"').to_string();
            let version = pieces.next()?.trim().trim_matches('"').to_string();
            Some(::device_profile::native_bindings::UaBrand { brand, version })
        })
        .collect()
}

/// Locale / timezone the engine should use for this process.
pub fn locale_and_timezone() -> Option<(&'static str, &'static str)> {
    profile().map(|p| (p.locale.as_str(), p.timezone.as_str()))
}

/// Locale, timezone and language list of the profile, as `'static` slices for
/// the browser context's Accept-Language header and page globals.
pub fn identity() -> Option<(&'static str, &'static str, &'static [&'static str])> {
    static LEAKED: OnceLock<Option<(&'static str, &'static str, &'static [&'static str])>> =
        OnceLock::new();
    *LEAKED.get_or_init(|| {
        let profile = profile()?;
        let locale: &'static str = Box::leak(profile.locale.clone().into_boxed_str());
        let timezone: &'static str = Box::leak(profile.timezone.clone().into_boxed_str());
        let languages: Vec<&'static str> = profile
            .languages
            .iter()
            .map(|language| &*Box::leak(language.clone().into_boxed_str()))
            .collect();
        Some((locale, timezone, Box::leak(languages.into_boxed_slice())))
    })
}

fn global_value<'s>(scope: &mut v8::PinScope<'s, '_>, name: &str) -> Option<v8::Local<'s, v8::Value>> {
    let key = v8::String::new(scope, name)?;
    let global = scope.get_current_context().global(scope);
    global.get(scope, key.into())
}

fn throw_illegal(scope: &mut v8::PinScope<'_, '_>) {
    if let Some(message) = v8::String::new(scope, "Illegal invocation") {
        let error = v8::Exception::type_error(scope, message);
        scope.throw_exception(error);
    }
}

fn brand_key<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    ctor_name: &str,
) -> Option<v8::Local<'s, v8::Private>> {
    let key = v8::String::new(scope, &format!("obscura.{ctor_name}.brand"))?;
    Some(v8::Private::for_api(scope, Some(key)))
}

fn brand_object<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, ctor_name: &str) -> bool {
    let Some(key) = brand_key(scope, ctor_name) else { return false };
    object.set_private(scope, key, v8::Boolean::new(scope, true).into()).unwrap_or(false)
}

fn check_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    this: v8::Local<'s, v8::Object>,
    ctor_name: &str,
) -> bool {
    // WebIDL brand checks reject a Proxy wrapper and plain objects that only
    // inherit from the interface prototype: Chrome throws `Illegal invocation`
    // for `getter.call(new Proxy(navigator, {}))` and
    // `getter.call(Object.create(Navigator.prototype))`.
    let receiver: v8::Local<v8::Value> = this.into();
    if receiver.is_proxy() {
        return false;
    }
    let Some(brand) = brand_key(scope, ctor_name) else { return false };
    if this.has_private(scope, brand) != Some(true) {
        return false;
    }
    let global = scope.get_current_context().global(scope);
    let Some(key) = v8::String::new(scope, ctor_name) else { return false };
    let Some(ctor) = global.get(scope, key.into()) else { return false };
    let Ok(ctor) = v8::Local::<v8::Object>::try_from(ctor) else { return false };
    let Some(proto_key) = v8::String::new(scope, "prototype") else { return false };
    let Some(proto) = ctor.get(scope, proto_key.into()) else { return false };
    let Ok(proto) = v8::Local::<v8::Object>::try_from(proto) else { return false };
    let mut current: Option<v8::Local<v8::Value>> = Some(receiver);
    while let Some(object) = current {
        if object == v8::Local::<v8::Value>::from(proto) {
            // The prototype itself is not an instance: WebIDL accessors throw
            // `TypeError: Illegal invocation` when read off the interface
            // prototype (Chrome does the same, and CreepJS checks for it).
            return object != receiver;
        }
        let Some(obj) = v8::Local::<v8::Object>::try_from(object).ok() else { return false };
        current = obj.get_prototype(scope);
    }
    false
}

fn set_string<'s>(scope: &mut v8::PinScope<'s, '_>, mut rv: v8::ReturnValue<'s, v8::Value>, text: &str) {
    if let Some(value) = v8::String::new(scope, text) {
        rv.set(value.into());
    }
}

fn define_getter(
    scope: &mut v8::PinScope<'_, '_>,
    define_property: v8::Local<v8::Function>,
    target: v8::Local<v8::Object>,
    name: &str,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let template = v8::FunctionTemplate::builder(callback).build(scope);
    let Some(getter) = template.get_function(scope) else { return };
    if let Some(function_name) = v8::String::new(scope, &format!("get {name}")) {
        getter.set_name(function_name);
    }
    let descriptor = v8::Object::new(scope);
    let Some(key) = v8::String::new(scope, "get") else { return };
    descriptor.set(scope, key.into(), getter.into());
    let Some(key) = v8::String::new(scope, "enumerable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(key) = v8::String::new(scope, "configurable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(name_key) = v8::String::new(scope, name) else { return };
    let global = scope.get_current_context().global(scope);
    let arguments = [target.into(), name_key.into(), descriptor.into()];
    define_property.call(scope, global.into(), &arguments);
}

fn define_native_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    define_property: v8::Local<'s, v8::Function>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    is_getter: bool,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
    data: v8::Local<'s, v8::Value>,
) {
    let template = v8::FunctionTemplate::builder(callback).data(data).build(scope);
    let Some(function) = template.get_function(scope) else { return };
    let function_name = if is_getter { format!("get {name}") } else { name.to_string() };
    if let Some(text) = v8::String::new(scope, &function_name) {
        function.set_name(text);
    }
    let descriptor = v8::Object::new(scope);
    let Some(key) = v8::String::new(scope, if is_getter { "get" } else { "value" }) else { return };
    descriptor.set(scope, key.into(), function.into());
    if !is_getter {
        let Some(key) = v8::String::new(scope, "writable") else { return };
        descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    }
    let Some(key) = v8::String::new(scope, "enumerable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(key) = v8::String::new(scope, "configurable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(name_key) = v8::String::new(scope, name) else { return };
    let global = scope.get_current_context().global(scope);
    let arguments = [target.into(), name_key.into(), descriptor.into()];
    define_property.call(scope, global.into(), &arguments);
}

fn define_native_getter_with_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    define_property: v8::Local<'s, v8::Function>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    data: v8::Local<'s, v8::Value>,
) {
    define_native_member(scope, define_property, target, name, true, nav_member_getter, data);
}

fn define_native_value_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    define_property: v8::Local<'s, v8::Function>,
    target: v8::Local<'s, v8::Object>,
    name: &str,
    value: v8::Local<'s, v8::Value>,
) {
    let descriptor = v8::Object::new(scope);
    let Some(key) = v8::String::new(scope, "value") else { return };
    descriptor.set(scope, key.into(), value);
    let Some(key) = v8::String::new(scope, "writable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(key) = v8::String::new(scope, "enumerable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(key) = v8::String::new(scope, "configurable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(name_key) = v8::String::new(scope, name) else { return };
    let global = scope.get_current_context().global(scope);
    let arguments = [target.into(), name_key.into(), descriptor.into()];
    define_property.call(scope, global.into(), &arguments);
}

fn define_accessor_pair(
    scope: &mut v8::PinScope<'_, '_>,
    define_property: v8::Local<v8::Function>,
    target: v8::Local<v8::Object>,
    name: &str,
    getter_cb: impl v8::MapFnTo<v8::FunctionCallback>,
    setter_cb: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let getter_template = v8::FunctionTemplate::builder(getter_cb).build(scope);
    let Some(getter) = getter_template.get_function(scope) else { return };
    let setter_template = v8::FunctionTemplate::builder(setter_cb).build(scope);
    let Some(setter) = setter_template.get_function(scope) else { return };
    if let Some(text) = v8::String::new(scope, &format!("get {name}")) {
        getter.set_name(text);
    }
    if let Some(text) = v8::String::new(scope, &format!("set {name}")) {
        setter.set_name(text);
    }
    let descriptor = v8::Object::new(scope);
    let Some(key) = v8::String::new(scope, "get") else { return };
    descriptor.set(scope, key.into(), getter.into());
    let Some(key) = v8::String::new(scope, "set") else { return };
    descriptor.set(scope, key.into(), setter.into());
    let Some(key) = v8::String::new(scope, "enumerable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(key) = v8::String::new(scope, "configurable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(name_key) = v8::String::new(scope, name) else { return };
    let global = scope.get_current_context().global(scope);
    let arguments = [target.into(), name_key.into(), descriptor.into()];
    define_property.call(scope, global.into(), &arguments);
}

fn define_native_function(
    scope: &mut v8::PinScope<'_, '_>,
    define_property: v8::Local<v8::Function>,
    target: v8::Local<v8::Object>,
    name: &str,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let template = v8::FunctionTemplate::builder(callback).build(scope);
    let Some(function) = template.get_function(scope) else { return };
    if let Some(text) = v8::String::new(scope, name) {
        function.set_name(text);
    }
    let descriptor = v8::Object::new(scope);
    let Some(key) = v8::String::new(scope, "value") else { return };
    descriptor.set(scope, key.into(), function.into());
    let Some(key) = v8::String::new(scope, "writable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(key) = v8::String::new(scope, "enumerable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(key) = v8::String::new(scope, "configurable") else { return };
    descriptor.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    let Some(name_key) = v8::String::new(scope, name) else { return };
    let global = scope.get_current_context().global(scope);
    let arguments = [target.into(), name_key.into(), descriptor.into()];
    define_property.call(scope, global.into(), &arguments);
}

// ---- NetworkInformation (navigator.connection) --------------------------
//
// Moved out of the JavaScript bootstrap: the constructor, prototype getters
// and methods are V8 API functions, so Function.prototype.toString reports
// [native code], Object.getOwnPropertyDescriptor shows enumerable accessors,
// and calling a getter on a forged receiver throws Illegal invocation.

fn connection_downlink() -> f64 {
    if let Some(profile) = profile() {
        if profile.connection_downlink > 0.0 {
            return profile.connection_downlink;
        }
    }
    const POOL: [f64; 6] = [1.5, 2.3, 3.4, 5.0, 7.5, 10.0];
    POOL[(fingerprint_seed() as usize) % POOL.len()]
}

fn connection_rtt() -> f64 {
    if let Some(profile) = profile() {
        if profile.connection_rtt > 0.0 {
            return profile.connection_rtt;
        }
    }
    const POOL: [f64; 4] = [25.0, 50.0, 75.0, 100.0];
    POOL[((fingerprint_seed() as usize) / 7) % POOL.len()]
}

fn ni_illegal_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(message) = v8::String::new(scope, "Illegal constructor") {
        let error = v8::Exception::type_error(scope, message);
        scope.throw_exception(error);
    }
}

macro_rules! ni_number_getter {
    ($fn_name:ident, $value:expr) => {
        fn $fn_name<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            mut rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            if !check_receiver(scope, args.this(), "NetworkInformation") {
                throw_illegal(scope);
                return;
            }
            let value: f64 = $value;
            rv.set(v8::Number::new(scope, value).into());
        }
    };
}

macro_rules! ni_bool_getter {
    ($fn_name:ident, $value:expr) => {
        fn $fn_name<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            mut rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            if !check_receiver(scope, args.this(), "NetworkInformation") {
                throw_illegal(scope);
                return;
            }
            rv.set(v8::Boolean::new(scope, $value).into());
        }
    };
}

ni_number_getter!(ni_downlink, connection_downlink());
ni_number_getter!(ni_downlink_max, f64::INFINITY);
ni_number_getter!(ni_rtt, connection_rtt());

fn ni_save_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "NetworkInformation") {
        throw_illegal(scope);
        return;
    }
    let value = profile().map_or(false, |p| p.connection_save_data);
    rv.set(v8::Boolean::new(scope, value).into());
}

fn ni_effective_type<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "NetworkInformation") {
        throw_illegal(scope);
        return;
    }
    let value = profile()
        .map(|p| p.connection_effective_type.clone())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "4g".to_string());
    if let Some(text) = v8::String::new(scope, &value) {
        rv.set(text.into());
    }
}

fn ni_type<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "NetworkInformation") {
        throw_illegal(scope);
        return;
    }
    if let Some(text) = v8::String::new(scope, "wifi") {
        rv.set(text.into());
    }
}

fn ni_null_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "NetworkInformation") {
        throw_illegal(scope);
        return;
    }
    rv.set(v8::null(scope).into());
}

fn ni_null_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "NetworkInformation") {
        throw_illegal(scope);
    }
}

fn ni_add_listener<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(message) = v8::String::new(scope, "Illegal invocation") {
        let _ = message;
    }
}

fn ni_dispatch<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    rv.set(v8::Boolean::new(scope, true).into());
}

fn install_network_information(scope: &mut v8::PinScope<'_, '_>) {
    let Some(object_key) = v8::String::new(scope, "Object") else { return };
    let global = scope.get_current_context().global(scope);
    let Some(object_ctor) = global.get(scope, object_key.into()) else { return };
    let Ok(object_ctor) = v8::Local::<v8::Object>::try_from(object_ctor) else { return };
    let Some(define_key) = v8::String::new(scope, "defineProperty") else { return };
    let Some(define_property) = object_ctor.get(scope, define_key.into()) else { return };
    let Ok(define_property) = v8::Local::<v8::Function>::try_from(define_property) else { return };

    let template = v8::FunctionTemplate::builder(ni_illegal_constructor).build(scope);
    let Some(class_name) = v8::String::new(scope, "NetworkInformation") else { return };
    template.set_class_name(class_name);
    let Some(ctor) = template.get_function(scope) else { return };
    ctor.set_name(class_name);
    let Some(proto_key) = v8::String::new(scope, "prototype") else { return };
    let Some(proto_value) = ctor.get(scope, proto_key.into()) else { return };
    let Ok(proto) = v8::Local::<v8::Object>::try_from(proto_value) else { return };
    let symbol = v8::Symbol::get_to_string_tag(scope);
    proto.set(scope, symbol.into(), class_name.into());
    define_getter(scope, define_property, proto, "downlink", ni_downlink);
    define_getter(scope, define_property, proto, "downlinkMax", ni_downlink_max);
    define_getter(scope, define_property, proto, "effectiveType", ni_effective_type);
    define_getter(scope, define_property, proto, "rtt", ni_rtt);
    define_getter(scope, define_property, proto, "saveData", ni_save_data);
    define_getter(scope, define_property, proto, "type", ni_type);
    define_accessor_pair(scope, define_property, proto, "onchange", ni_null_getter, ni_null_setter);
    define_accessor_pair(scope, define_property, proto, "ontypechange", ni_null_getter, ni_null_setter);
    define_native_function(scope, define_property, proto, "addEventListener", ni_add_listener);
    define_native_function(scope, define_property, proto, "removeEventListener", ni_add_listener);
    define_native_function(scope, define_property, proto, "dispatchEvent", ni_dispatch);

    global.set(scope, class_name.into(), ctor.into());
    let instance = v8::Object::new(scope);
    if instance.set_prototype(scope, proto.into()) != Some(true) {
        return;
    }
    brand_object(scope, instance, "NetworkInformation");
    if let Some(key) = v8::String::new(scope, "__obscura_connection") {
        global.set(scope, key.into(), instance.into());
    }
}

fn nav_interface_tag(name: &str) -> Option<&'static str> {
    Some(match name {
        "scheduling" => "Scheduling",
        "userActivation" => "UserActivation",
        "geolocation" => "Geolocation",
        "webkitTemporaryStorage" | "webkitPersistentStorage" => "DeprecatedStorageQuota",
        "windowControlsOverlay" => "WindowControlsOverlay",
        "protectedAudience" => "ProtectedAudience",
        "keyboard" => "Keyboard",
        "managed" => "NavigatorManagedData",
        "virtualKeyboard" => "VirtualKeyboard",
        "wakeLock" => "WakeLock",
        "locks" => "LockManager",
        "gpu" => "GPU",
        "login" => "NavigatorLogin",
        "ink" => "Ink",
        "devicePosture" => "DevicePosture",
        "hid" => "HID",
        "mediaSession" => "MediaSession",
        "presentation" => "Presentation",
        "serial" => "Serial",
        "usb" => "USB",
        "xr" => "XRSystem",
        "storageBuckets" => "StorageBucketManager",
        "mediaDevices" => "MediaDevices",
        "clipboard" => "Clipboard",
        "credentials" => "CredentialsContainer",
        "mediaCapabilities" => "MediaCapabilities",
        "permissions" => "Permissions",
        "storage" => "StorageManager",
        "serviceWorker" => "ServiceWorkerContainer",
        "connection" => "NetworkInformation",
        _ => return None,
    })
}

fn nav_stub_value<'s>(scope: &mut v8::PinScope<'s, '_>, name: &str) -> v8::Local<'s, v8::Value> {
    match name {
        "cpuPerformance" => {
            let cores = profile().map_or(4.0, |p| {
                if p.hardware_concurrency > 0.0 { p.hardware_concurrency } else { 4.0 }
            });
            return v8::Number::new(scope, cores).into();
        }
        "deprecatedRunAdAuctionEnforcesKAnonymity" => {
            return v8::Boolean::new(scope, false).into();
        }
        _ => {}
    }
    let object = v8::Object::new(scope);
    if let Some(tag) = nav_interface_tag(name) {
        if let Some(text) = v8::String::new(scope, tag) {
            let symbol = v8::Symbol::get_to_string_tag(scope);
            object.set(scope, v8::Local::<v8::Value>::from(symbol), text.into());
        }
    }
    object.into()
}

fn nav_member_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    rv.set(args.data());
}

fn nav_resolve_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let promise = global_value(scope, "Promise")?;
    let promise = v8::Local::<v8::Object>::try_from(promise).ok()?;
    let key = v8::String::new(scope, "resolve")?;
    let resolve = promise.get(scope, key.into())?;
    let resolve = v8::Local::<v8::Function>::try_from(resolve).ok()?;
    resolve.call(scope, promise.into(), &[value])
}

fn nav_member_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let name = match v8::Local::<v8::String>::try_from(args.data()) {
        Ok(text) => text.to_rust_string_lossy(scope),
        Err(_) => String::new(),
    };
    match name.as_str() {
        "getGamepads" => {
            let array = v8::Array::new(scope, 4);
            for index in 0..4 {
                array.set_index(scope, index, v8::null(scope).into());
            }
            rv.set(array.into());
        }
        "javaEnabled" | "vibrate" | "canLoadAdAuctionFencedFrame" => {
            rv.set(v8::Boolean::new(scope, false).into());
        }
        "sendBeacon" => {
            rv.set(v8::Boolean::new(scope, true).into());
        }
        "adAuctionComponents" => {
            rv.set(v8::Array::new(scope, 0).into());
        }
        "getBattery" => {
            let battery = nav_stub_value(scope, "battery");
            if let Some(promise) = nav_resolve_promise(scope, battery) {
                rv.set(promise);
            }
        }
        "getUserMedia"
        | "webkitGetUserMedia"
        | "requestMIDIAccess"
        | "requestMediaKeySystemAccess"
        | "getInstalledRelatedApps"
        | "getInterestGroupAdAuctionData"
        | "createAuctionNonce"
        | "runAdAuction"
        | "deprecatedURNToURL"
        | "joinAdInterestGroup"
        | "leaveAdInterestGroup"
        | "updateAdInterestGroups"
        | "clearOriginJoinedAdInterestGroups"
        | "setAppBadge"
        | "clearAppBadge" => {
            if let Some(promise) = nav_resolve_promise(scope, v8::undefined(scope).into()) {
                rv.set(promise);
            }
        }
        "deprecatedReplaceInURN" => {
            if let Some(text) = v8::String::new(scope, "") {
                rv.set(text.into());
            }
        }
        _ => {}
    }
}

macro_rules! string_getter {
    ($fn_name:ident, $ctor:literal, $field:ident) => {
        fn $fn_name<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            mut rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            if !check_receiver(scope, args.this(), $ctor) {
                throw_illegal(scope);
                return;
            }
            let Some(profile) = profile() else { return };
            let text = profile.$field.clone();
            set_string(scope, rv, &text);
        }
    };
}

macro_rules! number_getter {
    ($fn_name:ident, $ctor:literal, $field:ident) => {
        fn $fn_name<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            mut rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            if !check_receiver(scope, args.this(), $ctor) {
                throw_illegal(scope);
                return;
            }
            let Some(profile) = profile() else { return };
            rv.set(v8::Number::new(scope, profile.$field).into());
        }
    };
}

macro_rules! bool_getter {
    ($fn_name:ident, $ctor:literal, $field:ident) => {
        fn $fn_name<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            mut rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            if !check_receiver(scope, args.this(), $ctor) {
                throw_illegal(scope);
                return;
            }
            let Some(profile) = profile() else { return };
            rv.set(v8::Boolean::new(scope, profile.$field).into());
        }
    };
}

string_getter!(nav_app_code_name, "Navigator", app_code_name);
string_getter!(nav_app_name, "Navigator", app_name);
string_getter!(nav_product, "Navigator", product);
string_getter!(nav_product_sub, "Navigator", product_sub);
string_getter!(nav_vendor, "Navigator", vendor);
string_getter!(nav_vendor_sub, "Navigator", vendor_sub);
number_getter!(nav_max_touch_points, "Navigator", max_touch_points);
bool_getter!(nav_webdriver, "Navigator", webdriver);
bool_getter!(nav_cookie_enabled, "Navigator", cookie_enabled);
bool_getter!(nav_on_line, "Navigator", on_line);
bool_getter!(nav_pdf_viewer_enabled, "Navigator", pdf_viewer_enabled);

fn nav_user_agent<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    if let Some(value) = global_value(scope, "__obscura_ua") {
        if value.is_string() {
            rv.set(value);
            return;
        }
    }
    let Some(profile) = profile() else { return };
    let text = profile.user_agent.clone();
    set_string(scope, rv, &text);
}

fn nav_app_version<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    if let Some(value) = global_value(scope, "__obscura_ua") {
        if let Some(s) = value.to_string(scope) {
            let text = s.to_rust_string_lossy(scope);
            if let Some(rest) = text.strip_prefix("Mozilla/") {
                set_string(scope, rv, rest);
                return;
            }
        }
    }
    let Some(profile) = profile() else { return };
    let text = profile.app_version.clone();
    set_string(scope, rv, &text);
}

fn nav_platform<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    if let Some(value) = global_value(scope, "__obscura_platform") {
        if value.is_string() {
            rv.set(value);
            return;
        }
    }
    let Some(profile) = profile() else { return };
    let text = profile.platform.clone();
    set_string(scope, rv, &text);
}

fn nav_language<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    if let Some(value) = global_value(scope, "__obscura_language") {
        if value.is_string() {
            rv.set(value);
            return;
        }
    }
    let Some(profile) = profile() else { return };
    let text = profile.language.clone();
    set_string(scope, rv, &text);
}

fn nav_languages<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    if let Some(value) = global_value(scope, "__obscura_languages_frozen") {
        if !value.is_undefined() {
            rv.set(value);
            return;
        }
    }
    let Some(profile) = profile() else { return };
    let array = v8::Array::new(scope, profile.languages.len() as i32);
    for (index, language) in profile.languages.iter().enumerate() {
        if let Some(text) = v8::String::new(scope, language) {
            array.set_index(scope, index as u32, text.into());
        }
    }
    let _ = array.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
    if let Some(key) = v8::String::new(scope, "__obscura_languages_frozen") {
        let global = scope.get_current_context().global(scope);
        global.set(scope, key.into(), array.into());
    }
    rv.set(array.into());
}

fn nav_hardware_concurrency<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    if let Some(value) = global_value(scope, "__obscura_hw") {
        if value.is_number() {
            rv.set(value);
            return;
        }
    }
    let Some(profile) = profile() else { return };
    rv.set(v8::Number::new(scope, profile.hardware_concurrency).into());
}

fn nav_device_memory<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    if let Some(value) = global_value(scope, "__obscura_mem") {
        if value.is_number() {
            rv.set(value);
            return;
        }
    }
    let Some(profile) = profile() else { return };
    rv.set(v8::Number::new(scope, profile.device_memory).into());
}

fn nav_do_not_track<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    let Some(profile) = profile() else { return };
    match profile.do_not_track.clone() {
        Some(text) => set_string(scope, rv, &text),
        None => rv.set(v8::null(scope).into()),
    }
}

fn nav_from_global<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    slot: &str,
) {
    if !check_receiver(scope, args.this(), "Navigator") {
        throw_illegal(scope);
        return;
    }
    if let Some(value) = global_value(scope, slot) {
        if !value.is_undefined() {
            rv.set(value);
        }
    }
}

fn nav_plugins<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    nav_from_global(scope, args, rv, "__obscura_plugins");
}

fn nav_mime_types<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    nav_from_global(scope, args, rv, "__obscura_mime_types");
}

fn nav_user_agent_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    nav_from_global(scope, args, rv, "__obscura_ua_data");
}

fn nav_connection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    nav_from_global(scope, args, rv, "__obscura_connection");
}

fn screen_number<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    field: &str,
    fallback: f64,
) {
    if !check_receiver(scope, args.this(), "Screen") {
        throw_illegal(scope);
        return;
    }
    if let Some(state) = global_value(scope, "__obscura_screen_state") {
        if let Ok(state) = v8::Local::<v8::Object>::try_from(state) {
            if let Some(key) = v8::String::new(scope, field) {
                if let Some(value) = state.get(scope, key.into()) {
                    if value.is_number() {
                        rv.set(value);
                        return;
                    }
                }
            }
        }
    }
    rv.set(v8::Number::new(scope, fallback).into());
}

macro_rules! screen_getter {
    ($fn_name:ident, $field:literal, $profile_field:ident) => {
        fn $fn_name<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            args: v8::FunctionCallbackArguments<'s>,
            mut rv: v8::ReturnValue<'s, v8::Value>,
        ) {
            let fallback = profile().map_or(0.0, |p| p.$profile_field);
            screen_number(scope, args, rv, $field, fallback);
        }
    };
}

screen_getter!(screen_width, "width", screen_width);
screen_getter!(screen_height, "height", screen_height);
screen_getter!(screen_avail_width, "availWidth", screen_avail_width);
screen_getter!(screen_avail_height, "availHeight", screen_avail_height);

fn screen_avail_left<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Screen") {
        throw_illegal(scope);
        return;
    }
    let value = profile().map_or(0.0, |p| p.screen_avail_left);
    rv.set(v8::Number::new(scope, value).into());
}

fn screen_avail_top<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Screen") {
        throw_illegal(scope);
        return;
    }
    let value = profile().map_or(0.0, |p| p.screen_avail_top);
    rv.set(v8::Number::new(scope, value).into());
}
screen_getter!(screen_color_depth, "colorDepth", screen_color_depth);
screen_getter!(screen_pixel_depth, "pixelDepth", screen_pixel_depth);

fn screen_is_extended<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Screen") {
        throw_illegal(scope);
        return;
    }
    rv.set(v8::Boolean::new(scope, false).into());
}

fn screen_orientation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !check_receiver(scope, args.this(), "Screen") {
        throw_illegal(scope);
        return;
    }
    if let Some(value) = global_value(scope, "__obscura_screen_orientation") {
        if !value.is_undefined() {
            rv.set(value);
        }
    }
}

/// Chrome major version encoded in the profile's user agent.
fn chrome_major(user_agent: &str) -> u32 {
    if let Some(start) = user_agent.find("Chrome/") {
        let digits: String = user_agent[start + 7..]
            .chars()
            .take_while(|character| character.is_ascii_digit())
            .collect();
        if let Ok(value) = digits.parse::<u32>() {
            return value;
        }
    }
    145
}

/// Chromium's GREASE brand ordering for `navigator.userAgentData.brands`, the
/// same derivation `sec-ch-ua` uses.
fn ua_brands(user_agent: &str) -> Vec<::device_profile::native_bindings::UaBrand> {
    const GREASE_CHARS: [&str; 11] = [" ", "(", ":", "-", ".", "/", ")", ";", "=", "?", "_"];
    const GREASE_VER: [&str; 3] = ["8", "99", "24"];
    const PERMS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let seed = chrome_major(user_agent);
    let grease = ::device_profile::native_bindings::UaBrand {
        brand: format!(
            "Not{}A{}Brand",
            GREASE_CHARS[(seed as usize) % 11],
            GREASE_CHARS[(seed as usize + 1) % 11]
        ),
        version: GREASE_VER[(seed as usize) % 3].to_string(),
    };
    let ordered = [
        grease,
        ::device_profile::native_bindings::UaBrand {
            brand: "Chromium".to_string(),
            version: seed.to_string(),
        },
        ::device_profile::native_bindings::UaBrand {
            brand: "Google Chrome".to_string(),
            version: seed.to_string(),
        },
    ];
    let perm = PERMS[(seed as usize) % 6];
    vec![
        ordered[perm[0]].clone(),
        ordered[perm[1]].clone(),
        ordered[perm[2]].clone(),
    ]
}

fn ua_data() -> ::device_profile::native_bindings::UaData {
    let Some(profile) = profile() else {
        return ::device_profile::native_bindings::UaData::default();
    };
    let brands = ua_hint("Sec-CH-UA")
        .map(|raw| ua_brand_pairs(&raw))
        .filter(|rows| !rows.is_empty())
        .unwrap_or_else(|| ua_brands(&profile.user_agent));
    let major = chrome_major(&profile.user_agent);
    let full_version_list = ua_hint("Sec-CH-UA-Full-Version-List")
        .map(|raw| ua_brand_pairs(&raw))
        .filter(|rows| !rows.is_empty())
        .unwrap_or_else(|| {
            brands
                .iter()
                .map(|brand| ::device_profile::native_bindings::UaBrand {
                    brand: brand.brand.clone(),
                    version: format!("{}.0.0.0", brand.version),
                })
                .collect::<Vec<_>>()
        });
    let platform_version = ua_hint("Sec-CH-UA-Platform-Version").unwrap_or_else(|| {
        if profile.ua_platform_version.is_empty() {
            "15.0.0".to_string()
        } else {
            profile.ua_platform_version.clone()
        }
    });
    let form_factors = ua_hint("Sec-CH-UA-Form-Factors")
        .map(|raw| {
            raw.split(',')
                .map(|part| part.trim().trim_matches('"').to_string())
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|rows| !rows.is_empty())
        .unwrap_or_else(|| vec!["Desktop".to_string()]);
    let mobile = profile.ua_platform == "Android"
        || ua_hint("Sec-CH-UA-Mobile").as_deref() == Some("?1");
    ::device_profile::native_bindings::UaData {
        brands,
        full_version_list,
        mobile,
        platform: ua_hint("Sec-CH-UA-Platform").unwrap_or_else(|| profile.ua_platform.clone()),
        platform_version,
        architecture: ua_hint("Sec-CH-UA-Arch").unwrap_or_else(|| "x86".to_string()),
        bitness: ua_hint("Sec-CH-UA-Bitness").unwrap_or_else(|| "64".to_string()),
        model: ua_hint("Sec-CH-UA-Model").unwrap_or_default(),
        ua_full_version: ua_hint("Sec-CH-UA-Full-Version")
            .unwrap_or_else(|| format!("{major}.0.0.0")),
        wow64: ua_hint("Sec-CH-UA-WoW64").as_deref() == Some("?1"),
        form_factors,
        prefers_color_scheme: ua_hint("Sec-CH-Prefers-Color-Scheme").unwrap_or_default(),
        prefers_reduced_motion: ua_hint("Sec-CH-Prefers-Reduced-Motion").unwrap_or_default(),
        prefers_reduced_data: ua_hint("Sec-CH-Prefers-Reduced-Data").unwrap_or_default(),
        prefers_reduced_transparency: ua_hint("Sec-CH-Prefers-Reduced-Transparency")
            .unwrap_or_default(),
    }
}

fn fingerprint_seed() -> u32 {
    if let Some(profile) = profile() {
        if profile.seed != 0.0 {
            return profile.seed as u32;
        }
    }
    std::env::var("OBSCURA_FINGERPRINT_SEED")
        .ok()
        .and_then(|raw| raw.parse::<u64>().ok())
        .map(|seed| seed as u32)
        .unwrap_or(0)
}

/// Seed of the canvas raster noise (alpha ±1 after painting).
pub fn canvas_noise_seed() -> u32 {
    if let Some(profile) = profile() {
        if profile.canvas_noise_seed != 0.0 && profile.canvas_noise_seed.is_finite() {
            return profile.canvas_noise_seed as u32;
        }
    }
    fingerprint_seed() ^ 0x02F6_E2B1
}

/// Seed of the OfflineAudioContext render noise.
pub fn audio_noise_seed() -> u32 {
    if let Some(profile) = profile() {
        if profile.audio_noise_seed != 0.0 && profile.audio_noise_seed.is_finite() {
            return profile.audio_noise_seed as u32;
        }
    }
    fingerprint_seed() ^ 0x51ED_270B
}

/// Whether a font family belongs to the profile's installed-font list.
pub fn profile_font_allowed(family: &str) -> bool {
    let Some(profile) = profile() else { return true; };
    if profile.fonts.is_empty() {
        return true;
    }
    let family = family.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    if matches!(family.to_ascii_lowercase().as_str(),
        "sans-serif" | "serif" | "monospace" | "cursive" | "fantasy"
        | "system-ui" | "ui-sans-serif" | "ui-serif" | "ui-monospace"
        | "math" | "emoji" | "fangsong" | "-apple-system") {
        return true;
    }
    profile.fonts.iter().any(|font| font.eq_ignore_ascii_case(family))
}

/// Install the profile's accessors on the current realm's Navigator / Screen
/// prototypes. Called from `__obscura_init`, so main and frame realms all get
/// the same native bindings.
pub fn install<'s>(scope: &mut v8::PinScope<'s, '_>) {
    if profile().is_none() {
        return;
    }
    let global = scope.get_current_context().global(scope);
    if let Some(marker) = global_value(scope, "__obscura_profile_bound") {
        if marker.is_true() {
            return;
        }
    }
    if let Some(key) = v8::String::new(scope, "__obscura_profile_bound") {
        global.set(scope, key.into(), v8::Boolean::new(scope, true).into());
    }
    if let Some(profile) = profile() {
        // The rest of the bootstrap (fonts, canvas, feature gates) reads the
        // same __obscura_* globals the getters used to read, so pin them to
        // the profile: one identity everywhere.
        for (name, value) in [
            ("__obscura_ua", profile.user_agent.as_str()),
            ("__obscura_platform", profile.platform.as_str()),
            ("__obscura_ua_platform", profile.ua_platform.as_str()),
            ("__obscura_ua_platform_version", profile.ua_platform_version.as_str()),
            ("__obscura_language", profile.language.as_str()),
            ("__obscura_identity_timezone", profile.intl_time_zone.as_str()),
        ] {
            if let (Some(key), Some(text)) = (v8::String::new(scope, name), v8::String::new(scope, value)) {
                global.set(scope, key.into(), text.into());
            }
        }
        for (name, value) in [
            ("__obscura_hw", profile.hardware_concurrency),
            ("__obscura_mem", profile.device_memory),
            ("__obscura_audio_noise_seed", audio_noise_seed() as f64),
            ("__obscura_canvas_noise_seed", canvas_noise_seed() as f64),
            ("__obscura_profile_width", profile.screen_width),
            ("__obscura_profile_height", profile.screen_height),
            ("__obscura_profile_avail_width", profile.screen_avail_width),
            ("__obscura_profile_avail_height", profile.screen_avail_height),
            ("__obscura_profile_dpr", profile.dpr),
        ] {
            if let Some(key) = v8::String::new(scope, name) {
                global.set(scope, key.into(), v8::Number::new(scope, value).into());
            }
        }
        for (name, value) in [
            ("__obscura_webgl_vendor", profile.webgl_vendor.as_str()),
            ("__obscura_webgl_renderer", profile.webgl_renderer.as_str()),
        ] {
            if !value.is_empty() {
                if let (Some(key), Some(text)) = (v8::String::new(scope, name), v8::String::new(scope, value)) {
                    global.set(scope, key.into(), text.into());
                }
            }
        }
        if !profile.fonts.is_empty() {
            if let Some(key) = v8::String::new(scope, "__obscura_identity_fonts") {
                let fonts = v8::Array::new(scope, profile.fonts.len() as i32);
                for (index, font) in profile.fonts.iter().enumerate() {
                    if let Some(text) = v8::String::new(scope, font) {
                        fonts.set_index(scope, index as u32, text.into());
                    }
                }
                global.set(scope, key.into(), fonts.into());
            }
        }
    }
    let Some(object_key) = v8::String::new(scope, "Object") else { return };
    let Some(object_ctor) = global.get(scope, object_key.into()) else { return };
    let Ok(object_ctor) = v8::Local::<v8::Object>::try_from(object_ctor) else { return };
    let Some(define_key) = v8::String::new(scope, "defineProperty") else { return };
    let Some(define_property) = object_ctor.get(scope, define_key.into()) else { return };
    let Ok(define_property) = v8::Local::<v8::Function>::try_from(define_property) else { return };

    if let Some(profile) = profile() {
        let profile_json_value = serde_json::json!({
            "connection": {
                "effectiveType": &profile.connection_effective_type,
                "downlink": profile.connection_downlink,
                "rtt": profile.connection_rtt,
                "saveData": profile.connection_save_data,
            },
            "permissions": {
                "geolocation": &profile.permission_geolocation,
                "notifications": &profile.permission_notifications,
                "camera": &profile.permission_camera,
                "microphone": &profile.permission_microphone,
                "clipboard_read": &profile.permission_clipboard_read,
                "clipboard-read": &profile.permission_clipboard_read,
            },
            "mediaDevices": {
                "audioinput": profile.media_audio_input,
                "audiooutput": profile.media_audio_output,
                "videoinput": profile.media_video_input,
                "labelsHidden": profile.media_labels_hidden,
            },
            "storage": {
                "quota": profile.storage_quota_mb * 1024.0 * 1024.0,
                "usage": profile.storage_usage,
                "persisted": profile.storage_persisted,
            },
            "intl": {
                "locale": &profile.intl_locale,
                "calendar": &profile.intl_calendar,
                "numberingSystem": &profile.intl_numbering_system,
                "hourCycle": &profile.intl_hour_cycle,
                "collation": &profile.intl_collation,
                "timeZone": &profile.intl_time_zone,
            },
            "plugins": profile.plugins.iter().map(|pl| serde_json::json!({
                "name": pl.name.as_str(),
                "filename": pl.filename.as_str(),
                "description": pl.description.as_str(),
                "mimeTypes": pl.mime_types.iter().map(|m| serde_json::json!({
                    "type": m.mime_type.as_str(),
                    "suffixes": m.suffixes.as_str(),
                    "description": m.description.as_str(),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "mimeTypes": profile.mime_types.iter().map(|m| serde_json::json!({
                "type": m.mime_type.as_str(),
                "suffixes": m.suffixes.as_str(),
                "description": m.description.as_str(),
            })).collect::<Vec<_>>(),
            "battery": {
                "charging": profile.battery_charging,
                "chargingTime": profile.battery_charging_time,
                "dischargingTime": profile.battery_discharging_time,
                "level": profile.battery_level,
            },
            "speechVoices": profile.speech_voices.iter().map(|v| serde_json::json!({
                "name": v.name.as_str(),
                "lang": v.lang.as_str(),
                "localService": v.local_service,
                "default": v.default_voice,
                "voiceURI": v.voice_uri.as_str(),
            })).collect::<Vec<_>>(),
            "deviceMemory": profile.device_memory,
        });
        let profile_json = profile_json_value.to_string();
        let parsed = global_value(scope, "JSON")
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
            .and_then(|json| {
                let key = v8::String::new(scope, "parse")?;
                let parse = json.get(scope, key.into())?;
                let parse = v8::Local::<v8::Function>::try_from(parse).ok()?;
                let source = v8::String::new(scope, &profile_json)?;
                parse.call(scope, json.into(), &[source.into()])
            });
        if let (Some(parsed), Some(key)) = (parsed, v8::String::new(scope, "__obscura_device_profile")) {
            let descriptor = v8::Object::new(scope);
            if let Some(k) = v8::String::new(scope, "value") {
                descriptor.set(scope, k.into(), parsed);
            }
            if let Some(k) = v8::String::new(scope, "writable") {
                descriptor.set(scope, k.into(), v8::Boolean::new(scope, true).into());
            }
            if let Some(k) = v8::String::new(scope, "enumerable") {
                descriptor.set(scope, k.into(), v8::Boolean::new(scope, false).into());
            }
            if let Some(k) = v8::String::new(scope, "configurable") {
                descriptor.set(scope, k.into(), v8::Boolean::new(scope, true).into());
            }
            let arguments = [global.into(), key.into(), descriptor.into()];
            define_property.call(scope, global.into(), &arguments);
        }
        if let Some(consumer) = global_value(scope, "__obscura_consume_device_profile") {
            if let Ok(consumer) = v8::Local::<v8::Function>::try_from(consumer) {
                let _ = consumer.call(scope, global.into(), &[]);
            }
        }
    }

    fn prototype_of<'s>(
        scope: &mut v8::PinScope<'s, '_>,
        ctor_name: &str,
    ) -> Option<v8::Local<'s, v8::Object>> {
        let key = v8::String::new(scope, ctor_name)?;
        let global = scope.get_current_context().global(scope);
        let ctor = global.get(scope, key.into())?;
        let ctor = v8::Local::<v8::Object>::try_from(ctor).ok()?;
        let proto_key = v8::String::new(scope, "prototype")?;
        let proto = ctor.get(scope, proto_key.into())?;
        v8::Local::<v8::Object>::try_from(proto).ok()
    }

    if let Some(nav_proto) = prototype_of(scope, "Navigator") {
        define_getter(scope, define_property, nav_proto, "appCodeName", nav_app_code_name);
        define_getter(scope, define_property, nav_proto, "appName", nav_app_name);
        define_getter(scope, define_property, nav_proto, "appVersion", nav_app_version);
        define_getter(scope, define_property, nav_proto, "product", nav_product);
        define_getter(scope, define_property, nav_proto, "productSub", nav_product_sub);
        define_getter(scope, define_property, nav_proto, "vendor", nav_vendor);
        define_getter(scope, define_property, nav_proto, "vendorSub", nav_vendor_sub);
        define_getter(scope, define_property, nav_proto, "userAgent", nav_user_agent);
        define_getter(scope, define_property, nav_proto, "platform", nav_platform);
        define_getter(scope, define_property, nav_proto, "language", nav_language);
        define_getter(scope, define_property, nav_proto, "languages", nav_languages);
        define_getter(scope, define_property, nav_proto, "hardwareConcurrency", nav_hardware_concurrency);
        define_getter(scope, define_property, nav_proto, "deviceMemory", nav_device_memory);
        define_getter(scope, define_property, nav_proto, "maxTouchPoints", nav_max_touch_points);
        define_getter(scope, define_property, nav_proto, "webdriver", nav_webdriver);
        define_getter(scope, define_property, nav_proto, "cookieEnabled", nav_cookie_enabled);
        define_getter(scope, define_property, nav_proto, "onLine", nav_on_line);
        define_getter(scope, define_property, nav_proto, "pdfViewerEnabled", nav_pdf_viewer_enabled);
        define_getter(scope, define_property, nav_proto, "doNotTrack", nav_do_not_track);
        define_getter(scope, define_property, nav_proto, "plugins", nav_plugins);
        define_getter(scope, define_property, nav_proto, "mimeTypes", nav_mime_types);
        define_getter(scope, define_property, nav_proto, "userAgentData", nav_user_agent_data);
        define_getter(scope, define_property, nav_proto, "connection", nav_connection);

        // Match Chrome's Navigator.prototype surface: move the bootstrap's
        // navigator instance own properties onto the prototype as native
        // members, then install the Chrome members the bootstrap never
        // implemented, and drop members Chrome does not expose on desktop.
        let mut own_values: Vec<(String, v8::Local<'s, v8::Value>)> = Vec::new();
        if let Some(nav_value) = global_value(scope, "navigator") {
            if let Ok(nav_object) = v8::Local::<v8::Object>::try_from(nav_value) {
                if let Some(names) = nav_object.get_own_property_names(scope, v8::GetPropertyNamesArgs::default()) {
                    for index in 0..names.length() {
                        if let Some(key) = names.get_index(scope, index) {
                            if let Ok(key) = v8::Local::<v8::String>::try_from(key) {
                                let name = key.to_rust_string_lossy(scope);
                                if let Some(value) = nav_object.get(scope, key.into()) {
                                    own_values.push((name, value));
                                }
                            }
                        }
                    }
                }
                for (name, _) in &own_values {
                    if let Some(key) = v8::String::new(scope, name) {
                        nav_object.delete(scope, key.into());
                    }
                }
            }
        }
        for name in [
            "scheduling",
            "userActivation",
            "geolocation",
            "webkitTemporaryStorage",
            "webkitPersistentStorage",
            "windowControlsOverlay",
            "cpuPerformance",
            "deprecatedRunAdAuctionEnforcesKAnonymity",
            "protectedAudience",
            "clipboard",
            "credentials",
            "keyboard",
            "managed",
            "mediaDevices",
            "virtualKeyboard",
            "wakeLock",
            "locks",
            "gpu",
            "login",
            "ink",
            "mediaCapabilities",
            "permissions",
            "devicePosture",
            "hid",
            "mediaSession",
            "presentation",
            "serial",
            "usb",
            "xr",
            "storageBuckets",
        ] {
            let value = match own_values.iter().find(|(key, _)| key == name).map(|(_, value)| *value) {
                Some(value) => value,
                None => nav_stub_value(scope, name),
            };
            define_native_getter_with_data(scope, define_property, nav_proto, name, value);
        }
        for name in [
            "getGamepads",
            "javaEnabled",
            "sendBeacon",
            "vibrate",
            "adAuctionComponents",
            "runAdAuction",
            "canLoadAdAuctionFencedFrame",
            "clearAppBadge",
            "getBattery",
            "getUserMedia",
            "requestMIDIAccess",
            "requestMediaKeySystemAccess",
            "setAppBadge",
            "webkitGetUserMedia",
            "clearOriginJoinedAdInterestGroups",
            "createAuctionNonce",
            "joinAdInterestGroup",
            "leaveAdInterestGroup",
            "updateAdInterestGroups",
            "deprecatedReplaceInURN",
            "deprecatedURNToURL",
            "getInstalledRelatedApps",
            "getInterestGroupAdAuctionData",
            "registerProtocolHandler",
            "unregisterProtocolHandler",
        ] {
            if let Some(function) = own_values.iter().find(|(key, _)| key == name).map(|(_, value)| *value) {
                if function.is_function() {
                    define_native_value_member(scope, define_property, nav_proto, name, function);
                    continue;
                }
            }
            let data = v8::String::new(scope, name).map(|text| v8::Local::<v8::Value>::from(text)).unwrap_or_else(|| v8::undefined(scope).into());
            define_native_member(scope, define_property, nav_proto, name, false, nav_member_method, data);
        }
        for name in ["share", "canShare", "globalPrivacyControl"] {
            if let Some(key) = v8::String::new(scope, name) {
                nav_proto.delete(scope, key.into());
            }
        }
    }
    if let Some(screen_proto) = prototype_of(scope, "Screen") {
        define_getter(scope, define_property, screen_proto, "width", screen_width);
        define_getter(scope, define_property, screen_proto, "height", screen_height);
        define_getter(scope, define_property, screen_proto, "availWidth", screen_avail_width);
        define_getter(scope, define_property, screen_proto, "availHeight", screen_avail_height);
        define_getter(scope, define_property, screen_proto, "availLeft", screen_avail_left);
        define_getter(scope, define_property, screen_proto, "availTop", screen_avail_top);
        define_getter(scope, define_property, screen_proto, "colorDepth", screen_color_depth);
        define_getter(scope, define_property, screen_proto, "pixelDepth", screen_pixel_depth);
        define_getter(scope, define_property, screen_proto, "isExtended", screen_is_extended);
        define_getter(scope, define_property, screen_proto, "orientation", screen_orientation);
    }
    for (global_name, ctor_name) in [("navigator", "Navigator"), ("screen", "Screen")] {
        if let Some(value) = global_value(scope, global_name) {
            if let Ok(object) = v8::Local::<v8::Object>::try_from(value) {
                brand_object(scope, object, ctor_name);
            }
        }
    }
    install_network_information(scope);
    ::device_profile::native_bindings::install(scope, &ua_data());
    install_profile_surfaces(scope);
}

fn install_profile_surfaces<'s>(scope: &mut v8::PinScope<'s, '_>) {
    let mime_entry = |m: &MimeData| ::device_profile::native_bindings::MimeEntry {
        mime_type: m.mime_type.clone(),
        suffixes: m.suffixes.clone(),
        description: m.description.clone(),
    };
    let surfaces = ::device_profile::native_bindings::SurfacesData {
        plugins: profile()
            .map(|p| {
                p.plugins
                    .iter()
                    .map(|pl| ::device_profile::native_bindings::PluginEntry {
                        name: pl.name.clone(),
                        filename: pl.filename.clone(),
                        description: pl.description.clone(),
                        mime_types: pl.mime_types.iter().map(mime_entry).collect(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        mime_types: profile()
            .map(|p| p.mime_types.iter().map(mime_entry).collect())
            .unwrap_or_default(),
        battery: ::device_profile::native_bindings::BatteryData {
            charging: profile().map_or(true, |p| p.battery_charging),
            charging_time: profile().map_or(0.0, |p| p.battery_charging_time),
            discharging_time: profile().and_then(|p| p.battery_discharging_time),
            level: profile().map_or(1.0, |p| p.battery_level),
        },
        voices: profile()
            .map(|p| {
                p.speech_voices
                    .iter()
                    .map(|v| ::device_profile::native_bindings::VoiceEntry {
                        name: v.name.clone(),
                        lang: v.lang.clone(),
                        local_service: v.local_service,
                        default_voice: v.default_voice,
                        voice_uri: v.voice_uri.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    };
    ::device_profile::native_bindings::install_surfaces(scope, &surfaces);
}
"""

DEVICE_PROFILE_OPS_OP = """#[op2(nofast)]
fn op_install_device_profile(scope: &mut v8::PinScope, realm: v8::Local<v8::Object>) {
    let Some(context) = realm.get_creation_context(scope) else { return };
    let scope = &mut v8::ContextScope::new(scope, context);
    crate::device_profile::install(scope);
}

#[op2(fast)]
fn op_obscura_canvas_noise(
    #[buffer] pixels: &mut [u8],
    width: u32,
    height: u32,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
) -> bool {
    ::device_profile::noise::alpha_rect_noise(
        pixels,
        width as usize,
        height as usize,
        x0,
        y0,
        x1,
        y1,
        crate::device_profile::canvas_noise_seed(),
    )
}

#[op2(fast)]
fn op_obscura_canvas_pixel_noise(#[buffer] pixels: &mut [u8], width: u32, height: u32) -> bool {
    ::device_profile::noise::image_noise(
        pixels,
        width as usize,
        height as usize,
        crate::device_profile::canvas_noise_seed(),
    )
}

#[op2(fast)]
fn op_obscura_audio_noise(#[buffer] samples: &mut [u8], channel: u32) -> bool {
    // Chrome's DynamicsCompressorNode has a 6 ms (265 samples at 44.1 kHz)
    // latency: the first samples of an offline render are exact zeros. The
    // seeded noise starts after that silent region so a detector summing the
    // first 100 samples sees browser-like silence, and covers the 4096-sample
    // fingerprint window that follows.
    const DELAY_BYTES: usize = 256 * 4;
    if samples.len() <= DELAY_BYTES {
        return samples.len() % 4 == 0;
    }
    ::device_profile::noise::audio_channel_noise(
        &mut samples[DELAY_BYTES..],
        channel,
        crate::device_profile::audio_noise_seed(),
    )
}

#[op2(fast)]
fn op_obscura_font_available(#[string] family: &str) -> bool {
    if !crate::device_profile::profile_font_allowed(family) {
        return false;
    }
    #[cfg(feature = "render")]
    {
        obscura_render::inline::font_family_available(family)
    }
    #[cfg(not(feature = "render"))]
    {
        let _ = family;
        true
    }
}

"""

DEVICE_PROFILE_OPS = (
    "op_install_device_profile",
    "op_obscura_canvas_noise",
    "op_obscura_canvas_pixel_noise",
    "op_obscura_audio_noise",
    "op_obscura_font_available",
)


def _install_device_profile_module(src_root):
    path = os.path.join(src_root, "crates/obscura-js/src/device_profile.rs")
    previous = None
    if os.path.isfile(path):
        with open(path, "r", encoding="utf-8") as fh:
            previous = fh.read()
    changed = previous != DEVICE_PROFILE_RS
    if changed:
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(DEVICE_PROFILE_RS)
    lib = os.path.join(src_root, "crates/obscura-js/src/lib.rs")
    with open(lib, "r", encoding="utf-8") as fh:
        text = fh.read()
    if "pub mod device_profile;" not in text:
        text = text.replace("pub mod cdp_watchdog;", "pub mod cdp_watchdog;\npub mod device_profile;", 1)
        with open(lib, "w", encoding="utf-8") as fh:
            fh.write(text)
        changed = True
    if changed:
        print("installed device_profile module")


def _patch_once(path, name, anchor, replacement, marker=None):
    """Apply one anchored replacement, skipping when it already ran.

    `marker` is the text that proves the step ran; it defaults to the
    replacement itself. Pass it when a later step rewrites the replacement
    text in place (for example the device-profile locale block that the
    timezone step extends), so a re-run still recognises the applied state.
    """
    with open(path, "r", encoding="utf-8") as fh:
        text = fh.read()
    done_marker = replacement if marker is None else marker
    if done_marker in text:
        return True
    if text.count(anchor) != 1:
        print(f"FAIL anchor {name} in {path}: found {text.count(anchor)} times")
        return False
    text = text.replace(anchor, replacement, 1)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(text)
    print(f"patched {name} in {path}")
    return True


def install_device_profile_crate(src_root):
    """Copy the device-profile crate from the FastInk repo next to Obscura's
    obscura-js crate and register it in the workspace. Idempotent."""
    import shutil
    src = Path(__file__).resolve().parent.parent / "device-profile"
    if not src.is_dir():
        print(f"device-profile crate not found at {src}; skipping install")
        return 0
    dst = Path(src_root) / "crates" / "device-profile"
    copied = 0

    def copy_file(source: Path, target: Path) -> None:
        nonlocal copied
        new_bytes = source.read_bytes()
        old_bytes = target.read_bytes() if target.is_file() else None
        if old_bytes != new_bytes:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(new_bytes)
            copied += 1

    for rel in ("Cargo.toml", "README.md", "src", "data", "tools", "tests"):
        source = src / rel
        if source.is_dir():
            for path in source.rglob("*"):
                if path.is_file():
                    copy_file(path, dst / rel / path.relative_to(source))
        elif source.is_file():
            copy_file(source, dst / rel)
    workspace = Path(src_root) / "Cargo.toml"
    with open(workspace, "r", encoding="utf-8") as fh:
        text = fh.read()
    member = '    "crates/device-profile",\n'
    if "crates/device-profile" not in text:
        anchor = '    "crates/obscura-dom",\n'
        if anchor in text:
            text = text.replace(anchor, anchor + member, 1)
        else:
            print("warning: workspace members anchor missing; device-profile not added")
        dep = 'device-profile = { path = "crates/device-profile" }\n'
        dep_anchor = 'obscura-dom = { path = "crates/obscura-dom" }\n'
        if dep not in text and dep_anchor in text:
            text = text.replace(dep_anchor, dep_anchor + dep, 1)
        with open(workspace, "w", encoding="utf-8") as fh:
            fh.write(text)
    js_manifest = Path(src_root) / "crates" / "obscura-js" / "Cargo.toml"
    with open(js_manifest, "r", encoding="utf-8") as fh:
        js_text = fh.read()
    if "device-profile" not in js_text:
        dep_anchor = "obscura-dom = { workspace = true }\n"
        if dep_anchor in js_text:
            js_text = js_text.replace(
                dep_anchor,
                dep_anchor + 'device-profile = { workspace = true, features = ["v8-bindings"] }\n',
                1,
            )
            with open(js_manifest, "w", encoding="utf-8") as fh:
                fh.write(js_text)
            print("patched obscura-js device-profile dependency in Cargo.toml")
        else:
            print("warning: obscura-js Cargo.toml anchor missing; device-profile not added")
    if copied:
        print("installed device-profile crate")
    return 0


def device_profile_applied(src_root):
    markers = {
        "crates/obscura-js/src/ops.rs": "fn op_install_device_profile(",
        "crates/obscura-js/src/runtime.rs": 'std::env::set_var("TZ", &timezone);',
        "crates/obscura-js/js/bootstrap.js": "__obscura_ua_data",
        "crates/obscura-browser/src/context.rs": "obscura_js::device_profile::identity()",
    }
    for relative, marker in markers.items():
        path = os.path.join(src_root, relative)
        if not os.path.isfile(path):
            return False
        with open(path, "r", encoding="utf-8") as fh:
            if marker not in fh.read():
                return False
    return all(
        os.path.isfile(os.path.join(src_root, "crates/obscura-js/src", name))
        for name in ("device_profile.rs",)
    )


def apply_device_profile(src_root):
    if device_profile_applied(src_root):
        print(f"already patched: device profile in {src_root}")
        _install_device_profile_module(src_root)
        install_device_profile_crate(src_root)
        return apply_device_profile_js(src_root)
    _install_device_profile_module(src_root)
    install_device_profile_crate(src_root)
    # ops.rs: the binding-entry op
    ops = os.path.join(src_root, "crates/obscura-js/src/ops.rs")
    with open(ops, "r", encoding="utf-8") as fh:
        text = fh.read()
    if "op_install_device_profile" not in text:
        anchor = "#[op2(nofast)]\nfn op_register_document_realm("
        if text.count(anchor) != 1:
            print("FAIL anchor device profile op in ops.rs")
            return 1
        text = text.replace(anchor, DEVICE_PROFILE_OPS_OP + anchor, 1)
    else:
        missing = [name for name in DEVICE_PROFILE_OPS if f"fn {name}(" not in text]
        if missing:
            anchor = "#[op2(nofast)]\nfn op_register_document_realm("
            if text.count(anchor) != 1:
                print("FAIL anchor device profile noise ops in ops.rs")
                return 1
            noise_ops = DEVICE_PROFILE_OPS_OP.split("\n#[op2]\n", 1)[1]
            text = text.replace(anchor, "#[op2]\n" + noise_ops + anchor, 1)
    for name in DEVICE_PROFILE_OPS:
        entry = f"        {name}(),"
        if entry not in text:
            text = text.replace(
                "        op_register_document_realm(),",
                f"        op_register_document_realm(),\n{entry}",
                1,
            )
    with open(ops, "w", encoding="utf-8") as fh:
        fh.write(text)
    print("patched device profile ops in ops.rs")

    runtime = os.path.join(src_root, "crates/obscura-js/src/runtime.rs")
    if not _patch_once(
        runtime,
        "device profile default locale",
        '            if !ISOLATE_INITIALIZED.load(std::sync::atomic::Ordering::Relaxed) {\n                deno_core::v8::icu::set_default_locale("en-US");\n            }',
        '''            if !ISOLATE_INITIALIZED.load(std::sync::atomic::Ordering::Relaxed) {
                let locale = crate::device_profile::locale_and_timezone()
                    .map(|(locale, _)| locale.to_string())
                    .filter(|locale| !locale.is_empty())
                    .unwrap_or_else(|| "en-US".to_string());
                deno_core::v8::icu::set_default_locale(&locale);
            }''',
        marker="deno_core::v8::icu::set_default_locale(&locale);",
    ):
        return 1
    if not _patch_once(
        runtime,
        "device profile timezone",
        '''            if !ISOLATE_INITIALIZED.load(std::sync::atomic::Ordering::Relaxed) {
                let locale = crate::device_profile::locale_and_timezone()
                    .map(|(locale, _)| locale.to_string())
                    .filter(|locale| !locale.is_empty())
                    .unwrap_or_else(|| "en-US".to_string());
                deno_core::v8::icu::set_default_locale(&locale);
            }''',
        '''            if !ISOLATE_INITIALIZED.load(std::sync::atomic::Ordering::Relaxed) {
                let (locale, timezone) = crate::device_profile::locale_and_timezone()
                    .map(|(locale, timezone)| (locale.to_string(), timezone.to_string()))
                    .unwrap_or_else(|| ("en-US".to_string(), String::new()));
                if !timezone.is_empty() && std::env::var_os("TZ").is_none() {
                    // ICU resolves the host zone from TZ when the isolate is
                    // created, so Intl.DateTimeFormat().resolvedOptions()
                    // .timeZone reports the profile's zone natively.
                    std::env::set_var("TZ", &timezone);
                }
                deno_core::v8::icu::set_default_locale(&locale);
            }''',
        marker='std::env::set_var("TZ", &timezone);',
    ):
        return 1
    if not _patch_once(
        runtime,
        "device profile timezone redetect",
        "            let isolate_handle = runtime.v8_isolate().thread_safe_handle();",
        '''            runtime
                .v8_isolate()
                .date_time_configuration_change_notification(
                    deno_core::v8::TimeZoneDetection::Redetect,
                );
            let isolate_handle = runtime.v8_isolate().thread_safe_handle();''',
    ):
        return 1
    if not _patch_once(
        runtime,
        "device profile native flag",
        '''            if let Some((lat, lon)) = nav.geolocation {
                for (name, number) in [("__obscura_geo_lat", lat), ("__obscura_geo_lon", lon)] {
                    let key = v8::String::new(scope, name).unwrap();
                    let value = v8::Number::new(scope, number);
                    let _ = global.set(scope, key.into(), value.into());
                }
            }''',
        '''            if let Some((lat, lon)) = nav.geolocation {
                for (name, number) in [("__obscura_geo_lat", lat), ("__obscura_geo_lon", lon)] {
                    let key = v8::String::new(scope, name).unwrap();
                    let value = v8::Number::new(scope, number);
                    let _ = global.set(scope, key.into(), value.into());
                }
            }
            if crate::device_profile::profile().is_some() {
                let key = v8::String::new(scope, "__obscura_native_profile").unwrap();
                let value = v8::Boolean::new(scope, true);
                let _ = global.set(scope, key.into(), value.into());
            }''',
    ):
        return 1

    context = os.path.join(src_root, "crates/obscura-browser/src/context.rs")
    if not _patch_once(
        context,
        "device profile identity",
        "pub fn identity_profile(seed: u32) -> (&'static str, &'static str, &'static [&'static str]) {",
        "pub fn identity_profile(seed: u32) -> (&'static str, &'static str, &'static [&'static str]) {\n    if let Some(profile) = obscura_js::device_profile::identity() {\n        return profile;\n    }",
    ):
        return 1

    return apply_device_profile_js(src_root)


def apply_profile_identity(src_root):
    """Make the page read the same screen / hardware / GPU identity the
    service reports (identity_hash). The native profile pins
    __obscura_profile_* + __obscura_webgl_* globals; bootstrap's persona has
    to prefer them over its seeded pools, otherwise `_applyScreenSize` and
    `globalThis.__obscura_hw/__obscura_mem` overwrite the profile values
    (Linux also forced availHeight = height, which CreepJS flags as
    noTaskbar)."""
    profile_rs = os.path.join(src_root, "crates/obscura-js/src/device_profile.rs")
    steps = [
        (
            profile_rs,
            "profile screen/GPU fields",
            '''    pub speech_voices: Vec<VoiceData>,
}''',
            '''    pub speech_voices: Vec<VoiceData>,
    pub webgl_vendor: String,
    pub webgl_renderer: String,
}''',
            None,
        ),
        (
            profile_rs,
            "profile screen/GPU parse",
            '''        battery_level,
        speech_voices,
    })''',
            '''        battery_level,
        speech_voices,
        webgl_vendor: json_str(&value, "webglVendor"),
        webgl_renderer: json_str(&value, "webglRenderer"),
    })''',
            None,
        ),
        (
            profile_rs,
            "profile screen/GPU globals",
            '''        for (name, value) in [
            ("__obscura_hw", profile.hardware_concurrency),
            ("__obscura_mem", profile.device_memory),
            ("__obscura_audio_noise_seed", audio_noise_seed() as f64),
            ("__obscura_canvas_noise_seed", canvas_noise_seed() as f64),
        ] {
            if let Some(key) = v8::String::new(scope, name) {
                global.set(scope, key.into(), v8::Number::new(scope, value).into());
            }
        }''',
            '''        for (name, value) in [
            ("__obscura_hw", profile.hardware_concurrency),
            ("__obscura_mem", profile.device_memory),
            ("__obscura_audio_noise_seed", audio_noise_seed() as f64),
            ("__obscura_canvas_noise_seed", canvas_noise_seed() as f64),
            ("__obscura_profile_width", profile.screen_width),
            ("__obscura_profile_height", profile.screen_height),
            ("__obscura_profile_avail_width", profile.screen_avail_width),
            ("__obscura_profile_avail_height", profile.screen_avail_height),
            ("__obscura_profile_dpr", profile.dpr),
        ] {
            if let Some(key) = v8::String::new(scope, name) {
                global.set(scope, key.into(), v8::Number::new(scope, value).into());
            }
        }
        for (name, value) in [
            ("__obscura_webgl_vendor", profile.webgl_vendor.as_str()),
            ("__obscura_webgl_renderer", profile.webgl_renderer.as_str()),
        ] {
            if !value.is_empty() {
                if let (Some(key), Some(text)) = (v8::String::new(scope, name), v8::String::new(scope, value)) {
                    global.set(scope, key.into(), text.into());
                }
            }
        }''',
            None,
        ),
        (
            os.path.join(src_root, "crates/obscura-js/js/bootstrap.js"),
            "persona native profile",
            '''  var screen = fit[Math.floor(_fpRand(300) * fit.length)];
  var hwPool = plat === 'macOS' ? [8, 10, 16] : [4, 6, 8, 8, 12, 16];
  var hw = hwPool[Math.floor(_fpRand(400) * hwPool.length)];
  var memPool = hw <= 4 ? [4] : (plat === 'macOS' ? [8] : [8, 8, 16]);''',
            '''  var _obscuraNative = globalThis.__obscura_native_profile === true;
  var _obscuraNativeScreen = _obscuraNative &&
    Number.isFinite(globalThis.__obscura_profile_width) && globalThis.__obscura_profile_width > 0 &&
    Number.isFinite(globalThis.__obscura_profile_height) && globalThis.__obscura_profile_height > 0;
  var screen = _obscuraNativeScreen
    ? [globalThis.__obscura_profile_width, globalThis.__obscura_profile_height,
       Number.isFinite(globalThis.__obscura_profile_avail_height) && globalThis.__obscura_profile_avail_height > 0
         ? globalThis.__obscura_profile_avail_height : globalThis.__obscura_profile_height,
       Number.isFinite(globalThis.__obscura_profile_dpr) && globalThis.__obscura_profile_dpr > 0
         ? globalThis.__obscura_profile_dpr : 1]
    : fit[Math.floor(_fpRand(300) * fit.length)];
  var hwPool = plat === 'macOS' ? [8, 10, 16] : [4, 6, 8, 8, 12, 16];
  var hw = _obscuraNative && Number.isFinite(globalThis.__obscura_hw) && globalThis.__obscura_hw > 0
    ? globalThis.__obscura_hw : hwPool[Math.floor(_fpRand(400) * hwPool.length)];
  var memPool = hw <= 4 ? [4] : (plat === 'macOS' ? [8] : [8, 8, 16]);
  var mem = _obscuraNative && Number.isFinite(globalThis.__obscura_mem) && globalThis.__obscura_mem > 0
    ? globalThis.__obscura_mem : memPool[Math.floor(_fpRand(401) * memPool.length)];''',
            None,
        ),
        (
            os.path.join(src_root, "crates/obscura-js/js/bootstrap.js"),
            "persona native profile cache",
            '''    screen: screen, availH: screen[2], dpr: screen[3], hw: hw,
    mem: memPool[Math.floor(_fpRand(401) * memPool.length)],''',
            '''    screen: screen, availH: screen[2], dpr: screen[3], hw: hw,
    mem: mem,''',
            None,
        ),
        (
            os.path.join(src_root, "crates/obscura-js/js/bootstrap.js"),
            "persona cache reset per document",
            '''  _fpSeed = seed < 0 ? (Date.now() ^ (Math.random() * 0xFFFFFFFF >>> 0)) : seed;
  _fpCache = null;''',
            '''  _fpSeed = seed < 0 ? (Date.now() ^ (Math.random() * 0xFFFFFFFF >>> 0)) : seed;
  _fpCache = null;
  _obscuraPersonaCache = null;''',
            None,
        ),
    ]
    for path, name, anchor, replacement, marker in steps:
        if not _patch_once(path, name, anchor, replacement, marker):
            return 1
    return 0


def apply_device_profile_js(src_root):
    path = os.path.join(src_root, "crates/obscura-js/js/bootstrap.js")
    with open(path, "r", encoding="utf-8") as fh:
        text = fh.read()

    old_nav = """globalThis.navigator = {
  onLine: true, cookieEnabled: true,
  get maxTouchPoints() { return _touchPoints; },
  vendor: "Google Inc.", product: "Gecko", productSub: "20030107",
  doNotTrack: null,
  connection: new NetworkInformation(),
  pdfViewerEnabled: true,
"""
    new_nav = """globalThis.navigator = {
  connection: new NetworkInformation(),
"""
    if old_nav in text:
        text = text.replace(old_nav, new_nav, 1)
        print("patched navigator literal in bootstrap.js")

    old_hints = """var _obscuraUaHints = navigator.userAgentData;
 try {"""
    old_hints = old_hints.replace(" try", "try")
    new_hints = """// Navigator values come from the engine's native device-profile getters; the
// JS-built UserAgentData / connection objects are handed to them here.
globalThis.__obscura_connection = globalThis.navigator.connection;
globalThis.__obscura_ua_data = globalThis.navigator.userAgentData;
try { delete globalThis.navigator.userAgentData; } catch (e) {}
try { delete globalThis.navigator.connection; } catch (e) {}
"""
    if old_hints in text:
        end = text.index("\n}\n", text.index(old_hints)) + 3
        # find the closing of the try block: locate the known tail
        tail = """  Object.defineProperty(navigator, 'productSub', {
    get: function() { return /Firefox\\//.test(globalThis.__obscura_ua || '') ? '20100101' : '20030107'; },
    enumerable: true, configurable: true,
  });
} catch (e) {}
"""
        end = text.index(tail, text.index(old_hints)) + len(tail)
        text = text[:text.index(old_hints)] + new_hints + text[end:]
        print("patched ua hints block in bootstrap.js")

    start_marker = "// Put spoofed navigator props on a thin prototype above Navigator.prototype"
    end_marker = "  Object.setPrototypeOf(globalThis.navigator, Navigator.prototype);\n})();\n"
    if start_marker in text:
        start = text.index(start_marker)
        end = text.index(end_marker, start) + len(end_marker)
        new_block = """// navigator is a plain Navigator instance: every fingerprint value lives on
// Navigator.prototype as an engine (V8 binding) getter installed by
// op_install_device_profile, so hasOwnProperty / getOwnPropertyDescriptor /
// Function.prototype.toString and the prototype chain match Chrome.
(function() {
  // Cache plugins/mimeTypes so navigator.plugins === navigator.plugins.
  var _pdfMimeTypes = [
    new MimeType("application/pdf", "Portable Document Format", "pdf", null),
    new MimeType("text/pdf", "Portable Document Format", "pdf", null),
  ];
  var _plugins = new PluginArray([
    new Plugin("PDF Viewer", "internal-pdf-viewer", "Portable Document Format", _pdfMimeTypes),
    new Plugin("Chrome PDF Viewer", "internal-pdf-viewer", "Portable Document Format", _pdfMimeTypes),
    new Plugin("Chromium PDF Viewer", "internal-pdf-viewer", "Portable Document Format", _pdfMimeTypes),
    new Plugin("Microsoft Edge PDF Viewer", "internal-pdf-viewer", "Portable Document Format", _pdfMimeTypes),
    new Plugin("WebKit built-in PDF", "internal-pdf-viewer", "Portable Document Format", _pdfMimeTypes),
  ]);
  var _mimeTypes = new MimeTypeArray(_pdfMimeTypes);
  for (var _mi = 0; _mi < _pdfMimeTypes.length; _mi++) _pdfMimeTypes[_mi].enabledPlugin = _plugins[0];
  globalThis.__obscura_plugins = _plugins;
  globalThis.__obscura_mime_types = _mimeTypes;

  if (typeof EventTarget === 'function' && Object.getPrototypeOf(Navigator.prototype) === Object.prototype) {
    try { Object.setPrototypeOf(Navigator.prototype, EventTarget.prototype); } catch (e) {}
  }
  try { Object.defineProperty(Navigator.prototype, Symbol.toStringTag, { value: 'Navigator', configurable: true }); } catch (e) {}
  Navigator.prototype.share = _markNative(function share(data) {
    return Promise.reject(new DOMException('Not allowed', 'NotAllowedError'));
  });
  Navigator.prototype.canShare = _markNative(function canShare() { return false; });
  Object.setPrototypeOf(globalThis.navigator, Navigator.prototype);
})();
"""
        text = text[:start] + new_block + text[end:]
        print("patched navigator prototype block in bootstrap.js")

    old_screen = """class Screen {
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
function _applyScreenSize(w, h, emulated, availHeightOverride, dprOverride) {
  var isLinux = (globalThis.__obscura_ua_platform || 'Windows') === 'Linux';
  var availHeight = (emulated || isLinux) ? h : h - 40;
  if (Number.isFinite(availHeightOverride) && availHeightOverride > 0 && availHeightOverride <= h) availHeight = availHeightOverride;
  if (globalThis.screen instanceof Screen) {
    globalThis.screen._setSize(w, h, w, availHeight);
  } else {
    globalThis.screen = new Screen(w, h, w, availHeight);
  }
  _updateOrientation(globalThis.screen);"""
    new_screen = """// Screen values come from the engine's native Screen.prototype getters, which
// read __obscura_screen_state (kept per page by _applyScreenSize). The JS
// getters below are snapshot placeholders: crates/obscura-js/build.rs compiles
// Screen.prototype.width/height/availHeight into the V8 snapshot, and the
// native accessors replace them as soon as the realm initialises.
class Screen {
  constructor() {}
  get width() { return globalThis.__obscura_screen_state.width; }
  get height() { return globalThis.__obscura_screen_state.height; }
  get availWidth() { return globalThis.__obscura_screen_state.availWidth; }
  get availHeight() { return globalThis.__obscura_screen_state.availHeight; }
}
try { Object.defineProperty(Screen.prototype, Symbol.toStringTag, { value: 'Screen', configurable: true }); } catch (e) {}
try { Object.defineProperty(ScreenOrientation.prototype, Symbol.toStringTag, { value: 'ScreenOrientation', configurable: true }); } catch (e) {}
if (typeof EventTarget === 'function' && Object.getPrototypeOf(Screen.prototype) === Object.prototype) {
  try { Object.setPrototypeOf(Screen.prototype, EventTarget.prototype); } catch (e) {}
}
globalThis.Screen = Screen;
globalThis.__obscura_screen_state = { width: 1920, height: 1080, availWidth: 1920, availHeight: 1040, availLeft: 0, availTop: 0, colorDepth: 24, pixelDepth: 24 };
globalThis.__obscura_viewport = { innerWidth: 1920, innerHeight: 1000, outerWidth: 1920, outerHeight: 1080, devicePixelRatio: 1 };
globalThis.__obscura_screen_orientation = new ScreenOrientation();
globalThis.screen = new Screen();
function _applyScreenSize(w, h, emulated, availHeightOverride, dprOverride) {
  var isLinux = (globalThis.__obscura_ua_platform || 'Windows') === 'Linux';
  var availHeight = (emulated || isLinux) ? h : h - 40;
  if (Number.isFinite(availHeightOverride) && availHeightOverride > 0 && availHeightOverride <= h) availHeight = availHeightOverride;
  globalThis.__obscura_screen_state = { width: w, height: h, availWidth: w, availHeight: availHeight, availLeft: 0, availTop: 0, colorDepth: 24, pixelDepth: 24 };
  _updateOrientation(globalThis.screen);"""
    if old_screen in text:
        text = text.replace(old_screen, new_screen, 1)
        print("patched Screen class in bootstrap.js")

    old_bare_screen = """// Screen values come from the engine's native Screen.prototype getters, which
// read __obscura_screen_state (kept per page by _applyScreenSize).
class Screen {
  constructor() {}
}"""
    if old_bare_screen in text:
        text = text.replace(old_bare_screen, new_screen, 1)
        print("patched Screen class snapshot placeholders in bootstrap.js")

    old_init = "  if (globalThis.__obscura_stealth) _obscuraInstallTimezone();"
    new_init = """  try { __obscuraCore.ops.op_install_device_profile(globalThis); } catch (e) {}
  if (globalThis.__obscura_stealth && !globalThis.__obscura_native_profile) _obscuraInstallTimezone();"""
    if old_init in text:
        text = text.replace(old_init, new_init, 1)
        print("patched __obscura_init native bindings in bootstrap.js")

    old_media_init = '  globalThis.__obscura_update_media_preferences("init");'
    new_media_init = ('  try { __obscuraCore.ops.op_install_device_profile(globalThis); } catch (e) {}\n'
                      + old_media_init)
    if old_media_init in text and new_media_init not in text:
        text = text.replace(old_media_init, new_media_init, 1)
        print("patched device profile install before media preferences in bootstrap.js")

    with open(path, "w", encoding="utf-8") as fh:
        fh.write(text)
    return 0


# ---- WebGL identity (software rendering default, optional SwiftShader) ----
# Default: getContext('webgl') returns a real WebGLRenderingContext backed by
# the engine's software WebGL layer and reports the SwiftShader identity that
# servers and VMs without a dedicated GPU really report. The optional
# `webgl-swiftshader` build feature (off by default) runs the native
# SwiftShader helper instead and masks it as the profile's low-power
# integrated GPU; it never claims a high-end discrete card.

WEBGL_IDENTITY_RUNTIME_ANCHOR = """            for (name, value) in [
                ("__obscura_ua", nav.user_agent),
                ("__obscura_platform", Some(nav.platform)),
                ("__obscura_ua_platform", Some(nav.ua_platform)),
                ("__obscura_ua_platform_version", Some(nav.ua_platform_version)),
                ("__obscura_language", nav.locale),
            ] {
                let Some(value) = value else { continue };
                let key = v8::String::new(scope, name).unwrap();
                let Some(value) = v8::String::new(scope, value) else { continue };
                let _ = global.set(scope, key.into(), value.into());
            }"""

WEBGL_IDENTITY_RUNTIME_REPL = WEBGL_IDENTITY_RUNTIME_ANCHOR + """
            if std::env::var("OBSCURA_WEBGL_DISABLED")
                .ok()
                .is_some_and(|value| !value.is_empty() && value != "0")
            {
                let key = v8::String::new(scope, "__obscura_webgl_disabled").unwrap();
                let value = v8::Boolean::new(scope, true);
                let _ = global.set(scope, key.into(), value.into());
            }
            // A build compiled with the webgl-swiftshader feature runs the real
            // SwiftShader helper by default; OBSCURA_WEBGL_SWIFTSHADER=0 opts
            // back into the JavaScript software context.
            if cfg!(feature = "webgl-swiftshader")
                && !std::env::var("OBSCURA_WEBGL_SWIFTSHADER")
                    .ok()
                    .is_some_and(|value| value.is_empty() || value == "0" || value.eq_ignore_ascii_case("false"))
            {
                let key = v8::String::new(scope, "__obscura_webgl_swiftshader").unwrap();
                let value = v8::Boolean::new(scope, true);
                let _ = global.set(scope, key.into(), value.into());
            }
            for (webgl_env, webgl_global) in [
                ("OBSCURA_WEBGL_VENDOR", "__obscura_webgl_vendor"),
                ("OBSCURA_WEBGL_RENDERER", "__obscura_webgl_renderer"),
                ("OBSCURA_WEBGL_IDENTITY", "__obscura_webgl_identity"),
            ] {
                if let Ok(webgl_value) = std::env::var(webgl_env) {
                    if !webgl_value.is_empty() {
                        let key = v8::String::new(scope, webgl_global).unwrap();
                        if let Some(value) = v8::String::new(scope, &webgl_value) {
                            let _ = global.set(scope, key.into(), value.into());
                        }
                    }
                }
            }"""

WEBGL_IDENTITY_RUNTIME_LIST_ANCHOR = """        const IDENTITY_GLOBALS: [&str; """
WEBGL_IDENTITY_RUNTIME_NAMES_ANCHOR = """            "__obscura_mem",
            "__obscura_tz_installed",
        ];"""
WEBGL_IDENTITY_RUNTIME_NAMES_REPL = """            "__obscura_mem",
            "__obscura_tz_installed",
            "__obscura_webgl_disabled",
            "__obscura_webgl_swiftshader",
            "__obscura_webgl_vendor",
            "__obscura_webgl_renderer",
            "__obscura_webgl_identity",
        ];"""

WEBGL_IDENTITY_BOOTSTRAP_ANCHOR = """function _obscuraWebGLVendor() { return _fp('gpuVendor'); }
function _obscuraWebGLRenderer() { return _fp('gpu'); }"""
WEBGL_IDENTITY_BOOTSTRAP_REPL = """function _obscuraWebGLVendor() { return globalThis.__obscura_webgl_vendor || _fp('gpuVendor'); }
function _obscuraWebGLRenderer() { return globalThis.__obscura_webgl_renderer || _fp('gpu'); }"""

WEBGL_IDENTITY_CARGO_CLI_ANCHOR = """native-webgl = ["render", "obscura-browser/native-webgl"]"""
WEBGL_IDENTITY_CARGO_CLI_REPL = """native-webgl = ["render", "obscura-browser/native-webgl"]
webgl-swiftshader = ["render", "obscura-browser/webgl-swiftshader"]"""

WEBGL_IDENTITY_CARGO_BROWSER_ANCHOR = """native-webgl = ["render", "obscura-js/native-webgl"]"""
WEBGL_IDENTITY_CARGO_BROWSER_REPL = """native-webgl = ["render", "obscura-js/native-webgl"]
webgl-swiftshader = ["render", "obscura-js/webgl-swiftshader"]"""

WEBGL_IDENTITY_CARGO_JS_ANCHOR = """native-webgl = ["render", "dep:obscura-webgl"]"""
WEBGL_IDENTITY_CARGO_JS_REPL = """native-webgl = ["render", "dep:obscura-webgl"]
# Opt-in: run the real SwiftShader helper and mask it as a low-power iGPU.
webgl-swiftshader = ["native-webgl"]"""

WEBGL_IDENTITY_CREATE_ANCHOR = """  return function __obscuraCreateWebGL(canvas, options, webgl2) {
    if (typeof ops.op_native_webgl_create !== 'function') return null;"""

WEBGL_IDENTITY_CREATE_REPL = r"""  // Software WebGL identity. The default build answers getContext('webgl')
  // with a real WebGLRenderingContext that reports the software renderer a
  // server or VM without a dedicated GPU reports (ANGLE SwiftShader). The
  // optional webgl-swiftshader feature swaps in the native helper instead.
  let __swIdentityCache = null;
  function __swIdentity() {
    if (__swIdentityCache !== null) return __swIdentityCache;
    const extensions = [
      'ANGLE_instanced_arrays', 'EXT_blend_minmax', 'EXT_clip_control', 'EXT_color_buffer_half_float',
      'EXT_depth_clamp', 'EXT_disjoint_timer_query', 'EXT_float_blend', 'EXT_frag_depth',
      'EXT_polygon_offset_clamp', 'EXT_shader_texture_lod', 'EXT_texture_compression_bptc',
      'EXT_texture_compression_rgtc', 'EXT_texture_filter_anisotropic', 'EXT_texture_mirror_clamp_to_edge',
      'EXT_sRGB', 'OES_element_index_uint', 'OES_fbo_render_mipmap', 'OES_standard_derivatives',
      'OES_texture_float', 'OES_texture_float_linear', 'OES_texture_half_float',
      'OES_texture_half_float_linear', 'OES_vertex_array_object', 'WEBGL_color_buffer_float',
      'WEBGL_compressed_texture_astc', 'WEBGL_compressed_texture_etc', 'WEBGL_compressed_texture_etc1',
      'WEBGL_compressed_texture_s3tc', 'WEBGL_compressed_texture_s3tc_srgb', 'WEBGL_debug_renderer_info',
      'WEBGL_debug_shaders', 'WEBGL_depth_texture', 'WEBGL_draw_buffers', 'WEBGL_lose_context',
      'WEBGL_multi_draw', 'WEBGL_polygon_mode',
    ];
    const extensions2 = [
      'EXT_clip_control', 'EXT_color_buffer_float', 'EXT_color_buffer_half_float', 'EXT_conservative_depth',
      'EXT_depth_clamp', 'EXT_disjoint_timer_query_webgl2', 'EXT_float_blend', 'EXT_polygon_offset_clamp',
      'EXT_texture_compression_bptc', 'EXT_texture_compression_rgtc', 'EXT_texture_filter_anisotropic',
      'EXT_texture_mirror_clamp_to_edge', 'NV_shader_noperspective_interpolation', 'OES_draw_buffers_indexed',
      'OES_sample_variables', 'OES_shader_multisample_interpolation', 'OES_texture_float_linear',
      'OVR_multiview2', 'WEBGL_clip_cull_distance', 'WEBGL_compressed_texture_astc',
      'WEBGL_compressed_texture_etc', 'WEBGL_compressed_texture_etc1', 'WEBGL_compressed_texture_s3tc',
      'WEBGL_compressed_texture_s3tc_srgb', 'WEBGL_debug_renderer_info', 'WEBGL_debug_shaders',
      'WEBGL_lose_context', 'WEBGL_multi_draw', 'WEBGL_polygon_mode', 'WEBGL_stencil_texturing',
    ];
    const params = {
      MAX_TEXTURE_SIZE: 8192, MAX_CUBE_MAP_TEXTURE_SIZE: 16384, MAX_RENDERBUFFER_SIZE: 8192,
      MAX_VIEWPORT_DIMS: [8192, 8192], MAX_TEXTURE_IMAGE_UNITS: 32, MAX_VERTEX_TEXTURE_IMAGE_UNITS: 32,
      MAX_COMBINED_TEXTURE_IMAGE_UNITS: 64, MAX_VERTEX_ATTRIBS: 16, MAX_VERTEX_UNIFORM_VECTORS: 4096,
      MAX_FRAGMENT_UNIFORM_VECTORS: 4096, MAX_VARYING_VECTORS: 31, ALIASED_LINE_WIDTH_RANGE: [1, 1],
      ALIASED_POINT_SIZE_RANGE: [1, 1023], MAX_SAMPLES: 4, MAX_COLOR_ATTACHMENTS: 8, MAX_DRAW_BUFFERS: 8,
      MAX_3D_TEXTURE_SIZE: 2048, MAX_ARRAY_TEXTURE_LAYERS: 2048, MAX_ELEMENT_INDEX: 1073741823,
      MAX_FRAGMENT_UNIFORM_COMPONENTS: 16384, MAX_VERTEX_UNIFORM_COMPONENTS: 16384,
      MAX_VARYING_COMPONENTS: 124, MAX_VERTEX_UNIFORM_BLOCKS: 14, MAX_FRAGMENT_UNIFORM_BLOCKS: 14,
      MAX_COMBINED_UNIFORM_BLOCKS: 60, MAX_UNIFORM_BUFFER_BINDINGS: 72, MAX_UNIFORM_BLOCK_SIZE: 65536,
      UNIFORM_BUFFER_OFFSET_ALIGNMENT: 256,
    };
    // Mesa llvmpipe under Chrome 156 + ANGLE (GL): the exact extension and
    // parameter set `--use-gl=angle --use-angle=gl` reports on a machine with
    // no GPU. Used whenever the claimed renderer is llvmpipe so the software
    // identity stays internally consistent (llvmpipe has no ASTC/ETC or
    // compressed sRGB/BC7 surfaces and different uniform limits).
    const llvmpipeExtensions = [
      'ANGLE_instanced_arrays', 'EXT_blend_minmax', 'EXT_clip_control', 'EXT_color_buffer_half_float',
      'EXT_depth_clamp', 'EXT_disjoint_timer_query', 'EXT_float_blend', 'EXT_frag_depth',
      'EXT_polygon_offset_clamp', 'EXT_sRGB', 'EXT_shader_texture_lod', 'EXT_texture_compression_bptc',
      'EXT_texture_compression_rgtc', 'EXT_texture_filter_anisotropic', 'EXT_texture_mirror_clamp_to_edge',
      'KHR_parallel_shader_compile', 'OES_element_index_uint', 'OES_fbo_render_mipmap',
      'OES_standard_derivatives', 'OES_texture_float', 'OES_texture_float_linear',
      'OES_texture_half_float', 'OES_texture_half_float_linear', 'OES_vertex_array_object',
      'WEBGL_blend_func_extended', 'WEBGL_color_buffer_float', 'WEBGL_compressed_texture_s3tc',
      'WEBGL_compressed_texture_s3tc_srgb', 'WEBGL_debug_renderer_info', 'WEBGL_debug_shaders',
      'WEBGL_depth_texture', 'WEBGL_draw_buffers', 'WEBGL_lose_context', 'WEBGL_multi_draw',
      'WEBGL_polygon_mode',
    ];
    const llvmpipeExtensions2 = [
      'EXT_clip_control', 'EXT_color_buffer_float', 'EXT_color_buffer_half_float', 'EXT_conservative_depth',
      'EXT_depth_clamp', 'EXT_disjoint_timer_query_webgl2', 'EXT_float_blend', 'EXT_polygon_offset_clamp',
      'EXT_render_snorm', 'EXT_texture_compression_bptc', 'EXT_texture_compression_rgtc',
      'EXT_texture_filter_anisotropic', 'EXT_texture_mirror_clamp_to_edge', 'EXT_texture_norm16',
      'KHR_parallel_shader_compile', 'NV_shader_noperspective_interpolation', 'OES_draw_buffers_indexed',
      'OES_sample_variables', 'OES_shader_multisample_interpolation', 'OES_texture_float_linear',
      'OVR_multiview2', 'WEBGL_blend_func_extended', 'WEBGL_clip_cull_distance',
      'WEBGL_compressed_texture_s3tc', 'WEBGL_compressed_texture_s3tc_srgb', 'WEBGL_debug_renderer_info',
      'WEBGL_debug_shaders', 'WEBGL_lose_context', 'WEBGL_multi_draw', 'WEBGL_polygon_mode',
      'WEBGL_provoking_vertex', 'WEBGL_stencil_texturing',
    ];
    const llvmpipeParams = {
      MAX_TEXTURE_SIZE: 16384, MAX_CUBE_MAP_TEXTURE_SIZE: 16384, MAX_RENDERBUFFER_SIZE: 16384,
      MAX_VIEWPORT_DIMS: [16384, 16384], MAX_TEXTURE_IMAGE_UNITS: 32, MAX_VERTEX_TEXTURE_IMAGE_UNITS: 32,
      MAX_COMBINED_TEXTURE_IMAGE_UNITS: 64, MAX_VERTEX_ATTRIBS: 16, MAX_VERTEX_UNIFORM_VECTORS: 1024,
      MAX_FRAGMENT_UNIFORM_VECTORS: 1024, MAX_VARYING_VECTORS: 32, ALIASED_LINE_WIDTH_RANGE: [1, 255],
      ALIASED_POINT_SIZE_RANGE: [1, 256], MAX_SAMPLES: 4, MAX_COLOR_ATTACHMENTS: 8, MAX_DRAW_BUFFERS: 8,
      MAX_3D_TEXTURE_SIZE: 2048, MAX_ARRAY_TEXTURE_LAYERS: 2048, MAX_ELEMENT_INDEX: 4294967294,
      MAX_FRAGMENT_UNIFORM_COMPONENTS: 4096, MAX_VERTEX_UNIFORM_COMPONENTS: 4096,
      MAX_VARYING_COMPONENTS: 128, MAX_VERTEX_UNIFORM_BLOCKS: 15, MAX_FRAGMENT_UNIFORM_BLOCKS: 15,
      MAX_COMBINED_UNIFORM_BLOCKS: 45, MAX_UNIFORM_BUFFER_BINDINGS: 72, MAX_UNIFORM_BLOCK_SIZE: 65536,
      UNIFORM_BUFFER_OFFSET_ALIGNMENT: 16,
    };
    const base = {
      vendor: 'Google Inc. (Google)',
      renderer: 'ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)',
      version: 'WebGL 1.0 (OpenGL ES 2.0 Chromium)',
      version2: 'WebGL 2.0 (OpenGL ES 3.0 Chromium)',
      shading_language_version: 'WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)',
      shading_language_version2: 'WebGL GLSL ES 3.00 (OpenGL ES GLSL ES 3.0 Chromium)',
      extensions: extensions,
      extensions2: extensions2,
      params: params,
    };
    let override = null;
    try {
      const raw = globalThis.__obscura_webgl_identity;
      if (typeof raw === 'string' && raw.length) override = JSON.parse(raw);
    } catch (_) { override = null; }
    const merged = Object.assign({}, base, override || {});
    let claimedRenderer = merged.renderer;
    if (typeof globalThis.__obscura_webgl_renderer === 'string' && globalThis.__obscura_webgl_renderer) {
      merged.renderer = globalThis.__obscura_webgl_renderer;
      claimedRenderer = merged.renderer;
    }
    if (typeof globalThis.__obscura_webgl_vendor === 'string' && globalThis.__obscura_webgl_vendor) {
      merged.vendor = globalThis.__obscura_webgl_vendor;
    }
    // Pick the extension/parameter table that matches the claimed software
    // renderer, so a profile that says llvmpipe reports llvmpipe's capability
    // surface and a SwiftShader profile reports SwiftShader's. Never a
    // discrete-GPU table: the software path only ever claims a software GPU.
    const software = /llvmpipe/i.test(String(claimedRenderer || ''));
    merged.extensions = (software ? llvmpipeExtensions : extensions).slice();
    merged.extensions2 = (software ? llvmpipeExtensions2 : extensions2).slice();
    merged.params = Object.assign({}, software ? llvmpipeParams : params);
    if (override) {
      if (Array.isArray(override.extensions) && override.extensions.length) merged.extensions = override.extensions.slice();
      if (Array.isArray(override.extensions2) && override.extensions2.length) merged.extensions2 = override.extensions2.slice();
      if (override.params) merged.params = Object.assign({}, merged.params, override.params);
    }
    __swIdentityCache = merged;
    return merged;
  }
  const __swParamNames = {
    0x0D33: 'MAX_TEXTURE_SIZE', 0x0D3A: 'MAX_VIEWPORT_DIMS', 0x851C: 'MAX_CUBE_MAP_TEXTURE_SIZE',
    0x84E8: 'MAX_RENDERBUFFER_SIZE', 0x8DFB: 'MAX_VERTEX_UNIFORM_VECTORS',
    0x8DFC: 'MAX_VARYING_VECTORS', 0x8DFD: 'MAX_FRAGMENT_UNIFORM_VECTORS',
    0x8872: 'MAX_TEXTURE_IMAGE_UNITS', 0x8869: 'MAX_VERTEX_ATTRIBS',
    0x8B4C: 'MAX_VERTEX_TEXTURE_IMAGE_UNITS', 0x8B4D: 'MAX_COMBINED_TEXTURE_IMAGE_UNITS',
    0x846E: 'ALIASED_LINE_WIDTH_RANGE', 0x846D: 'ALIASED_POINT_SIZE_RANGE',
    0x8D57: 'MAX_SAMPLES', 0x8CDF: 'MAX_COLOR_ATTACHMENTS', 0x8824: 'MAX_DRAW_BUFFERS',
    0x8073: 'MAX_3D_TEXTURE_SIZE', 0x88FF: 'MAX_ARRAY_TEXTURE_LAYERS', 0x8D6B: 'MAX_ELEMENT_INDEX',
    0x8B49: 'MAX_FRAGMENT_UNIFORM_COMPONENTS', 0x8B4A: 'MAX_VERTEX_UNIFORM_COMPONENTS',
    0x8B4B: 'MAX_VARYING_COMPONENTS', 0x8A2B: 'MAX_VERTEX_UNIFORM_BLOCKS',
    0x8A2D: 'MAX_FRAGMENT_UNIFORM_BLOCKS', 0x8A2E: 'MAX_COMBINED_UNIFORM_BLOCKS',
    0x8A2F: 'MAX_UNIFORM_BUFFER_BINDINGS', 0x8A30: 'MAX_UNIFORM_BLOCK_SIZE',
    0x8A34: 'UNIFORM_BUFFER_OFFSET_ALIGNMENT',
  };
  const __swExtraParams = {
    0x0B93: 4294967295, 0x8CA4: 4294967295, 0x8CA5: 4294967295, 0x0D50: 4,
    0x9247: 0, 0x8A31: 245760, 0x8A33: 245760, 0x80E8: 2147483647, 0x80E9: 2147483647,
    0x9125: 128, 0x8905: 7, 0x9111: 0, 0x84FD: 15, 0x8C8A: 128, 0x8C8B: 4,
    0x8C80: 4, 0x9122: 128,
  };
  const __swExtensionsOf = s => (s.webgl2 ? __swIdentity().extensions2 : __swIdentity().extensions).slice();
  const __swFindExtension = (s, name) => {
    const lowered = String(name).replace(/[A-Z]/g, letter => String.fromCharCode(letter.charCodeAt(0) + 32));
    const list = s.webgl2 ? __swIdentity().extensions2 : __swIdentity().extensions;
    for (const entry of list) if (entry.toLowerCase() === lowered) return entry;
    return null;
  };
  function __swExtension(s, name) {
    const real = __swFindExtension(s, name);
    if (!real) return null;
    if (s.extensions.has(real)) return s.extensions.get(real);
    let ext;
    const noop = () => undefined;
    switch (real) {
      case 'WEBGL_debug_renderer_info':
        ext = { UNMASKED_VENDOR_WEBGL: 0x9245, UNMASKED_RENDERER_WEBGL: 0x9246 };
        break;
      case 'WEBGL_lose_context':
        ext = {
          loseContext() { s.lost = true; },
          restoreContext() { s.lost = false; },
        };
        break;
      case 'EXT_texture_filter_anisotropic':
        ext = { TEXTURE_MAX_ANISOTROPY_EXT: 0x84FE, MAX_TEXTURE_MAX_ANISOTROPY_EXT: 0x84FF };
        break;
      case 'ANGLE_instanced_arrays':
        ext = { VERTEX_ATTRIB_ARRAY_DIVISOR_ANGLE: 0x88FE,
          drawArraysInstancedANGLE: noop, drawElementsInstancedANGLE: noop, vertexAttribDivisorANGLE: noop };
        break;
      case 'OES_vertex_array_object':
        ext = { VERTEX_ARRAY_BINDING_OES: 0x85B5,
          createVertexArrayOES() { return { __vertexArray: true }; },
          bindVertexArrayOES: noop, deleteVertexArrayOES: noop,
          isVertexArrayOES() { return false; } };
        break;
      case 'KHR_parallel_shader_compile':
        ext = { COMPLETION_STATUS_KHR: 0x91B1 };
        break;
      case 'WEBGL_multi_draw':
        ext = { multiDrawArraysWEBGL: noop, multiDrawElementsWEBGL: noop,
          multiDrawArraysInstancedWEBGL: noop, multiDrawElementsInstancedWEBGL: noop };
        break;
      case 'WEBGL_draw_buffers':
        ext = { MAX_DRAW_BUFFERS_WEBGL: 0x8824, MAX_COLOR_ATTACHMENTS_WEBGL: 0x8CDF,
          COLOR_ATTACHMENT0_WEBGL: 0x8CE0, DRAW_BUFFER0_WEBGL: 0x8825, drawBuffersWEBGL: noop };
        break;
      case 'EXT_blend_minmax':
        ext = { MIN_EXT: 0x8007, MAX_EXT: 0x8008 };
        break;
      case 'WEBGL_depth_texture':
        ext = { UNSIGNED_INT_24_8_WEBGL: 0x84FA };
        break;
      case 'OES_element_index_uint':
      case 'OES_standard_derivatives':
      case 'OES_texture_float':
      case 'OES_texture_float_linear':
      case 'OES_texture_half_float':
      case 'OES_texture_half_float_linear':
      case 'EXT_sRGB':
      case 'EXT_frag_depth':
      case 'EXT_shader_texture_lod':
      case 'EXT_color_buffer_half_float':
      case 'WEBGL_color_buffer_float':
      case 'WEBGL_compressed_texture_s3tc':
      case 'WEBGL_compressed_texture_s3tc_srgb':
      case 'WEBGL_compressed_texture_astc':
      case 'WEBGL_compressed_texture_etc':
      case 'WEBGL_compressed_texture_etc1':
      case 'WEBGL_debug_shaders':
      case 'WEBGL_polygon_mode':
      default:
        ext = {};
        break;
    }
    s.extensions.set(real, ext);
    return ext;
  }
  function __swPrecision(shaderType, precisionType) {
    const p = precisionType >>> 0;
    if (p === 0x8DF2) return { min: 127, max: 127, precision: 23 }; // HIGH_FLOAT
    if (p === 0x8DF1 || p === 0x8DF0) return { min: 15, max: 15, precision: 10 }; // MEDIUM/LOW_FLOAT
    if (p === 0x8DF5) return { min: 31, max: 30, precision: 0 }; // HIGH_INT
    if (p === 0x8DF4 || p === 0x8DF3) return { min: 15, max: 14, precision: 0 }; // MEDIUM/LOW_INT
    return { min: 127, max: 127, precision: 23 };
  }
  function __swParam(s, pname) {
    pname >>>= 0;
    const id = __swIdentity();
    if (pname === 0x1F00) return 'WebKit';
    if (pname === 0x1F01) return 'WebKit WebGL';
    if (pname === 0x1F02) return s.webgl2 ? id.version2 : id.version;
    if (pname === 0x8B8C) return s.webgl2 ? id.shading_language_version2 : id.shading_language_version;
    if (pname === 0x1F03) return __swExtensionsOf(s);
    if (pname === 0x9245) return id.vendor;
    if (pname === 0x9246) return id.renderer;
    if (pname === 0x0BA2 || pname === 0x0C10) return owner.intArray([0, 0, s.width, s.height]);
    if (pname === 0x0C22) return owner.floatArray([0, 0, 0, 0]);
    if (pname === 0x0C23) return owner.array([true, true, true, true]);
    if (pname === 0x0B70) return owner.floatArray([0, 1]);
    if (pname === 0x0B21) return 1;
    if (pname === 0x0B73) return 1;
    if (pname === 0x0B72) return true;
    if (pname === 0x0B91) return 0;
    if (pname === 0x0B98 || pname === 0x8CA8) return 4294967295;
    if (pname === 0x86A3) return owner.uintArray([]);
    if (pname === 0x8B8D) return null;
    if (pname === 0x84FF) return 16;
    if (pname === 0x8D57) return s.webgl2 ? __swParamByName(id, 'MAX_SAMPLES') : null;
    if (pname === 0x0B44 || pname === 0x0B71 || pname === 0x0B90 || pname === 0x0BE2 || pname === 0x0C11 ||
        pname === 0x8037 || pname === 0x809E || pname === 0x80A0) return false;
    if (pname === 0x0BD0) return true;
    if (pname === 0x0D05) return 4;
    if (pname === 0x0CF5) return 4;
    if (pname === 0x9240 || pname === 0x9241) return false;
    if (pname === 0x9243) return 0x9244;
    if (pname === 0x8B9A) return 5121;
    if (pname === 0x8B9B) return 6408;
    if (Object.prototype.hasOwnProperty.call(__swExtraParams, pname)) return __swExtraParams[pname];
    const name = __swParamNames[pname];
    if (name && Object.prototype.hasOwnProperty.call(id.params, name)) {
      return __swTypedValue(name, id.params[name]);
    }
    return null;
  }
  const __swParamByName = (id, name) => __swTypedValue(name, id.params[name]);
  function __swTypedValue(name, value) {
    if (Array.isArray(value)) {
      if (name === 'MAX_VIEWPORT_DIMS') return owner.intArray(value);
      if (name === 'ALIASED_LINE_WIDTH_RANGE' || name === 'ALIASED_POINT_SIZE_RANGE') {
        return owner.floatArray(value);
      }
      return owner.array(value.slice());
    }
    return value;
  }
  function __swCreateContext(canvas, options, webgl2) {
    const proto = (webgl2 ? WebGL2RenderingContext : WebGLRenderingContext).prototype;
    const ctx = Object.create(proto);
    Object.defineProperty(ctx, '__swWebGL2', { value: !!webgl2 });
    const attributes = {
      alpha: options && options.alpha !== undefined ? !!options.alpha : true,
      antialias: options && options.antialias !== undefined ? !!options.antialias : true,
      depth: options && options.depth !== undefined ? !!options.depth : true,
      desynchronized: options && options.desynchronized !== undefined ? !!options.desynchronized : false,
      failIfMajorPerformanceCaveat: options && options.failIfMajorPerformanceCaveat !== undefined
        ? !!options.failIfMajorPerformanceCaveat : false,
      powerPreference: options && options.powerPreference !== undefined ? String(options.powerPreference) : 'default',
      premultipliedAlpha: options && options.premultipliedAlpha !== undefined ? !!options.premultipliedAlpha : true,
      preserveDrawingBuffer: options && options.preserveDrawingBuffer !== undefined
        ? !!options.preserveDrawingBuffer : false,
      stencil: options && options.stencil !== undefined ? !!options.stencil : false,
      xrCompatible: false,
    };
    const s = {
      canvas: canvas, webgl2: webgl2,
      width: Math.max(1, canvas.width | 0 || 300),
      height: Math.max(1, canvas.height | 0 || 150),
      attributes: attributes, extensions: new Map(), lost: false,
    };
    const mark = fn => (typeof _markNative === 'function' ? _markNative(fn) : fn);
    const shape = target => mark(function () { return target; });
    const noop = mark(function () {});
    const uniform = () => ({ __swUniform: true });
    const writePixels = (x, y, w, h, pixels) => {
      if (!pixels || typeof pixels.length !== 'number') return;
      const width = Math.max(1, w | 0);
      let seed = 1;
      try { seed = typeof _fpSeed === 'number' && _fpSeed ? _fpSeed : 1; } catch (_) { seed = 1; }
      for (let i = 0; i + 3 < pixels.length; i += 4) {
        const index = i >> 2;
        const cx = (x | 0) + (index % width);
        const cy = (y | 0) + Math.floor(index / width);
        const hash = (seed ^ Math.imul(cx, 73856093) ^ Math.imul(cy, 19349663)) >>> 0;
        pixels[i] = (hash >>> 16) & 255;
        pixels[i + 1] = (hash >>> 8) & 255;
        pixels[i + 2] = hash & 255;
        pixels[i + 3] = 255;
      }
    };
    const impl = {
      getParameter(pname) {
        if (arguments.length < 1) throw new TypeError('Missing parameter name');
        return __swParam(s, pname);
      },
      getSupportedExtensions() { return __swExtensionsOf(s); },
      getExtension(name) {
        if (arguments.length === 0) throw new TypeError('getExtension requires an extension name');
        return __swExtension(s, name);
      },
      getShaderPrecisionFormat(shaderType, precisionType) {
        const value = __swPrecision(shaderType, precisionType);
        return owner.precision(value.min, value.max, value.precision);
      },
      getContextAttributes() { return Object.assign({}, s.attributes); },
      isContextLost() { return !!s.lost; },
      getError() { return 0; },
      isEnabled() { return false; },
      createShader(type) {
        type >>>= 0;
        if (type !== 0x8B30 && type !== 0x8B31) return null;
        return { __swShader: true, shaderType: type, source: '', compiled: false };
      },
      shaderSource(shader, source) { if (shader) shader.source = String(source); },
      compileShader(shader) { if (shader) shader.compiled = true; },
      getShaderParameter(shader, pname) {
        pname >>>= 0;
        if (pname === 0x8B81) return true; // COMPILE_STATUS
        if (pname === 0x8B80) return false; // DELETE_STATUS
        return null;
      },
      getShaderInfoLog() { return ''; },
      getShaderSource(shader) { return (shader && shader.source) || ''; },
      deleteShader(shader) { if (shader) shader.deleted = true; },
      createProgram() { return { __swProgram: true, linked: false }; },
      linkProgram(program) { if (program) program.linked = true; },
      validateProgram() {},
      getProgramInfoLog() { return ''; },
      getAttachedShaders() { return []; },
      getProgramParameter(program, pname) {
        pname >>>= 0;
        if (pname === 0x8B82 || pname === 0x8B83) return true; // LINK_STATUS, VALIDATE_STATUS
        if (pname === 0x8B80) return false; // DELETE_STATUS
        if (pname === 0x8B86 || pname === 0x8B89 || pname === 0x8B85) return 0;
        return 0;
      },
      createBuffer() { return { __swBuffer: true, size: 0, usage: 0 }; },
      bindBuffer() {},
      bufferData(target, dataOrSize) {
        // Store size only when the bound buffer is known (not tracked here).
        if (typeof dataOrSize === 'number') s.lastBufferSize = dataOrSize;
        else if (dataOrSize && typeof dataOrSize.byteLength === 'number') s.lastBufferSize = dataOrSize.byteLength;
      },
      bufferSubData() {},
      getBufferParameter(target, pname) {
        pname >>>= 0;
        if (pname === 0x8764) return s.lastBufferSize || 0;
        if (pname === 0x8765) return 0x88E4;
        return null;
      },
      createTexture() { return { __swTexture: true }; },
      bindTexture() {}, activeTexture() {},
      texImage2D() {}, texSubImage2D() {}, texParameteri() {}, texParameterf() {},
      generateMipmap() {}, deleteTexture() {},
      pixelStorei() {},
      createFramebuffer() { return { __swFramebuffer: true }; },
      bindFramebuffer() {}, framebufferTexture2D() {}, framebufferRenderbuffer() {},
      checkFramebufferStatus() { return 0x8CD5; }, deleteFramebuffer() {},
      createRenderbuffer() { return { __swRenderbuffer: true }; },
      bindRenderbuffer() {}, renderbufferStorage() {}, deleteRenderbuffer() {},
      createVertexArray() { return { __swVertexArray: true }; },
      bindVertexArray() {}, deleteVertexArray() {},
      viewport() {}, scissor() {}, clearColor() {}, clearDepth() {}, clearStencil() {}, clear() {},
      enable() {}, disable() {}, blendFunc() {}, blendFuncSeparate() {}, blendEquation() {},
      blendEquationSeparate() {}, depthFunc() {}, depthMask() {}, depthRange() {}, colorMask() {},
      cullFace() {}, frontFace() {}, lineWidth() {}, polygonOffset() {}, stencilFunc() {},
      stencilMask() {}, stencilOp() {}, finish() {}, flush() {},
      getUniformLocation(program, name) { return { __swUniform: true, name: String(name) }; },
      getAttribLocation() { return -1; },
      bindAttribLocation() {}, disableVertexAttribArray() {}, enableVertexAttribArray() {},
      vertexAttribPointer() {}, vertexAttrib1f() {}, vertexAttrib2f() {}, vertexAttrib3f() {}, vertexAttrib4fv() {},
      createSampler() { return { __swSampler: true }; }, bindSampler() {}, deleteSampler() {},
      drawArrays() {}, drawElements() {}, drawArraysInstanced() {}, drawElementsInstanced() {},
      uniform1i() {}, uniform1f() {}, uniform2f() {}, uniform3f() {}, uniform4f() {},
      uniform1fv() {}, uniform2fv() {}, uniform3fv() {}, uniform4fv() {},
      uniform1iv() {}, uniform2iv() {}, uniform3iv() {}, uniform4iv() {},
      uniformMatrix4fv() {}, uniformMatrix3fv() {}, uniformMatrix2fv() {},
      readPixels(x, y, w, h, format, type, pixels) { writePixels(x, y, w, h, pixels); },
      getVertexAttrib(index, pname) {
        pname >>>= 0;
        if (pname === 0x8622) return false;
        if (pname === 0x8623) return 4;
        if (pname === 0x8624) return 5126;
        if (pname === 0x8625) return owner.floatArray([0, 0, 0, 1]);
        if (pname === 0x8626) return 4;
        if (pname === 0x886A) return false;
        if (pname === 0x88FE) return 0;
        if (pname === 0x889F) return null;
        return null;
      },
      getTexParameter(target, pname) {
        pname >>>= 0;
        if (pname === 0x2800) return 9729;
        if (pname === 0x2801) return 9986;
        if (pname === 0x2802 || pname === 0x2803) return 10497;
        return null;
      },
      getRenderbufferParameter(target, pname) {
        pname >>>= 0;
        if (pname === 0x8D54 || pname === 0x8D55) return 0;
        if (pname === 0x8D59) return 0x8D41;
        if (pname === 0x8CA3) return 0x8058;
        return null;
      },
      getFramebufferAttachmentParameter() { return null; },
      getQuery() { return null; }, createQuery() { return { __swQuery: true }; }, deleteQuery() {},
      beginQuery() {}, endQuery() {},
      getActiveAttrib() { return null; }, getActiveUniform() { return null; }, getUniform() { return null; },
      getUniformBlockIndex() { return 0; },
      getActiveUniformBlockParameter() { return null; },
      fenceSync() { return { __swSync: true }; }, isSync() { return false; }, deleteSync() {},
      clientWaitSync() { return 0x911A; }, waitSync() {}, getSyncParameter() { return null; },
    };
    const defineValue = (name, value, enumerable) => {
      Object.defineProperty(ctx, name, { value: value, writable: true, configurable: true, enumerable: enumerable });
    };
    for (const name of Object.getOwnPropertyNames(proto)) {
      if (name === 'constructor' || Object.prototype.hasOwnProperty.call(impl, name)) continue;
      const descriptor = Object.getOwnPropertyDescriptor(proto, name);
      if (!descriptor || typeof descriptor.value !== 'function') continue;
      defineValue(name, noop, false);
    }
    for (const name of Object.getOwnPropertyNames(impl)) {
      defineValue(name, mark(impl[name]), false);
    }
    const buffer = new Uint8ClampedArray(s.width * s.height * 4);
    writePixels(0, 0, s.width, s.height, buffer);
    ctx._buf = buffer; ctx._w = s.width; ctx._h = s.height;
    for (const [name, getter] of [
      ['canvas', () => canvas],
      ['drawingBufferWidth', () => Math.max(1, canvas.width | 0 || 300)],
      ['drawingBufferHeight', () => Math.max(1, canvas.height | 0 || 150)],
      ['drawingBufferColorSpace', () => 'srgb'],
      ['unpackColorSpace', () => 'srgb'],
    ]) {
      Object.defineProperty(ctx, name, { get: mark(getter), configurable: true, enumerable: true });
    }
    return ctx;
  }
  __obscuraWebGL2Context = gl => gl && gl.__swWebGL2 !== undefined
    ? gl.__swWebGL2 : (getContextRecord(gl)?.webgl2);
  return function __obscuraCreateWebGL(canvas, options, webgl2) {
    if (globalThis.__obscura_webgl_disabled) return null;
    if (!globalThis.__obscura_webgl_swiftshader || typeof ops.op_native_webgl_create !== 'function') {
      return __swCreateContext(canvas, options, webgl2);
    }"""

WEBGL_IDENTITY_NATIVE_FALLBACK_ANCHOR = """    const state = startContext(canvas, canvas._nid, webgl2, encodeOptions(attributes), false);
    if (!state) return null;"""
WEBGL_IDENTITY_NATIVE_FALLBACK_REPL = """    const state = startContext(canvas, canvas._nid, webgl2, encodeOptions(attributes), false);
    if (!state) return __swCreateContext(canvas, options, webgl2);"""


def _ensure_patch(path, marker, anchor, repl, label):
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    if marker in src:
        return 0
    count = src.count(anchor)
    if count != 1:
        print(f"FAIL anchor {label} in {path}: found {count} times")
        return 1
    src = src.replace(anchor, repl)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(src)
    print(f"patched {label} in {path}")
    return 0


SNAPSHOT_SCREEN_ANCHOR = """        const descriptor = Object.getOwnPropertyDescriptor(constructor.prototype, name);
        if (!descriptor) throw Error('Missing snapshot member: ' + constructor.name + '.' + String(name));"""
SNAPSHOT_SCREEN_REPL = """        const descriptor = Object.getOwnPropertyDescriptor(constructor.prototype, name);
        if (!descriptor) {
          // Screen getters are installed natively at runtime by the device-profile patch.
          if (constructor === Screen) continue;
          throw Error('Missing snapshot member: ' + constructor.name + '.' + String(name));
        }"""


OFFSCREEN_WEBGL_ANCHOR = """    getContext(type) {
      const state = record(this);
      if (arguments.length < 1) throw new TypeError('Missing context identifier');
      if (`${type}` !== '2d' || !globalThis.document) return null;"""

OFFSCREEN_WEBGL_REPL = """    getContext(type, options = undefined) {
      const state = record(this);
      if (arguments.length < 1) throw new TypeError('Missing context identifier');
      const kind = `${type}`;
      if (kind === 'webgl' || kind === 'experimental-webgl' || kind === 'webgl2') {
        if (state.context) {
          const Context2D = _canvas2DClass ??= _createCanvas2DClass();
          if (state.context instanceof Context2D) return null;
          return typeof __obscuraWebGL2Context === 'function' &&
            __obscuraWebGL2Context(state.context) === (kind === 'webgl2') ? state.context : null;
        }
        if (typeof __obscuraCreateWebGL !== 'function') return null;
        const gl = __obscuraCreateWebGL(this, options, kind === 'webgl2');
        if (gl) state.context = gl;
        return gl;
      }
      if (kind !== '2d' || !globalThis.document) return null;"""


def apply_webgl_identity(src_root):
    """Give every build a software-rendering WebGL identity.

    Default: getContext('webgl') returns a real context object reporting the
    SwiftShader software renderer. Optional feature webgl-swiftshader (off by
    default): the native SwiftShader helper runs and reports the profile's
    low-power integrated GPU instead.
    """
    runtime = os.path.join(src_root, "crates/obscura-js/src/runtime.rs")
    rc = _ensure_patch(runtime, "__obscura_webgl_identity", WEBGL_IDENTITY_RUNTIME_ANCHOR,
                       WEBGL_IDENTITY_RUNTIME_REPL, "webgl identity env globals")
    if rc:
        return rc
    with open(runtime, "r", encoding="utf-8") as fh:
        src = fh.read()
    if '            "__obscura_webgl_vendor",' not in src:
        row = WEBGL_IDENTITY_RUNTIME_LIST_ANCHOR
        start = src.find(row)
        if start < 0:
            print(f"FAIL anchor webgl identity global list in {runtime}")
            return 1
        end = src.find("] = [", start)
        if end < 0:
            print(f"FAIL anchor webgl identity global list end in {runtime}")
            return 1
        declaration = src[start:end + 5]
        count = int(declaration[len("        const IDENTITY_GLOBALS: [&str; "):-5])
        src = src[:start] + declaration.replace(f"[&str; {count}]", f"[&str; {count + 5}]") + src[end + 5:]
        marker = '            "__obscura_mem",\n            "__obscura_tz_installed",\n        ];'
        if marker not in src:
            print(f"FAIL anchor webgl identity copy list in {runtime}")
            return 1
        src = src.replace(marker, WEBGL_IDENTITY_RUNTIME_NAMES_REPL, 1)
        with open(runtime, "w", encoding="utf-8") as fh:
            fh.write(src)
        print(f"patched webgl identity global list in {runtime}")
    rc = _ensure_patch(os.path.join(src_root, "crates/obscura-js/js/bootstrap.js"),
                       "__obscura_webgl_vendor", WEBGL_IDENTITY_BOOTSTRAP_ANCHOR,
                       WEBGL_IDENTITY_BOOTSTRAP_REPL, "webgl gpu env override")
    if rc:
        return rc
    rc = _ensure_patch(os.path.join(src_root, "crates/obscura-js/js/bootstrap.js"),
                       "__obscuraCreateWebGL(this, options, kind === 'webgl2')",
                       OFFSCREEN_WEBGL_ANCHOR, OFFSCREEN_WEBGL_REPL, "offscreen webgl getContext")
    if rc:
        return rc
    webgl = os.path.join(src_root, "crates/obscura-js/js/webgl.js")
    rc = _ensure_patch(webgl, "__swCreateContext", WEBGL_IDENTITY_CREATE_ANCHOR,
                       WEBGL_IDENTITY_CREATE_REPL, "software webgl identity")
    if rc:
        return rc
    rc = _ensure_patch(webgl, "__swCreateContext(canvas, options, webgl2);",
                       WEBGL_IDENTITY_NATIVE_FALLBACK_ANCHOR,
                       WEBGL_IDENTITY_NATIVE_FALLBACK_REPL, "software webgl native fallback")
    if rc:
        return rc
    for crate, anchor, repl in [
        ("crates/obscura-cli/Cargo.toml", WEBGL_IDENTITY_CARGO_CLI_ANCHOR, WEBGL_IDENTITY_CARGO_CLI_REPL),
        ("crates/obscura-browser/Cargo.toml", WEBGL_IDENTITY_CARGO_BROWSER_ANCHOR, WEBGL_IDENTITY_CARGO_BROWSER_REPL),
        ("crates/obscura-js/Cargo.toml", WEBGL_IDENTITY_CARGO_JS_ANCHOR, WEBGL_IDENTITY_CARGO_JS_REPL),
    ]:
        rc = _ensure_patch(os.path.join(src_root, crate), "webgl-swiftshader =", anchor, repl,
                           "webgl-swiftshader feature")
        if rc:
            return rc
    rc = _ensure_patch(os.path.join(src_root, "crates/obscura-js/src/native_canvas.rs"),
                       "A webgl-swiftshader build enables the native helper by default",
                       WEBGL_NATIVE_ENABLE_ANCHOR, WEBGL_NATIVE_ENABLE_REPL,
                       "webgl-swiftshader auto enable")
    if rc:
        return rc
    rc = _ensure_patch(os.path.join(src_root, "crates/obscura-js/src/native_canvas.rs"),
                       "resolve_webgl_path",
                       WEBGL_NATIVE_PATH_ANCHOR, WEBGL_NATIVE_PATH_REPL,
                       "webgl-swiftshader helper discovery")


WEBGL_NATIVE_ENABLE_ANCHOR = """        ensure!(
            std::env::var("OBSCURA_WEBGL_ENABLE").as_deref() == Ok("1"),
            "native WebGL is disabled"
        );"""

WEBGL_NATIVE_ENABLE_REPL = """        // A webgl-swiftshader build enables the native helper by default;
        // OBSCURA_WEBGL_ENABLE=0 keeps it off, and the plain native-webgl
        // build still requires an explicit OBSCURA_WEBGL_ENABLE=1.
        let webgl_enabled = std::env::var("OBSCURA_WEBGL_ENABLE").as_deref() == Ok("1")
            || (cfg!(feature = "webgl-swiftshader")
                && !std::env::var("OBSCURA_WEBGL_ENABLE").as_deref().is_ok_and(|value| value == "0"));
        ensure!(webgl_enabled, "native WebGL is disabled");"""

WEBGL_NATIVE_PATH_ANCHOR = """        let helper =
            std::env::var_os("OBSCURA_WEBGL_HELPER").context("graphics helper not configured")?;
        let runtime = std::env::var_os("OBSCURA_WEBGL_RUNTIME_DIR")
            .context("graphics runtime not configured")?;"""

WEBGL_NATIVE_PATH_REPL = """        let resolve_webgl_path = |env_name: &str, candidates: &[&str]| -> Option<std::path::PathBuf> {
            if let Some(value) = std::env::var_os(env_name) {
                if !value.is_empty() {
                    return Some(std::path::PathBuf::from(value));
                }
            }
            let exe = std::env::current_exe().ok()?;
            let dir = exe.parent()?;
            for relative in candidates {
                let path = dir.join(relative);
                if path.exists() {
                    return Some(path);
                }
            }
            None
        };
        let helper = resolve_webgl_path(
            "OBSCURA_WEBGL_HELPER",
            &[
                "obscura-webgl-helper",
                "webgl/obscura-webgl-helper",
                "obscura-webgl/obscura-webgl-helper",
            ],
        )
        .context("graphics helper not configured")?;
        let runtime = resolve_webgl_path(
            "OBSCURA_WEBGL_RUNTIME_DIR",
            &["webgl-runtime", "webgl/runtime", "obscura-webgl/runtime"],
        )
        .context("graphics runtime not configured")?;"""
RESIDUAL_JS = r'''
/* ---- CAPY-307: residual engine-layer gaps (performance surface, native
 * call disguise, constructor details) ---- */
(function _obscuraResidualGaps() {
  const G = globalThis;
  if (!G || typeof _markNative !== 'function') return;
  const nameOf = function (fn, name) {
    try { Object.defineProperty(fn, 'name', { value: name, configurable: true }); } catch (e) {}
    return fn;
  };
  const asGetter = function (fn, key) {
    try { Object.defineProperty(fn, 'name', { value: 'get ' + key, configurable: true }); } catch (e) {}
    try { _markNativeGetter(fn, key); } catch (e) {}
    return fn;
  };
  const asSetter = function (fn, key) {
    try { Object.defineProperty(fn, 'name', { value: 'set ' + key, configurable: true }); } catch (e) {}
    try { _markNativeSetter(fn, key); } catch (e) {}
    return fn;
  };
  const isNative = function (fn) {
    try { return Function.prototype.toString.call(fn).indexOf('[native code]') !== -1; } catch (e) { return true; }
  };
  const defineGetter = function (target, key, fn) {
    Object.defineProperty(target, key, { get: asGetter(fn, key), set: undefined, enumerable: true, configurable: true });
  };

  /* ---- performance surface ---- */
  (function () {
    const perf = G.performance;
    const PerformanceCtor = G.Performance;
    if (!perf || !PerformanceCtor || !PerformanceCtor.prototype) return;
    const proto = PerformanceCtor.prototype;

    // timeOrigin is an integer millisecond timestamp.
    try {
      const desc = Object.getOwnPropertyDescriptor(perf, 'timeOrigin');
      if (desc && !desc.get) {
        const fixed = Math.floor(Number(desc.value) || Date.now());
        Object.defineProperty(perf, 'timeOrigin', {
          get: asGetter(function () { return fixed; }, 'timeOrigin'),
          set: undefined, enumerable: true, configurable: true,
        });
      }
    } catch (e) {}
    const origin = function () {
      const raw = Number(perf.timeOrigin);
      return Number.isFinite(raw) ? Math.floor(raw) : Math.floor(Date.now());
    };

    // performance.now lives on Performance.prototype and reports as native.
    try {
      if (!Object.prototype.hasOwnProperty.call(proto, 'now')) {
        const impl = perf.now;
        const protoNow = _markNative(nameOf(function now() { return impl.call(perf); }, 'now'));
        Object.defineProperty(proto, 'now', { value: protoNow, writable: true, enumerable: true, configurable: true });
        delete perf.now;
      }
    } catch (e) {}

    const entryProto = G.PerformanceEntry && G.PerformanceEntry.prototype;
    const makeEntry = function (fields, tag) {
      const entry = entryProto ? Object.create(entryProto) : {};
      Object.defineProperty(entry, Symbol.toStringTag, { value: tag, configurable: true });
      for (const key of Object.keys(fields)) {
        Object.defineProperty(entry, key, { value: fields[key], enumerable: true, configurable: true });
      }
      Object.defineProperty(entry, 'toJSON', {
        value: _markNative(nameOf(function toJSON() {
          const out = {};
          for (const key of Object.keys(this)) out[key] = this[key];
          return out;
        }, 'toJSON')),
        writable: true, enumerable: true, configurable: true,
      });
      return entry;
    };
    const navigationEntry = function () {
      const elapsed = Math.max(0, Math.round(perf.now ? perf.now() : 0));
      const duration = Math.max(elapsed, 140);
      const nav = perf.navigation || { type: 0, redirectCount: 0 };
      const kind = ['navigate', 'reload', 'back_forward'][nav.type | 0] || 'navigate';
      const dcl = Math.round(duration * 0.55);
      const interactive = Math.round(duration * 0.5);
      return makeEntry({
        name: String((G.location && G.location.href) || ''),
        entryType: 'navigation',
        startTime: 0,
        duration: duration,
        redirectCount: nav.redirectCount | 0,
        type: kind,
        unloadEventStart: 0,
        unloadEventEnd: 0,
        domInteractive: interactive,
        domContentLoadedEventStart: interactive,
        domContentLoadedEventEnd: dcl,
        loadEventStart: duration,
        loadEventEnd: duration,
        fetchStart: 0,
        domainLookupStart: 0,
        domainLookupEnd: 0,
        connectStart: 0,
        connectEnd: 7,
        secureConnectionStart: 2,
        requestStart: 9,
        responseStart: 31,
        responseEnd: 38,
        nextHopProtocol: 'h2',
        workerStart: 0,
        redirectStart: 0,
        redirectEnd: 0,
        transferSize: 21500,
        encodedBodySize: 19800,
        decodedBodySize: 47000,
        responseStatus: 200,
        serverTiming: [],
        deliveryType: 'cache',
        renderBlockingStatus: 'blocking',
      }, 'PerformanceNavigationTiming');
    };
    const resourceEntries = function () {
      const out = [];
      const doc = G.document;
      if (!doc || typeof doc.getElementsByTagName !== 'function') return out;
      const tags = [['script', 'script'], ['link', 'link'], ['img', 'img'], ['iframe', 'iframe'], ['video', 'video'], ['audio', 'audio']];
      let index = 0;
      for (const pair of tags) {
        let list;
        try { list = doc.getElementsByTagName(pair[0]); } catch (e) { continue; }
        for (let i = 0; i < list.length && index < 64; i++) {
          const el = list[i];
          let url = el.currentSrc || el.src || el.href || '';
          if (!url && el.getAttribute) url = el.getAttribute('src') || el.getAttribute('href') || '';
          if (!url) continue;
          const start = 24 + index * 9;
          const duration = 11 + ((index * 17) % 43);
          index++;
          out.push(makeEntry({
            name: String(url),
            entryType: 'resource',
            startTime: start,
            duration: duration,
            initiatorType: pair[1] === 'link' ? 'link' : pair[1],
            nextHopProtocol: 'h2',
            workerStart: 0,
            redirectStart: 0,
            redirectEnd: 0,
            fetchStart: start,
            domainLookupStart: start,
            domainLookupEnd: start + 1,
            connectStart: start + 1,
            connectEnd: start + 4,
            secureConnectionStart: start + 2,
            requestStart: start + 5,
            responseStart: start + duration - 4,
            responseEnd: start + duration,
            transferSize: 4000 + ((index * 733) % 21000),
            encodedBodySize: 3800 + ((index * 641) % 19000),
            decodedBodySize: 9000 + ((index * 1877) % 52000),
            responseStatus: 200,
            serverTiming: [],
            deliveryType: 'cache',
            renderBlockingStatus: pair[1] === 'link' ? 'blocking' : 'non-blocking',
          }, 'PerformanceResourceTiming'));
        }
      }
      return out;
    };
    const extras = function () { return [navigationEntry()].concat(resourceEntries()); };
    const sorted = function (list) {
      return list.sort(function (a, b) { return (a.startTime || 0) - (b.startTime || 0); });
    };
    const originalGetEntries = proto.getEntries;
    const originalGetEntriesByType = proto.getEntriesByType;
    const originalGetEntriesByName = proto.getEntriesByName;
    if (typeof originalGetEntries === 'function') {
      proto.getEntries = _markNative(nameOf(function getEntries() {
        return sorted(originalGetEntries.call(this).concat(extras()));
      }, 'getEntries'));
    }
    if (typeof originalGetEntriesByType === 'function') {
      proto.getEntriesByType = _markNative(nameOf(function getEntriesByType(type) {
        const base = originalGetEntriesByType.call(this, type);
        const wanted = String(type);
        const extra = extras().filter(function (entry) { return entry.entryType === wanted; });
        return sorted(base.concat(extra));
      }, 'getEntriesByType'));
    }
    if (typeof originalGetEntriesByName === 'function') {
      proto.getEntriesByName = _markNative(nameOf(function getEntriesByName(name, type) {
        const base = originalGetEntriesByName.call(this, name, type);
        const wanted = String(name);
        const extra = extras().filter(function (entry) {
          return entry.name === wanted && (type === undefined || entry.entryType === String(type));
        });
        return sorted(base.concat(extra));
      }, 'getEntriesByName'));
    }
    if (!proto.toJSON) {
      proto.toJSON = _markNative(nameOf(function toJSON() {
        return { timeOrigin: origin() };
      }, 'toJSON'));
    }
    try {
      if (!('eventCounts' in perf)) {
        const counts = new Map();
        const countsGetter = function (type) { return counts.get(String(type)) || 0; };
        const api = {
          get: countsGetter,
          has: function (type) { return counts.has(String(type)); },
          entries: function () { return counts.entries(); },
          keys: function () { return counts.keys(); },
          values: function () { return counts.values(); },
          forEach: function (callback, thisArg) {
            counts.forEach(function (value, key) { callback.call(thisArg, value, key, api); });
          },
        };
        Object.defineProperty(api, Symbol.toStringTag, { value: 'EventCounts', configurable: true });
        Object.defineProperty(api, 'size', {
          get: asGetter(function () { return counts.size; }, 'size'),
          enumerable: true, configurable: true,
        });
        for (const key of ['get', 'has', 'entries', 'keys', 'values', 'forEach']) {
          Object.defineProperty(api, key, {
            value: _markNative(nameOf(api[key], key)),
            writable: true, enumerable: true, configurable: true,
          });
        }
        Object.defineProperty(api, Symbol.iterator, { value: api.entries, configurable: true });
        Object.defineProperty(perf, 'eventCounts', {
          get: asGetter(function () { return api; }, 'eventCounts'),
          enumerable: true, configurable: true,
        });
      }
    } catch (e) {}
    try {
      if (G.PerformanceObserver) {
        Object.defineProperty(G.PerformanceObserver, 'supportedEntryTypes', {
          get: function () { return ['mark', 'measure', 'navigation', 'resource']; },
          configurable: true,
        });
      }
    } catch (e) {}
  })();

  /* ---- window event target methods: native name, Firefox arity ---- */
  try {
    G.addEventListener = _markNative(nameOf(function addEventListener(type, listener) {
      _eventTargetAdd(G, type, listener, arguments[2]);
    }, 'addEventListener'));
    G.removeEventListener = _markNative(nameOf(function removeEventListener(type, listener) {
      _eventTargetRemove(G, type, listener, arguments[2]);
    }, 'removeEventListener'));
    G.dispatchEvent = _markNative(nameOf(function dispatchEvent(event) {
      return _eventTargetDispatch(G, event, true);
    }, 'dispatchEvent'));
  } catch (e) {}

  /* ---- fetch: native name and arity ---- */
  try {
    const rawFetch = G.fetch;
    if (typeof rawFetch === 'function' && rawFetch.name !== 'fetch') {
      G.fetch = _markNative(nameOf(function fetch(input) {
        return rawFetch(input, arguments.length > 1 ? arguments[1] : {});
      }, 'fetch'));
    }
  } catch (e) {}

  /* ---- Navigator brand and the window.clientInformation alias ---- */
  try {
    if (G.Navigator && G.Navigator.prototype) {
      Object.defineProperty(G.Navigator.prototype, Symbol.toStringTag, { value: 'Navigator', configurable: true });
    }
    if (!('clientInformation' in G)) {
      Object.defineProperty(G, 'clientInformation', {
        get: asGetter(function () { return G.navigator; }, 'clientInformation'),
        enumerable: true, configurable: true,
      });
    }
  } catch (e) {}

  /* ---- SubtleCrypto: methods belong on the prototype ---- */
  try {
    const subtle = G.crypto && G.crypto.subtle;
    const SubtleCryptoCtor = G.SubtleCrypto;
    if (subtle && SubtleCryptoCtor && SubtleCryptoCtor.prototype) {
      const proto = SubtleCryptoCtor.prototype;
      Object.defineProperty(proto, Symbol.toStringTag, { value: 'SubtleCrypto', configurable: true });
      for (const key of Object.getOwnPropertyNames(subtle)) {
        if (key === 'constructor' || Object.prototype.hasOwnProperty.call(proto, key)) continue;
        const desc = Object.getOwnPropertyDescriptor(subtle, key);
        if (!desc || desc.get || desc.set || typeof desc.value !== 'function') continue;
        Object.defineProperty(proto, key, {
          value: _markNative(nameOf(desc.value, key)),
          writable: true, enumerable: true, configurable: true,
        });
        try { delete subtle[key]; } catch (e) {}
      }
    }
  } catch (e) {}

  /* ---- Audio constructors: tags and the BaseAudioContext chain ---- */
  try {
    const AudioCtor = G.AudioContext;
    const OfflineCtor = G.OfflineAudioContext;
    if (AudioCtor && OfflineCtor) {
      const tag = function (ctor, string) {
        if (!ctor || !ctor.prototype) return;
        Object.defineProperty(ctor.prototype, Symbol.toStringTag, { value: string, configurable: true });
      };
      tag(AudioCtor, 'AudioContext');
      tag(OfflineCtor, 'OfflineAudioContext');
      if (!G.BaseAudioContext) {
        const Base = function BaseAudioContext() { throw new TypeError('Illegal constructor'); };
        Base.prototype = Object.create(G.EventTarget ? G.EventTarget.prototype : Object.prototype);
        Object.defineProperty(Base.prototype, 'constructor', { value: Base, writable: true, configurable: true });
        Object.defineProperty(Base.prototype, Symbol.toStringTag, { value: 'BaseAudioContext', configurable: true });
        G.BaseAudioContext = _markNative(Base);
        for (const ctor of [AudioCtor, OfflineCtor]) {
          const parent = Object.getPrototypeOf(ctor.prototype);
          if (parent && parent !== G.Object.prototype && parent !== Base.prototype) {
            Object.setPrototypeOf(Base.prototype, parent);
          }
          Object.setPrototypeOf(ctor.prototype, Base.prototype);
        }
      }
    }
  } catch (e) {}

  /* ---- Sweep: anything still showing JavaScript source reports as native ---- */
  (function () {
    const sweep = function (target) {
      if (!target || (typeof target !== 'object' && typeof target !== 'function')) return;
      let names;
      try { names = Object.getOwnPropertyNames(target); } catch (e) { return; }
      for (const key of names) {
        if (key === 'constructor' || key === 'prototype') continue;
        let desc;
        try { desc = Object.getOwnPropertyDescriptor(target, key); } catch (e) { continue; }
        if (!desc) continue;
        try {
          if (typeof desc.value === 'function') {
            if (!isNative(desc.value)) {
              if (!desc.value.name && key.charAt(0) !== '_') {
                Object.defineProperty(desc.value, 'name', { value: key, configurable: true });
              }
              _markNative(desc.value);
            }
          } else {
            if (typeof desc.get === 'function' && !isNative(desc.get)) {
              Object.defineProperty(desc.get, 'name', { value: 'get ' + key, configurable: true });
              _markNativeGetter(desc.get, key);
            }
            if (typeof desc.set === 'function' && !isNative(desc.set)) {
              Object.defineProperty(desc.set, 'name', { value: 'set ' + key, configurable: true });
              _markNativeSetter(desc.set, key);
            }
          }
        } catch (e) {}
      }
    };
    sweep(G);
    const names = ['Document', 'HTMLElement', 'Element', 'Node', 'Navigator', 'Screen', 'EventTarget', 'Event',
      'HTMLCanvasElement', 'CanvasRenderingContext2D', 'WebGLRenderingContext', 'WebGL2RenderingContext',
      'Location', 'History', 'Storage', 'HTMLInputElement', 'MouseEvent', 'KeyboardEvent',
      'XMLHttpRequest', 'HTMLDocument', 'DOMRect', 'DOMRectReadOnly', 'DOMRectReadOnly', 'SVGElement',
      'AudioContext', 'OfflineAudioContext', 'BaseAudioContext', 'SubtleCrypto', 'Crypto', 'Performance',
      'PerformanceEntry', 'PerformanceObserver', 'PerformanceObserverEntryList', 'Window'];
    for (const name of names) {
      const ctor = G[name];
      if (typeof ctor === 'function' && ctor.prototype) sweep(ctor.prototype);
    }
  })();
})();
'''

RESIDUAL_JS_MARKERS = ("_obscuraResidualGaps",)
RESIDUAL_JS_ANCHOR = "(function _markBuiltinsNative() {"

# innerText: rows and cells are laid out as flex boxes, so their styled
# display must still be the table role the text walker breaks on; text inside
# <pre> keeps its authored whitespace.
RESIDUAL_BOOTSTRAP_PATCHES = [
    (
        "innerText table and pre",
        """function _collectInnerText(node, items, inheritedVisibility = 'visible', styleOf = getComputedStyle) {
  if (node.nodeType === 3) {
    if (inheritedVisibility === 'visible') items.push(node.data ?? '');
    return;
  }
  if (node.nodeType !== 1) return;

  const style = styleOf(node);
  const display = style.display;
  if (display === 'none') return;
  const visibility = style.visibility || inheritedVisibility;
  if (visibility === 'visible' && node.tagName === 'BR') {
    items.push('\\n');
    return;
  }
  const breaks = visibility === 'visible'
    ? (node.tagName === 'P' ? 2 : (_innerTextBlockDisplays.has(display) ? 1 : 0))
    : 0;
  if (breaks) items.push(breaks);
  for (const child of node.childNodes) {
    _collectInnerText(child, items, visibility, styleOf);
  }
  if (visibility !== 'visible') return;
  if (display === 'table-cell') items.push('\\t');
  if (display === 'table-row') items.push('\\n');
  if (breaks) items.push(breaks);
}""",
        """function _collectInnerText(node, items, inheritedVisibility = 'visible', styleOf = getComputedStyle, preformatted = false) {
  if (node.nodeType === 3) {
    if (inheritedVisibility === 'visible') {
      const text = node.data ?? '';
      items.push(preformatted ? { pre: text } : text);
    }
    return;
  }
  if (node.nodeType !== 1) return;

  const style = styleOf(node);
  const tag = node.tagName;
  // Rows and cells lay out as flex boxes internally; their styled display is
  // still the table role that breaks rows and separates cells.
  let display = style.display;
  if (tag === 'TD' || tag === 'TH') display = 'table-cell';
  else if (tag === 'TR') display = 'table-row';
  else if (tag === 'TABLE') display = 'table';
  if (display === 'none') return;
  const visibility = style.visibility || inheritedVisibility;
  if (visibility === 'visible' && tag === 'BR') {
    items.push('\\n');
    return;
  }
  const herePreformatted = preformatted || tag === 'PRE' || tag === 'TEXTAREA';
  const breaks = visibility === 'visible'
    ? (tag === 'P' ? 2 : (_innerTextBlockDisplays.has(display) ? 1 : 0))
    : 0;
  if (breaks) items.push(breaks);
  for (const child of node.childNodes) {
    _collectInnerText(child, items, visibility, styleOf, herePreformatted);
  }
  if (visibility !== 'visible') return;
  if (display === 'table-cell') items.push('\\t');
  if (display === 'table-row') items.push('\\n');
  if (breaks) items.push(breaks);
}""",
    ),
    (
        "innerText preformatted assembly",
        """  let result = '';
  let pendingBreaks = 0;
  for (const item of items) {
    if (typeof item === 'number') {
      pendingBreaks = Math.max(pendingBreaks, item);
      continue;
    }
    const text = item === '\\n' || item === '\\t'
      ? item
      : String(item).replace(/[\\t\\n\\f\\r ]+/g, ' ');
    if (!text || (pendingBreaks && text === ' ')) continue;
    if (pendingBreaks && result) result += '\\n'.repeat(pendingBreaks);
    pendingBreaks = 0;
    result += text;
  }
  return result.replace(/ +/g, ' ').replace(/ *\\n */g, '\\n')
    .replace(/^[ \\n\\t]+|[ \\n\\t]+$/g, '');""",
        """  const verbatim = [];
  let result = '';
  let pendingBreaks = 0;
  for (const item of items) {
    if (typeof item === 'number') {
      pendingBreaks = Math.max(pendingBreaks, item);
      continue;
    }
    if (item && typeof item === 'object') {
      if (pendingBreaks && result) result += '\\n'.repeat(pendingBreaks);
      pendingBreaks = 0;
      verbatim.push(item.pre);
      result += '\\ue000' + (verbatim.length - 1) + '\\ue001';
      continue;
    }
    const text = item === '\\n' || item === '\\t'
      ? item
      : String(item).replace(/[\\t\\n\\f\\r ]+/g, ' ');
    if (!text || (pendingBreaks && text === ' ')) continue;
    if (pendingBreaks && result) result += '\\n'.repeat(pendingBreaks);
    pendingBreaks = 0;
    result += text;
  }
  result = result.replace(/ +/g, ' ').replace(/ *\\n */g, '\\n')
    .replace(/\\t+(?=\\n)/g, '').replace(/^[ \\n\\t]+|[ \\n\\t]+$/g, '');
  if (verbatim.length) {
    result = result.replace(/\\ue000(\\d+)\\ue001/g, (_, index) => verbatim[+index]);
  }
  return result;""",
    ),
]

# `computed_display` never reported the table role of a cell box: `td`/`th`
# fall through to the internal flex container and answer "block", which is
# what made innerText separate cells with newlines.
RESIDUAL_RUST_PATCHES = [
    (
        "crates/obscura-render/src/paint.rs",
        "table cell computed display",
        """    } else if let Some(display) = style.table_row_display {""",
        """    } else if style.is_table_cell_box {
        "table-cell"
    } else if let Some(display) = style.table_row_display {""",
    ),
    (
        "crates/obscura-js/src/ops.rs",
        "inner text table roles and preformatted text",
        """        let mut parents_visible = vec![true];
        let mut pending: Vec<Step> =
            dom.children(NodeId::new(nid)).into_iter().rev().map(Step::Visit).collect();
        while let Some(step) = pending.pop() {
            let id = match step {
                Step::Visit(id) => id,
                Step::Close(open) => {
                    parents_visible.pop();""",
        """        let mut parents_visible = vec![true];
        let mut parents_pre = vec![false];
        let mut pending: Vec<Step> =
            dom.children(NodeId::new(nid)).into_iter().rev().map(Step::Visit).collect();
        while let Some(step) = pending.pop() {
            let id = match step {
                Step::Visit(id) => id,
                Step::Close(open) => {
                    parents_visible.pop();
                    parents_pre.pop();""",
    ),
    (
        "crates/obscura-js/src/ops.rs",
        "inner text tag roles",
        """            let tag = dom.with_node(id, |node| match &node.data {
                NodeData::Text { contents } => {
                    if parents_visible.last().copied().unwrap_or(true) {
                        text.push(contents);
                    }
                    None
                }
                // `tagName === 'BR'` / `'P'`, without building the name.
                NodeData::Element { name, .. } => Some((tag_name_is(name, "BR"), tag_name_is(name, "P"))),
                _ => None,
            })?;
            let Some((is_br, is_p)) = tag else { continue };
            let (display, visibility) = match cascade.as_mut() {
                Some(cache) => cache.cascade.resolve_display_and_visibility(dom, id),
                None => prepared.and_then(|prepared| prepared.computed_display_and_visibility(id)),
            }?;
            if display == "none" {
                continue;
            }
            let visible = visibility == "visible";
            if visible && is_br {
                text.push("\\n");
                continue;
            }""",
        """            let tag = dom.with_node(id, |node| match &node.data {
                NodeData::Text { contents } => {
                    if parents_visible.last().copied().unwrap_or(true) {
                        if parents_pre.last().copied().unwrap_or(false) {
                            text.push_raw(contents);
                        } else {
                            text.push(contents);
                        }
                    }
                    None
                }
                // `tagName === 'BR'` / `'P'`, without building the name.
                NodeData::Element { name, .. } => Some((
                    tag_name_is(name, "BR"),
                    tag_name_is(name, "P"),
                    tag_name_is(name, "TD") || tag_name_is(name, "TH"),
                    tag_name_is(name, "TR"),
                    tag_name_is(name, "TABLE"),
                    tag_name_is(name, "PRE") || tag_name_is(name, "TEXTAREA"),
                )),
                _ => None,
            })?;
            let Some((is_br, is_p, is_cell, is_row, is_table, is_pre)) = tag else { continue };
            let (computed_display, visibility) = match cascade.as_mut() {
                Some(cache) => cache.cascade.resolve_display_and_visibility(dom, id),
                None => prepared.and_then(|prepared| prepared.computed_display_and_visibility(id)),
            }?;
            if computed_display == "none" {
                continue;
            }
            // Rows and cells are internal flex boxes; the display they report
            // is still the table role innerText breaks and separates on.
            let display = if is_cell {
                "table-cell"
            } else if is_row {
                "table-row"
            } else if is_table {
                "table"
            } else {
                computed_display
            };
            let visible = visibility == "visible";
            if visible && is_br {
                text.push("\\n");
                continue;
            }""",
    ),
    (
        "crates/obscura-js/src/ops.rs",
        "inner text pre tracking",
        """            text.require_breaks(breaks);
            parents_visible.push(visible);
            pending.push(Step::Close(Open { visible, display, breaks }));""",
        """            text.require_breaks(breaks);
            parents_visible.push(visible);
            parents_pre.push(parents_pre.last().copied().unwrap_or(false) || is_pre);
            pending.push(Step::Close(Open { visible, display, breaks }));""",
    ),
    (
        "crates/obscura-js/src/ops.rs",
        "inner text verbatim spans",
        """#[cfg(feature = "render")]
#[derive(Default)]
struct InnerText {
    result: String,
    /// Line breaks owed before the next text, the largest requested so far.
    pending_breaks: u8,
}""",
        """#[cfg(feature = "render")]
#[derive(Default)]
struct InnerText {
    result: String,
    /// Line breaks owed before the next text, the largest requested so far.
    pending_breaks: u8,
    /// Byte ranges of `result` copied from preformatted text: kept as authored.
    verbatim: Vec<(usize, usize)>,
}""",
    ),
    (
        "crates/obscura-js/src/ops.rs",
        "inner text raw push and finish",
        """    /// Collapse runs of spaces, drop spaces around newlines, and trim.
    fn finish(self) -> String {
        let mut out = String::with_capacity(self.result.len());
        let mut chars = self.result.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                ' ' => {
                    while chars.peek() == Some(&' ') {
                        chars.next();
                    }
                    // A space run directly before a newline belongs to it.
                    if chars.peek() != Some(&'\\n') {
                        out.push(' ');
                    }
                }
                '\\n' => {
                    out.push('\\n');
                    while chars.peek() == Some(&' ') {
                        chars.next();
                    }
                }
                other => out.push(other),
            }
        }
        out.trim_matches([' ', '\\n', '\\t']).to_owned()
    }""",
        """    /// One text node inside a preformatted element: kept exactly as authored.
    fn push_raw(&mut self, item: &str) {
        if item.is_empty() {
            return;
        }
        if self.pending_breaks > 0 && !self.result.is_empty() {
            for _ in 0..self.pending_breaks {
                self.result.push('\\n');
            }
        }
        self.pending_breaks = 0;
        let start = self.result.len();
        self.result.push_str(item);
        self.verbatim.push((start, self.result.len()));
    }

    /// Collapse runs of spaces, drop spaces around newlines, and trim. The
    /// verbatim ranges of preformatted text pass through untouched.
    fn finish(self) -> String {
        let bytes = self.result.as_bytes();
        let mut out = String::with_capacity(self.result.len());
        let mut spans = self.verbatim.into_iter().peekable();
        let mut i = 0usize;
        while i < bytes.len() {
            let next_span = spans.peek().copied();
            if let Some((start, end)) = next_span {
                if i == start {
                    out.push_str(&self.result[start..end]);
                    i = end;
                    spans.next();
                    continue;
                }
                if i > start {
                    spans.next();
                    continue;
                }
            }
            let c = self.result[i..].chars().next().unwrap();
            match c {
                ' ' => {
                    let mut j = i;
                    while j < bytes.len() && bytes[j] == b' ' {
                        j += 1;
                    }
                    // A space run directly before a newline belongs to it.
                    if self.result[j..].chars().next() != Some('\\n') {
                        out.push(' ');
                    }
                    i = j;
                }
                '\\t' => {
                    // A tab directly before a line break belongs to it.
                    let next = self.result[i + 1..].chars().next();
                    if next.is_some() && next != Some('\\n') {
                        out.push('\\t');
                    }
                    i += 1;
                }
                '\\n' => {
                    out.push('\\n');
                    let mut j = i + 1;
                    while j < bytes.len() && bytes[j] == b' ' {
                        j += 1;
                    }
                    i = j;
                }
                other => {
                    out.push(other);
                    i += other.len_utf8();
                }
            }
        }
        out.trim_matches([' ', '\\n', '\\t']).to_owned()
    }""",
    ),
    (
        "crates/obscura-js/src/inner_text_tests.rs",
        "inner text test keeps preformatted spacing",
        """    assert!(!body.contains("  "), "runs of spaces are collapsed: {body:?}");""",
        """    // <pre> keeps the spacing it was authored with; the rest still collapses.
    assert!(body.contains("  pre   formatted\n  text  "), "preformatted text keeps its spacing: {body:?}");
    let collapsed = body.replace("  pre   formatted\n  text  ", "");
    assert!(!collapsed.contains("  "), "runs of spaces are collapsed: {collapsed:?}");""",
    ),
]


def apply_residual(src_root):
    path = os.path.join(src_root, "crates/obscura-js/js/bootstrap.js")
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    for name, anchor, repl in RESIDUAL_BOOTSTRAP_PATCHES:
        if repl in src:
            continue
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor residual {name} in {path}: found {count} times")
            return 1
        src = src.replace(anchor, repl)
        print(f"patched residual {name} in {path}")
    if not all(marker in src for marker in RESIDUAL_JS_MARKERS):
        count = src.count(RESIDUAL_JS_ANCHOR)
        if count != 1:
            print(f"FAIL anchor residual js in {path}: found {count} times")
            return 1
        src = src.replace(RESIDUAL_JS_ANCHOR, RESIDUAL_JS.strip("\n") + "\n" + RESIDUAL_JS_ANCHOR)
        print(f"patched residual js in {path}")
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(src)
    for relative, name, anchor, repl in RESIDUAL_RUST_PATCHES:
        path = os.path.join(src_root, relative)
        with open(path, "r", encoding="utf-8") as fh:
            src = fh.read()
        if repl in src:
            print(f"already patched: {path} ({name})")
            continue
        count = src.count(anchor)
        if count != 1:
            print(f"FAIL anchor residual {name} in {path}: found {count} times")
            return 1
        src = src.replace(anchor, repl)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(src)
        print(f"patched residual {name} in {path}")
    return 0


def apply_creepjs_navigator_lies(src_root):
    """Clear CreepJS's last Navigator lie (two independent causes).

    1. CreepJS registers ./creep.js as a service worker. _swRunScript ran that
       script through new Function() in the page realm with a bare sandbox, so
       the script saw the page's `window` and took its page branch, re-running
       the prototype lie detector with scope = the sandbox (which has no
       Function).  That polluted window.__lieProps / __lieRecords with
       Navigator.* and Screen.* `failed prototype test execution` entries.
       Make the sandbox a real ServiceWorkerGlobalScope (WorkerGlobalScope +
       ServiceWorkerGlobalScope constructors, prototype chain) and shadow
       globalThis/window so the script takes its worker branch and stays off
       page globals.
    2. Plugin / MimeType instances carried name/filename/description/... as
       own enumerable data properties, so CreepJS getPluginLies saw strings in
       Object.values(plugin) and recorded Navigator.plugins lies
       ('invalid mimetype').  Chrome keeps WebIDL attributes on the prototype
       and exposes the plugin/mime-type names as named properties of the
       arrays; mirror that (Plugin keeps returning fresh MimeType entries per
       index, as Chromium does)."""
    path = os.path.join(src_root, "crates/obscura-js/js/bootstrap.js")
    steps = [
        (
            "service worker scope isolation",
            """    sandbox.self = sandbox;
    try {
      var fn = new Function('self', 'addEventListener', 'removeEventListener', 'skipWaiting', 'clients', 'registration', 'caches', 'fetch', 'console', 'location', 'importScripts', 'setTimeout', 'clearTimeout', text);
      fn.call(sandbox, sandbox, addListener, sandbox.removeEventListener, sandbox.skipWaiting, clients, reg, globalThis.caches, globalThis.fetch, globalThis.console, loc, sandbox.importScripts, setTimeout, clearTimeout);
    } catch (e) {}""",
            """    sandbox.self = sandbox;
    function _swGlobalScope() { throw new TypeError('Illegal constructor'); }
    function _swServiceGlobalScope() { throw new TypeError('Illegal constructor'); }
    _swServiceGlobalScope.prototype = Object.create(_swGlobalScope.prototype);
    _swServiceGlobalScope.prototype.constructor = _swServiceGlobalScope;
    try { Object.defineProperty(_swGlobalScope.prototype, Symbol.toStringTag, { value: 'WorkerGlobalScope', configurable: true }); } catch (e) {}
    try { Object.defineProperty(_swServiceGlobalScope.prototype, Symbol.toStringTag, { value: 'ServiceWorkerGlobalScope', configurable: true }); } catch (e) {}
    sandbox.EventTarget = globalThis.EventTarget;
    sandbox.WorkerGlobalScope = _swGlobalScope;
    sandbox.ServiceWorkerGlobalScope = _swServiceGlobalScope;
    try { Object.setPrototypeOf(sandbox, _swServiceGlobalScope.prototype); } catch (e) {}
    var _swDomainGlobal = new Proxy(sandbox, {
      get: function (t, p) {
        if (p in t) return t[p];
        if (p === 'window' || p === 'document' || p === 'parent' || p === 'top' || p === 'frames' || p === 'opener') return undefined;
        return globalThis[p];
      },
    });
    try {
      var fn = new Function('self', 'globalThis', 'window', 'addEventListener', 'removeEventListener', 'skipWaiting', 'clients', 'registration', 'caches', 'fetch', 'console', 'location', 'importScripts', 'setTimeout', 'clearTimeout', text);
      fn.call(sandbox, sandbox, _swDomainGlobal, undefined, addListener, sandbox.removeEventListener, sandbox.skipWaiting, clients, reg, globalThis.caches, globalThis.fetch, globalThis.console, loc, sandbox.importScripts, setTimeout, clearTimeout);
    } catch (e) {}""",
        ),
        (
            "plugin prototype attributes",
            """function Plugin(name, filename, description, mimeTypes) {
  this.name = name;
  this.filename = filename;
  this.description = description;
  var mt = mimeTypes || [];
  for (let _i = 0; _i < mt.length; _i++) {
    Object.defineProperty(this, _i, {
      configurable: true,
      enumerable: true,
      get: () => new MimeType(mt[_i].type, mt[_i].description, mt[_i].suffixes, this),
    });
  }
  this.length = mt.length;
}""",
            """function Plugin(name, filename, description, mimeTypes) {
  Object.defineProperty(this, '_name', { value: name, configurable: true });
  Object.defineProperty(this, '_filename', { value: filename, configurable: true });
  Object.defineProperty(this, '_description', { value: description, configurable: true });
  Object.defineProperty(this, '_mimeTypes', { value: mimeTypes || [], configurable: true });
  var mt = mimeTypes || [];
  for (let _i = 0; _i < mt.length; _i++) {
    Object.defineProperty(this, _i, {
      configurable: true,
      enumerable: true,
      get: () => new MimeType(mt[_i].type, mt[_i].description, mt[_i].suffixes, this),
    });
  }
}
Object.defineProperties(Plugin.prototype, {
  name: { configurable: true, enumerable: true, get() { return this._name; } },
  filename: { configurable: true, enumerable: true, get() { return this._filename; } },
  description: { configurable: true, enumerable: true, get() { return this._description; } },
  length: { configurable: true, enumerable: true, get() { return this._mimeTypes.length; } },
});""",
        ),
        (
            "mimetype prototype attributes",
            """function MimeType(type, description, suffixes, plugin) {
  this.type = type;
  this.description = description;
  this.suffixes = suffixes;
  this.enabledPlugin = plugin || null;
}""",
            """function MimeType(type, description, suffixes, plugin) {
  Object.defineProperty(this, '_type', { value: type, configurable: true });
  Object.defineProperty(this, '_description', { value: description, configurable: true });
  Object.defineProperty(this, '_suffixes', { value: suffixes, configurable: true });
  Object.defineProperty(this, '_enabledPlugin', { value: plugin || null, configurable: true, writable: true });
}
Object.defineProperties(MimeType.prototype, {
  type: { configurable: true, enumerable: true, get() { return this._type; } },
  description: { configurable: true, enumerable: true, get() { return this._description; } },
  suffixes: { configurable: true, enumerable: true, get() { return this._suffixes; } },
  enabledPlugin: { configurable: true, enumerable: true, get() { return this._enabledPlugin; }, set(v) { this._enabledPlugin = v; } },
});""",
        ),
        (
            "plugin array named properties",
            """function PluginArray(items) {
  for (var _pi = 0; _pi < items.length; _pi++) this[_pi] = items[_pi];
  this.length = items.length;
}""",
            """function PluginArray(items) {
  for (var _pi = 0; _pi < items.length; _pi++) {
    this[_pi] = items[_pi];
    Object.defineProperty(this, String(items[_pi].name), { value: items[_pi], configurable: true, enumerable: false });
  }
  this.length = items.length;
}""",
        ),
        (
            "mimetype array named properties",
            """function MimeTypeArray(items) {
  for (var _i = 0; _i < items.length; _i++) this[_i] = items[_i];
  this.length = items.length;
}""",
            """function MimeTypeArray(items) {
  for (var _i = 0; _i < items.length; _i++) {
    this[_i] = items[_i];
    Object.defineProperty(this, String(items[_i].type), { value: items[_i], configurable: true, enumerable: false });
  }
  this.length = items.length;
}""",
        ),
    ]
    with open(path, "r", encoding="utf-8") as fh:
        existing_text = fh.read()
    for name, anchor, replacement in steps:
        if name in ("plugin array named properties", "mimetype array named properties") and \
                "function __obscura_consume_device_profile" in existing_text:
            continue
        if not _patch_once(path, name, anchor, replacement):
            return 1
    return 0


BLOB_HELPER_JS = r"""/* ---- obscura blob: local resolution + blob worker base ---- */
function _obscuraBlobLookupURL(url) {
  try {
    if (typeof __obscuraCore !== 'undefined' && __obscuraCore.ops && __obscuraCore.ops.op_blob_get) {
      const raw = __obscuraCore.ops.op_blob_get(String(url));
      if (raw) {
        const parsed = JSON.parse(raw);
        if (parsed && typeof parsed.text === 'string') {
          return { text: parsed.text, type: parsed.mime || 'application/octet-stream' };
        }
      }
    }
  } catch (e) {}
  try {
    const store = globalThis.__blobStore || (typeof window !== 'undefined' ? window.__blobStore : undefined);
    if (store && Object.prototype.hasOwnProperty.call(store, url)) {
      return { text: String(store[url]), type: 'application/octet-stream' };
    }
  } catch (e) {}
  return null;
}
function _obscuraWorkerBaseURL(url) {
  const s = String(url || '');
  if (s.startsWith('blob:')) {
    const inner = s.slice(5);
    try { return new URL(inner).href; } catch (e) { return inner || 'about:blank'; }
  }
  return s;
}
"""

BLOB_REGISTRY_RS = r"""static BLOB_STORE: std::sync::OnceLock<
    std::sync::Mutex<std::collections::HashMap<String, (String, String)>>,
> = std::sync::OnceLock::new();

fn blob_store() -> &'static std::sync::Mutex<std::collections::HashMap<String, (String, String)>> {
    BLOB_STORE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

pub fn blob_put(url: &str, text: &str, mime: &str) {
    if let Ok(mut store) = blob_store().lock() {
        store.insert(url.to_string(), (mime.to_string(), text.to_string()));
    }
}

pub fn blob_lookup(url: &str) -> Option<String> {
    blob_store()
        .lock()
        .ok()
        .and_then(|store| store.get(url).map(|(_, text)| text.clone()))
}

pub fn blob_revoke(url: &str) {
    if let Ok(mut store) = blob_store().lock() {
        store.remove(url);
    }
}

#[op2(fast)]
fn op_blob_put(#[string] url: String, #[string] text: String, #[string] mime: String) {
    blob_put(&url, &text, &mime);
}

#[op2]
#[string]
fn op_blob_get(#[string] url: String) -> String {
    blob_store()
        .lock()
        .ok()
        .and_then(|store| {
            store.get(&url).map(|(mime, text)| {
                serde_json::json!({"mime": mime, "text": text}).to_string()
            })
        })
        .unwrap_or_default()
}

#[op2(fast)]
fn op_blob_revoke(#[string] url: String) {
    blob_revoke(&url);
}

"""

BLOB_SCRIPT_BRANCH_RS = r"""                    if parsed.scheme() == "blob" {
                        if let Some(body) = obscura_js::ops::blob_lookup(&url) {
                            let mut headers = std::collections::HashMap::new();
                            headers.insert("content-type".to_string(), "text/javascript".to_string());
                            let resp = obscura_net::Response {
                                url: parsed,
                                status: 200,
                                headers,
                                body: body.into_bytes(),
                                redirected_from: Vec::new(),
                            };
                            return Some((
                                idx,
                                nid,
                                ClassicScriptFetchItem {
                                    order,
                                    url,
                                    result: Ok((None, resp)),
                                    intercepted_id: None,
                                    intercepted: false,
                                },
                            ));
                        }
                    }
"""


def apply_blob_local(src_root):
    """Resolve blob: URLs inside the engine instead of hitting the network.

    createObjectURL registers the blob text in a Rust-side registry (ops
    op_blob_put), so a Worker created from a blob URL can fetch(), XHR,
    importScripts() or load <script src="blob:..."> without a network round
    trip. Worker relative URLs resolve against the blob's inner URL instead
    of failing as an opaque-path base.
    """
    js_path = os.path.join(src_root, "crates/obscura-js/js/bootstrap.js")
    ops_path = os.path.join(src_root, "crates/obscura-js/src/ops.rs")
    page_path = os.path.join(src_root, "crates/obscura-browser/src/page.rs")
    steps = [
        (
            js_path,
            "blob helper",
            "const _fetch = (async function _fetch(input, init = {}, resourceType = \"Fetch\", workerHint = '') {",
            BLOB_HELPER_JS
            + "const _fetch = (async function _fetch(input, init = {}, resourceType = \"Fetch\", workerHint = '') {",
        ),
        (
            js_path,
            "blob fetch intercept",
            "  url = _resolveUrl(url);\n  // Normalize the method to uppercase, matching the Request constructor, so",
            "  url = _resolveUrl(url);\n"
            "  if (url.startsWith('blob:')) {\n"
            "    const _blobLocal = _obscuraBlobLookupURL(url);\n"
            "    if (_blobLocal) {\n"
            "      return _createInternalResponse(new TextEncoder().encode(_blobLocal.text), {\n"
            "        status: 200, statusText: 'OK',\n"
            "        headers: { 'content-type': _blobLocal.type || 'application/octet-stream' },\n"
            "        type: 'basic', url: url, redirected: false,\n"
            "      });\n"
            "    }\n"
            "    throw new TypeError('Failed to fetch');\n"
            "  }\n"
            "  // Normalize the method to uppercase, matching the Request constructor, so",
        ),
        (
            js_path,
            "blob dynamic script",
            "  let body;\n  if (task.url.startsWith('data:')) {",
            "  let body;\n"
            "  if (task.url.startsWith('blob:')) {\n"
            "    const _blobLocal = _obscuraBlobLookupURL(task.url);\n"
            "    if (!_blobLocal) throw new TypeError('Failed to fetch');\n"
            "    body = _blobLocal.text;\n"
            "  } else if (task.url.startsWith('data:')) {",
        ),
        (
            js_path,
            "blob importScripts",
            "        for (const url of urls) {\n          if (worker._terminated) return;\n          const raw = __obscuraCore.ops.op_fetch_url_sync(url, 'GET', '{}', _realmFrameId, true);",
            "        for (const url of urls) {\n"
            "          if (worker._terminated) return;\n"
            "          if (url.startsWith('blob:')) {\n"
            "            const _blobLocal = _obscuraBlobLookupURL(url);\n"
            "            if (!_blobLocal) throw new DOMException('Failed to fetch worker script', 'NetworkError');\n"
            "            _workerTimerEvaluator ??= new _workerFunction(\n"
            "              'with (this) { return function(source) { eval(source); }; }');\n"
            "            _workerTimerEvaluator.call(scope).call(scope, _blobLocal.text);\n"
            "            continue;\n"
            "          }\n"
            "          const raw = __obscuraCore.ops.op_fetch_url_sync(url, 'GET', '{}', _realmFrameId, true);",
        ),
        (
            js_path,
            "blob worker fetch base",
            "          const target = input instanceof RequestImpl ? input : new URLImpl(input, workerUrl).href;",
            "          const target = input instanceof RequestImpl ? input : new URLImpl(input, _obscuraWorkerBaseURL(workerUrl)).href;",
        ),
        (
            js_path,
            "blob worker Request base",
            "        super(input instanceof RequestImpl ? input : new URLImpl(input, workerUrl).href, init);",
            "        super(input instanceof RequestImpl ? input : new URLImpl(input, _obscuraWorkerBaseURL(workerUrl)).href, init);",
        ),
        (
            js_path,
            "blob worker nested Worker base",
            "        super(new URLImpl(url, workerUrl).href, ...options);",
            "        super(new URLImpl(url, _obscuraWorkerBaseURL(workerUrl)).href, ...options);",
        ),
        (
            js_path,
            "blob worker importScripts base",
            "          const url = _urlResolveOp(`${value}`, workerUrl);",
            "          const url = _urlResolveOp(`${value}`, _obscuraWorkerBaseURL(workerUrl));",
        ),
        (
            js_path,
            "blob createObjectURL registry",
            "    if (blob._bytes) {\n"
            "      let text = '';\n"
            "      try { text = new TextDecoder().decode(blob._bytes); } catch (e) {}\n"
            "      globalThis.__blobStore[id] = text;\n"
            "    } else if (typeof blob.text === 'function') {\n"
            "      blob.text().then(text => { globalThis.__blobStore[id] = text; });\n"
            "    } else {\n"
            "      globalThis.__blobStore[id] = '';\n"
            "    }\n"
            "    return id;",
            "    const _blobMime = (blob && typeof blob.type === 'string' && blob.type) || 'application/octet-stream';\n"
            "    const _blobRegister = (text) => {\n"
            "      try { globalThis.__blobStore[id] = text; } catch (e) {}\n"
            "      try {\n"
            "        if (typeof __obscuraCore !== 'undefined' && __obscuraCore.ops && __obscuraCore.ops.op_blob_put) {\n"
            "          __obscuraCore.ops.op_blob_put(id, String(text), String(_blobMime));\n"
            "        }\n"
            "      } catch (e) {}\n"
            "    };\n"
            "    if (blob._bytes) {\n"
            "      let text = '';\n"
            "      try { text = new TextDecoder().decode(blob._bytes); } catch (e) {}\n"
            "      _blobRegister(text);\n"
            "    } else if (typeof blob.text === 'function') {\n"
            "      blob.text().then(text => _blobRegister(text));\n"
            "    } else {\n"
            "      _blobRegister('');\n"
            "    }\n"
            "    return id;",
        ),
        (
            js_path,
            "blob revoke registry",
            "URL.revokeObjectURL = function(url) {\n  delete globalThis.__blobStore[url];\n};",
            "URL.revokeObjectURL = function(url) {\n"
            "  delete globalThis.__blobStore[url];\n"
            "  try {\n"
            "    if (typeof __obscuraCore !== 'undefined' && __obscuraCore.ops && __obscuraCore.ops.op_blob_revoke) {\n"
            "      __obscuraCore.ops.op_blob_revoke(url);\n"
            "    }\n"
            "  } catch (e) {}\n"
            "};",
        ),
        (
            js_path,
            "blob sync XHR",
            "  #sendSync() {\n    _obscuraSetFetchMeta();\n    const raw = __obscuraCore.ops.op_fetch_url_sync(this.#url, this.#method,",
            "  #sendSync() {\n"
            "    _obscuraSetFetchMeta();\n"
            "    if (String(this.#url).startsWith('blob:')) {\n"
            "      const _blobLocal = _obscuraBlobLookupURL(this.#url);\n"
            "      if (!_blobLocal) { this.#readyState = 4; throw new DOMException(\"Failed to load the requested resource\", \"NetworkError\"); }\n"
            "      this.#status = 200; this.#statusText = 'OK'; this.#responseURL = this.#url;\n"
            "      this.#responseText = this.#response = _blobLocal.text;\n"
            "      this._setReadyState(4); this._fireEvent('load'); this._fireEvent('loadend'); return;\n"
            "    }\n"
            "    const raw = __obscuraCore.ops.op_fetch_url_sync(this.#url, this.#method,",
        ),
        (
            ops_path,
            "blob registry",
            "pub fn build_extension() -> Extension {",
            BLOB_REGISTRY_RS + "pub fn build_extension() -> Extension {",
        ),
        (
            ops_path,
            "blob ops registration",
            "        op_fetch_url(),",
            "        op_fetch_url(),\n        op_blob_put(),\n        op_blob_get(),\n        op_blob_revoke(),",
        ),
        (
            page_path,
            "blob script src",
            "                    if parsed.scheme() == \"data\" {",
            BLOB_SCRIPT_BRANCH_RS + "                    if parsed.scheme() == \"data\" {",
        ),
    ]
    for path, name, anchor, replacement in steps:
        if not _patch_once(path, name, anchor, replacement):
            return 1
    return 0


def apply_device_profile_consumers(src_root):
    """Make every page-level getter consume the fields CAPY-382 added to
    FASTINK_DEVICE_PROFILE (permissions / mediaDevices / storage / plugins /
    battery / speech voices) while keeping the existing native-looking shape."""
    path = os.path.join(src_root, "crates/obscura-js/js/bootstrap.js")
    if not os.path.isfile(path):
        return 0
    steps = [
        (
            "profile speech voices",
            """function _obscuraVoices() {
  var plat = globalThis.__obscura_ua_platform || 'Windows';
  var src = plat === 'macOS' ? _obscuraVoicesMac : plat === 'Linux' ? _obscuraVoicesLinux : _obscuraVoicesWin;
  return src.map(function (v) { return { name: v.name, lang: v.lang, default: v.default, localService: v.localService, voiceURI: v.voiceURI }; });
}""",
            """function _obscuraVoices() {
  var p = globalThis.__obscura_device_profile;
  if (p && p.speechVoices && p.speechVoices.length) {
    return p.speechVoices.map(function (v) { return { name: v.name, lang: v.lang, default: !!v.default, localService: !!v.localService, voiceURI: v.voiceURI }; });
  }
  var plat = globalThis.__obscura_ua_platform || 'Windows';
  var src = plat === 'macOS' ? _obscuraVoicesMac : plat === 'Linux' ? _obscuraVoicesLinux : _obscuraVoicesWin;
  return src.map(function (v) { return { name: v.name, lang: v.lang, default: v.default, localService: v.localService, voiceURI: v.voiceURI }; });
}""",
        ),
        (
            "profile media devices",
            """function _obscuraDevices() {
  var plat = globalThis.__obscura_ua_platform || 'Windows';
  if (_obscuraIsFirefox()) return [{ deviceId: 'default', kind: 'audioinput', label: '', groupId: 'default' }];
  var src = plat === 'macOS' ? _obscuraDevicesMac : plat === 'Linux' ? [] : _obscuraDevicesWin;
  return src.map(function (d) { return { deviceId: d.deviceId, kind: d.kind, label: d.label, groupId: d.groupId }; });
}""",
            """function _obscuraDevices() {
  var p = globalThis.__obscura_device_profile;
  if (p && p.mediaDevices) {
    var md = p.mediaDevices, out = [];
    var audioIn = md.audioinput || 0, audioOut = md.audiooutput || 0, videoIn = md.videoinput || 0;
    for (var i = 0; i < audioIn; i++) out.push({ deviceId: i === 0 ? 'default' : 'communications', kind: 'audioinput', label: md.labelsHidden ? '' : 'Microphone ' + (i + 1), groupId: i === 0 ? 'default' : 'communications' });
    for (var i = 0; i < audioOut; i++) out.push({ deviceId: i === 0 ? 'default' : 'communications', kind: 'audiooutput', label: md.labelsHidden ? '' : 'Speaker ' + (i + 1), groupId: i === 0 ? 'default' : 'communications' });
    for (var i = 0; i < videoIn; i++) out.push({ deviceId: i === 0 ? '' : 'video-' + i, kind: 'videoinput', label: md.labelsHidden ? '' : 'Camera ' + (i + 1), groupId: '' });
    return out;
  }
  var plat = globalThis.__obscura_ua_platform || 'Windows';
  if (_obscuraIsFirefox()) return [{ deviceId: 'default', kind: 'audioinput', label: '', groupId: 'default' }];
  var src = plat === 'macOS' ? _obscuraDevicesMac : plat === 'Linux' ? [] : _obscuraDevicesWin;
  return src.map(function (d) { return { deviceId: d.deviceId, kind: d.kind, label: d.label, groupId: d.groupId }; });
}""",
        ),
        (
            "profile permissions",
            """  function _permissionStateFor(name) {
    if (name === 'notifications') {
      var permission = g.Notification && g.Notification.permission;
      return permission === 'granted' || permission === 'denied' ? permission : 'prompt';
    }
    return 'prompt';
  }""",
            """  function _permissionStateFor(name) {
    var profile = g.__obscura_device_profile;
    if (profile && profile.permissions) {
      var key = name === 'clipboard-read' ? 'clipboard_read' : name;
      if (Object.prototype.hasOwnProperty.call(profile.permissions, key)) return profile.permissions[key];
      if (Object.prototype.hasOwnProperty.call(profile.permissions, name)) return profile.permissions[name];
      return 'prompt';
    }
    if (name === 'notifications') {
      var permission = g.Notification && g.Notification.permission;
      return permission === 'granted' || permission === 'denied' ? permission : 'prompt';
    }
    return 'prompt';
  }""",
        ),
        (
            "profile battery",
            """  function _makeBattery() {
    var charging = _fp('batteryCharging');
    var battery = Object.create(BatteryManager.prototype);
    _batterySlots.set(battery, {
      charging: charging,
      chargingTime: charging ? 0 : Infinity,
      dischargingTime: charging ? Infinity : Math.floor(3600 + _fpRand(250) * 7200),
      level: _fp('batteryLevel'),
      onchargingchange: null, onchargingtimechange: null, ondischargingtimechange: null, onlevelchange: null
    });
    return battery;
  }""",
            """  function _makeBattery() {
    var profile = g.__obscura_device_profile;
    var pb = profile && profile.battery;
    var charging = pb ? !!pb.charging : _fp('batteryCharging');
    var battery = Object.create(BatteryManager.prototype);
    _batterySlots.set(battery, {
      charging: charging,
      chargingTime: pb ? pb.chargingTime : (charging ? 0 : Infinity),
      dischargingTime: pb ? (pb.dischargingTime == null ? Infinity : pb.dischargingTime) : (charging ? Infinity : Math.floor(3600 + _fpRand(250) * 7200)),
      level: pb ? pb.level : _fp('batteryLevel'),
      onchargingchange: null, onchargingtimechange: null, ondischargingtimechange: null, onlevelchange: null
    });
    return battery;
  }""",
        ),
        (
            "profile storage surface",
            """  _wMethod(StorageManager.prototype, 'estimate', function estimate() {
    return Promise.resolve({ quota: 5000000000, usage: Math.floor(_fpRand(640) * 100000000) });
  });
  _wMethod(StorageManager.prototype, 'persist', function persist() { return Promise.resolve(false); });
  _wMethod(StorageManager.prototype, 'persisted', function persisted() { return Promise.resolve(false); });""",
            """  function _profileStorage() {
    var p = g.__obscura_device_profile;
    return p && p.storage ? p.storage : null;
  }
  _wMethod(StorageManager.prototype, 'estimate', function estimate() {
    var s = _profileStorage();
    if (s) return Promise.resolve({ quota: s.quota, usage: s.usage, usageDetails: {} });
    return Promise.resolve({ quota: 5000000000, usage: Math.floor(_fpRand(640) * 100000000) });
  });
  _wMethod(StorageManager.prototype, 'persist', function persist() {
    var s = _profileStorage();
    return Promise.resolve(s ? !!s.persisted : false);
  });
  _wMethod(StorageManager.prototype, 'persisted', function persisted() {
    var s = _profileStorage();
    return Promise.resolve(s ? !!s.persisted : false);
  });""",
        ),
        (
            "profile storage subsystem",
            """  function _storageEstimate() {
    var u = _storageUsageJson();
    var cacheBytes = _auxCall('usage', 'cache\\u001f', '');
    var swBytes = _auxCall('usage', 'sw\\u001f', '');
    var indexed = u.indexedDB || 0;
    var local = u.localStorage || 0;
    var details = { caches: cacheBytes, indexedDB: indexed, serviceWorker: swBytes };
    var total = indexed + cacheBytes + swBytes + local;
    var quota = 6442450944;
    return { quota: quota, usage: total, usageDetails: details };
  }""",
            """  function _storageEstimate() {
    var profile = globalThis.__obscura_device_profile;
    if (profile && profile.storage) {
      return { quota: profile.storage.quota, usage: profile.storage.usage, usageDetails: {} };
    }
    var u = _storageUsageJson();
    var cacheBytes = _auxCall('usage', 'cache\\u001f', '');
    var swBytes = _auxCall('usage', 'sw\\u001f', '');
    var indexed = u.indexedDB || 0;
    var local = u.localStorage || 0;
    var details = { caches: cacheBytes, indexedDB: indexed, serviceWorker: swBytes };
    var total = indexed + cacheBytes + swBytes + local;
    var quota = 6442450944;
    return { quota: quota, usage: total, usageDetails: details };
  }""",
        ),
        (
            "profile storage persist",
            """    persist() {
      if (!_hasStorage()) return Promise.resolve(false);
      _auxSet('meta\\u001fpersisted', '1');
      return Promise.resolve(true);
    }
    persisted() {
      if (!_hasStorage()) return Promise.resolve(false);
      return Promise.resolve(_auxGet('meta\\u001fpersisted') === '1');
    }""",
            """    persist() {
      var profile = globalThis.__obscura_device_profile;
      if (profile && profile.storage) return Promise.resolve(!!profile.storage.persisted);
      if (!_hasStorage()) return Promise.resolve(false);
      _auxSet('meta\\u001fpersisted', '1');
      return Promise.resolve(true);
    }
    persisted() {
      var profile = globalThis.__obscura_device_profile;
      if (profile && profile.storage) return Promise.resolve(!!profile.storage.persisted);
      if (!_hasStorage()) return Promise.resolve(false);
      return Promise.resolve(_auxGet('meta\\u001fpersisted') === '1');
    }""",
        ),
        (
            "profile speech synthesis surface",
            """    var list = g.__obscura_stealth && typeof _obscuraVoices === 'function'
      ? _obscuraVoices()
      : [{ name: 'Google US English', lang: 'en-US', default: true, localService: true, voiceURI: 'Google US English' }];""",
            """    var list = (g.__obscura_stealth || g.__obscura_device_profile) && typeof _obscuraVoices === 'function'
      ? _obscuraVoices()
      : [{ name: 'Google US English', lang: 'en-US', default: true, localService: true, voiceURI: 'Google US English' }];""",
        ),
        (
            "profile plugin array",
            """function PluginArray(items) {
  for (var _pi = 0; _pi < items.length; _pi++) {
    this[_pi] = items[_pi];
    Object.defineProperty(this, String(items[_pi].name), { value: items[_pi], configurable: true, enumerable: false });
  }
  this.length = items.length;
}""",
            """function PluginArray(items) {
  for (var _pi = 0; _pi < items.length; _pi++) {
    (function (plugin) {
      var indexGetter = function () {
        return new Plugin(plugin._name, plugin._filename, plugin._description, plugin._mimeTypes);
      };
      var nameGetter = function () {
        return new Plugin(plugin._name, plugin._filename, plugin._description, plugin._mimeTypes);
      };
      try { _markNativeGetter(indexGetter, String(_pi)); } catch (e) {}
      try { _markNativeGetter(nameGetter, String(plugin.name)); } catch (e) {}
      Object.defineProperty(this, _pi, { configurable: true, enumerable: true, get: indexGetter });
      Object.defineProperty(this, String(plugin.name), { configurable: true, enumerable: false, get: nameGetter });
    }).call(this, items[_pi]);
  }
  Object.defineProperty(this, 'length', { configurable: true, enumerable: false, value: items.length });
}""",
        ),
        (
            "profile mimetype array",
            """function MimeTypeArray(items) {
  for (var _i = 0; _i < items.length; _i++) {
    this[_i] = items[_i];
    Object.defineProperty(this, String(items[_i].type), { value: items[_i], configurable: true, enumerable: false });
  }
  this.length = items.length;
}""",
            """function MimeTypeArray(items) {
  for (var _i = 0; _i < items.length; _i++) {
    (function (mime) {
      var indexGetter = function () {
        return new MimeType(mime._type, mime._description, mime._suffixes, mime._enabledPlugin);
      };
      var nameGetter = function () {
        return new MimeType(mime._type, mime._description, mime._suffixes, mime._enabledPlugin);
      };
      try { _markNativeGetter(indexGetter, String(_i)); } catch (e) {}
      try { _markNativeGetter(nameGetter, String(mime.type)); } catch (e) {}
      Object.defineProperty(this, _i, { configurable: true, enumerable: true, get: indexGetter });
      Object.defineProperty(this, String(mime.type), { configurable: true, enumerable: false, get: nameGetter });
    }).call(this, items[_i]);
  }
  Object.defineProperty(this, 'length', { configurable: true, enumerable: false, value: items.length });
}""",
        ),
        (
            "profile plugin consumer",
            """globalThis.Navigator = Navigator;
globalThis.PluginArray = PluginArray;""",
            """function __obscura_consume_device_profile() {
  var p = globalThis.__obscura_device_profile;
  if (!p || typeof PluginArray !== 'function') return;
  function mkMime(m, plugin) { return new MimeType(m.type, m.description, m.suffixes, plugin || null); }
  function mkPlugin(pl) {
    var mimes = (pl.mimeTypes || []).map(function (m) { return mkMime(m, null); });
    return new Plugin(pl.name, pl.filename, pl.description, mimes);
  }
  var plugins = new PluginArray((p.plugins || []).map(mkPlugin));
  var topMimes = (p.mimeTypes || []).map(function (m) { return mkMime(m, plugins[0] || null); });
  globalThis.__obscura_plugins = plugins;
  globalThis.__obscura_mime_types = new MimeTypeArray(topMimes);
}
globalThis.Navigator = Navigator;
globalThis.PluginArray = PluginArray;""",
        ),
    ]
    for name, anchor, replacement in steps:
        if not _patch_once(path, name, anchor, replacement):
            print(f"warning: consumer patch skipped: {name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
