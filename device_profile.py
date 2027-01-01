"""Device profile system: one coherent browser device snapshot per session.

A device profile is a single desktop machine description (OS, browser
release, full Sec-CH-UA-* client hints, platform, CPU/RAM, screen, timezone,
locale, ordered font list, GPU and noise seeds). Every field is drawn from the
distribution tables of the profile's own OS, paired with one locale profile,
modelled on BrowserForge / fpgen real-world proportions (which GPUs ship with
which OS, which resolutions actually exist). Fields never cross profiles: a
Windows user agent can never come with an Apple GPU or a Beijing timezone.

Identities for the engines are derived from a profile with
``profile_to_identity`` and never built ad hoc, so the fingerprint module and
both engines consume the same single source.

CLI::

    python3 device_profile.py --profile random
    python3 device_profile.py --profile random --seed 42 --os windows
    python3 device_profile.py --profile fixed=/path/to/profile.json
"""

import argparse
import hashlib
import json
import random
import re
import secrets
import sys

__all__ = [
    "generate_profile",
    "validate_profile",
    "validate_identity",
    "profile_to_identity",
    "load_profile",
    "load_profile_file",
    "main",
]


CHROME_VERSIONS = ((143, 12), (144, 22), (145, 34), (146, 32))
OS_WEIGHTS = (("windows", 68), ("macos", 20), ("linux", 12))
DEVICE_MEMORY = ((4, 35), (8, 65))
DO_NOT_TRACK = ((None, 88), ("1", 10), ("0", 2))

GREASE_CHARS = [" ", "(", ":", "-", ".", "/", ")", ";", "=", "?", "_"]
GREASE_VERSIONS = ["8", "99", "24"]
BRAND_PERMUTATIONS = [(0, 1, 2), (0, 2, 1), (1, 0, 2), (1, 2, 0), (2, 0, 1), (2, 1, 0)]

# WebGL surface reported by Chrome 156 on the SwiftShader (software) backend,
# measured on Linux with `chromium --headless=new --use-angle=swiftshader
# --enable-unsafe-swiftshader` (probe: rust/obscura-kernel/webgl_identity_probe.py).
# Every desktop platform ships the same ANGLE feature set, so the extension
# lists and limits do not vary per OS.
WEBGL_EXTENSIONS = [
    "ANGLE_instanced_arrays",
    "EXT_blend_minmax",
    "EXT_clip_control",
    "EXT_color_buffer_half_float",
    "EXT_depth_clamp",
    "EXT_disjoint_timer_query",
    "EXT_float_blend",
    "EXT_frag_depth",
    "EXT_polygon_offset_clamp",
    "EXT_shader_texture_lod",
    "EXT_texture_compression_bptc",
    "EXT_texture_compression_rgtc",
    "EXT_texture_filter_anisotropic",
    "EXT_texture_mirror_clamp_to_edge",
    "EXT_sRGB",
    "OES_element_index_uint",
    "OES_fbo_render_mipmap",
    "OES_standard_derivatives",
    "OES_texture_float",
    "OES_texture_float_linear",
    "OES_texture_half_float",
    "OES_texture_half_float_linear",
    "OES_vertex_array_object",
    "WEBGL_color_buffer_float",
    "WEBGL_compressed_texture_astc",
    "WEBGL_compressed_texture_etc",
    "WEBGL_compressed_texture_etc1",
    "WEBGL_compressed_texture_s3tc",
    "WEBGL_compressed_texture_s3tc_srgb",
    "WEBGL_debug_renderer_info",
    "WEBGL_debug_shaders",
    "WEBGL_depth_texture",
    "WEBGL_draw_buffers",
    "WEBGL_lose_context",
    "WEBGL_multi_draw",
    "WEBGL_polygon_mode",
]

WEBGL2_EXTENSIONS = [
    "EXT_clip_control",
    "EXT_color_buffer_float",
    "EXT_color_buffer_half_float",
    "EXT_conservative_depth",
    "EXT_depth_clamp",
    "EXT_disjoint_timer_query_webgl2",
    "EXT_float_blend",
    "EXT_polygon_offset_clamp",
    "EXT_texture_compression_bptc",
    "EXT_texture_compression_rgtc",
    "EXT_texture_filter_anisotropic",
    "EXT_texture_mirror_clamp_to_edge",
    "NV_shader_noperspective_interpolation",
    "OES_draw_buffers_indexed",
    "OES_sample_variables",
    "OES_shader_multisample_interpolation",
    "OES_texture_float_linear",
    "OVR_multiview2",
    "WEBGL_clip_cull_distance",
    "WEBGL_compressed_texture_astc",
    "WEBGL_compressed_texture_etc",
    "WEBGL_compressed_texture_etc1",
    "WEBGL_compressed_texture_s3tc",
    "WEBGL_compressed_texture_s3tc_srgb",
    "WEBGL_debug_renderer_info",
    "WEBGL_debug_shaders",
    "WEBGL_lose_context",
    "WEBGL_multi_draw",
    "WEBGL_polygon_mode",
    "WEBGL_stencil_texturing",
]

WEBGL_VERSION = "WebGL 1.0 (OpenGL ES 2.0 Chromium)"
WEBGL_VERSION2 = "WebGL 2.0 (OpenGL ES 3.0 Chromium)"
WEBGL_GLSL_VERSION = "WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)"
WEBGL_GLSL_VERSION2 = "WebGL GLSL ES 3.00 (OpenGL ES GLSL ES 3.0 Chromium)"

# getParameter() values of the SwiftShader backend (same probe, Chrome 156).
WEBGL_SOFTWARE_PARAMS = {
    "MAX_TEXTURE_SIZE": 8192,
    "MAX_CUBE_MAP_TEXTURE_SIZE": 16384,
    "MAX_RENDERBUFFER_SIZE": 8192,
    "MAX_VIEWPORT_DIMS": [8192, 8192],
    "MAX_TEXTURE_IMAGE_UNITS": 32,
    "MAX_VERTEX_TEXTURE_IMAGE_UNITS": 32,
    "MAX_COMBINED_TEXTURE_IMAGE_UNITS": 64,
    "MAX_VERTEX_ATTRIBS": 16,
    "MAX_VERTEX_UNIFORM_VECTORS": 4096,
    "MAX_FRAGMENT_UNIFORM_VECTORS": 4096,
    "MAX_VARYING_VECTORS": 31,
    "ALIASED_LINE_WIDTH_RANGE": [1, 1],
    "ALIASED_POINT_SIZE_RANGE": [1, 1023],
    "MAX_SAMPLES": 4,
    "MAX_COLOR_ATTACHMENTS": 8,
    "MAX_DRAW_BUFFERS": 8,
    "MAX_3D_TEXTURE_SIZE": 2048,
    "MAX_ARRAY_TEXTURE_LAYERS": 2048,
    "MAX_ELEMENT_INDEX": 1073741823,
    "MAX_FRAGMENT_UNIFORM_COMPONENTS": 16384,
    "MAX_VERTEX_UNIFORM_COMPONENTS": 16384,
    "MAX_VARYING_COMPONENTS": 124,
    "MAX_VERTEX_UNIFORM_BLOCKS": 14,
    "MAX_FRAGMENT_UNIFORM_BLOCKS": 14,
    "MAX_COMBINED_UNIFORM_BLOCKS": 60,
    "MAX_UNIFORM_BUFFER_BINDINGS": 72,
    "MAX_UNIFORM_BLOCK_SIZE": 65536,
    "UNIFORM_BUFFER_OFFSET_ALIGNMENT": 256,
}

# Two WebGL identity modes. `software` is the default: the page gets a real
# WebGL context backed by the engine's software renderer and reports the
# SwiftShader identity a server or VM without a dedicated GPU really reports.
# `swiftshader` is the opt-in build feature (`--features webgl-swiftshader`):
# the engine runs the SwiftShader helper and masks it as the profile's
# low-power integrated GPU, never as a high-end discrete card.
WEBGL_MODES = ("software", "swiftshader")
SOFTWARE_WEBGL_VENDOR = "Google Inc. (Google)"
SOFTWARE_WEBGL_RENDERER = (
    "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), "
    "SwiftShader driver)"
)

# Locale -> (weight, timezones, languages). Timezone must be one of the
# locale's real zones; languages follow Accept-Language order for that locale.
LOCALES = {
    "en-US": (34, ["America/New_York", "America/Chicago", "America/Denver", "America/Los_Angeles"], ["en-US", "en"]),
    "en-GB": (8, ["Europe/London"], ["en-GB", "en"]),
    "en-CA": (3, ["America/Toronto", "America/Vancouver"], ["en-CA", "en"]),
    "en-AU": (3, ["Australia/Sydney"], ["en-AU", "en"]),
    "en-IN": (4, ["Asia/Kolkata"], ["en-IN", "en"]),
    "de-DE": (8, ["Europe/Berlin"], ["de-DE", "de", "en"]),
    "fr-FR": (5, ["Europe/Paris"], ["fr-FR", "fr", "en"]),
    "es-ES": (4, ["Europe/Madrid"], ["es-ES", "es"]),
    "it-IT": (3, ["Europe/Rome"], ["it-IT", "it"]),
    "nl-NL": (2, ["Europe/Amsterdam"], ["nl-NL", "nl"]),
    "pl-PL": (2, ["Europe/Warsaw"], ["pl-PL", "pl"]),
    "pt-BR": (4, ["America/Sao_Paulo"], ["pt-BR", "pt"]),
    "ru-RU": (4, ["Europe/Moscow"], ["ru-RU", "ru"]),
    "tr-TR": (2, ["Europe/Istanbul"], ["tr-TR", "tr"]),
    "ja-JP": (5, ["Asia/Tokyo"], ["ja-JP", "ja"]),
    "ko-KR": (2, ["Asia/Seoul"], ["ko-KR", "ko"]),
    "zh-CN": (8, ["Asia/Shanghai"], ["zh-CN", "zh"]),
    "zh-TW": (1, ["Asia/Taipei"], ["zh-TW", "zh"]),
}

# Font packs installed per OS, in the order the OS exposes them. Locale packs
# are appended for locales whose script needs extra CJK fonts.
OS_FONTS = {
    "windows": [
        "Arial", "Arial Black", "Bahnschrift", "Calibri", "Cambria", "Cambria Math",
        "Candara", "Comic Sans MS", "Consolas", "Constantia", "Corbel", "Courier New",
        "Ebrima", "Franklin Gothic Medium", "Gabriola", "Gadugi", "Georgia",
        "Impact", "Ink Free", "Javanese Text", "Leelawadee UI", "Lucida Console",
        "Lucida Sans Unicode", "Microsoft Himalaya", "Microsoft Yi Baiti",
        "Mongolian Baiti", "MV Boli", "Myanmar Text", "Nirmala UI", "Palatino Linotype",
        "Segoe Print", "Segoe Script", "Segoe UI", "Sitka", "Sylfaen", "Symbol",
        "Tahoma", "Times New Roman", "Trebuchet MS", "Verdana", "Webdings", "Wingdings",
    ],
    "macos": [
        "American Typewriter", "Andale Mono", "Apple Braille", "Apple Color Emoji",
        "Arial", "Arial Black", "Arial Hebrew", "Arial Unicode MS", "Avenir",
        "Avenir Next", "Baskerville", "Chalkboard", "Cochin", "Comic Sans MS",
        "Copperplate", "Courier", "Courier New", "Didot", "Futura", "Geneva",
        "Georgia", "Helvetica", "Helvetica Neue", "Herculanum", "Hiragino Sans",
        "Impact", "Lucida Grande", "Menlo", "Monaco", "Optima", "Palatino", "Papyrus",
        "SF Pro Text", "Skia", "Snell Roundhand", "Tahoma", "Times", "Times New Roman",
        "Trebuchet MS", "Verdana", "Zapfino",
    ],
    "linux": [
        "Arial", "Cantarell", "DejaVu Sans", "DejaVu Sans Mono", "DejaVu Serif",
        "FreeMono", "FreeSans", "FreeSerif", "Liberation Mono", "Liberation Sans",
        "Liberation Serif", "Noto Color Emoji", "Noto Mono", "Noto Sans", "Noto Serif",
        "Open Sans", "Roboto", "Ubuntu", "Ubuntu Condensed", "Ubuntu Mono",
        "Times New Roman", "Courier New", "Verdana", "Georgia",
    ],
}

LOCALE_FONTS = {
    "windows": {
        "zh-CN": ["Microsoft YaHei", "Microsoft YaHei UI", "SimSun", "NSimSun", "SimHei", "KaiTi", "FangSong", "DengXian"],
        "zh-TW": ["Microsoft JhengHei", "Microsoft JhengHei UI", "MingLiU", "PMingLiU", "DFKai-SB"],
        "ja-JP": ["Yu Gothic", "Yu Gothic UI", "MS Gothic", "MS PGothic", "Meiryo", "MS Mincho"],
        "ko-KR": ["Malgun Gothic", "Gulim", "Batang", "Dotum"],
    },
    "macos": {
        "zh-CN": ["PingFang SC", "Hiragino Sans GB", "STHeiti", "Songti SC"],
        "zh-TW": ["PingFang TC", "Songti TC", "Heiti TC"],
        "ja-JP": ["Hiragino Kaku Gothic ProN", "Hiragino Mincho ProN", "Yu Gothic"],
        "ko-KR": ["Apple SD Gothic Neo", "Nanum Gothic"],
    },
    "linux": {
        "zh-CN": ["Noto Sans CJK SC", "Noto Serif CJK SC", "WenQuanYi Micro Hei", "WenQuanYi Zen Hei"],
        "zh-TW": ["Noto Sans CJK TC", "Noto Serif CJK TC", "WenQuanYi Zen Hei"],
        "ja-JP": ["Noto Sans CJK JP", "Noto Serif CJK JP", "TakaoGothic"],
        "ko-KR": ["Noto Sans CJK KR", "UnDotum"],
    },
}

OS_SPECS = {
    "windows": {
        "ua": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{version}.0.0.0 Safari/537.36",
        "platform": "Win32",
        "ua_platform": "Windows",
        "platform_versions": (("15.0.0", 55), ("10.0.0", 45)),
        "screens": (
            # width, height, availHeight, dpr, weight
            (1920, 1080, 1040, 1.0, 36),
            (1366, 768, 728, 1.0, 18),
            (1536, 864, 824, 1.25, 10),
            (1440, 900, 860, 1.0, 5),
            (1600, 900, 860, 1.0, 4),
            (1680, 1050, 1010, 1.0, 4),
            (2560, 1440, 1400, 1.0, 6),
            (1920, 1080, 1040, 1.25, 5),
            (1280, 720, 680, 1.0, 3),
            (3840, 2160, 2120, 1.5, 3),
            (2560, 1080, 1040, 1.0, 2),
            (1920, 1200, 1160, 1.0, 2),
        ),
        "gpus": (
            # vendor, renderer, arch, bitness, cores, weight
            ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 Direct3D11 vs_5_0 ps_5_0, D3D11)", "x86", "64", None, 7),
            ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 SUPER Direct3D11 vs_5_0 ps_5_0, D3D11)", "x86", "64", None, 5),
            ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 3070 Direct3D11 vs_5_0 ps_5_0, D3D11)", "x86", "64", None, 4),
            ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce GTX 1080 Ti Direct3D11 vs_5_0 ps_5_0, D3D11)", "x86", "64", None, 2),
            ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) UHD Graphics 630 Direct3D11 vs_5_0 ps_5_0, D3D11)", "x86", "64", None, 13),
            ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) Iris(R) Xe Graphics Direct3D11 vs_5_0 ps_5_0, D3D11)", "x86", "64", None, 11),
            ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) UHD Graphics 770 Direct3D11 vs_5_0 ps_5_0, D3D11)", "x86", "64", None, 6),
            ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 580 Direct3D11 vs_5_0 ps_5_0, D3D11)", "x86", "64", None, 4),
            ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 6700 XT Direct3D11 vs_5_0 ps_5_0, D3D11)", "x86", "64", None, 3),
            ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 5700 XT Direct3D11 vs_5_0 ps_5_0, D3D11)", "x86", "64", None, 2),
        ),
        "cores": ((4, 12), (6, 8), (8, 30), (12, 20), (16, 18), (20, 7), (24, 5)),
    },
    "macos": {
        "ua": "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{version}.0.0.0 Safari/537.36",
        "platform": "MacIntel",
        "ua_platform": "macOS",
        "platform_versions": (("15.2.0", 35), ("14.5.0", 35), ("13.6.0", 20), ("15.0.0", 10)),
        "screens": (
            (1440, 900, 875, 2.0, 20),
            (1512, 982, 957, 2.0, 25),
            (1728, 1117, 1092, 2.0, 18),
            (2560, 1440, 1415, 2.0, 10),
            (2880, 1800, 1775, 2.0, 8),
            (1920, 1080, 1055, 1.0, 12),
            (1680, 1050, 1025, 1.0, 7),
        ),
        "gpus": (
            ("Google Inc. (Apple)", "ANGLE (Apple, ANGLE Metal Renderer: Apple M1, Unspecified Version)", "arm", "64", 8, 20),
            ("Google Inc. (Apple)", "ANGLE (Apple, ANGLE Metal Renderer: Apple M1 Pro, Unspecified Version)", "arm", "64", 10, 10),
            ("Google Inc. (Apple)", "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)", "arm", "64", 8, 15),
            ("Google Inc. (Apple)", "ANGLE (Apple, ANGLE Metal Renderer: Apple M3, Unspecified Version)", "arm", "64", 8, 8),
            ("Google Inc. (Intel Inc.)", "ANGLE (Intel Inc., ANGLE Metal Renderer: Intel(R) Iris(TM) Plus Graphics, Unspecified Version)", "x86", "64", 4, 5),
        ),
    },
    "linux": {
        "ua": "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{version}.0.0.0 Safari/537.36",
        "platform": "Linux x86_64",
        "ua_platform": "Linux",
        "platform_versions": (("6.6.0", 50), ("5.15.0", 30), ("6.8.0", 20)),
        "screens": (
            (1920, 1080, 1050, 1.0, 42),
            (1366, 768, 738, 1.0, 16),
            (2560, 1440, 1410, 1.0, 14),
            (1920, 1200, 1170, 1.0, 10),
            (1920, 1080, 1050, 1.25, 6),
            (3840, 2160, 2130, 1.5, 4),
        ),
        "gpus": (
            ("Google Inc. (Intel)", "ANGLE (Intel, Mesa Intel(R) UHD Graphics 630 (CFL GT2), OpenGL 4.6)", "x86", "64", None, 8),
            ("Google Inc. (Intel)", "ANGLE (Intel, Mesa Intel(R) Iris(R) Xe Graphics (TGL GT2), OpenGL 4.6)", "x86", "64", None, 7),
            ("Google Inc. (Intel)", "ANGLE (Intel, Mesa Intel(R) UHD Graphics 770 (RPL-S), OpenGL 4.6)", "x86", "64", None, 5),
            ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 6700 XT (navi22, LLVM 16.0.6, DRM 3.54, LLVM 16.0.6), OpenGL 4.6)", "x86", "64", None, 4),
            ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 OpenGL 4.6)", "x86", "64", None, 4),
            ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 4070 OpenGL 4.6)", "x86", "64", None, 3),
        ),
        "cores": ((4, 18), (6, 12), (8, 30), (12, 18), (16, 15), (20, 4), (32, 3)),
    },
}

GPU_FAMILY = {
    "Google Inc. (Apple)": "Apple",
    "Google Inc. (Intel Inc.)": "Intel Inc.",
    "Google Inc. (Intel)": "Intel",
    "Google Inc. (NVIDIA)": "NVIDIA",
    "Google Inc. (AMD)": "AMD",
}

LOW_POWER_GPU_KEYS = {
    "windows": (
        "Intel(R) UHD Graphics 630",
        "Intel(R) Iris(R) Xe Graphics",
        "Intel(R) UHD Graphics 770",
    ),
    "macos": ("Intel(R) Iris(TM) Plus Graphics",),
    "linux": (
        "Mesa Intel(R) UHD Graphics 630",
        "Mesa Intel(R) Iris(R) Xe Graphics",
        "Mesa Intel(R) UHD Graphics 770",
    ),
}
SWIFTSHADER_GPUS = {
    os_name: tuple(
        gpu for gpu in OS_SPECS[os_name]["gpus"]
        if any(key in gpu[1] for key in keys)
    )
    for os_name, keys in LOW_POWER_GPU_KEYS.items()
}

REQUIRED_KEYS = {
    "os", "ua", "ua_client_hints", "platform", "hardware_concurrency", "device_memory",
    "screen", "timezone", "locale", "languages", "fonts", "webgl", "webgl_vendor",
    "webgl_renderer", "webgl_extensions", "canvas_noise_seed", "audio_noise_seed",
    "do_not_track",
}
SCREEN_KEYS = {"width", "height", "availWidth", "availHeight", "colorDepth", "pixelDepth", "dpr"}
HINT_KEYS_BASE = {
    "Sec-CH-UA", "Sec-CH-UA-Mobile", "Sec-CH-UA-Platform", "Sec-CH-UA-Platform-Version",
    "Sec-CH-UA-Arch", "Sec-CH-UA-Bitness", "Sec-CH-UA-Model", "Sec-CH-UA-Full-Version",
    "Sec-CH-UA-Full-Version-List", "Sec-CH-UA-Form-Factors",
}
HINT_KEYS_WINDOWS = HINT_KEYS_BASE | {"Sec-CH-UA-WoW64"}


def _pick_row(rng, rows):
    total = sum(row[-1] for row in rows)
    roll = rng.random() * total
    for row in rows:
        roll -= row[-1]
        if roll <= 0:
            return row
    return rows[-1]


def _pick(rng, pairs):
    return _pick_row(rng, pairs)[0]


def _brand_entries(major):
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


def _brand_list(entries, versions):
    return ", ".join('"%s";v="%s"' % (entry["brand"], version) for entry, version in zip(entries, versions))


def _ua_major(ua):
    match = re.search(r"Chrome/(\d+)\.0\.0\.0 Safari/537\.36$", ua or "")
    return int(match.group(1)) if match else None


def _strip_quotes(value):
    if isinstance(value, str) and len(value) >= 2 and value[0] == '"' and value[-1] == '"':
        return value[1:-1]
    return value


def _fonts_for(os_name, locale):
    return list(OS_FONTS[os_name]) + list(LOCALE_FONTS.get(os_name, {}).get(locale, []))


def webgl_identity(mode, vendor, renderer):
    """The WebGL surface a profile exposes for one mode.

    ``software`` reports the real SwiftShader identity of a machine without a
    dedicated GPU; ``swiftshader`` masks the SwiftShader helper as the
    profile's low-power integrated GPU (``vendor`` / ``renderer``).
    """
    if mode not in WEBGL_MODES:
        raise ValueError(f"Unknown WebGL mode {mode!r}; expected one of {list(WEBGL_MODES)}")
    if mode == "software":
        vendor, renderer = SOFTWARE_WEBGL_VENDOR, SOFTWARE_WEBGL_RENDERER
    return {
        "mode": mode,
        "vendor": vendor,
        "renderer": renderer,
        "version": WEBGL_VERSION,
        "version2": WEBGL_VERSION2,
        "shading_language_version": WEBGL_GLSL_VERSION,
        "shading_language_version2": WEBGL_GLSL_VERSION2,
        "extensions": list(WEBGL_EXTENSIONS),
        "extensions2": list(WEBGL2_EXTENSIONS),
        "params": {key: list(value) if isinstance(value, list) else value
                   for key, value in WEBGL_SOFTWARE_PARAMS.items()},
    }


def generate_profile(seed=None, os_name=None, webgl=None):
    """Draw one complete, self-consistent device profile."""
    if webgl is None:
        webgl = "software"
    if webgl not in WEBGL_MODES:
        raise ValueError(f"Unknown WebGL mode {webgl!r}; expected one of {list(WEBGL_MODES)}")
    rng = random.Random(seed if seed is not None else secrets.randbits(64))
    if os_name is None:
        os_name = _pick(rng, OS_WEIGHTS)
    spec = OS_SPECS.get(os_name)
    if spec is None:
        raise ValueError(f"Unknown OS profile {os_name!r}; expected one of {sorted(OS_SPECS)}")
    major = _pick(rng, CHROME_VERSIONS)
    ua = spec["ua"].format(version=major)
    platform_version = _pick(rng, spec["platform_versions"])

    width, height, avail_height, dpr, _ = _pick_row(rng, spec["screens"])
    locale = _pick(rng, tuple((name, data[0]) for name, data in LOCALES.items()))
    locale_timezones = LOCALES[locale][1]
    timezone_id = rng.choice(locale_timezones)
    languages = list(LOCALES[locale][2])

    gpu_pool = SWIFTSHADER_GPUS[os_name] if webgl == "swiftshader" else spec["gpus"]
    gpu = _pick_row(rng, gpu_pool)
    webgl_vendor, webgl_renderer, arch, bitness, gpu_cores = gpu[:5]
    if gpu_cores is not None:
        hardware_concurrency = gpu_cores
    else:
        hardware_concurrency = _pick(rng, spec["cores"])
    device_memory = _pick(rng, DEVICE_MEMORY)

    brands = _brand_entries(major)
    build = rng.randint(7000, 7800)
    patch = rng.randint(10, 220)
    full_version = f"{major}.0.{build}.{patch}"
    full_versions = []
    for entry in brands:
        if entry["brand"] in ("Chromium", "Google Chrome"):
            full_versions.append(full_version)
        else:
            full_versions.append(f"{entry['version']}.0.0.0")

    hints = {
        "Sec-CH-UA": _brand_list(brands, [entry["version"] for entry in brands]),
        "Sec-CH-UA-Mobile": "?0",
        "Sec-CH-UA-Platform": f'"{spec["ua_platform"]}"',
        "Sec-CH-UA-Platform-Version": f'"{platform_version}"',
        "Sec-CH-UA-Arch": f'"{arch}"',
        "Sec-CH-UA-Bitness": f'"{bitness}"',
        "Sec-CH-UA-Model": '""',
        "Sec-CH-UA-Full-Version": f'"{full_version}"',
        "Sec-CH-UA-Full-Version-List": _brand_list(brands, full_versions),
        "Sec-CH-UA-Form-Factors": '"Desktop"',
    }
    if os_name == "windows":
        hints["Sec-CH-UA-WoW64"] = "?0"

    return {
        "os": os_name,
        "ua": ua,
        "ua_client_hints": hints,
        "platform": spec["platform"],
        "hardware_concurrency": hardware_concurrency,
        "device_memory": device_memory,
        "screen": {
            "width": width,
            "height": height,
            "availWidth": width,
            "availHeight": avail_height,
            "colorDepth": 24,
            "pixelDepth": 24,
            "dpr": dpr,
        },
        "timezone": timezone_id,
        "locale": locale,
        "languages": languages,
        "fonts": _fonts_for(os_name, locale),
        "webgl": webgl_identity(webgl, webgl_vendor, webgl_renderer),
        "webgl_vendor": webgl_vendor,
        "webgl_renderer": webgl_renderer,
        "webgl_extensions": list(WEBGL_EXTENSIONS),
        "canvas_noise_seed": rng.randint(1, 2**31 - 1),
        "audio_noise_seed": rng.randint(1, 2**31 - 1),
        "do_not_track": _pick(rng, DO_NOT_TRACK),
    }


def validate_profile(profile):
    """Raise ValueError listing every field that crosses its OS/locale tables."""
    if not isinstance(profile, dict):
        raise ValueError("device profile must be a JSON object")
    problems = []
    missing = REQUIRED_KEYS - set(profile)
    if missing:
        raise ValueError("device profile missing keys: " + ", ".join(sorted(missing)))
    extra = set(profile) - REQUIRED_KEYS
    if extra:
        problems.append("unknown keys: " + ", ".join(sorted(extra)))

    os_name = profile.get("os")
    spec = OS_SPECS.get(os_name)
    if spec is None:
        raise ValueError(f"unknown OS profile {os_name!r}; expected one of {sorted(OS_SPECS)}")

    ua = profile.get("ua")
    major = _ua_major(ua)
    valid_majors = [version for version, _ in CHROME_VERSIONS]
    if major not in valid_majors:
        problems.append(f"ua chrome major {major!r} outside {valid_majors}")
    if major is not None and ua != spec["ua"].format(version=major):
        problems.append("ua does not belong to the OS profile")
    if profile.get("platform") != spec["platform"]:
        problems.append("platform does not belong to the OS profile")

    locale = profile.get("locale")
    locale_info = LOCALES.get(locale)
    if locale_info is None:
        problems.append(f"unknown locale {locale!r}")
    else:
        if profile.get("timezone") not in locale_info[1]:
            problems.append("timezone does not belong to the locale")
        if profile.get("languages") != locale_info[2]:
            problems.append("languages do not belong to the locale")

    fonts = profile.get("fonts")
    if locale_info is not None and fonts != _fonts_for(os_name, locale):
        problems.append("font list does not belong to the OS and locale")

    screen = profile.get("screen")
    if not isinstance(screen, dict):
        problems.append("screen must be an object")
    else:
        if set(screen) != SCREEN_KEYS:
            problems.append("screen keys must be " + ", ".join(sorted(SCREEN_KEYS)))
        else:
            allowed = [entry[:4] for entry in spec["screens"]]
            chosen = (screen["width"], screen["height"], screen["availHeight"], screen["dpr"])
            if chosen not in allowed:
                problems.append("screen resolution does not belong to the OS profile")
            if screen["availWidth"] != screen["width"]:
                problems.append("availWidth must equal width")
            if not 0 < screen["availHeight"] <= screen["height"]:
                problems.append("availHeight must fit the screen")
            if screen["colorDepth"] != 24 or screen["pixelDepth"] != 24:
                problems.append("colorDepth and pixelDepth must be 24")

    gpu = None
    for entry in spec["gpus"]:
        if entry[0] == profile.get("webgl_vendor") and entry[1] == profile.get("webgl_renderer"):
            gpu = entry
            break
    if gpu is None:
        problems.append("WebGL vendor/renderer does not belong to the OS profile")
    else:
        family = GPU_FAMILY.get(gpu[0])
        if not profile.get("webgl_renderer", "").startswith(f"ANGLE ({family},"):
            problems.append("WebGL vendor and renderer disagree")
        if gpu[4] is not None and profile.get("hardware_concurrency") != gpu[4]:
            problems.append("hardware_concurrency does not match the GPU profile")
    if profile.get("hardware_concurrency") not in [cores for cores, _ in spec.get("cores", ())] and not (
        gpu is not None and gpu[4] is not None and profile.get("hardware_concurrency") == gpu[4]
    ):
        problems.append("hardware_concurrency outside the OS pool")
    if profile.get("device_memory") not in [memory for memory, _ in DEVICE_MEMORY]:
        problems.append("device_memory outside the pool")

    if profile.get("webgl_extensions") != WEBGL_EXTENSIONS:
        problems.append("webgl_extensions do not match the engine extension set")

    webgl = profile.get("webgl")
    if not isinstance(webgl, dict):
        problems.append("webgl must be an object")
    else:
        mode = webgl.get("mode")
        expected_webgl = webgl_identity(
            mode, profile.get("webgl_vendor"), profile.get("webgl_renderer"),
        ) if mode in WEBGL_MODES else None
        if expected_webgl is None:
            problems.append(f"webgl.mode must be one of {list(WEBGL_MODES)}")
        else:
            for key in expected_webgl:
                if webgl.get(key) != expected_webgl[key]:
                    problems.append(f"webgl.{key} does not match the profile WebGL identity")
            if mode == "swiftshader" and gpu is not None and gpu not in SWIFTSHADER_GPUS[os_name]:
                problems.append("swiftshader WebGL identity requires a low-power integrated GPU")

    hints = profile.get("ua_client_hints")
    expected_hint_keys = HINT_KEYS_WINDOWS if os_name == "windows" else HINT_KEYS_BASE
    if not isinstance(hints, dict):
        problems.append("ua_client_hints must be an object")
    else:
        if set(hints) != expected_hint_keys:
            problems.append("ua_client_hints keys must be " + ", ".join(sorted(expected_hint_keys)))
        if major is not None:
            brands = _brand_entries(major)
            if hints.get("Sec-CH-UA") != _brand_list(brands, [entry["version"] for entry in brands]):
                problems.append("Sec-CH-UA brands do not match the UA chrome major")
            full_version = _strip_quotes(hints.get("Sec-CH-UA-Full-Version"))
            if not re.fullmatch(rf"{major}\.0\.\d+\.\d+", str(full_version)):
                problems.append("Sec-CH-UA-Full-Version does not match the UA chrome major")
            else:
                full_versions = [
                    full_version if entry["brand"] in ("Chromium", "Google Chrome") else f"{entry['version']}.0.0.0"
                    for entry in brands
                ]
                if hints.get("Sec-CH-UA-Full-Version-List") != _brand_list(brands, full_versions):
                    problems.append("Sec-CH-UA-Full-Version-List does not match the brands and full version")
        if hints.get("Sec-CH-UA-Mobile") != "?0":
            problems.append("Sec-CH-UA-Mobile must be ?0 for desktop profiles")
        if hints.get("Sec-CH-UA-Platform") != f'"{spec["ua_platform"]}"':
            problems.append("Sec-CH-UA-Platform does not belong to the OS profile")
        platform_version = _strip_quotes(hints.get("Sec-CH-UA-Platform-Version"))
        if platform_version not in [version for version, _ in spec["platform_versions"]]:
            problems.append("Sec-CH-UA-Platform-Version does not belong to the OS profile")
        if gpu is not None:
            if hints.get("Sec-CH-UA-Arch") != f'"{gpu[2]}"':
                problems.append("Sec-CH-UA-Arch does not match the GPU architecture")
            if hints.get("Sec-CH-UA-Bitness") != f'"{gpu[3]}"':
                problems.append("Sec-CH-UA-Bitness does not match the GPU bitness")
        if hints.get("Sec-CH-UA-Model") != '""':
            problems.append("Sec-CH-UA-Model must be empty for desktop profiles")
        if hints.get("Sec-CH-UA-Form-Factors") != '"Desktop"':
            problems.append("Sec-CH-UA-Form-Factors must be Desktop")

    for seed_field in ("canvas_noise_seed", "audio_noise_seed"):
        value = profile.get(seed_field)
        if not isinstance(value, int) or isinstance(value, bool) or not 1 <= value <= 2**31 - 1:
            problems.append(f"{seed_field} must be a positive 31-bit integer")
    if profile.get("do_not_track") not in (None, "1", "0"):
        problems.append("do_not_track must be null, \"1\" or \"0\"")

    if problems:
        raise ValueError("incoherent device profile: " + "; ".join(problems))
    return profile


def _window_for_profile(profile):
    screen = profile["screen"]
    digest = hashlib.sha256(_canonical(profile).encode()).digest()
    rng = random.Random(int.from_bytes(digest[:8], "big"))
    width, height, avail_height = screen["width"], screen["height"], screen["availHeight"]
    taskbar_room = max(360, min(avail_height - 60, 1080))
    inner_width = max(800, min(width - rng.choice([0, 100, 180, 240]), 1920))
    inner_height = max(520, min(taskbar_room - 85, 1000))
    return {
        "inner_width": inner_width,
        "inner_height": inner_height,
        "outer_width": inner_width + rng.choice([0, 0, 16]),
        "outer_height": inner_height + 85,
        "screen_x": rng.choice([0, 0, 0, 40, 80]),
        "screen_y": rng.choice([0, 0, 0, 20, 40]),
    }


def _canonical(profile):
    return json.dumps(profile, sort_keys=True, separators=(",", ":"))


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


def profile_to_identity(profile):
    """Derive the engine identity dict from one validated device profile."""
    validate_profile(profile)
    os_name = profile["os"]
    spec = OS_SPECS[os_name]
    ua = profile["ua"]
    major = _ua_major(ua)
    hints = profile["ua_client_hints"]
    brands = _brand_entries(major)
    full_version = _strip_quotes(hints["Sec-CH-UA-Full-Version"])
    screen = profile["screen"]
    return {
        "os": os_name,
        "chrome_major": major,
        "user_agent": ua,
        "app_version": ua[len("Mozilla/"):],
        "platform": profile["platform"],
        "ua_platform": spec["ua_platform"],
        "ua_platform_version": _strip_quotes(hints["Sec-CH-UA-Platform-Version"]),
        "brands": brands,
        "full_version_list": [
            {"brand": entry["brand"], "version": full_version if entry["brand"] in ("Chromium", "Google Chrome") else f"{entry['version']}.0.0.0"}
            for entry in brands
        ],
        "hardware_concurrency": profile["hardware_concurrency"],
        "device_memory": profile["device_memory"],
        "max_touch_points": 0,
        "locale": profile["locale"],
        "timezone": profile["timezone"],
        "languages": list(profile["languages"]),
        "screen": {
            "width": screen["width"],
            "height": screen["height"],
            "avail_width": screen["availWidth"],
            "avail_height": screen["availHeight"],
            "avail_left": 0,
            "avail_top": 0,
            "color_depth": screen["colorDepth"],
            "pixel_depth": screen["pixelDepth"],
            "dpr": screen["dpr"],
        },
        "window": _window_for_profile(profile),
        "webgl": json.loads(json.dumps(profile["webgl"])),
        "fonts": list(profile["fonts"]),
        "voices": VOICES[os_name],
        "media_devices": MEDIA_DEVICES[os_name],
        "canvas_noise_seed": profile["canvas_noise_seed"],
        "audio_noise_seed": profile["audio_noise_seed"],
        "do_not_track": profile["do_not_track"],
        "device_profile": profile,
    }


def validate_identity(identity, profile=None):
    """Raise ValueError when the identity contradicts its device profile.

    ``profile`` pins the identity to one specific profile: passing a profile
    the identity was not generated from is rejected as cross-profile mixing.
    """
    if not isinstance(identity, dict):
        raise ValueError("identity must be a dict")
    embedded = identity.get("device_profile")
    if embedded is None:
        raise ValueError("identity carries no device_profile")
    validate_profile(embedded)
    if profile is not None and embedded != profile:
        raise ValueError("identity belongs to a different device profile")
    expected = profile_to_identity(embedded)
    problems = []
    for key in (
        "os", "chrome_major", "user_agent", "app_version", "platform", "ua_platform",
        "ua_platform_version", "brands", "full_version_list", "hardware_concurrency",
        "device_memory", "max_touch_points", "locale", "timezone", "languages",
        "webgl", "fonts", "voices", "media_devices", "canvas_noise_seed", "audio_noise_seed",
        "do_not_track",
    ):
        if identity.get(key) != expected[key]:
            problems.append(f"{key} does not come from the device profile")
    screen = identity.get("screen", {})
    for profile_key, identity_key in (
        ("width", "width"), ("height", "height"), ("availWidth", "avail_width"),
        ("availHeight", "avail_height"), ("colorDepth", "color_depth"),
        ("pixelDepth", "pixel_depth"), ("dpr", "dpr"),
    ):
        if screen.get(identity_key) != embedded["screen"][profile_key]:
            problems.append(f"screen.{identity_key} does not come from the device profile")
    window = identity.get("window", {})
    if not (0 < window.get("inner_width", 0) <= screen.get("width", 0)
            and 0 < window.get("inner_height", 0) <= screen.get("height", 0)):
        problems.append("window does not fit the screen")
    if window.get("outer_width", 0) < window.get("inner_width", 0):
        problems.append("outer_width is narrower than inner_width")
    if window.get("outer_height", 0) <= window.get("inner_height", 0):
        problems.append("outer_height does not exceed inner_height")
    if problems:
        raise ValueError("incoherent identity: " + "; ".join(problems))
    return identity


def load_profile(spec, seed=None, os_name=None, webgl=None):
    """Resolve ``random`` or ``fixed=/path/to/profile.json`` into a profile."""
    if spec is None or spec == "random":
        return generate_profile(seed=seed, os_name=os_name, webgl=webgl)
    if spec.startswith("fixed="):
        profile = load_profile_file(spec[len("fixed="):])
        if webgl is not None and profile["webgl"]["mode"] != webgl:
            raise ValueError(
                f"fixed profile has webgl.mode={profile['webgl']['mode']!r}, requested {webgl!r}"
            )
        return profile
    raise ValueError("--profile must be 'random' or 'fixed=<path to profile.json>'")


def load_profile_file(path):
    with open(path, "r", encoding="utf-8") as handle:
        data = json.load(handle)
    return validate_profile(data)


def main(argv=None):
    parser = argparse.ArgumentParser(description="Generate or validate one FastInk device profile.")
    parser.add_argument("--profile", default="random", help="random or fixed=/path/to/profile.json")
    parser.add_argument("--seed", type=int, default=None, help="seed for random profile generation")
    parser.add_argument("--os", dest="os_name", default=None, choices=sorted(OS_SPECS), help="pin the OS")
    parser.add_argument("--webgl", default=None, choices=WEBGL_MODES, help="WebGL identity mode (default software)")
    parser.add_argument("--out", default=None, help="write the profile JSON to this path instead of stdout")
    args = parser.parse_args(argv)
    profile = load_profile(args.profile, seed=args.seed, os_name=args.os_name, webgl=args.webgl)
    payload = json.dumps(profile, indent=2, ensure_ascii=False) + "\n"
    if args.out:
        with open(args.out, "w", encoding="utf-8") as handle:
            handle.write(payload)
    else:
        sys.stdout.write(payload)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
