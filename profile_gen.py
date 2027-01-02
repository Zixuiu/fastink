"""Profile generator: one coherent browser device snapshot per session.

Two policy tiers share every distribution table; the policy only changes the
device class. ``economy`` draws a mainstream consumer desktop (GPU present),
``stealth`` draws an enterprise machine with no GPU and a software renderer
(SwiftShader / llvmpipe) plus a stronger proxy tier.

A device profile is a single desktop machine description (OS, browser
release, full Sec-CH-UA-* client hints, platform, CPU/RAM, screen, timezone,
locale, ordered font list, GPU and noise seeds, device tier, plugins and MIME
types, battery and media devices). Every field is drawn from the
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
    "select_proxy",
    "main",
]


CHROME_VERSIONS = ((143, 10), (144, 18), (145, 28), (146, 26), (147, 18), (148, 12))
OS_WEIGHTS = (("windows", 68), ("macos", 20), ("linux", 12))
DEVICE_MEMORY = ((4, 35), (8, 65))
DO_NOT_TRACK = ((None, 88), ("1", 10), ("0", 2))

# Device tier per OS: which physical machine the profile describes. Drives the
# battery shape (laptops run on a battery, desktops and servers report mains
# power) and the camera label of the media device table.
DEVICE_TIERS = {
    "windows": (("laptop", 62), ("desktop", 38)),
    "macos": (("laptop", 72), ("desktop", 28)),
    "linux": (("desktop", 48), ("laptop", 32), ("server", 20)),
}

# Real Chrome plugin entries exposed through navigator.plugins. Chrome ships
# the PDF viewers with every desktop build; Native Client is the Windows and
# macOS legacy entry, and the platform-specific PDF viewer name is kept apart
# per OS so the list is never identical across platforms.
CHROME_PLUGINS = {
    "windows": (
        ("PDF Viewer", "internal-pdf-viewer", "Portable Document Format"),
        ("Chrome PDF Viewer", "internal-pdf-viewer", "Portable Document Format"),
        ("Chromium PDF Viewer", "internal-pdf-viewer", "Portable Document Format"),
        ("Microsoft Edge PDF Viewer", "internal-pdf-viewer", "Portable Document Format"),
        ("Native Client", "internal-nacl-plugin", "Native Client"),
    ),
    "macos": (
        ("PDF Viewer", "internal-pdf-viewer", "Portable Document Format"),
        ("Chrome PDF Viewer", "internal-pdf-viewer", "Portable Document Format"),
        ("Chromium PDF Viewer", "internal-pdf-viewer", "Portable Document Format"),
        ("WebKit built-in PDF", "internal-pdf-viewer", "Portable Document Format"),
        ("Native Client", "internal-nacl-plugin", "Native Client"),
    ),
    "linux": (
        ("PDF Viewer", "internal-pdf-viewer", "Portable Document Format"),
        ("Chrome PDF Viewer", "internal-pdf-viewer", "Portable Document Format"),
        ("Chromium PDF Viewer", "internal-pdf-viewer", "Portable Document Format"),
        ("Native Client", "internal-nacl-plugin", "Native Client"),
        ("WebKit built-in PDF", "internal-pdf-viewer", "Portable Document Format"),
    ),
}

# navigator.mimeTypes entries Chrome reports next to the plugin list: the two
# PDF types plus the Native Client ones for the platform that ships the plugin.
CHROME_MIME_TYPES = (
    ("application/pdf", "pdf", "Portable Document Format"),
    ("text/pdf", "pdf", "Portable Document Format"),
    ("application/x-nacl", "", "Native Client Executable"),
    ("application/x-pnacl", "", "Portable Native Client Executable"),
)

GREASE_CHARS = [" ", "(", ":", "-", ".", "/", ")", ";", "=", "?", "_"]
GREASE_VERSIONS = ["8", "99", "24"]
BRAND_PERMUTATIONS = [(0, 1, 2), (0, 2, 1), (1, 0, 2), (1, 2, 0), (2, 0, 1), (2, 1, 0)]

# The wire side of one profile (TLS ClientHello + HTTP/2 SETTINGS): every Chrome
# major we claim maps to the matching wreq emulation profile (Chrome132..148 all
# send the same ClientHello / SETTINGS as real Chrome 143-147). These values are
# the Chrome baseline in rust/docs/network-fingerprint-alignment.md and are
# asserted against fixtures/tls/chrome-<major>.bin by tools/tls_acceptance.py.
CHROME_WIRE_JA4 = "t13d1516h2_8daaf6152771_d8a2da3f94cd"
CHROME_WIRE_HTTP2 = {
    "settings": "1:65536;2:0;4:6291456;6:262144",
    "window_update": 15663105,
    "pseudo_order": ("method", "authority", "scheme", "path"),
    "akamai": "1:65536;2:0;4:6291456;6:262144|15663105|0|m,a,s,p",
    "headers_priority_weight": 256,
}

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
    "SUBPIXEL_BITS": 4,
    "STENCIL_VALUE_MASK": 4294967295,
    "STENCIL_BACK_VALUE_MASK": 4294967295,
    "STENCIL_BACK_WRITEMASK": 4294967295,
    "MAX_CLIENT_WAIT_TIMEOUT_WEBGL": 0,
    "MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS": 245760,
    "MAX_COMBINED_FRAGMENT_UNIFORM_COMPONENTS": 245760,
    "MAX_ELEMENTS_VERTICES": 2147483647,
    "MAX_ELEMENTS_INDICES": 2147483647,
    "MAX_VERTEX_OUTPUT_COMPONENTS": 128,
    "MAX_FRAGMENT_INPUT_COMPONENTS": 128,
    "MAX_TEXTURE_LOD_BIAS": 15,
    "MAX_PROGRAM_TEXEL_OFFSET": 7,
    "MAX_SERVER_WAIT_TIMEOUT": 0,
    "MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS": 4,
    "MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS": 128,
    "MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS": 4,
}

SOFTWARE_WEBGL_VENDOR = "Google Inc. (Google)"
SOFTWARE_WEBGL_RENDERER = (
    "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), "
    "SwiftShader driver)"
)

# Two WebGL identity modes. `software` is the default: the page gets a real
# WebGL context backed by the engine's software renderer and reports the
# software renderer of the profile (SwiftShader/llvmpipe) or, for consumer
# profiles, the SwiftShader fallback a blacklisted GPU really reports.
# `swiftshader` is the opt-in build feature (`--features webgl-swiftshader`):
# the engine runs the SwiftShader helper and masks it as the profile's
# low-power integrated GPU, never as a high-end discrete card.
WEBGL_MODES = ("software", "swiftshader")
LOW_POWER_GPU_KEYS = {
    "windows": (
        "Intel(R) UHD Graphics 630",
        "Intel(R) Iris(R) Xe Graphics",
        "Intel(R) UHD Graphics 770",
        "Intel(R) HD Graphics 620",
        "Intel(R) HD Graphics 530",
    ),
    "macos": ("Intel(R) Iris(TM) Plus Graphics",),
    "linux": (
        "Mesa Intel(R) UHD Graphics 630",
        "Mesa Intel(R) Iris(R) Xe Graphics",
        "Mesa Intel(R) UHD Graphics 770",
    ),
}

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
    "Google Inc. (Google)": "Google",
    "Mesa": "Mesa",
}

LOW_POWER_GPUS = {
    os_name: tuple(
        gpu for gpu in OS_SPECS[os_name]["gpus"]
        if any(key in gpu[1] for key in keys)
    )
    for os_name, keys in LOW_POWER_GPU_KEYS.items()
}

SWIFTSHADER_GPU = (
    "Google Inc. (Google)",
    "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)",
)
LLVMPIPE_GPU = (
    "Mesa",
    "ANGLE (Mesa, llvmpipe (LLVM 18.1.8, 256 bits), OpenGL 4.6)",
)

# Enterprise fleet machines: no discrete GPU, software rasteriser only.
ENTERPRISE_GPUS = {
    "windows": (SWIFTSHADER_GPU,),
    "linux": (SWIFTSHADER_GPU, LLVMPIPE_GPU),
}
ENTERPRISE_WEIGHTS = (("windows", 70), ("linux", 30))
ENTERPRISE_SCREENS = (
    (1366, 768, 728, 1.0, 34),
    (1920, 1080, 1040, 1.0, 46),
    (1600, 900, 860, 1.0, 12),
    (1440, 900, 860, 1.0, 8),
)
POLICIES = ("economy", "stealth")
PROXY_TIERS = {"economy": "standard", "stealth": "strong"}

REQUIRED_KEYS = {
    "os", "ua", "ua_client_hints", "platform", "hardware_concurrency", "device_memory",
    "screen", "timezone", "locale", "languages", "fonts", "webgl", "webgl_vendor",
    "webgl_renderer", "webgl_extensions", "canvas_noise_seed", "audio_noise_seed",
    "do_not_track", "device_type", "plugins", "mime_types", "battery", "media_devices",
    "policy", "proxy_tier",
}
SCREEN_KEYS = {"width", "height", "availWidth", "availHeight", "colorDepth", "pixelDepth", "dpr"}
# User preferences the engine renders with: dark colour scheme (CreepJS's
# prefersColorLight is a headless signal), no reduced motion/data/transparency.
PREFERS_HINTS = {
    "Sec-CH-Prefers-Color-Scheme": '"dark"',
    "Sec-CH-Prefers-Reduced-Motion": '"no-preference"',
    "Sec-CH-Prefers-Reduced-Data": '"no-preference"',
    "Sec-CH-Prefers-Reduced-Transparency": '"no-preference"',
}
HINT_KEYS_BASE = {
    "Sec-CH-UA", "Sec-CH-UA-Mobile", "Sec-CH-UA-Platform", "Sec-CH-UA-Platform-Version",
    "Sec-CH-UA-Arch", "Sec-CH-UA-Bitness", "Sec-CH-UA-Model", "Sec-CH-UA-Full-Version",
    "Sec-CH-UA-Full-Version-List", "Sec-CH-UA-Form-Factors",
} | set(PREFERS_HINTS)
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


def wire_claim(spec, os_name, major, build, patch, platform_version, arch, bitness):
    """The single generator of every wire claim a profile makes.

    User-Agent and every `Sec-CH-UA-*` / `Sec-CH-Prefers-*` Client Hint come
    out of this one call, from the same `major`, so the UA, the client hints,
    the TLS ClientHello and the HTTP/2 profile can never disagree.
    `generate_profile` and `reclaim_chrome_major` are the only callers.
    """
    ua = spec["ua"].format(version=major)
    brands = _brand_entries(major)
    full_version = f"{major}.0.{build}.{patch}"
    full_versions = [
        full_version if entry["brand"] in ("Chromium", "Google Chrome") else f"{entry['version']}.0.0.0"
        for entry in brands
    ]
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
    hints.update(PREFERS_HINTS)
    if os_name == "windows":
        hints["Sec-CH-UA-WoW64"] = "?0"
    return ua, hints


def chrome_wire_identity(profile):
    """One generation of every wire claim a profile makes.

    The UA, the Client Hints (low- and high-entropy), the TLS ClientHello and
    the HTTP/2 profile are produced together here and are never read from
    separate tables: TLS/HTTP2 follow the same Chrome major the UA claims.
    """
    validate_profile(profile)
    major = _ua_major(profile["ua"])
    hints = profile["ua_client_hints"]
    low = ("Sec-CH-UA", "Sec-CH-UA-Mobile", "Sec-CH-UA-Platform")
    return {
        "chrome_major": major,
        "user_agent": profile["ua"],
        "tls": {
            "emulation_profile": f"Chrome{major}",
            "ja4": CHROME_WIRE_JA4,
            "alpn": ["h2", "http/1.1"],
        },
        "http2": dict(CHROME_WIRE_HTTP2),
        "client_hints": {
            "low_entropy": {key: hints[key] for key in low},
            "high_entropy": {key: value for key, value in hints.items() if key not in low},
        },
        "sec_ch_ua": hints["Sec-CH-UA"],
        "sec_ch_ua_mobile": hints["Sec-CH-UA-Mobile"],
        "sec_ch_ua_platform": hints["Sec-CH-UA-Platform"],
        "sec_ch_ua_platform_version": hints["Sec-CH-UA-Platform-Version"],
        "sec_ch_ua_full_version": hints["Sec-CH-UA-Full-Version"],
        "sec_ch_ua_full_version_list": hints["Sec-CH-UA-Full-Version-List"],
    }


def reclaim_chrome_major(profile, major):
    """Return a copy of `profile` that claims another Chrome major.

    The UA and every `ua_client_hints` entry are regenerated together by
    `_wire_claim`; nothing is patched field by field.
    """
    validate_profile(profile)
    if major not in [version for version, _ in CHROME_VERSIONS]:
        raise ValueError(f"unsupported Chrome major {major}")
    spec = OS_SPECS[profile["os"]]
    current = profile["ua_client_hints"]
    full_version = _strip_quotes(current["Sec-CH-UA-Full-Version"])
    parts = full_version.split(".")
    build, patch = int(parts[2]), int(parts[3])
    ua, hints = wire_claim(
        spec,
        profile["os"],
        major,
        build,
        patch,
        _strip_quotes(current["Sec-CH-UA-Platform-Version"]),
        _strip_quotes(current["Sec-CH-UA-Arch"]),
        _strip_quotes(current["Sec-CH-UA-Bitness"]),
    )
    out = dict(profile)
    out["ua"] = ua
    out["ua_client_hints"] = hints
    return out


def webgl_identity(mode, vendor, renderer):
    """The WebGL identity a profile exposes for one mode.

    ``software`` reports the software renderer (SwiftShader/llvmpipe) the
    profile already describes, or the SwiftShader fallback Chrome reports on a
    consumer machine whose GPU is blocklisted. ``swiftshader`` masks the real
    SwiftShader helper as the profile's low-power integrated GPU.
    """
    if mode not in WEBGL_MODES:
        raise ValueError(f"Unknown WebGL mode {mode!r}; expected one of {list(WEBGL_MODES)}")
    if mode == "software":
        if "SwiftShader" in renderer or "llvmpipe" in renderer:
            vendor, renderer = vendor, renderer
        else:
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


def generate_profile(seed=None, os_name=None, policy="economy", webgl=None):
    """Draw one complete, self-consistent device profile for a policy tier."""
    if policy not in POLICIES:
        raise ValueError(f"Unknown policy {policy!r}; expected one of {POLICIES}")
    if webgl is None:
        webgl = "software"
    if webgl not in WEBGL_MODES:
        raise ValueError(f"Unknown WebGL mode {webgl!r}; expected one of {list(WEBGL_MODES)}")

    rng = random.Random(seed if seed is not None else secrets.randbits(64))
    enterprise = policy == "stealth"
    if os_name is None:
        os_name = _pick(rng, ENTERPRISE_WEIGHTS if enterprise else OS_WEIGHTS)
    spec = OS_SPECS.get(os_name)
    if spec is None:
        raise ValueError(f"Unknown OS profile {os_name!r}; expected one of {sorted(OS_SPECS)}")
    if enterprise and os_name not in ENTERPRISE_GPUS:
        raise ValueError(f"Policy stealth has no enterprise profile for OS {os_name!r}")
    major = _pick(rng, CHROME_VERSIONS)
    platform_version = _pick(rng, spec["platform_versions"])

    if enterprise:
        width, height, avail_height, dpr, _ = _pick_row(rng, ENTERPRISE_SCREENS)
    else:
        width, height, avail_height, dpr, _ = _pick_row(rng, spec["screens"])
    locale = _pick(rng, tuple((name, data[0]) for name, data in LOCALES.items()))
    locale_timezones = LOCALES[locale][1]
    timezone_id = rng.choice(locale_timezones)
    languages = list(LOCALES[locale][2])

    device_type = _pick(rng, DEVICE_TIERS[os_name])
    if webgl == "swiftshader":
        gpu = _pick_row(rng, LOW_POWER_GPUS[os_name])
        webgl_vendor, webgl_renderer, arch, bitness, gpu_cores = gpu[:5]
    elif enterprise:
        vendor, renderer = rng.choice(ENTERPRISE_GPUS[os_name])
        webgl_vendor, webgl_renderer = vendor, renderer
        arch, bitness, gpu_cores = "x86", "64", 4
    else:
        gpu = _pick_row(rng, spec["gpus"])
        webgl_vendor, webgl_renderer, arch, bitness, gpu_cores = gpu[:5]
    if gpu_cores is not None:
        hardware_concurrency = gpu_cores
    else:
        hardware_concurrency = _pick(rng, spec["cores"])
    device_memory = 8 if enterprise else _pick(rng, DEVICE_MEMORY)

    build = rng.randint(7000, 7800)
    patch = rng.randint(10, 220)
    ua, hints = wire_claim(spec, os_name, major, build, patch, platform_version, arch, bitness)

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
        "device_type": device_type,
        "plugins": _plugins_for(os_name),
        "mime_types": _mime_types_for(os_name),
        "battery": _battery_for(rng, device_type),
        "media_devices": [dict(device) for device in MEDIA_DEVICES[os_name][device_type]],
        "policy": policy,
        "proxy_tier": PROXY_TIERS[policy],
    }


def generate(seed=None, os_name=None, policy="economy"):
    """Public entry point: one self-consistent device profile as a dict."""
    return generate_profile(seed=seed, os_name=os_name, policy=policy)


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
            if profile.get("policy") == "stealth":
                allowed = [entry[:4] for entry in ENTERPRISE_SCREENS] + allowed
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
    candidates = [(entry[0], entry[1], entry[2], entry[3], entry[4]) for entry in spec["gpus"]]
    if profile.get("policy") == "stealth":
        if os_name not in ENTERPRISE_GPUS:
            problems.append("stealth policy requires an enterprise OS profile")
        else:
            candidates = [
                (vendor, renderer, "x86", "64", 4)
                for vendor, renderer in ENTERPRISE_GPUS[os_name]
            ] + candidates
    for entry in candidates:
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
    if not isinstance(webgl, dict) or webgl.get("mode") not in WEBGL_MODES:
        problems.append(f"webgl must be an object with mode in {list(WEBGL_MODES)}")
    else:
        expected_webgl = webgl_identity(
            webgl["mode"], profile.get("webgl_vendor"), profile.get("webgl_renderer"),
        )
        for key, value in expected_webgl.items():
            if webgl.get(key) != value:
                problems.append(f"webgl.{key} does not match the profile WebGL identity")
        if webgl["mode"] == "swiftshader":
            low_power = [(row[0], row[1]) for row in LOW_POWER_GPUS.get(os_name, ())]
            if (profile.get("webgl_vendor"), profile.get("webgl_renderer")) not in low_power:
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
        for key, value in PREFERS_HINTS.items():
            if hints.get(key) != value:
                problems.append(f"{key} must be {value}")

    for seed_field in ("canvas_noise_seed", "audio_noise_seed"):
        value = profile.get(seed_field)
        if not isinstance(value, int) or isinstance(value, bool) or not 1 <= value <= 2**31 - 1:
            problems.append(f"{seed_field} must be a positive 31-bit integer")
    if profile.get("do_not_track") not in (None, "1", "0"):
        problems.append("do_not_track must be null, \"1\" or \"0\"")

    device_type = profile.get("device_type")
    allowed_tiers = [tier for tier, _ in DEVICE_TIERS[os_name]]
    if device_type not in allowed_tiers:
        problems.append("device_type does not belong to the OS profile")

    plugins = profile.get("plugins")
    if not isinstance(plugins, list) or not plugins:
        problems.append("plugins must be a non-empty list")
    elif plugins != _plugins_for(os_name):
        problems.append("plugins do not belong to the OS profile")

    mime_types = profile.get("mime_types")
    if not isinstance(mime_types, list) or not mime_types:
        problems.append("mime_types must be a non-empty list")
    elif mime_types != _mime_types_for(os_name):
        problems.append("mime_types do not belong to the OS profile")

    battery = profile.get("battery")
    if not isinstance(battery, dict):
        problems.append("battery must be an object")
    elif set(battery) != BATTERY_KEYS:
        problems.append("battery keys must be " + ", ".join(sorted(BATTERY_KEYS)))
    else:
        charging = battery["charging"]
        level = battery["level"]
        charging_time = battery["chargingTime"]
        discharging_time = battery["dischargingTime"]
        if not isinstance(charging, bool):
            problems.append("battery.charging must be a boolean")
        if isinstance(level, bool) or not isinstance(level, (int, float)) or not 0 < level <= 1:
            problems.append("battery.level must be in (0, 1]")
        for name, value in (("chargingTime", charging_time), ("dischargingTime", discharging_time)):
            if value is not None and (
                isinstance(value, bool) or not isinstance(value, int) or value < 0
            ):
                problems.append(f"battery.{name} must be a non-negative integer or null")
        if charging is True:
            if discharging_time is not None:
                problems.append("battery.dischargingTime must be null while charging")
            if not isinstance(charging_time, int) or isinstance(charging_time, bool):
                problems.append("battery.chargingTime must be an integer while charging")
        elif charging is False:
            if charging_time is not None:
                problems.append("battery.chargingTime must be null while discharging")
            if not isinstance(discharging_time, int) or isinstance(discharging_time, bool) or discharging_time <= 0:
                problems.append("battery.dischargingTime must be a positive integer while discharging")
        if device_type in allowed_tiers and device_type != "laptop" and battery != NO_BATTERY:
            problems.append("battery does not match the device tier")

    media_devices = profile.get("media_devices")
    if not isinstance(media_devices, list) or not media_devices:
        problems.append("media_devices must be a non-empty list")
    else:
        kinds = set()
        for device in media_devices:
            if not isinstance(device, dict) or set(device) != {"deviceId", "kind", "label", "groupId"}:
                problems.append("media_devices entries need deviceId, kind, label and groupId")
                break
            if device["kind"] not in ("audioinput", "audiooutput", "videoinput"):
                problems.append("media_devices kind outside the media device kinds")
            if not isinstance(device["label"], str) or not device["label"]:
                problems.append("media_devices labels must be real device names")
            kinds.add(device["kind"])
        else:
            if kinds != {"audioinput", "audiooutput", "videoinput"}:
                problems.append("media_devices must list audio input, audio output and a camera")
            if device_type in allowed_tiers and media_devices != [
                dict(device) for device in MEDIA_DEVICES[os_name][device_type]
            ]:
                problems.append("media_devices do not belong to the OS and device tier")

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

def _device(device_id, kind, label, group_id):
    return {"deviceId": device_id, "kind": kind, "label": label, "groupId": group_id}


# navigator.mediaDevices.enumerateDevices() as seen after the page has been
# granted audio and camera access: real hardware labels for the machine tier.
MEDIA_DEVICES = {
    "windows": {
        "laptop": [
            _device("default", "audioinput", "Microphone (Realtek(R) Audio)", "group-1"),
            _device("communications", "audioinput", "Microphone (Realtek(R) Audio)", "group-1"),
            _device("default", "audiooutput", "Speakers (Realtek(R) Audio)", "group-1"),
            _device("communications", "audiooutput", "Speakers (Realtek(R) Audio)", "group-1"),
            _device("device-1", "videoinput", "Integrated Webcam", "group-2"),
        ],
        "desktop": [
            _device("default", "audioinput", "Microphone (Realtek(R) Audio)", "group-1"),
            _device("communications", "audioinput", "Microphone (Realtek(R) Audio)", "group-1"),
            _device("default", "audiooutput", "Speakers (Realtek(R) Audio)", "group-1"),
            _device("communications", "audiooutput", "Speakers (Realtek(R) Audio)", "group-1"),
            _device("device-1", "videoinput", "HD Pro Webcam C920", "group-2"),
        ],
        "server": [
            _device("default", "audioinput", "Microphone (Realtek(R) Audio)", "group-1"),
            _device("default", "audiooutput", "Speakers (Realtek(R) Audio)", "group-1"),
            _device("device-1", "videoinput", "HD Pro Webcam C920", "group-2"),
        ],
    },
    "macos": {
        "laptop": [
            _device("default", "audioinput", "MacBook Pro Microphone", "group-1"),
            _device("default", "audiooutput", "MacBook Pro Speakers", "group-1"),
            _device("device-1", "videoinput", "FaceTime HD Camera", "group-2"),
        ],
        "desktop": [
            _device("default", "audioinput", "External Microphone", "group-1"),
            _device("default", "audiooutput", "Mac Studio Speakers", "group-1"),
            _device("device-1", "videoinput", "Studio Display Camera", "group-2"),
        ],
        "server": [
            _device("default", "audioinput", "External Microphone", "group-1"),
            _device("default", "audiooutput", "Mac Studio Speakers", "group-1"),
            _device("device-1", "videoinput", "Studio Display Camera", "group-2"),
        ],
    },
    "linux": {
        "laptop": [
            _device("default", "audioinput", "Built-in Audio Analog Stereo", "group-1"),
            _device("default", "audiooutput", "Built-in Audio Analog Stereo", "group-1"),
            _device("device-1", "videoinput", "Integrated Webcam", "group-2"),
        ],
        "desktop": [
            _device("default", "audioinput", "Built-in Audio Analog Stereo", "group-1"),
            _device("default", "audiooutput", "Built-in Audio Analog Stereo", "group-1"),
            _device("device-1", "videoinput", "HD Webcam", "group-2"),
        ],
        "server": [
            _device("default", "audioinput", "Built-in Audio Analog Stereo", "group-1"),
            _device("default", "audiooutput", "Built-in Audio Analog Stereo", "group-1"),
            _device("device-1", "videoinput", "HD Webcam", "group-2"),
        ],
    },
}

NO_BATTERY = {"charging": True, "level": 1.0, "chargingTime": 0, "dischargingTime": None}
BATTERY_KEYS = {"charging", "level", "chargingTime", "dischargingTime"}


def _plugins_for(os_name):
    return [
        {"name": name, "filename": filename, "description": description}
        for name, filename, description in CHROME_PLUGINS[os_name]
    ]


def _mime_types_for(os_name):
    has_nacl = any(name == "Native Client" for name, _, _ in CHROME_PLUGINS[os_name])
    return [
        {"type": mime_type, "suffixes": suffixes, "description": description}
        for mime_type, suffixes, description in CHROME_MIME_TYPES
        if has_nacl or mime_type not in ("application/x-nacl", "application/x-pnacl")
    ]


def _battery_for(rng, device_type):
    """BatteryManager snapshot: laptops sit on a live battery, desktops and
    servers run on mains and report the no-battery shape Chrome returns."""
    if device_type != "laptop":
        return dict(NO_BATTERY)
    level = round(rng.uniform(0.18, 1.0), 2)
    if rng.random() < 0.45:
        charging_time = 0 if level >= 1.0 else int((1.0 - level) * rng.uniform(3600, 7200))
        return {"charging": True, "level": level, "chargingTime": charging_time, "dischargingTime": None}
    discharge_time = max(900, int(level * rng.uniform(7200, 14400)))
    return {"charging": False, "level": level, "chargingTime": None, "dischargingTime": discharge_time}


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
        "device_type": profile["device_type"],
        "plugins": [dict(plugin) for plugin in profile["plugins"]],
        "mime_types": [dict(mime_type) for mime_type in profile["mime_types"]],
        "battery": dict(profile["battery"]),
        "media_devices": [dict(device) for device in profile["media_devices"]],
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
        "webgl", "fonts", "voices", "device_type", "plugins", "mime_types", "battery",
        "media_devices", "canvas_noise_seed", "audio_noise_seed", "do_not_track",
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


def select_proxy(policy, entries):
    """Pick the first proxy entry for a policy tier, or None when unset."""
    if not entries:
        return None
    return entries[0]


def load_profile(spec, seed=None, os_name=None, policy="economy", webgl=None):
    """Resolve ``random`` or ``fixed=/path/to/profile.json`` into a profile."""
    if spec is None or spec == "random":
        return generate_profile(seed=seed, os_name=os_name, policy=policy, webgl=webgl)
    if spec.startswith("fixed="):
        return load_profile_file(spec[len("fixed="):])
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
    parser.add_argument("--policy", default="economy", choices=POLICIES,
                        help="economy = consumer device, stealth = enterprise no-GPU software renderer")
    parser.add_argument("--webgl", default=None, choices=WEBGL_MODES,
                        help="WebGL identity mode (default software)")
    parser.add_argument("--out", default=None, help="write the profile JSON to this path instead of stdout")
    parser.add_argument("--json", action="store_true",
                        help="print the profile JSON to stdout (also when --out is given)")
    args = parser.parse_args(argv)
    profile = load_profile(args.profile, seed=args.seed, os_name=args.os_name, policy=args.policy,
                           webgl=args.webgl)
    payload = json.dumps(profile, indent=2, ensure_ascii=False) + "\n"
    if args.out:
        with open(args.out, "w", encoding="utf-8") as handle:
            handle.write(payload)
    if args.json or not args.out:
        sys.stdout.write(payload)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
