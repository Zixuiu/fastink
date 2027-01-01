"""Generate one coherent desktop browser fingerprint per session.

Every field of an identity (OS, User-Agent, Client Hints, screen, window,
timezone, locale, fonts, WebGL vendor/renderer, hardwareConcurrency,
deviceMemory, speech voices, media devices, canvas/audio noise seeds) is drawn
together from one profile with one RNG, so no attribute can contradict
another. Runners apply the identity through Playwright context options and a
document-start init script; this module never launches anything.

The property set follows what Camoufox/Camoucat exposes through its
fingerprint config (MIT licensed, github.com/daijro/camoufox); the generator
and the init script here are written from scratch for FastInk's engines.
"""

import json
import random
import secrets

__all__ = ["generate_identity", "validate_identity", "context_options", "init_script"]


CHROME_VERSIONS = (143, 144, 145, 146)

OS_PROFILES = {
    "windows": {
        "ua": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{version}.0.0.0 Safari/537.36",
        "platform": "Win32",
        "ua_platform": "Windows",
        "ua_platform_version": "15.0.0",
        "weight": 70,
    },
    "macos": {
        "ua": "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{version}.0.0.0 Safari/537.36",
        "platform": "MacIntel",
        "ua_platform": "macOS",
        "ua_platform_version": "14.5.0",
        "weight": 15,
    },
    "linux": {
        "ua": "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{version}.0.0.0 Safari/537.36",
        "platform": "Linux x86_64",
        "ua_platform": "Linux",
        "ua_platform_version": "6.6.0",
        "weight": 15,
    },
}

SCREENS = {
    "windows": [
        (1920, 1080, 1040, 1.0),
        (1366, 768, 728, 1.0),
        (1536, 864, 824, 1.25),
        (1440, 900, 860, 1.0),
        (1680, 1050, 1010, 1.0),
        (2560, 1440, 1400, 1.25),
        (1600, 900, 860, 1.0),
        (1920, 1080, 1040, 1.25),
        (1280, 720, 680, 1.0),
        (2560, 1080, 1040, 1.0),
        (3840, 2160, 2120, 1.5),
    ],
    "macos": [
        (1440, 900, 875, 2.0),
        (1728, 1117, 1092, 2.0),
        (1512, 982, 957, 2.0),
        (2560, 1440, 1415, 2.0),
        (1920, 1080, 1055, 1.0),
    ],
    "linux": [
        (1920, 1080, 1080, 1.0),
        (1366, 768, 768, 1.0),
        (2560, 1440, 1440, 1.0),
        (1920, 1200, 1200, 1.0),
        (1920, 1080, 1080, 1.25),
    ],
}

HARDWARE_CONCURRENCY = (4, 6, 8, 8, 12, 16)
DEVICE_MEMORY = (4, 8, 8)

LOCALE_PROFILES = [
    ("en-US", "America/New_York", ["en-US", "en"]),
    ("en-US", "America/Chicago", ["en-US", "en"]),
    ("en-US", "America/Los_Angeles", ["en-US", "en"]),
    ("en-US", "America/Denver", ["en-US", "en"]),
    ("en-GB", "Europe/London", ["en-GB", "en"]),
    ("en-CA", "America/Toronto", ["en-CA", "en", "fr-CA"]),
    ("en-AU", "Australia/Sydney", ["en-AU", "en"]),
    ("en-IN", "Asia/Kolkata", ["en-IN", "en"]),
    ("de-DE", "Europe/Berlin", ["de-DE", "de", "en"]),
    ("fr-FR", "Europe/Paris", ["fr-FR", "fr", "en"]),
    ("es-ES", "Europe/Madrid", ["es-ES", "es"]),
    ("pt-BR", "America/Sao_Paulo", ["pt-BR", "pt"]),
    ("ja-JP", "Asia/Tokyo", ["ja-JP", "ja"]),
    ("zh-CN", "Asia/Shanghai", ["zh-CN", "zh"]),
    ("ru-RU", "Europe/Moscow", ["ru-RU", "ru"]),
]

GPU_POOLS = {
    "windows": [
        ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 Direct3D11 vs_5_0 ps_5_0, D3D11)"),
        ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 SUPER Direct3D11 vs_5_0 ps_5_0, D3D11)"),
        ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 3070 Direct3D11 vs_5_0 ps_5_0, D3D11)"),
        ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce GTX 1080 Ti Direct3D11 vs_5_0 ps_5_0, D3D11)"),
        ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) UHD Graphics 630 Direct3D11 vs_5_0 ps_5_0, D3D11)"),
        ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) Iris(R) Xe Graphics Direct3D11 vs_5_0 ps_5_0, D3D11)"),
        ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) UHD Graphics 770 Direct3D11 vs_5_0 ps_5_0, D3D11)"),
        ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 580 Direct3D11 vs_5_0 ps_5_0, D3D11)"),
        ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 6700 XT Direct3D11 vs_5_0 ps_5_0, D3D11)"),
        ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 5700 XT Direct3D11 vs_5_0 ps_5_0, D3D11)"),
    ],
    "macos": [
        ("Google Inc. (Apple)", "ANGLE (Apple, ANGLE Metal Renderer: Apple M1, Unspecified Version)"),
        ("Google Inc. (Apple)", "ANGLE (Apple, ANGLE Metal Renderer: Apple M1 Pro, Unspecified Version)"),
        ("Google Inc. (Apple)", "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)"),
        ("Google Inc. (Apple)", "ANGLE (Apple, ANGLE Metal Renderer: Apple M3, Unspecified Version)"),
        ("Google Inc. (Intel Inc.)", "ANGLE (Intel Inc., ANGLE Metal Renderer: Intel(R) Iris(TM) Plus Graphics, Unspecified Version)"),
    ],
    "linux": [
        ("Google Inc. (Intel)", "ANGLE (Intel, Mesa Intel(R) UHD Graphics 630 (CFL GT2), OpenGL 4.6)"),
        ("Google Inc. (Intel)", "ANGLE (Intel, Mesa Intel(R) Iris(R) Xe Graphics (TGL GT2), OpenGL 4.6)"),
        ("Google Inc. (Intel)", "ANGLE (Intel, Mesa Intel(R) UHD Graphics 770 (RPL-S), OpenGL 4.6)"),
        ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 6700 XT (navi22, LLVM 16.0.6, DRM 3.54, LLVM 16.0.6), OpenGL 4.6)"),
        ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 OpenGL 4.6)"),
        ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 4070 OpenGL 4.6)"),
    ],
}

FONT_POOLS = {
    "windows": [
        "Arial", "Arial Black", "Bahnschrift", "Calibri", "Cambria", "Cambria Math",
        "Candara", "Comic Sans MS", "Consolas", "Constantia", "Corbel", "Courier New",
        "Ebrima", "Franklin Gothic Medium", "Gabriola", "Gadugi", "Georgia",
        "Impact", "Ink Free", "Javanese Text", "Leelawadee UI", "Lucida Console",
        "Lucida Sans Unicode", "Malgun Gothic", "Microsoft Himalaya", "Microsoft JhengHei",
        "Microsoft YaHei", "Microsoft Yi Baiti", "MingLiU-ExtB", "Mongolian Baiti",
        "MS Gothic", "MV Boli", "Myanmar Text", "Nirmala UI", "Palatino Linotype",
        "Segoe Print", "Segoe Script", "Segoe UI", "SimSun", "Sitka", "Sylfaen",
        "Symbol", "Tahoma", "Times New Roman", "Trebuchet MS", "Verdana", "Webdings",
        "Wingdings", "Yu Gothic", "SimHei", "KaiTi", "FangSong",
    ],
    "macos": [
        "American Typewriter", "Andale Mono", "Apple Braille", "Apple Color Emoji",
        "Apple SD Gothic Neo", "Arial", "Arial Black", "Arial Hebrew", "Arial Unicode MS",
        "Avenir", "Avenir Next", "Baskerville", "Chalkboard", "Cochin", "Comic Sans MS",
        "Copperplate", "Courier", "Courier New", "Didot", "Futura", "Geneva", "Georgia",
        "Helvetica", "Helvetica Neue", "Herculanum", "Hiragino Sans", "Impact",
        "Lucida Grande", "Menlo", "Monaco", "Optima", "Palatino", "Papyrus", "SF Pro Text",
        "Skia", "Snell Roundhand", "Tahoma", "Times", "Times New Roman", "Trebuchet MS",
        "Verdana", "Zapfino", "PingFang SC", "Hiragino Sans GB",
    ],
    "linux": [
        "Arial", "Cantarell", "DejaVu Sans", "DejaVu Sans Mono", "DejaVu Serif",
        "FreeMono", "FreeSans", "FreeSerif", "Liberation Mono", "Liberation Sans",
        "Liberation Serif", "Noto Color Emoji", "Noto Mono", "Noto Sans", "Noto Serif",
        "Open Sans", "Roboto", "Ubuntu", "Ubuntu Condensed", "Ubuntu Mono",
        "Times New Roman", "Courier New", "Verdana", "Georgia",
    ],
}

VOICES = {
    "windows": [
        {"name": "Microsoft David - English (United States)", "lang": "en-US", "localService": True, "default": True, "voiceURI": "Microsoft David - English (United States)"},
        {"name": "Microsoft Mark - English (United States)", "lang": "en-US", "localService": True, "default": False, "voiceURI": "Microsoft Mark - English (United States)"},
        {"name": "Microsoft Zira - English (United States)", "lang": "en-US", "localService": True, "default": False, "voiceURI": "Microsoft Zira - English (United States)"},
        {"name": "Microsoft David Desktop - English (United States)", "lang": "en-US", "localService": True, "default": False, "voiceURI": "Microsoft David Desktop - English (United States)"},
        {"name": "Microsoft Zira Desktop - English (United States)", "lang": "en-US", "localService": True, "default": False, "voiceURI": "Microsoft Zira Desktop - English (United States)"},
    ],
    "macos": [
        {"name": "Alex", "lang": "en-US", "localService": True, "default": True, "voiceURI": "Alex"},
        {"name": "Samantha", "lang": "en-US", "localService": True, "default": False, "voiceURI": "Samantha"},
        {"name": "Daniel", "lang": "en-GB", "localService": True, "default": False, "voiceURI": "Daniel"},
        {"name": "Karen", "lang": "en-AU", "localService": True, "default": False, "voiceURI": "Karen"},
    ],
    "linux": [
        {"name": "English (United States)", "lang": "en-US", "localService": True, "default": True, "voiceURI": "English (United States)"},
        {"name": "English (United Kingdom)", "lang": "en-GB", "localService": True, "default": False, "voiceURI": "English (United Kingdom)"},
    ],
}

MEDIA_DEVICES = {
    "windows": [
        {"deviceId": "default", "kind": "audioinput", "label": "", "groupId": "default"},
        {"deviceId": "communications", "kind": "audioinput", "label": "", "groupId": "communications"},
        {"deviceId": "default", "kind": "audiooutput", "label": "", "groupId": "default"},
        {"deviceId": "communications", "kind": "audiooutput", "label": "", "groupId": "communications"},
        {"deviceId": "device-1", "kind": "videoinput", "label": "", "groupId": "group-1"},
    ],
    "macos": [
        {"deviceId": "default", "kind": "audioinput", "label": "", "groupId": "default"},
        {"deviceId": "default", "kind": "audiooutput", "label": "", "groupId": "default"},
        {"deviceId": "device-1", "kind": "videoinput", "label": "", "groupId": "group-1"},
    ],
    "linux": [
        {"deviceId": "default", "kind": "audioinput", "label": "", "groupId": "default"},
        {"deviceId": "default", "kind": "audiooutput", "label": "", "groupId": "default"},
        {"deviceId": "device-1", "kind": "videoinput", "label": "", "groupId": "group-1"},
    ],
}

GREASE_CHARS = [" ", "(", ":", "-", ".", "/", ")", ";", "=", "?", "_"]
GREASE_VERSIONS = ["8", "99", "24"]
BRAND_PERMUTATIONS = [(0, 1, 2), (0, 2, 1), (1, 0, 2), (1, 2, 0), (2, 0, 1), (2, 1, 0)]


def _brands(major):
    grease = {
        "brand": "Not" + GREASE_CHARS[major % 11] + "A" + GREASE_CHARS[(major + 1) % 11] + "Brand",
        "version": GREASE_VERSIONS[major % 3],
    }
    ordered = [
        grease,
        {"brand": "Chromium", "version": str(major)},
        {"brand": "Google Chrome", "version": str(major)},
    ]
    order = BRAND_PERMUTATIONS[major % 6]
    return [ordered[order[0]], ordered[order[1]], ordered[order[2]]]


def _pick(rng, weighted):
    total = sum(item[-1] for item in weighted)
    roll = rng.random() * total
    for *value, weight in weighted:
        roll -= weight
        if roll <= 0:
            return value
    return [v for *v, _ in weighted][-1]


def generate_identity(seed=None, os_name=None):
    """Build one coherent desktop browser identity."""
    rng = random.Random(seed if seed is not None else secrets.randbits(64))
    if os_name is None:
        os_name = _pick(rng, [[name, profile["weight"]] for name, profile in OS_PROFILES.items()])[0]
    profile = OS_PROFILES[os_name]
    major = rng.choice(CHROME_VERSIONS)
    user_agent = profile["ua"].format(version=major)
    width, height, avail_height, dpr = rng.choice(SCREENS[os_name])
    locale, timezone_id, languages = rng.choice(LOCALE_PROFILES)

    taskbar_room = max(360, min(avail_height - 60, 1080))
    inner_width = max(800, min(width - rng.choice([0, 100, 180, 240]), 1920))
    inner_height = max(520, min(taskbar_room - 85, 1000))
    outer_width = inner_width + rng.choice([0, 0, 16])
    outer_height = inner_height + 85
    screen_x = rng.choice([0, 0, 0, 40, 80])
    screen_y = rng.choice([0, 0, 0, 20, 40])

    webgl_vendor, webgl_renderer = rng.choice(GPU_POOLS[os_name])
    fonts = sorted(rng.sample(FONT_POOLS[os_name], k=max(20, min(len(FONT_POOLS[os_name]), rng.randint(24, 32)))))

    identity = {
        "os": os_name,
        "chrome_major": major,
        "user_agent": user_agent,
        "app_version": user_agent[len("Mozilla/"):],
        "platform": profile["platform"],
        "ua_platform": profile["ua_platform"],
        "ua_platform_version": profile["ua_platform_version"],
        "brands": _brands(major),
        "full_version_list": [
            {"brand": "Google Chrome", "version": "%d.0.%d.%d" % (major, rng.randint(60, 120), rng.randint(10, 200))},
            {"brand": "Chromium", "version": "%d.0.%d.%d" % (major, rng.randint(60, 120), rng.randint(10, 200))},
        ],
        "hardware_concurrency": rng.choice(HARDWARE_CONCURRENCY),
        "device_memory": rng.choice(DEVICE_MEMORY),
        "max_touch_points": 0,
        "locale": locale,
        "timezone": timezone_id,
        "languages": languages,
        "screen": {
            "width": width,
            "height": height,
            "avail_width": width,
            "avail_height": avail_height,
            "avail_left": 0,
            "avail_top": 0,
            "color_depth": 24,
            "pixel_depth": 24,
            "dpr": dpr,
        },
        "window": {
            "inner_width": inner_width,
            "inner_height": inner_height,
            "outer_width": outer_width,
            "outer_height": outer_height,
            "screen_x": screen_x,
            "screen_y": screen_y,
        },
        "webgl": {
            "vendor": webgl_vendor,
            "renderer": webgl_renderer,
            "version": "WebGL 1.0 (OpenGL ES 2.0 Chromium)",
            "shading_language_version": "WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.00 Chromium)",
            "version2": "WebGL 2.0 (OpenGL ES 3.0 Chromium)",
            "shading_language_version2": "WebGL GLSL ES 3.00 (OpenGL ES GLSL ES 3.00 Chromium)",
        },
        "fonts": fonts,
        "voices": VOICES[os_name],
        "media_devices": MEDIA_DEVICES[os_name],
        "canvas_noise_seed": rng.getrandbits(31),
        "audio_noise_seed": rng.getrandbits(31),
    }
    return identity


def validate_identity(identity):
    """Raise ValueError if any field contradicts the identity's OS profile."""
    problems = []
    os_name = identity.get("os")
    profile = OS_PROFILES.get(os_name)
    if profile is None:
        raise ValueError(f"unknown OS profile {os_name!r}")
    major = identity.get("chrome_major")
    if major not in CHROME_VERSIONS:
        problems.append(f"chrome_major {major!r} outside {CHROME_VERSIONS}")
    if identity.get("user_agent") != profile["ua"].format(version=major):
        problems.append("user_agent does not match OS profile and Chrome version")
    if identity.get("app_version") != identity.get("user_agent", "")[len("Mozilla/"):]:
        problems.append("app_version does not derive from user_agent")
    for field, key in (("platform", "platform"), ("ua_platform", "ua_platform"),
                       ("ua_platform_version", "ua_platform_version")):
        if identity.get(field) != profile[key]:
            problems.append(f"{field} does not match OS profile")
    if identity.get("brands") != _brands(major):
        problems.append("client hint brands do not match Chrome version")
    for entry in identity.get("full_version_list", []):
        if not entry["version"].startswith(f"{major}."):
            problems.append("full_version_list does not match Chrome version")
    screen = identity.get("screen", {})
    if (screen.get("width"), screen.get("height"), screen.get("avail_height"), screen.get("dpr")) not in SCREENS[os_name]:
        problems.append("screen does not belong to the OS profile")
    window = identity.get("window", {})
    if not (0 < window.get("inner_width", 0) <= screen.get("width", 0)
            and 0 < window.get("inner_height", 0) <= screen.get("height", 0)):
        problems.append("window does not fit the screen")
    locale_pair = (identity.get("locale"), identity.get("timezone"), identity.get("languages"))
    if locale_pair not in LOCALE_PROFILES:
        problems.append("locale/timezone/languages are not a known pair")
    webgl = identity.get("webgl", {})
    if (webgl.get("vendor"), webgl.get("renderer")) not in GPU_POOLS[os_name]:
        problems.append("WebGL vendor/renderer does not belong to the OS profile")
    fonts = identity.get("fonts", [])
    if not fonts or not set(fonts) <= set(FONT_POOLS[os_name]):
        problems.append("font list leaves the OS profile")
    if identity.get("voices") != VOICES[os_name]:
        problems.append("speech voices do not belong to the OS profile")
    if identity.get("media_devices") != MEDIA_DEVICES[os_name]:
        problems.append("media devices do not belong to the OS profile")
    if identity.get("hardware_concurrency") not in HARDWARE_CONCURRENCY:
        problems.append("hardware_concurrency outside pool")
    if identity.get("device_memory") not in DEVICE_MEMORY:
        problems.append("device_memory outside pool")
    for seed_field in ("canvas_noise_seed", "audio_noise_seed"):
        if not isinstance(identity.get(seed_field), int):
            problems.append(f"missing {seed_field}")
    if problems:
        raise ValueError("incoherent identity: " + "; ".join(problems))
    return identity


def context_options(identity):
    """Playwright context options carrying the parts the engine can apply natively."""
    return {
        "user_agent": identity["user_agent"],
        "viewport": {
            "width": identity["window"]["inner_width"],
            "height": identity["window"]["inner_height"],
        },
        "screen": {
            "width": identity["screen"]["width"],
            "height": identity["screen"]["height"],
        },
        "device_scale_factor": identity["screen"]["dpr"],
        "locale": identity["locale"],
        "timezone_id": identity["timezone"],
        "extra_http_headers": {
            "accept-language": "%s,%s;q=0.9" % (
                identity["locale"],
                identity["languages"][1] if len(identity["languages"]) > 1 else "en",
            ),
        },
    }


INIT_SCRIPT = r"""
(function () {
  'use strict';
  var I = __IDENTITY__;
  var g = globalThis;
  /* Forged policy: the Obscura kernel keys its canvas/audio noise PRNG and its
     font availability on the profile seeds below; set them before page code. */
  try {
    g.__obscura_canvas_noise_seed = I.canvas_noise_seed;
    g.__obscura_audio_noise_seed = I.audio_noise_seed;
    g.__obscura_identity_fonts = I.fonts.slice();
  } catch (e) {}
  var nativeNames = new WeakMap();
  var originalToString = Function.prototype.toString;
  var mark = function (fn, name) {
    try { nativeNames.set(fn, name || 'value'); } catch (e) {}
    return fn;
  };
  try {
    var patchedToString = function toString() {
      try {
        var name = nativeNames.get(this);
        if (name) return 'function ' + name + '() { [native code] }';
      } catch (e) {}
      return originalToString.apply(this, arguments);
    };
    nativeNames.set(patchedToString, 'toString');
    Object.defineProperty(Function.prototype, 'toString', { value: patchedToString, configurable: true, writable: true, enumerable: false });
  } catch (e) {}
  function protoOwner(obj, prop) {
    var t = obj;
    while (t && !Object.getOwnPropertyDescriptor(t, prop)) t = Object.getPrototypeOf(t);
    return t || obj;
  }
  function overrideProtoGetter(obj, prop, getter, name) {
    var owner = protoOwner(obj, prop);
    mark(getter, name || prop);
    try { Object.defineProperty(owner, prop, { get: getter, configurable: true, enumerable: true }); }
    catch (e) {
      try { Object.defineProperty(obj, prop, { get: getter, configurable: true, enumerable: true }); } catch (e2) {}
    }
  }

  /* ---- navigator ---- */
  var nav = g.navigator;
  if (nav) {
    var navProto = Object.getPrototypeOf(nav);
    var navCtorProto = g.Navigator && g.Navigator.prototype;
    function navValue(name, value) {
      try { delete nav[name]; } catch (e) {}
      var fn = mark(function () { return value; }, name);
      var desc = { get: fn, configurable: true, enumerable: true };
      var placed = false;
      if (navCtorProto) {
        try { Object.defineProperty(navCtorProto, name, desc); placed = true; } catch (e) {}
      }
      if (navProto && navProto !== navCtorProto) {
        try { Object.defineProperty(navProto, name, desc); } catch (e) {}
      }
      if (!placed) {
        try { Object.defineProperty(nav, name, desc); } catch (e2) {}
      }
    }
    navValue('userAgent', I.user_agent);
    navValue('appVersion', I.app_version);
    navValue('platform', I.platform);
    navValue('vendor', 'Google Inc.');
    navValue('hardwareConcurrency', I.hardware_concurrency);
    navValue('deviceMemory', I.device_memory);
    navValue('maxTouchPoints', I.max_touch_points);
    navValue('webdriver', false);
    navValue('language', I.languages[0]);
    var languages = I.languages.slice();
    navValue('languages', Object.freeze(languages));

    var uaData = {
      get brands() { return I.brands.map(function (b) { return { brand: b.brand, version: b.version }; }); },
      get mobile() { return false; },
      get platform() { return I.ua_platform; },
      getHighEntropyValues: function (hints) {
        return Promise.resolve({
          architecture: 'x86',
          bitness: '64',
          brands: uaData.brands,
          fullVersionList: I.full_version_list,
          mobile: false,
          model: '',
          platform: I.ua_platform,
          platformVersion: I.ua_platform_version,
          uaFullVersion: I.full_version_list[0].version,
          wow64: false,
        });
      },
      toJSON: function () { return { brands: uaData.brands, mobile: false, platform: I.ua_platform }; },
    };
    try { delete nav.userAgentData; } catch (e) {}
    try {
      var uaDataGetter = mark(function () { return uaData; }, 'userAgentData');
      var uaDataDesc = { get: uaDataGetter, configurable: true, enumerable: true };
      if (navProto) { try { Object.defineProperty(navProto, 'userAgentData', uaDataDesc); } catch (e) {} }
      if (navCtorProto && navCtorProto !== navProto) {
        try { Object.defineProperty(navCtorProto, 'userAgentData', uaDataDesc); } catch (e) {}
      }
    } catch (e) {}

    if (nav.mediaDevices && nav.mediaDevices.enumerateDevices) {
      var enumerate = function enumerateDevices() {
        return Promise.resolve(I.media_devices.map(function (d) { return { deviceId: d.deviceId, kind: d.kind, label: d.label, groupId: d.groupId }; }));
      };
      mark(enumerate, 'enumerateDevices');
      try { Object.defineProperty(nav.mediaDevices, 'enumerateDevices', { value: enumerate, configurable: true, writable: true }); } catch (e) {}
    }
  }

  /* ---- screen / window ---- */
  if (g.screen) {
    var scr = g.screen;
    var screenValues = {
      width: I.screen.width, height: I.screen.height,
      availWidth: I.screen.avail_width, availHeight: I.screen.avail_height,
      availLeft: I.screen.avail_left, availTop: I.screen.avail_top,
      colorDepth: I.screen.color_depth, pixelDepth: I.screen.pixel_depth,
    };
    Object.keys(screenValues).forEach(function (prop) {
      overrideProtoGetter(scr, prop, function () { return screenValues[prop]; }, prop);
    });
    if (!scr.orientation) {
      try {
        Object.defineProperty(scr, 'orientation', { value: { type: 'landscape-primary', angle: 0, addEventListener: function () {}, removeEventListener: function () {} }, configurable: true });
      } catch (e) {}
    }
  }
  var windowValues = {
    outerWidth: I.window.outer_width, outerHeight: I.window.outer_height,
    screenX: I.window.screen_x, screenY: I.window.screen_y,
    devicePixelRatio: I.screen.dpr,
  };
  Object.keys(windowValues).forEach(function (prop) {
    var fn = mark(function () { return windowValues[prop]; }, prop);
    try { Object.defineProperty(g, prop, { get: fn, configurable: true, enumerable: true }); } catch (e) {}
  });

  /* ---- timezone / locale ---- */
  var OrigDTF = Intl.DateTimeFormat;
  function dtfOptions(options) {
    var opts = {};
    if (options && typeof options === 'object') {
      for (var k in options) opts[k] = options[k];
    }
    if (!opts.timeZone) opts.timeZone = I.timezone;
    return opts;
  }
  var DTFProxy = new Proxy(OrigDTF, {
    construct: function (target, args) {
      return new target(args[0] === undefined ? I.locale : args[0], dtfOptions(args[1]));
    },
    apply: function (target, thisArg, args) {
      return new target(args[0] === undefined ? I.locale : args[0], dtfOptions(args[1]));
    },
  });
  try { Intl.DateTimeFormat = DTFProxy; } catch (e) {}

  var tzFormatter = null;
  function tzOffsetMinutes(date) {
    try {
      if (!tzFormatter) {
        tzFormatter = new OrigDTF('en-US', {
          timeZone: I.timezone, hourCycle: 'h23',
          year: 'numeric', month: '2-digit', day: '2-digit',
          hour: '2-digit', minute: '2-digit', second: '2-digit',
        });
      }
      var parts = tzFormatter.formatToParts(date);
      var map = {};
      for (var i = 0; i < parts.length; i++) map[parts[i].type] = parts[i].value;
      var asUTC = Date.UTC(+map.year, +map.month - 1, +map.day, +map.hour, +map.minute, +map.second);
      return -Math.round((asUTC - (date.getTime() - date.getMilliseconds())) / 60000);
    } catch (e) {
      return date.getTimezoneOffset();
    }
  }
  var getTZO = mark(function getTimezoneOffset() { return tzOffsetMinutes(this); }, 'getTimezoneOffset');
  try { Object.defineProperty(Date.prototype, 'getTimezoneOffset', { value: getTZO, configurable: true, writable: true }); } catch (e) {}

  var originalDateToString = Date.prototype.toString;
  var originalTimeString = Date.prototype.toTimeString;
  function localDateParts(date) {
    var parts = new OrigDTF('en-US', {
      timeZone: I.timezone, hourCycle: 'h23', weekday: 'short', month: 'short',
      day: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit',
      second: '2-digit', timeZoneName: 'long',
    }).formatToParts(date);
    var map = {};
    for (var i = 0; i < parts.length; i++) map[parts[i].type] = parts[i].value;
    return map;
  }
  function gmtSuffix(date) {
    var offset = tzOffsetMinutes(date);
    var sign = offset <= 0 ? '+' : '-';
    var abs = Math.abs(offset);
    return 'GMT' + sign + String(Math.floor(abs / 60)).padStart(2, '0') + String(abs % 60).padStart(2, '0');
  }
  var dateToString = mark(function toString() {
    try {
      var map = localDateParts(this);
      return map.weekday + ' ' + map.month + ' ' + map.day + ' ' + map.year + ' ' +
        map.hour + ':' + map.minute + ':' + map.second + ' ' + gmtSuffix(this) +
        ' (' + (map.timeZoneName || I.timezone) + ')';
    } catch (e) { return originalDateToString.apply(this, arguments); }
  }, 'toString');
  try { Object.defineProperty(Date.prototype, 'toString', { value: dateToString, configurable: true, writable: true }); } catch (e) {}
  var timeToString = mark(function toTimeString() {
    try {
      var map = localDateParts(this);
      return map.hour + ':' + map.minute + ':' + map.second + ' ' + gmtSuffix(this) +
        ' (' + (map.timeZoneName || I.timezone) + ')';
    } catch (e) { return originalTimeString.apply(this, arguments); }
  }, 'toTimeString');
  try { Object.defineProperty(Date.prototype, 'toTimeString', { value: timeToString, configurable: true, writable: true }); } catch (e) {}

  /* ---- canvas noise ---- */
  function hashUnit(seed, x, y, c) {
    var h = (seed ^ Math.imul(x | 0, 374761393) ^ Math.imul(y | 0, 668265263) ^ Math.imul(c | 0, 2246822519)) >>> 0;
    h = Math.imul(h ^ (h >>> 13), 1274126177) >>> 0;
    return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
  }
  function perturbPixels(data, width, height, seed) {
    var stride = Math.max(1, Math.floor((width * height) / 512));
    for (var index = 0; index < width * height; index += stride) {
      var x = index % width, y = (index / width) | 0;
      var base = index * 4;
      for (var channel = 0; channel < 3; channel++) {
        var value = data[base + channel];
        if (value === 0 && data[base + 3] === 0) continue;
        var delta = hashUnit(seed, x, y, channel) > 0.5 ? 1 : -1;
        data[base + channel] = Math.max(0, Math.min(255, value + delta));
      }
    }
  }
  var C2DProto = null;
  try {
    var declared2D = g.CanvasRenderingContext2D && g.CanvasRenderingContext2D.prototype;
    if (declared2D && declared2D.getImageData) {
      C2DProto = declared2D;
    } else {
      var probeCanvas = document.createElement('canvas');
      var probeContext = probeCanvas.getContext && probeCanvas.getContext('2d');
      if (probeContext) C2DProto = Object.getPrototypeOf(probeContext);
    }
  } catch (e) {}
  var origGetImageData = null;
  if (C2DProto && C2DProto.getImageData) {
    origGetImageData = C2DProto.getImageData;
    var noisyGetImageData = mark(function getImageData(x, y, w, h) {
      var image = origGetImageData.apply(this, arguments);
      try { perturbPixels(image.data, image.width, image.height, I.canvas_noise_seed); } catch (e) {}
      return image;
    }, 'getImageData');
    try { Object.defineProperty(C2DProto, 'getImageData', { value: noisyGetImageData, configurable: true, writable: true }); } catch (e) {}
  }
  if (g.HTMLCanvasElement && g.HTMLCanvasElement.prototype.toDataURL) {
    var origToDataURL = g.HTMLCanvasElement.prototype.toDataURL;
    var noisyToDataURL = mark(function toDataURL(type, quality) {
      try {
        if (origGetImageData && this.width > 0 && this.height > 0 && this.width <= 4096 && this.height <= 4096) {
          var copy = document.createElement('canvas');
          copy.width = this.width;
          copy.height = this.height;
          var ctx = copy.getContext('2d');
          ctx.drawImage(this, 0, 0);
          var image = origGetImageData.call(ctx, 0, 0, copy.width, copy.height);
          perturbPixels(image.data, image.width, image.height, I.canvas_noise_seed);
          ctx.putImageData(image, 0, 0);
          return origToDataURL.call(copy, type, quality);
        }
      } catch (e) {}
      return origToDataURL.apply(this, arguments);
    }, 'toDataURL');
    try { Object.defineProperty(g.HTMLCanvasElement.prototype, 'toDataURL', { value: noisyToDataURL, configurable: true, writable: true }); } catch (e) {}
  }

  /* ---- WebGL ---- */
  var glMeta = new WeakMap();
  var glOverrides = null;
  var GL_CONSTANTS = {
    VENDOR: 0x1F00, RENDERER: 0x1F01, VERSION: 0x1F02, SHADING_LANGUAGE_VERSION: 0x8B8C,
    EXTENSIONS: 0x1F03, MAX_TEXTURE_SIZE: 0x0D33, MAX_VIEWPORT_DIMS: 0x0D3A,
    MAX_TEXTURE_IMAGE_UNITS: 0x8872, MAX_VERTEX_ATTRIBS: 0x8869, MAX_VERTEX_TEXTURE_IMAGE_UNITS: 0x8B4C,
    MAX_COMBINED_TEXTURE_IMAGE_UNITS: 0x8B4D, MAX_CUBE_MAP_TEXTURE_SIZE: 0x851C, MAX_RENDERBUFFER_SIZE: 0x84E8,
    MAX_FRAGMENT_UNIFORM_VECTORS: 0x8DFD, MAX_VARYING_VECTORS: 0x8DFC, MAX_VERTEX_UNIFORM_VECTORS: 0x8DFB,
    ALIASED_LINE_WIDTH_RANGE: 0x846E, ALIASED_POINT_SIZE_RANGE: 0x846D, VIEWPORT: 0x0BA2, SCISSOR_BOX: 0x0C10,
    COLOR_CLEAR_VALUE: 0x0C22, COLOR_WRITEMASK: 0x0C23, DEPTH_CLEAR_VALUE: 0x0B73, DEPTH_RANGE: 0x0B70,
    DEPTH_WRITEMASK: 0x0B72, STENCIL_CLEAR_VALUE: 0x0B91, STENCIL_WRITEMASK: 0x0B98, STENCIL_BACK_WRITEMASK: 0x8CA8,
    CULL_FACE: 0x0B44, DEPTH_TEST: 0x0B71, DITHER: 0x0BD0, STENCIL_TEST: 0x0B90, BLEND: 0x0BE2,
    SCISSOR_TEST: 0x0C11, POLYGON_OFFSET_FILL: 0x8037, SAMPLE_ALPHA_TO_COVERAGE: 0x809E, SAMPLE_COVERAGE: 0x80A0,
    LINE_WIDTH: 0x0B21, MAX_SAMPLES: 0x8D57, MAX_COLOR_ATTACHMENTS: 0x8CDF, MAX_DRAW_BUFFERS: 0x8824,
    MAX_3D_TEXTURE_SIZE: 0x8073, MAX_ARRAY_TEXTURE_LAYERS: 0x88FF, MAX_ELEMENT_INDEX: 0x8D6B,
    MAX_TEXTURE_MAX_ANISOTROPY_EXT: 0x84FF, MAX_FRAGMENT_UNIFORM_COMPONENTS: 0x8B49,
    MAX_VERTEX_UNIFORM_COMPONENTS: 0x8B4A, MAX_VARYING_COMPONENTS: 0x8B4B, COMPRESSED_TEXTURE_FORMATS: 0x86A3,
    FRAGMENT_SHADER: 0x8B30, VERTEX_SHADER: 0x8B31, COMPILE_STATUS: 0x8B81, LINK_STATUS: 0x8B82,
    VALIDATE_STATUS: 0x8B83, DELETE_STATUS: 0x8B80, ACTIVE_UNIFORMS: 0x8B86, ACTIVE_ATTRIBUTES: 0x8B89,
    HIGH_FLOAT: 0x8DF2, MEDIUM_FLOAT: 0x8DF1, LOW_FLOAT: 0x8DF0, HIGH_INT: 0x8DF5, MEDIUM_INT: 0x8DF4, LOW_INT: 0x8DF3,
    FRAMEBUFFER_COMPLETE: 0x8CD5, NO_ERROR: 0, UNMASKED_VENDOR_WEBGL: 0x9245, UNMASKED_RENDERER_WEBGL: 0x9246,
    ARRAY_BUFFER: 0x8892, ELEMENT_ARRAY_BUFFER: 0x8893, BUFFER_SIZE: 0x8764, BUFFER_USAGE: 0x8765,
    STATIC_DRAW: 0x88E4, DYNAMIC_DRAW: 0x88E8, STREAM_DRAW: 0x88E0,
    TEXTURE_2D: 0x0DE1, TEXTURE_CUBE_MAP: 0x8513, TEXTURE0: 0x84C0, ACTIVE_TEXTURE: 0x84E0,
    RGBA: 0x1908, UNSIGNED_BYTE: 0x1401, FLOAT: 0x1406, TRIANGLES: 0x0004, TRIANGLE_STRIP: 0x0005,
    POINTS: 0x0000, LINES: 0x0001, COLOR_BUFFER_BIT: 0x4000, DEPTH_BUFFER_BIT: 0x0100, STENCIL_BUFFER_BIT: 0x0400,
    FRAMEBUFFER: 0x8D40, RENDERBUFFER: 0x8D41, VERTEX_ATTRIB_ARRAY_ENABLED: 0x8622,
    VERTEX_ATTRIB_ARRAY_SIZE: 0x8623, VERTEX_ATTRIB_ARRAY_TYPE: 0x8624, VERTEX_ATTRIB_ARRAY_NORMALIZED: 0x886A,
    VERTEX_ATTRIB_ARRAY_STRIDE: 0x8624, VERTEX_ATTRIB_ARRAY_POINTER: 0x8645, CURRENT_PROGRAM: 0x8B8D
  };
  var GL_EXT_BASE = ['ANGLE_instanced_arrays', 'EXT_blend_minmax', 'EXT_clip_control', 'EXT_color_buffer_half_float',
    'EXT_depth_clamp', 'EXT_float_blend', 'EXT_frag_depth', 'EXT_shader_texture_lod',
    'EXT_texture_compression_bptc', 'EXT_texture_compression_rgtc', 'EXT_texture_filter_anisotropic',
    'EXT_texture_norm16', 'KHR_parallel_shader_compile', 'OES_element_index_uint', 'OES_fbo_render_mipmap',
    'OES_standard_derivatives', 'OES_texture_float', 'OES_texture_float_linear', 'OES_texture_half_float',
    'OES_texture_half_float_linear', 'OES_vertex_array_object', 'WEBGL_color_buffer_float',
    'WEBGL_compressed_texture_s3tc', 'WEBGL_debug_renderer_info', 'WEBGL_debug_shaders', 'WEBGL_depth_texture',
    'WEBGL_draw_buffers', 'WEBGL_lose_context', 'WEBGL_multi_draw'];
  var GL_EXT_2 = ['EXT_color_buffer_float', 'EXT_conservative_depth', 'EXT_render_snorm', 'OVR_multiview2',
    'WEBGL_clip_cull_distance', 'WEBGL_provoking_vertex'];
  function glSupported(meta) {
    var out = GL_EXT_BASE.slice();
    if (meta && meta.is2) {
      for (var i = 0; i < GL_EXT_2.length; i++) if (out.indexOf(GL_EXT_2[i]) === -1) out.push(GL_EXT_2[i]);
    }
    return out;
  }
  function glNoop(name) { return mark(function () {}, name); }
  function glExtension(meta, name) {
    if (glSupported(meta).indexOf(name) === -1) return null;
    if (name === 'WEBGL_debug_renderer_info') {
      return { UNMASKED_VENDOR_WEBGL: 0x9245, UNMASKED_RENDERER_WEBGL: 0x9246 };
    }
    if (name === 'EXT_texture_filter_anisotropic') {
      return { TEXTURE_MAX_ANISOTROPY_EXT: 0x84FE, MAX_TEXTURE_MAX_ANISOTROPY_EXT: 0x84FF };
    }
    if (name === 'WEBGL_draw_buffers') {
      return { MAX_DRAW_BUFFERS_WEBGL: 0x8824, MAX_COLOR_ATTACHMENTS_WEBGL: 0x8CDF,
        COLOR_ATTACHMENT0_WEBGL: 0x8CE0, DRAW_BUFFER0_WEBGL: 0x8825,
        drawBuffersWEBGL: glNoop('drawBuffersWEBGL') };
    }
    if (name === 'WEBGL_lose_context') {
      return {
        loseContext: glNoop('loseContext'),
        restoreContext: glNoop('restoreContext'),
      };
    }
    if (name === 'ANGLE_instanced_arrays') {
      return {
        VERTEX_ATTRIB_ARRAY_DIVISOR_ANGLE: 0x88FE,
        drawArraysInstancedANGLE: glNoop('drawArraysInstancedANGLE'),
        drawElementsInstancedANGLE: glNoop('drawElementsInstancedANGLE'),
        vertexAttribDivisorANGLE: glNoop('vertexAttribDivisorANGLE'),
      };
    }
    if (name === 'OES_vertex_array_object') {
      return {
        VERTEX_ARRAY_BINDING_OES: 0x85B5,
        createVertexArrayOES: mark(function createVertexArrayOES() { return { __glVertexArray: true }; }, 'createVertexArrayOES'),
        bindVertexArrayOES: glNoop('bindVertexArrayOES'),
        deleteVertexArrayOES: glNoop('deleteVertexArrayOES'),
        isVertexArrayOES: mark(function isVertexArrayOES() { return false; }, 'isVertexArrayOES'),
      };
    }
    if (name === 'WEBGL_multi_draw') {
      return {
        multiDrawArraysWEBGL: glNoop('multiDrawArraysWEBGL'),
        multiDrawElementsWEBGL: glNoop('multiDrawElementsWEBGL'),
      };
    }
    if (name === 'KHR_parallel_shader_compile') {
      return { COMPLETION_STATUS_KHR: 0x91B1 };
    }
    return {};
  }
  function glParameter(meta, pname) {
    switch (pname >>> 0) {
      case 0x1F00: return 'WebKit';
      case 0x1F01: return 'WebKit WebGL';
      case 0x9245: return I.webgl.vendor;
      case 0x9246: return I.webgl.renderer;
      case 0x1F02: case 0x7938: return meta.version;
      case 0x8B8C: case 0x35724: return meta.slVersion;
      case 0x1F03: return glSupported(meta).slice();
      case 0x0D33: return 16384;
      case 0x0D3A: return new Int32Array([16384, 16384]);
      case 0x851C: return 16384;
      case 0x84E8: return 16384;
      case 0x8DFB: return 4096;
      case 0x8DFC: return 30;
      case 0x8DFD: return 1024;
      case 0x8872: return 16;
      case 0x8869: return 16;
      case 0x8B4C: return 16;
      case 0x8B4D: return 32;
      case 0x0BA2: case 0x0C10: return new Int32Array([0, 0, meta.width, meta.height]);
      case 0x846E: return new Float32Array([1, 1]);
      case 0x846D: return new Float32Array([1, 1024]);
      case 0x0B21: return 1;
      case 0x0C22: return new Float32Array([0, 0, 0, 0]);
      case 0x0C23: return [true, true, true, true];
      case 0x0B70: return new Float32Array([0, 1]);
      case 0x0B73: return 1;
      case 0x0B72: return true;
      case 0x0B91: return 0;
      case 0x0B98: case 0x8CA8: return 4294967295;
      case 0x8D57: return 4;
      case 0x8CDF: return 4;
      case 0x8824: return 4;
      case 0x8073: return 2048;
      case 0x88FF: return 256;
      case 0x8D6B: return 4294967295;
      case 0x84FF: return 16;
      case 0x8B49: return 1024;
      case 0x8B4A: return 4096;
      case 0x8B4B: return 30;
      case 0x86A3: return new Uint32Array([]);
      case 0x8B8D: return null;
      case 0x0B44: case 0x0B71: case 0x0B90: case 0x0BE2: case 0x0C11:
      case 0x8037: case 0x809E: case 0x80A0: return false;
      case 0x0BD0: return true;
      default: return null;
    }
  }
  function glPrecision(shaderType, precisionType) {
    var p = precisionType >>> 0;
    if (p === 0x8DF5) return { rangeMin: 31, rangeMax: 30, precision: 0 };
    if (p === 0x8DF4) return { rangeMin: 15, rangeMax: 14, precision: 0 };
    if (p === 0x8DF3) return { rangeMin: 7, rangeMax: 6, precision: 0 };
    if (p === 0x8DF2) return { rangeMin: 127, rangeMax: 127, precision: 23 };
    if (p === 0x8DF1) return { rangeMin: 15, rangeMax: 15, precision: 10 };
    if (p === 0x8DF0) return { rangeMin: 7, rangeMax: 7, precision: 8 };
    return { rangeMin: 127, rangeMax: 127, precision: 23 };
  }
  function installWebGL(cls) {
    var proto = cls && cls.prototype;
    if (!proto || Object.prototype.hasOwnProperty.call(proto, '__fastinkGl')) return;
    try { Object.defineProperty(proto, '__fastinkGl', { value: true, configurable: true }); } catch (e) {}
    for (var key in GL_CONSTANTS) {
      if (!(key in proto)) {
        try { Object.defineProperty(proto, key, { value: GL_CONSTANTS[key], configurable: true, enumerable: true }); } catch (e) {}
      }
    }
    var nativeGetParameter = proto.getParameter;
    var nativeGetSupported = proto.getSupportedExtensions;
    var nativeGetExtension = proto.getExtension;
    var nativeGetPrecision = proto.getShaderPrecisionFormat;
    var overrides = {
      getParameter: function (pname) {
        var meta = glMeta.get(this);
        if (meta) return glParameter(meta, pname);
        if (nativeGetParameter) return nativeGetParameter.apply(this, arguments);
        return null;
      },
      getSupportedExtensions: function () {
        var meta = glMeta.get(this);
        if (meta) return glSupported(meta).slice();
        if (nativeGetSupported) return nativeGetSupported.apply(this, arguments);
        return [];
      },
      getExtension: function (name) {
        var meta = glMeta.get(this);
        if (meta) return glExtension(meta, String(name));
        if (nativeGetExtension) return nativeGetExtension.apply(this, arguments);
        return null;
      },
      getShaderPrecisionFormat: function (shaderType, precisionType) {
        if (glMeta.get(this)) return glPrecision(shaderType, precisionType);
        if (nativeGetPrecision) return nativeGetPrecision.apply(this, arguments);
        return glPrecision(shaderType, precisionType);
      },
      getContextAttributes: function () {
        return { alpha: true, depth: true, stencil: true, antialias: true, premultipliedAlpha: true,
          preserveDrawingBuffer: false, powerPreference: 'default', failIfMajorPerformanceCaveat: false,
          desynchronized: false };
      },
      isContextLost: function () { return false; },
      getError: function () { return 0; },
      isEnabled: function () { return false; },
      createShader: function (type) { return { __glShader: true, shaderType: type, source: '', compiled: false }; },
      shaderSource: function (shader, source) { if (shader) shader.source = String(source); },
      compileShader: function (shader) { if (shader) shader.compiled = true; },
      getShaderParameter: function (shader, pname) {
        pname = pname >>> 0;
        if (pname === 0x8B81) return true;
        if (pname === 0x8B80) return false;
        return null;
      },
      getShaderInfoLog: function () { return ''; },
      getShaderSource: function (shader) { return (shader && shader.source) || ''; },
      deleteShader: function (shader) { if (shader) shader.deleted = true; },
      attachShader: function () {}, detachShader: function () {}, bindAttribLocation: function () {},
      createProgram: function () { return { __glProgram: true, linked: false }; },
      linkProgram: function (program) { if (program) program.linked = true; },
      validateProgram: function () {},
      getProgramInfoLog: function () { return ''; },
      getAttachedShaders: function () { return []; },
      useProgram: function () {}, deleteProgram: function () {},
      createBuffer: function () { return { __glBuffer: true }; },
      bindBuffer: function () {}, bufferData: function () {}, bufferSubData: function () {},
      deleteBuffer: function () {},
      createTexture: function () { return { __glTexture: true }; },
      bindTexture: function () {}, activeTexture: function () {}, texImage2D: function () {},
      texSubImage2D: function () {}, texParameteri: function () {}, texParameterf: function () {},
      generateMipmap: function () {}, deleteTexture: function () {},
      pixelStorei: function () {},
      createFramebuffer: function () { return { __glFramebuffer: true }; },
      bindFramebuffer: function () {}, framebufferTexture2D: function () {}, framebufferRenderbuffer: function () {},
      checkFramebufferStatus: function () { return 0x8CD5; }, deleteFramebuffer: function () {},
      createRenderbuffer: function () { return { __glRenderbuffer: true }; },
      bindRenderbuffer: function () {}, renderbufferStorage: function () {}, deleteRenderbuffer: function () {},
      createVertexArray: function () { return { __glVertexArray: true }; },
      bindVertexArray: function () {}, deleteVertexArray: function () {},
      viewport: function () {}, scissor: function () {}, clearColor: function () {}, clearDepth: function () {},
      clearStencil: function () {}, clear: function () {}, enable: function () {}, disable: function () {},
      blendFunc: function () {}, blendFuncSeparate: function () {}, blendEquation: function () {},
      blendEquationSeparate: function () {}, depthFunc: function () {}, depthMask: function () {},
      depthRange: function () {}, colorMask: function () {}, cullFace: function () {}, frontFace: function () {},
      lineWidth: function () {}, polygonOffset: function () {}, stencilFunc: function () {},
      stencilMask: function () {}, stencilOp: function () {}, finish: function () {}, flush: function () {},
      getUniformLocation: function (program, name) { return { __glUniform: true, name: String(name) }; },
      getAttribLocation: function () { return 0; },
      createSampler: function () { return {}; }, bindSampler: function () {}, deleteSampler: function () {},
      drawArrays: function () {}, drawElements: function () {}, drawArraysInstanced: function () {},
      drawElementsInstanced: function () {}, vertexAttribPointer: function () {},
      enableVertexAttribArray: function () {}, disableVertexAttribArray: function () {},
      uniform1i: function () {}, uniform1f: function () {}, uniform2f: function () {},
      uniform3f: function () {}, uniform4f: function () {}, uniform1fv: function () {},
      uniform2fv: function () {}, uniform3fv: function () {}, uniform4fv: function () {},
      uniformMatrix4fv: function () {},
      readPixels: function (x, y, w, h, format, type, pixels) {
        if (!pixels || !pixels.length) return;
        var seed = (I.canvas_noise_seed || 1) ^ 0x5F356495;
        var width = Math.max(1, w | 0);
        for (var i = 0; i + 3 < pixels.length; i += 4) {
          var px = i >> 2;
          var cx = (x | 0) + (px % width);
          var cy = (y | 0) + Math.floor(px / width);
          pixels[i] = Math.floor(hashUnit(seed, cx, cy, 0) * 256) & 255;
          pixels[i + 1] = Math.floor(hashUnit(seed, cx, cy, 1) * 256) & 255;
          pixels[i + 2] = Math.floor(hashUnit(seed, cx, cy, 2) * 256) & 255;
          pixels[i + 3] = 255;
        }
      },
      getBufferParameter: function (target, pname) {
        pname = pname >>> 0;
        if (pname === 0x8764) return 0;
        return null;
      },
      getVertexAttrib: function (index, pname) {
        pname = pname >>> 0;
        if (pname === 0x8622) return true;
        if (pname === 0x8626) return 4;
        if (pname === 0x886A) return 0;
        return null;
      },
      getTexParameter: function () { return null; },
      getRenderbufferParameter: function () { return null; },
      getFramebufferAttachmentParameter: function () { return null; },
      getQuery: function () { return null; },
      createQuery: function () { return { __glQuery: true }; },
      deleteQuery: function () {},
      beginQuery: function () {}, endQuery: function () {},
      getActiveAttrib: function () { return null; },
      getActiveUniform: function () { return null; },
      getUniform: function () { return null; },
      getUniformBlockIndex: function () { return 0; },
      getProgramParameter: function (program, pname) {
        pname = pname >>> 0;
        if (pname === 0x8B82 || pname === 0x8B83) return true;
        if (pname === 0x8B80) return false;
        return 0;
      },
    };
    if (!glOverrides) glOverrides = overrides;
    Object.keys(overrides).forEach(function (name) {
      var hasNative = typeof proto[name] === 'function';
      if (hasNative && name !== 'getParameter' && name !== 'getSupportedExtensions' &&
          name !== 'getExtension' && name !== 'getShaderPrecisionFormat') return;
      var fn = mark(overrides[name], name);
      try { Object.defineProperty(proto, name, { value: fn, configurable: true, writable: true }); } catch (e) {}
    });
  }
  function makeWebGLContext(canvas, is2) {
    var cls = is2 && g.WebGL2RenderingContext ? g.WebGL2RenderingContext : g.WebGLRenderingContext;
    var proto = cls && cls.prototype;
    if (!proto) return null;
    var ctx = Object.create(proto);
    var meta = {
      canvas: canvas, is2: is2,
      width: Math.max(1, canvas.width || 300), height: Math.max(1, canvas.height || 150),
      version: is2 ? I.webgl.version2 : I.webgl.version,
      slVersion: is2 ? I.webgl.shading_language_version2 : I.webgl.shading_language_version,
    };
    glMeta.set(ctx, meta);
    if (glOverrides) {
      Object.keys(glOverrides).forEach(function (name) {
        try {
          Object.defineProperty(ctx, name, {
            value: mark(glOverrides[name], name), configurable: true, writable: true,
          });
        } catch (e) {}
      });
    }
    try {
      Object.defineProperty(ctx, Symbol.toStringTag, {
        value: is2 ? 'WebGL2RenderingContext' : 'WebGLRenderingContext',
        configurable: true,
      });
    } catch (e) {}
    var props = {
      canvas: function () { return canvas; },
      drawingBufferWidth: function () { return Math.max(1, canvas.width || 300); },
      drawingBufferHeight: function () { return Math.max(1, canvas.height || 150); },
    };
    Object.keys(props).forEach(function (name) {
      try {
        Object.defineProperty(ctx, name, {
          get: mark(props[name], name), configurable: true, enumerable: true,
        });
      } catch (e) {}
    });
    try { Object.defineProperty(ctx, 'drawingBufferColorSpace', { value: 'srgb', configurable: true, enumerable: true }); } catch (e) {}
    try { Object.defineProperty(ctx, 'unpackColorSpace', { value: 'srgb', configurable: true, enumerable: true }); } catch (e) {}
    return ctx;
  }
  installWebGL(g.WebGLRenderingContext);
  installWebGL(g.WebGL2RenderingContext);
  if (g.HTMLCanvasElement && g.HTMLCanvasElement.prototype.getContext) {
    var origGetContext = g.HTMLCanvasElement.prototype.getContext;
    var canvasContexts = new WeakMap();
    var getContext = mark(function getContext(type, attributes) {
      var kind = String(type || '').toLowerCase();
      var isGL = kind === 'webgl' || kind === 'experimental-webgl' || kind === 'webgl2';
      var result = null;
      try { result = origGetContext.apply(this, arguments); } catch (e) {}
      if (result && isGL) {
        try {
          if (typeof result.isContextLost === 'function' && result.isContextLost()) result = null;
        } catch (e) {}
      }
      if (result || !isGL) return result;
      var key = kind === 'webgl2' ? 'webgl2' : 'webgl';
      var store = canvasContexts.get(this);
      if (!store) { store = {}; canvasContexts.set(this, store); }
      if (!store[key]) store[key] = makeWebGLContext(this, key === 'webgl2');
      return store[key];
    }, 'getContext');
    try { Object.defineProperty(g.HTMLCanvasElement.prototype, 'getContext', { value: getContext, configurable: true, writable: true }); } catch (e) {}
  }

  /* ---- offline audio compressor ---- */
  function audioParam(value, min, max, defaultValue) {
    return {
      value: value, minValue: min, maxValue: max, defaultValue: defaultValue,
      automationRate: 'a-rate',
      setValueAtTime: function () { return this; },
      linearRampToValueAtTime: function () { return this; },
      exponentialRampToValueAtTime: function () { return this; },
      setTargetAtTime: function () { return this; },
      setValueCurveAtTime: function () { return this; },
      cancelScheduledValues: function () { return this; },
      cancelAndHoldAtTime: function () { return this; },
    };
  }
  function installCompressor(proto) {
    if (!proto || proto.createDynamicsCompressor) return;
    var createCompressor = mark(function createDynamicsCompressor() {
      var ctx = this;
      var node = null;
      try { if (typeof ctx.createGain === 'function') node = ctx.createGain(); } catch (e) {}
      if (!node) {
        node = {
          connect: function () { return arguments[0]; },
          disconnect: function () {},
          addEventListener: function () {},
          removeEventListener: function () {},
        };
      }
      try { if (node.gain && typeof node.gain === 'object') node.gain.value = 0.891251; } catch (e) {}
      node.threshold = audioParam(-24, -100, 0, -24);
      node.knee = audioParam(30, 0, 40, 30);
      node.ratio = audioParam(12, 1, 20, 12);
      node.attack = audioParam(0.003, 0, 1, 0.003);
      node.release = audioParam(0.25, 0, 1, 0.25);
      node.reduction = audioParam(0, -20, 0, 0);
      return node;
    }, 'createDynamicsCompressor');
    try { Object.defineProperty(proto, 'createDynamicsCompressor', { value: createCompressor, configurable: true, writable: true }); } catch (e) {}
  }
  [g.BaseAudioContext, g.OfflineAudioContext, g.webkitOfflineAudioContext, g.AudioContext, g.webkitAudioContext]
    .forEach(function (ctor) { if (ctor && ctor.prototype) installCompressor(ctor.prototype); });

  /* ---- audio noise ---- */
  var OAC = g.OfflineAudioContext || g.webkitOfflineAudioContext;
  if (OAC && OAC.prototype.startRendering) {
    var originalStart = OAC.prototype.startRendering;
    var noisyStart = mark(function startRendering() {
      return originalStart.apply(this, arguments).then(function (buffer) {
        try {
          var channel = buffer.getChannelData(0);
          var count = Math.min(channel.length, 4096);
          for (var i = 0; i < count; i++) {
            channel[i] = channel[i] + (hashUnit(I.audio_noise_seed, i, 0, 0) - 0.5) * 2e-5;
          }
        } catch (e) {}
        return buffer;
      });
    }, 'startRendering');
    try { Object.defineProperty(OAC.prototype, 'startRendering', { value: noisyStart, configurable: true, writable: true }); } catch (e) {}
  }

  /* ---- fonts ---- */
  var GENERIC_FONT_FAMILIES = {
    'serif': 1, 'sans-serif': 1, 'monospace': 1, 'cursive': 1, 'fantasy': 1,
    'system-ui': 1, 'ui-serif': 1, 'ui-sans-serif': 1, 'ui-monospace': 1,
    'ui-rounded': 1, 'emoji': 1, 'math': 1, 'fangsong': 1,
    '-apple-system': 1, 'blinkmacsystemfont': 1
  };
  var GENERIC_FONT_SCALE = {
    'serif': 1.01, 'sans-serif': 0.93, 'monospace': 1.13, 'cursive': 1.05,
    'fantasy': 1.07, 'system-ui': 0.93, 'ui-serif': 1.01, 'ui-sans-serif': 0.93,
    'ui-monospace': 1.13, 'ui-rounded': 1.05, 'emoji': 1, 'math': 1,
    'fangsong': 1.01, '-apple-system': 0.93, 'blinkmacsystemfont': 0.93
  };
  var DEFAULT_GENERIC_SCALE = 0.93;
  var fontSet = {};
  var fontScale = {};
  function isGenericScale(value) {
    for (var gk in GENERIC_FONT_SCALE) {
      if (GENERIC_FONT_SCALE[gk] === value) return true;
    }
    return false;
  }
  function fontMetricScale(name) {
    var h = 2166136261 >>> 0;
    for (var i = 0; i < name.length; i++) {
      h ^= name.charCodeAt(i);
      h = Math.imul(h, 16777619) >>> 0;
    }
    var step = h % 41;
    var scale = 0.88 + step / 100;
    if (scale === 1 || isGenericScale(scale)) scale = 0.87;
    return scale;
  }
  for (var fi = 0; fi < I.fonts.length; fi++) {
    var fontName = String(I.fonts[fi]);
    var fontKey = fontName.toLowerCase();
    fontSet[fontKey] = true;
    fontScale[fontKey] = fontMetricScale(fontName);
  }
  function splitFamilies(css) {
    var parts = String(css || '').split(',');
    var families = [];
    for (var i = 0; i < parts.length; i++) {
      var family = parts[i].trim().replace(/^['"]|['"]$/g, '').trim();
      if (family) families.push(family);
    }
    return families;
  }
  function splitFontSpec(spec) {
    var text = String(spec || '').trim();
    var match = text.match(/^(.*?\d+(?:\.\d+)?(?:px|pt|em|rem|%|ex|ch|cm|mm|in|pc|q)(?:\s*\/\s*\S+)?\s+)(.+)$/i);
    if (!match) return null;
    var families = splitFamilies(match[2]);
    if (!families.length) return null;
    return { prefix: match[1], families: families };
  }
  function familyFromSpec(spec) {
    var parsed = splitFontSpec(spec);
    if (parsed) return parsed.families[0];
    var families = splitFamilies(spec);
    return families.length ? families[0] : '';
  }
  function resolveFontFamilies(families) {
    for (var i = 0; i < families.length; i++) {
      var key = String(families[i] || '').toLowerCase();
      if (Object.prototype.hasOwnProperty.call(fontSet, key)) {
        return { key: key, scale: fontScale[key] };
      }
      if (GENERIC_FONT_FAMILIES[key]) {
        return { key: key, scale: GENERIC_FONT_SCALE[key] || DEFAULT_GENERIC_SCALE };
      }
    }
    return { key: 'sans-serif', scale: DEFAULT_GENERIC_SCALE };
  }
  function pxSizeFromPrefix(prefix) {
    var match = String(prefix || '').match(/(\d+(?:\.\d+)?)\s*(px|pt|em|rem|%|ex|ch|cm|mm|in|pc|q)/i);
    if (!match) return 10;
    var value = parseFloat(match[1]);
    var unit = match[2].toLowerCase();
    var units = {
      px: 1, pt: 4 / 3, em: 16, rem: 16, '%': 0.16, ex: 8, ch: 8,
      cm: 37.7952755906, mm: 3.779527559, 'in': 96, pc: 16, q: 0.9448818898
    };
    var px = value * (units[unit] || 1);
    return px > 0 ? px : 10;
  }
  function styleFactor(weight, italic) {
    var factor = 1;
    if (weight >= 600) factor *= 1.04;
    else if (weight && weight <= 300) factor *= 0.97;
    if (italic) factor *= 1.02;
    return factor;
  }
  function charAdvanceEm(ch) {
    var code = ch.charCodeAt(0);
    if (code === 32 || code === 160) return 0.28;
    if (code === 9) return 1.12;
    if (code < 32) return 0;
    if (code >= 0x2E80 && code <= 0xA4CF) return 1;
    if (code >= 0xAC00 && code <= 0xD7A3) return 1;
    if (code >= 0xF900 && code <= 0xFAFF) return 1;
    if (code >= 0xFF01 && code <= 0xFF60) return 1;
    if (code >= 0xFFE0 && code <= 0xFFE6) return 1;
    if (code >= 0x2000 && code <= 0x206F) return 0.45;
    if (code >= 0x2190 && code <= 0x27BF) return 0.85;
    var c = String.fromCharCode(code);
    if ('iljtfrI.,;:\'!|`'.indexOf(c) >= 0) return 0.3;
    if ('mwMW'.indexOf(c) >= 0) return 0.86;
    if (c === '1') return 0.55;
    if (code >= 48 && code <= 57) return 0.56;
    if (code >= 65 && code <= 90) return 0.68;
    if (code >= 97 && code <= 122) return 0.54;
    if (c === '-') return 0.36;
    return 0.58;
  }
  function textWidthPx(text, sizePx, scale, weight, italic) {
    var str = String(text == null ? '' : text);
    var total = 0;
    var factor = styleFactor(weight, italic);
    for (var i = 0; i < str.length; i++) {
      var code = str.charCodeAt(i);
      if (code >= 0xD800 && code <= 0xDBFF) {
        total += 1;
        if (i + 1 < str.length) {
          var next = str.charCodeAt(i + 1);
          if (next >= 0xDC00 && next <= 0xDFFF) i++;
        }
        continue;
      }
      if (code === 10 || code === 13) continue;
      total += charAdvanceEm(str.charAt(i));
    }
    return total * sizePx * scale * factor;
  }
  function parseCanvasFont(spec) {
    var parsed = splitFontSpec(spec);
    if (!parsed) parsed = { prefix: '10px ', families: ['sans-serif'] };
    var prefix = parsed.prefix;
    var lower = prefix.toLowerCase();
    var weight = 400;
    if (lower.indexOf('bold') >= 0) weight = 700;
    var weightMatch = prefix.match(/(?:^|\s)([1-9]00)(?:\s|$)/);
    if (weightMatch) weight = parseInt(weightMatch[1], 10);
    var italic = lower.indexOf('italic') >= 0 || lower.indexOf('oblique') >= 0;
    return {
      resolved: resolveFontFamilies(parsed.families),
      sizePx: pxSizeFromPrefix(prefix),
      weight: weight,
      italic: italic
    };
  }
  function makeMetrics(width, sizePx, proto) {
    var metrics = proto ? Object.create(proto) : {};
    var ascent = Math.max(1, sizePx) * 0.8;
    var descent = Math.max(1, sizePx) * 0.2;
    var values = {
      width: width,
      actualBoundingBoxLeft: 0,
      actualBoundingBoxRight: width,
      actualBoundingBoxAscent: ascent,
      actualBoundingBoxDescent: descent,
      fontBoundingBoxAscent: ascent * 1.12,
      fontBoundingBoxDescent: descent * 1.18,
      emHeightAscent: ascent,
      emHeightDescent: descent,
      hangingBaseline: ascent * 0.8,
      alphabeticBaseline: 0,
      ideographicBaseline: -descent
    };
    for (var k in values) {
      try { Object.defineProperty(metrics, k, { value: values[k], enumerable: true, configurable: true }); }
      catch (e) { try { metrics[k] = values[k]; } catch (e2) {} }
    }
    return metrics;
  }
  function patchMeasureText(proto) {
    if (!proto || typeof proto.measureText !== 'function') return;
    var originalMeasure = proto.measureText;
    if (originalMeasure.__fastinkFontSpoof) return;
    var measure = mark(function measureText(text) {
      var spec = null;
      try { spec = this.font; } catch (e) {}
      var info = parseCanvasFont(spec);
      var width = textWidthPx(text, info.sizePx, info.resolved.scale, info.weight, info.italic);
      var metricProto = null;
      try {
        var hostMetrics = originalMeasure.call(this, text);
        if (hostMetrics) metricProto = Object.getPrototypeOf(hostMetrics);
      } catch (e) {}
      return makeMetrics(width, info.sizePx, metricProto);
    }, 'measureText');
    try { Object.defineProperty(measure, '__fastinkFontSpoof', { value: true }); } catch (e) {}
    try { Object.defineProperty(proto, 'measureText', { value: measure, configurable: true, writable: true }); } catch (e) {}
  }
  function patchCanvasMeasureText() {
    var patched = false;
    try {
      var canvas = g.document && g.document.createElement ? g.document.createElement('canvas') : null;
      var context = canvas && canvas.getContext ? canvas.getContext('2d') : null;
      var owner = context ? protoOwner(context, 'measureText') : null;
      if (owner && owner !== Object.prototype) {
        patchMeasureText(owner);
        patched = true;
      }
    } catch (e) {}
    if (!patched && g.CanvasRenderingContext2D && g.CanvasRenderingContext2D.prototype) {
      patchMeasureText(g.CanvasRenderingContext2D.prototype);
    }
    if (g.OffscreenCanvasRenderingContext2D && g.OffscreenCanvasRenderingContext2D.prototype) {
      patchMeasureText(g.OffscreenCanvasRenderingContext2D.prototype);
    }
  }
  patchCanvasMeasureText();
  if (g.FontFaceSet && g.FontFaceSet.prototype.check) {
    var checkFont = mark(function check(font, text) {
      try {
        var family = familyFromSpec(font).toLowerCase();
        if (!family || GENERIC_FONT_FAMILIES[family]) return true;
        return family in fontSet;
      } catch (e) { return true; }
    }, 'check');
    try { Object.defineProperty(g.FontFaceSet.prototype, 'check', { value: checkFont, configurable: true, writable: true }); } catch (e) {}
  }

  /* ---- layout metrics ---- */
  var INLINE_DISPLAYS = {
    'inline': 1, 'inline-block': 1, 'inline-flex': 1, 'inline-grid': 1, 'inline-table': 1, 'ruby': 1
  };
  function computedStyle(el) {
    try { return g.getComputedStyle ? g.getComputedStyle(el) : null; } catch (e) { return null; }
  }
  function pxValue(value) {
    var n = parseFloat(value);
    return isFinite(n) ? n : 0;
  }
  function elementFontInfo(el) {
    var style = computedStyle(el);
    if (!style) return null;
    var families = splitFamilies(style.fontFamily);
    if (!families.length) return null;
    var weight = 400;
    var fw = String(style.fontWeight || '');
    if (fw === 'bold' || fw === 'bolder') weight = 700;
    else if (fw === 'normal' || fw === 'lighter') weight = 400;
    else {
      var parsedWeight = parseInt(fw, 10);
      if (isFinite(parsedWeight)) weight = parsedWeight;
    }
    var fs = String(style.fontStyle || '');
    return {
      families: families,
      sizePx: pxValue(style.fontSize) || 16,
      weight: weight,
      italic: fs.indexOf('italic') >= 0 || fs.indexOf('oblique') >= 0,
      letterSpacing: pxValue(style.letterSpacing),
      wordSpacing: pxValue(style.wordSpacing)
    };
  }
  function ownText(el) {
    var out = '';
    var nodes = el && el.childNodes;
    if (!nodes) return '';
    for (var i = 0; i < nodes.length; i++) {
      var node = nodes[i];
      if (node.nodeType === 3) out += node.nodeValue || '';
      else if (node.nodeType === 8) continue;
      else return null;
    }
    return out;
  }
  function modelTextWidth(el, text) {
    var info = elementFontInfo(el);
    if (!info) return null;
    var resolved = resolveFontFamilies(info.families);
    var width = textWidthPx(text, info.sizePx, resolved.scale, info.weight, info.italic);
    if (info.letterSpacing) width += info.letterSpacing * text.length;
    if (info.wordSpacing) width += info.wordSpacing * Math.max(0, text.split(' ').length - 1);
    return width;
  }
  function adjustedBoxWidth(el, hostWidth, hostHeight, forScroll) {
    if (!el || el.nodeType !== 1) return null;
    var style = computedStyle(el);
    if (!style) return null;
    var display = String(style.display || '');
    if (!INLINE_DISPLAYS[display]) return null;
    if (forScroll && display === 'inline') return null;
    var text = ownText(el);
    if (!text || text.indexOf('\n') >= 0 || text.indexOf('\r') >= 0) return null;
    var lineHeight = pxValue(style.lineHeight);
    if (!lineHeight) lineHeight = pxValue(style.fontSize) * 1.2 || 19.2;
    if (hostHeight > lineHeight * 1.6 + 2) return null;
    var content = modelTextWidth(el, text);
    if (content == null) return null;
    var box = content + pxValue(style.paddingLeft) + pxValue(style.paddingRight) +
      pxValue(style.borderLeftWidth) + pxValue(style.borderRightWidth);
    if (!(box >= 0) || !isFinite(box)) return null;
    return box;
  }
  function makeRectLike(proto, left, top, width, height) {
    var rect = proto ? Object.create(proto) : {};
    var values = {
      x: left, y: top, width: width, height: height,
      left: left, top: top, right: left + width, bottom: top + height
    };
    for (var k in values) {
      try { Object.defineProperty(rect, k, { value: values[k], enumerable: true, configurable: true }); }
      catch (e) { try { rect[k] = values[k]; } catch (e2) {} }
    }
    try {
      Object.defineProperty(rect, 'toJSON', {
        value: function () { return { x: left, y: top, width: width, height: height, top: top, right: left + width, bottom: top + height, left: left }; },
        configurable: true
      });
    } catch (e) {}
    return rect;
  }
  function adjustRect(rect, box, style) {
    var rtl = style && String(style.direction || '').toLowerCase() === 'rtl';
    var left = rtl ? rect.right - box : rect.left;
    return makeRectLike(rect && Object.getPrototypeOf(rect), left, rect.top, box, rect.height);
  }
  function makeRectList(rects) {
    var list = [];
    for (var i = 0; i < rects.length; i++) list.push(rects[i]);
    list.item = function (index) { return this[index] || null; };
    return list;
  }
  function patchDomMetrics() {
    if (!g.document || !g.document.createElement) return;
    var probe;
    try { probe = g.document.createElement('div'); } catch (e) { return; }
    var rectOwner = protoOwner(probe, 'getBoundingClientRect');
    var rectDesc = rectOwner ? Object.getOwnPropertyDescriptor(rectOwner, 'getBoundingClientRect') : null;
    var originalGetRect = rectDesc && typeof rectDesc.value === 'function' ? rectDesc.value : null;
    var rectsOwner = protoOwner(probe, 'getClientRects');
    var rectsDesc = rectsOwner ? Object.getOwnPropertyDescriptor(rectsOwner, 'getClientRects') : null;
    var originalGetRects = rectsDesc && typeof rectsDesc.value === 'function' ? rectsDesc.value : null;
    var widthProps = ['offsetWidth', 'clientWidth', 'scrollWidth'];
    for (var i = 0; i < widthProps.length; i++) {
      (function (prop) {
        var owner = protoOwner(probe, prop);
        if (!owner) return;
        var desc = null;
        try { desc = Object.getOwnPropertyDescriptor(owner, prop); } catch (e) {}
        if (!desc || typeof desc.get !== 'function' || desc.get.__fastinkFontSpoof) return;
        var originalGetter = desc.get;
        var getter = mark(function () {
          var host = originalGetter.call(this);
          try {
            var height = 20;
            if (originalGetRect) {
              var rect = originalGetRect.call(this);
              height = rect ? rect.height : height;
            }
            var box = adjustedBoxWidth(this, host, height, prop !== 'offsetWidth');
            if (box != null) return Math.round(box);
          } catch (e) {}
          return host;
        }, prop);
        try { Object.defineProperty(getter, '__fastinkFontSpoof', { value: true }); } catch (e) {}
        try { Object.defineProperty(owner, prop, { get: getter, configurable: true, enumerable: desc.enumerable }); } catch (e) {}
      })(widthProps[i]);
    }
    if (rectOwner && originalGetRect && !originalGetRect.__fastinkFontSpoof) {
      var getRect = mark(function getBoundingClientRect() {
        var rect = originalGetRect.apply(this, arguments);
        try {
          var style = computedStyle(this);
          if (!style || !INLINE_DISPLAYS[String(style.display || '')]) return rect;
          var box = adjustedBoxWidth(this, rect.width, rect.height, false);
          if (box == null) return rect;
          return adjustRect(rect, box, style);
        } catch (e) { return rect; }
      }, 'getBoundingClientRect');
      try { Object.defineProperty(getRect, '__fastinkFontSpoof', { value: true }); } catch (e) {}
      try { Object.defineProperty(rectOwner, 'getBoundingClientRect', { value: getRect, configurable: true, writable: true }); } catch (e) {}
    }
    if (rectsOwner && originalGetRects && !originalGetRects.__fastinkFontSpoof) {
      var getRects = mark(function getClientRects() {
        var rects = originalGetRects.apply(this, arguments);
        try {
          if (!rects || rects.length !== 1) return rects;
          var style = computedStyle(this);
          if (!style || !INLINE_DISPLAYS[String(style.display || '')]) return rects;
          var rect = rects[0];
          var box = adjustedBoxWidth(this, rect.width, rect.height, false);
          if (box == null) return rects;
          return makeRectList([adjustRect(rect, box, style)]);
        } catch (e) { return rects; }
      }, 'getClientRects');
      try { Object.defineProperty(getRects, '__fastinkFontSpoof', { value: true }); } catch (e) {}
      try { Object.defineProperty(rectsOwner, 'getClientRects', { value: getRects, configurable: true, writable: true }); } catch (e) {}
    }
    if (g.Range && g.Range.prototype) {
      var rangeProto = g.Range.prototype;
      var rangeText = function (range) {
        try {
          if (range.startContainer !== range.endContainer) return null;
          var node = range.startContainer;
          if (node.nodeType === 3) {
            var text = String(node.nodeValue || '').slice(range.startOffset, range.endOffset);
            return { text: text, el: node.parentElement };
          }
          if (node.nodeType === 1) {
            return { text: String(node.textContent || ''), el: node };
          }
        } catch (e) {}
        return null;
      };
      var applyRangeBox = function (range, rect) {
        var info = rangeText(range);
        if (!info || !info.el || !info.text) return null;
        var style = computedStyle(info.el);
        if (!style || !INLINE_DISPLAYS[String(style.display || '')]) return null;
        if (info.text.indexOf('\n') >= 0 || info.text.indexOf('\r') >= 0) return null;
        var lineHeight = pxValue(style.lineHeight);
        if (!lineHeight) lineHeight = pxValue(style.fontSize) * 1.2 || 19.2;
        if (rect.height > lineHeight * 1.6 + 2) return null;
        var content = modelTextWidth(info.el, info.text);
        if (content == null) return null;
        return { box: content, style: style };
      };
      if (typeof rangeProto.getBoundingClientRect === 'function') {
        var origRangeRect = rangeProto.getBoundingClientRect;
        var rangeRectFn = mark(function getBoundingClientRect() {
          var rect = origRangeRect.apply(this, arguments);
          try {
            var applied = applyRangeBox(this, rect);
            if (!applied) return rect;
            return adjustRect(rect, applied.box, applied.style);
          } catch (e) { return rect; }
        }, 'getBoundingClientRect');
        try { Object.defineProperty(rangeRectFn, '__fastinkFontSpoof', { value: true }); } catch (e) {}
        try { Object.defineProperty(rangeProto, 'getBoundingClientRect', { value: rangeRectFn, configurable: true, writable: true }); } catch (e) {}
      }
      if (typeof rangeProto.getClientRects === 'function') {
        var origRangeRects = rangeProto.getClientRects;
        var rangeRectsFn = mark(function getClientRects() {
          var rects = origRangeRects.apply(this, arguments);
          try {
            if (!rects || rects.length !== 1) return rects;
            var rect = rects[0];
            var applied = applyRangeBox(this, rect);
            if (!applied) return rects;
            return makeRectList([adjustRect(rect, applied.box, applied.style)]);
          } catch (e) { return rects; }
        }, 'getClientRects');
        try { Object.defineProperty(rangeRectsFn, '__fastinkFontSpoof', { value: true }); } catch (e) {}
        try { Object.defineProperty(rangeProto, 'getClientRects', { value: rangeRectsFn, configurable: true, writable: true }); } catch (e) {}
      }
    }
  }
  patchDomMetrics();

  /* ---- speech voices ---- */
  if (g.speechSynthesis) {
    var voiceList = I.voices.map(function (v) {
      return { name: v.name, lang: v.lang, localService: v.localService, default: v['default'], voiceURI: v.voiceURI };
    });
    var getVoices = mark(function getVoices() { return voiceList.slice(); }, 'getVoices');
    try { Object.defineProperty(g.speechSynthesis, 'getVoices', { value: getVoices, configurable: true, writable: true }); } catch (e) {}
  }

  /* ---- chrome object ---- */
  if (!g.chrome) {
    try {
      g.chrome = {
        app: { isInstalled: false },
        runtime: {},
        loadTimes: function () { return { requestTime: Date.now() / 1000, startLoadTime: Date.now() / 1000 }; },
        csi: function () { return { startE: Date.now(), onloadT: Date.now() }; },
      };
    } catch (e) {}
  }
})();
"""


def init_script(identity):
    """Build the document-start script for one identity."""
    payload = json.dumps(identity, separators=(",", ":"))
    return INIT_SCRIPT.replace("__IDENTITY__", payload)
