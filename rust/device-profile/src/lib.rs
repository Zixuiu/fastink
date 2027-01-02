//! One coherent browser device profile per seed.
//!
//! A [`DeviceProfile`] is a single desktop machine description: OS and Chrome
//! release, full Sec-CH-UA-* client hints, platform, CPU/RAM, screen, timezone,
//! locale, ordered font list, GPU identity with the WebGL sampling table and
//! the canvas/audio noise seeds. Fields are sampled together from the embedded
//! BrowserForge/Camoufox Bayesian network, so a Windows user agent can never be
//! paired with an Apple GPU, a macOS font list or a Beijing timezone.
//!
//! Identical seed -> identical profile. Different seeds draw independent,
//! statistically realistic profiles.

pub mod dataset;
pub mod ffi;
#[cfg(feature = "v8-bindings")]
pub mod native_bindings;
pub mod noise;
pub mod tables;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use dataset::dataset;

pub const CHROME_VERSIONS: &[(u32, u32)] = &[
    (143, 10),
    (144, 18),
    (145, 28),
    (146, 26),
    (147, 18),
    (148, 12),
];

/// User preferences the engine renders with: dark colour scheme (CreepJS's
/// prefersColorLight is a headless signal), no reduced motion/data/transparency.
pub const PREFERS_HINTS: &[(&str, &str)] = &[
    ("Sec-CH-Prefers-Color-Scheme", "\"dark\""),
    ("Sec-CH-Prefers-Reduced-Motion", "\"no-preference\""),
    ("Sec-CH-Prefers-Reduced-Data", "\"no-preference\""),
    ("Sec-CH-Prefers-Reduced-Transparency", "\"no-preference\""),
];

const GREASE_CHARS: [&str; 11] = [" ", "(", ":", "-", ".", "/", ")", ";", "=", "?", "_"];
const GREASE_VERSIONS: [&str; 3] = ["8", "99", "24"];
const BRAND_PERMUTATIONS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

const WEBGL_EXTENSIONS: &[&str] = &[
    "ANGLE_instanced_arrays",
    "EXT_blend_minmax",
    "EXT_clip_control",
    "EXT_color_buffer_float",
    "EXT_color_buffer_half_float",
    "EXT_conservative_depth",
    "EXT_depth_clamp",
    "EXT_disjoint_timer_query",
    "EXT_float_blend",
    "EXT_frag_depth",
    "EXT_polygon_offset_clamp",
    "EXT_render_snorm",
    "EXT_sRGB",
    "EXT_shader_texture_lod",
    "EXT_texture_compression_bptc",
    "EXT_texture_compression_rgtc",
    "EXT_texture_filter_anisotropic",
    "EXT_texture_mirror_clamp_to_edge",
    "EXT_texture_norm16",
    "KHR_parallel_shader_compile",
    "OES_element_index_uint",
    "OES_fbo_render_mipmap",
    "OES_standard_derivatives",
    "OES_texture_float",
    "OES_texture_float_linear",
    "OES_texture_half_float",
    "OES_texture_half_float_linear",
    "OES_vertex_array_object",
    "WEBGL_blend_func_extended",
    "WEBGL_color_buffer_float",
    "WEBGL_compressed_texture_s3tc",
    "WEBGL_compressed_texture_s3tc_srgb",
    "WEBGL_debug_renderer_info",
    "WEBGL_debug_shaders",
    "WEBGL_depth_texture",
    "WEBGL_draw_buffers",
    "WEBGL_lose_context",
    "WEBGL_multi_draw",
    "WEBGL_polygon_mode",
    "WEBGL_provoking_vertex",
];

const WINDOWS_FONTS: &[&str] = &[
    "Arial",
    "Arial Black",
    "Bahnschrift",
    "Calibri",
    "Cambria",
    "Cambria Math",
    "Candara",
    "Comic Sans MS",
    "Consolas",
    "Constantia",
    "Corbel",
    "Courier New",
    "Ebrima",
    "Franklin Gothic Medium",
    "Gabriola",
    "Gadugi",
    "Georgia",
    "Impact",
    "Ink Free",
    "Javanese Text",
    "Leelawadee UI",
    "Lucida Console",
    "Lucida Sans Unicode",
    "Microsoft Himalaya",
    "Microsoft Yi Baiti",
    "Mongolian Baiti",
    "MV Boli",
    "Myanmar Text",
    "Nirmala UI",
    "Palatino Linotype",
    "Segoe Print",
    "Segoe Script",
    "Segoe UI",
    "Sitka",
    "Sylfaen",
    "Symbol",
    "Tahoma",
    "Times New Roman",
    "Trebuchet MS",
    "Verdana",
    "Webdings",
    "Wingdings",
];
const MACOS_FONTS: &[&str] = &[
    "American Typewriter",
    "Andale Mono",
    "Apple Braille",
    "Apple Color Emoji",
    "Arial",
    "Arial Black",
    "Arial Hebrew",
    "Arial Unicode MS",
    "Avenir",
    "Avenir Next",
    "Baskerville",
    "Chalkboard",
    "Cochin",
    "Comic Sans MS",
    "Copperplate",
    "Courier",
    "Courier New",
    "Didot",
    "Futura",
    "Geneva",
    "Georgia",
    "Helvetica",
    "Helvetica Neue",
    "Herculanum",
    "Hiragino Sans",
    "Impact",
    "Lucida Grande",
    "Menlo",
    "Monaco",
    "Optima",
    "Palatino",
    "Papyrus",
    "SF Pro Text",
    "Skia",
    "Snell Roundhand",
    "Tahoma",
    "Times",
    "Times New Roman",
    "Trebuchet MS",
    "Verdana",
    "Zapfino",
];
const LINUX_FONTS: &[&str] = &[
    "Arial",
    "Cantarell",
    "DejaVu Sans",
    "DejaVu Sans Mono",
    "DejaVu Serif",
    "FreeMono",
    "FreeSans",
    "FreeSerif",
    "Liberation Mono",
    "Liberation Sans",
    "Liberation Serif",
    "Noto Color Emoji",
    "Noto Mono",
    "Noto Sans",
    "Noto Serif",
    "Open Sans",
    "Roboto",
    "Ubuntu",
    "Ubuntu Condensed",
    "Ubuntu Mono",
    "Times New Roman",
    "Courier New",
    "Verdana",
    "Georgia",
];

/// Minimum coherence score a profile needs to be accepted (`from_seed`).
pub const MIN_COHERENCE_SCORE: f64 = 0.9;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenProfile {
    pub w: u32,
    pub h: u32,
    pub avail_w: u32,
    pub avail_h: u32,
    pub avail_left: i32,
    pub avail_top: i32,
    pub left: i32,
    pub top: i32,
    pub depth: u32,
    pub pixel_depth: u32,
    pub dpr: f64,
}

/// `navigator.connection` (NetworkInformation) values, measured by the
/// fingerprint baseline probes in this repository.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectionProfile {
    pub effective_type: String,
    pub downlink: f64,
    pub rtt: u32,
    pub save_data: bool,
}

/// `navigator.permissions.query()` states for the API surface Chrome exposes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PermissionsProfile {
    pub geolocation: String,
    pub notifications: String,
    pub camera: String,
    pub microphone: String,
    pub clipboard_read: String,
}

/// `navigator.mediaDevices.enumerateDevices()` shape for a desktop machine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaDevicesProfile {
    pub audioinput: u32,
    pub audiooutput: u32,
    pub videoinput: u32,
    pub labels_hidden: bool,
}

/// `navigator.storage.estimate()` values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StorageProfile {
    pub quota_mb: u32,
    pub usage: u64,
    pub persisted: bool,
}

/// `Intl.DateTimeFormat` / `Intl.NumberFormat` resolved options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntlProfile {
    pub locale: String,
    pub calendar: String,
    pub numbering_system: String,
    pub hour_cycle: String,
    pub collation: String,
    pub time_zone: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MimeTypeProfile {
    #[serde(rename = "type")]
    pub mime_type: String,
    pub suffixes: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginProfile {
    pub name: String,
    pub filename: String,
    pub description: String,
    pub mime_types: Vec<MimeTypeProfile>,
}

/// `navigator.getBattery()` values. `discharging_time: None` serializes as
/// `null` and means `Infinity` (a desktop that reports as charging).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatteryProfile {
    pub charging: bool,
    pub charging_time: f64,
    pub discharging_time: Option<f64>,
    pub level: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeechVoiceProfile {
    pub name: String,
    pub lang: String,
    pub local_service: bool,
    pub default: bool,
    pub voice_uri: String,
}

/// The five built-in Chrome PDF plugins, as measured by the fingerprint
/// baseline (`PDF Viewer`, `Chrome PDF Viewer`, ...).
pub const CHROME_PLUGINS: [(&str, &str, &str); 5] = [
    (
        "PDF Viewer",
        "internal-pdf-viewer",
        "Portable Document Format",
    ),
    (
        "Chrome PDF Viewer",
        "internal-pdf-viewer",
        "Portable Document Format",
    ),
    (
        "Chromium PDF Viewer",
        "internal-pdf-viewer",
        "Portable Document Format",
    ),
    (
        "Microsoft Edge PDF Viewer",
        "internal-pdf-viewer",
        "Portable Document Format",
    ),
    (
        "WebKit built-in PDF",
        "internal-pdf-viewer",
        "Portable Document Format",
    ),
];

/// The two built-in PDF MIME types (`navigator.mimeTypes.length == 2`).
pub const CHROME_MIME_TYPES: [(&str, &str, &str); 2] = [
    ("application/pdf", "pdf", "Portable Document Format"),
    ("text/pdf", "pdf", "Portable Document Format"),
];

/// Measured speech voices per OS (from `tools/fingerprint-baseline/results`).
/// macOS has no measured Chrome voice list in the repo; it reuses the Chrome
/// desktop default voice measured on Linux (`Google US English`).
pub fn speech_voices_for(os: &str) -> Vec<SpeechVoiceProfile> {
    let table = tables::audio_table();
    // Prefer the voice list that is characteristic for the OS: Chrome on
    // Windows enumerates the Microsoft voices, Chrome on Linux/macOS the
    // Google voice.
    let preferred = if os == "windows" {
        "Microsoft"
    } else {
        "Google"
    };
    let pick_row = |rows: &[tables::VoiceRow]| -> Option<Vec<tables::VoiceName>> {
        rows.iter()
            .filter(|row| {
                row.voices
                    .iter()
                    .any(|voice| voice.name.contains(preferred))
            })
            .max_by_key(|row| row.weight)
            .or_else(|| rows.iter().max_by_key(|row| row.weight))
            .map(|row| row.voices.clone())
    };
    let mut rows: Vec<tables::VoiceName> = table
        .os
        .get(os)
        .and_then(|entry| pick_row(&entry.speech_voices))
        .unwrap_or_default();
    if rows.is_empty() {
        for fallback in ["windows", "linux"] {
            if let Some(os_entry) = table.os.get(fallback) {
                if let Some(picked) = pick_row(&os_entry.speech_voices) {
                    rows = picked;
                    break;
                }
            }
        }
    }
    rows.into_iter()
        .enumerate()
        .map(|(index, voice)| SpeechVoiceProfile {
            name: voice.name,
            lang: voice.lang,
            local_service: voice.voice_uri.is_empty(),
            default: index == 0,
            voice_uri: voice.voice_uri,
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebGlProfile {
    pub vendor: String,
    pub renderer: String,
    pub version: String,
    pub extensions: Vec<String>,
    pub params: BTreeMap<String, Value>,
}

/// The complete wire claim of one profile: User-Agent plus every
/// `Sec-CH-UA-*` / `Sec-CH-Prefers-*` Client Hint, generated together.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WireClaim {
    pub chrome_major: u32,
    pub user_agent: String,
    pub hints: BTreeMap<String, String>,
}

impl WireClaim {
    /// The single generator of UA and Client Hints: both sides come from the
    /// same `major`, so they can never disagree.
    pub fn generate(
        ua_template: &str,
        os: &str,
        major: u32,
        build: u32,
        patch: u32,
        platform_version: &str,
        arch: &str,
        bitness: &str,
    ) -> Self {
        let user_agent = replace_chrome_major(ua_template, major);
        let brands = brand_entries(major);
        let brand_versions = brands.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>();
        let full_version = format!("{major}.0.{build}.{patch}");
        let full_versions = brands
            .iter()
            .map(|(brand, version)| {
                if brand == "Chromium" || brand == "Google Chrome" {
                    full_version.clone()
                } else {
                    format!("{version}.0.0.0")
                }
            })
            .collect::<Vec<_>>();
        let mut hints = BTreeMap::new();
        let mut put = |key: &str, value: String| {
            hints.insert(key.to_string(), value);
        };
        put("Sec-CH-UA", brand_list(&brands, &brand_versions));
        put("Sec-CH-UA-Mobile", "?0".to_string());
        put(
            "Sec-CH-UA-Platform",
            format!("\"{}\"", ua_platform_value(os)),
        );
        put(
            "Sec-CH-UA-Platform-Version",
            format!("\"{platform_version}\""),
        );
        put("Sec-CH-UA-Arch", format!("\"{arch}\""));
        put("Sec-CH-UA-Bitness", format!("\"{bitness}\""));
        put("Sec-CH-UA-Model", "\"\"".to_string());
        put("Sec-CH-UA-Full-Version", format!("\"{full_version}\""));
        put(
            "Sec-CH-UA-Full-Version-List",
            brand_list(&brands, &full_versions),
        );
        put("Sec-CH-UA-Form-Factors", "\"Desktop\"".to_string());
        for (key, value) in PREFERS_HINTS {
            put(key, (*value).to_string());
        }
        if os == "windows" {
            put("Sec-CH-UA-WoW64", "?0".to_string());
        }
        Self {
            chrome_major: major,
            user_agent,
            hints,
        }
    }

    pub fn hint(&self, key: &str) -> &str {
        self.hints.get(key).map(String::as_str).unwrap_or("")
    }
}

/// The wire claim (UA + every Client Hint) of an already sampled profile.
pub fn wire_claim(profile: &DeviceProfile) -> WireClaim {
    let mut hints = BTreeMap::new();
    for (key, value) in [
        ("Sec-CH-UA", &profile.sec_ch_ua),
        ("Sec-CH-UA-Mobile", &profile.sec_ch_ua_mobile),
        ("Sec-CH-UA-Platform", &profile.sec_ch_ua_platform),
        (
            "Sec-CH-UA-Platform-Version",
            &profile.sec_ch_ua_platform_version,
        ),
        ("Sec-CH-UA-Arch", &profile.sec_ch_ua_arch),
        ("Sec-CH-UA-Bitness", &profile.sec_ch_ua_bitness),
        ("Sec-CH-UA-Model", &profile.sec_ch_ua_model),
        ("Sec-CH-UA-Full-Version", &profile.sec_ch_ua_full_version),
        (
            "Sec-CH-UA-Full-Version-List",
            &profile.sec_ch_ua_full_version_list,
        ),
        ("Sec-CH-UA-Form-Factors", &profile.sec_ch_ua_form_factors),
        (
            "Sec-CH-Prefers-Color-Scheme",
            &profile.sec_ch_prefers_color_scheme,
        ),
        (
            "Sec-CH-Prefers-Reduced-Motion",
            &profile.sec_ch_prefers_reduced_motion,
        ),
        (
            "Sec-CH-Prefers-Reduced-Data",
            &profile.sec_ch_prefers_reduced_data,
        ),
        (
            "Sec-CH-Prefers-Reduced-Transparency",
            &profile.sec_ch_prefers_reduced_transparency,
        ),
    ] {
        hints.insert(key.to_string(), value.clone());
    }
    if let Some(wow64) = &profile.sec_ch_ua_wow64 {
        hints.insert("Sec-CH-UA-WoW64".to_string(), wow64.clone());
    }
    WireClaim {
        chrome_major: profile.chrome_major,
        user_agent: profile.ua.clone(),
        hints,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceProfile {
    pub seed: u64,
    pub os: String,
    pub ua: String,
    pub sec_ch_ua: String,
    pub sec_ch_ua_mobile: String,
    pub sec_ch_ua_platform: String,
    pub sec_ch_ua_platform_version: String,
    pub sec_ch_ua_arch: String,
    pub sec_ch_ua_bitness: String,
    pub sec_ch_ua_model: String,
    pub sec_ch_ua_full_version: String,
    pub sec_ch_ua_full_version_list: String,
    pub sec_ch_ua_form_factors: String,
    pub sec_ch_ua_wow64: Option<String>,
    pub sec_ch_prefers_color_scheme: String,
    pub sec_ch_prefers_reduced_motion: String,
    pub sec_ch_prefers_reduced_data: String,
    pub sec_ch_prefers_reduced_transparency: String,
    pub platform: String,
    pub hw_concurrency: u32,
    pub device_memory: u32,
    pub screen: ScreenProfile,
    pub timezone: String,
    pub locale: String,
    pub languages: Vec<String>,
    pub fonts: Vec<String>,
    pub canvas_seed: u32,
    pub audio_seed: u32,
    pub webgl: WebGlProfile,
    pub do_not_track: Option<String>,
    pub chrome_major: u32,
    pub navigator_vendor: String,
    pub connection: ConnectionProfile,
    pub permissions: PermissionsProfile,
    pub media_devices: MediaDevicesProfile,
    pub storage: StorageProfile,
    pub intl: IntlProfile,
    pub plugins: Vec<PluginProfile>,
    pub mime_types: Vec<MimeTypeProfile>,
    pub battery: BatteryProfile,
    pub speech_voices: Vec<SpeechVoiceProfile>,
    /// Base AudioContext fingerprint value for the OS, drawn from the
    /// measured AudioContext table (cycle-time noise comes from `audio_seed`).
    pub audio_fingerprint: f64,
    /// Coherence score in `[0, 1]`: 1.0 for a profile whose fields all belong
    /// to the same machine. Profiles below [`MIN_COHERENCE_SCORE`] are
    /// rejected by [`DeviceProfile::from_seed`].
    pub coherence_score: f64,
}

struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        let mut state = seed
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add(0x517C_C1B7_2722_0A95);
        if state == 0 {
            state = 0x2545_F491_4F6C_DD1D;
        }
        Rng { state }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }

    fn below(&mut self, bound: u64) -> u64 {
        if bound == 0 {
            return 0;
        }
        self.next_u64() % bound
    }
}

fn weighted(rows: &[(u32, u32)], rng: &mut Rng) -> u32 {
    let values = rows.iter().map(|(v, _)| *v).collect::<Vec<_>>();
    let probs = rows.iter().map(|(_, p)| *p as f64).collect::<Vec<_>>();
    dataset::weighted_pick(&values, &probs, &mut || rng.next_f64())
}

fn strip_stringified(value: &str) -> Option<&str> {
    value.strip_prefix("*STRINGIFIED*")
}

fn parse_number(value: &str) -> Option<u32> {
    let raw = strip_stringified(value).unwrap_or(value);
    raw.parse::<u32>().ok()
}

fn parse_string_list(value: &str) -> Option<Vec<String>> {
    let raw = strip_stringified(value)?;
    serde_json::from_str::<Vec<String>>(raw).ok()
}

fn brand_entries(major: u32) -> Vec<(String, String)> {
    let grease = (
        format!(
            "Not{}A{}Brand",
            GREASE_CHARS[major as usize % 11],
            GREASE_CHARS[(major as usize + 1) % 11]
        ),
        GREASE_VERSIONS[major as usize % 3].to_string(),
    );
    let ordered = vec![
        grease,
        ("Chromium".to_string(), major.to_string()),
        ("Google Chrome".to_string(), major.to_string()),
    ];
    let order = BRAND_PERMUTATIONS[major as usize % 6];
    vec![
        ordered[order[0]].clone(),
        ordered[order[1]].clone(),
        ordered[order[2]].clone(),
    ]
}

fn brand_list(entries: &[(String, String)], versions: &[String]) -> String {
    entries
        .iter()
        .zip(versions.iter())
        .map(|((brand, _), version)| format!("\"{brand}\";v=\"{version}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

fn ua_platform_value(os: &str) -> &'static str {
    match os {
        "windows" => "Windows",
        "macos" => "macOS",
        _ => "Linux",
    }
}

fn platform_versions(os: &str) -> &'static [(u32, u32, u32, u32)] {
    // (major, minor, patch, weight)
    match os {
        "windows" => &[(15, 0, 0, 55), (10, 0, 0, 45)],
        "macos" => &[
            (15, 2, 0, 35),
            (14, 5, 0, 35),
            (13, 6, 0, 20),
            (15, 0, 0, 10),
        ],
        _ => &[(6, 6, 0, 50), (5, 15, 0, 30), (6, 8, 0, 20)],
    }
}

fn pick_platform_version(os: &str, rng: &mut Rng) -> String {
    let rows = platform_versions(os);
    let total: u32 = rows.iter().map(|r| r.3).sum();
    let mut roll = rng.below(total as u64) as u32;
    for row in rows {
        if roll < row.3 {
            return format!("{}.{}.{}", row.0, row.1, row.2);
        }
        roll -= row.3;
    }
    let last = rows[rows.len() - 1];
    format!("{}.{}.{}", last.0, last.1, last.2)
}

fn zones_for_country(country: &str) -> &'static [&'static str] {
    match country {
        "US" => &[
            "America/New_York",
            "America/Chicago",
            "America/Denver",
            "America/Los_Angeles",
        ],
        "CA" => &["America/Toronto", "America/Vancouver"],
        "AU" => &["Australia/Sydney"],
        "BR" => &["America/Sao_Paulo"],
        "CN" => &["Asia/Shanghai"],
        "TW" => &["Asia/Taipei"],
        "HK" => &["Asia/Hong_Kong"],
        "IN" => &["Asia/Kolkata"],
        "JP" => &["Asia/Tokyo"],
        "KR" => &["Asia/Seoul"],
        "SG" => &["Asia/Singapore"],
        "NZ" => &["Pacific/Auckland"],
        "MY" => &["Asia/Kuala_Lumpur"],
        "ID" => &["Asia/Jakarta"],
        "PH" => &["Asia/Manila"],
        "TH" => &["Asia/Bangkok"],
        "VN" => &["Asia/Ho_Chi_Minh"],
        "RU" => &["Europe/Moscow"],
        "UA" => &["Europe/Kyiv"],
        "TR" => &["Europe/Istanbul"],
        "IL" => &["Asia/Jerusalem"],
        "AE" => &["Asia/Dubai"],
        "EG" => &["Africa/Cairo"],
        "MA" => &["Africa/Casablanca"],
        "DZ" => &["Africa/Algiers"],
        "TN" => &["Africa/Tunis"],
        "KE" => &["Africa/Nairobi"],
        "NG" => &["Africa/Lagos"],
        "PK" => &["Asia/Karachi"],
        "BD" => &["Asia/Dhaka"],
        "KZ" => &["Asia/Almaty"],
        "GE" => &["Asia/Tbilisi"],
        "BY" => &["Europe/Minsk"],
        "GB" => &["Europe/London"],
        "IE" => &["Europe/Dublin"],
        "DE" => &["Europe/Berlin"],
        "FR" => &["Europe/Paris"],
        "ES" => &["Europe/Madrid"],
        "PT" => &["Europe/Lisbon"],
        "IT" => &["Europe/Rome"],
        "NL" => &["Europe/Amsterdam"],
        "BE" => &["Europe/Brussels"],
        "CH" => &["Europe/Zurich"],
        "AT" => &["Europe/Vienna"],
        "SE" => &["Europe/Stockholm"],
        "NO" => &["Europe/Oslo"],
        "FI" => &["Europe/Helsinki"],
        "PL" => &["Europe/Warsaw"],
        "CZ" => &["Europe/Prague"],
        "HU" => &["Europe/Budapest"],
        "RO" => &["Europe/Bucharest"],
        "SK" => &["Europe/Bratislava"],
        "SI" => &["Europe/Ljubljana"],
        "LT" => &["Europe/Vilnius"],
        "EE" => &["Europe/Tallinn"],
        "MX" => &["America/Mexico_City"],
        "CL" => &["America/Santiago"],
        "CO" => &["America/Bogota"],
        "AR" => &["America/Buenos_Aires"],
        _ => &[],
    }
}

fn timezone_for(country: &str, locale: &str, rng: &mut Rng) -> String {
    let code = if zones_for_country(country).is_empty() {
        locale.rsplit('-').next().unwrap_or("US")
    } else {
        country
    };
    let mut zones = zones_for_country(code);
    if zones.is_empty() {
        zones = &["Etc/UTC"];
    }
    let index = rng.below(zones.len() as u64) as usize;
    zones[index].to_string()
}

fn normalize_locale(raw: &str) -> Option<String> {
    if raw.is_empty() || raw.starts_with('*') {
        return None;
    }
    let parts = raw.split('-').collect::<Vec<_>>();
    if parts.len() >= 3 {
        Some(format!("{}-{}", parts[0], parts[parts.len() - 1]))
    } else if parts.len() == 2 {
        Some(format!("{}-{}", parts[0], parts[1]))
    } else {
        Some(parts[0].to_string())
    }
}

fn fallback_fonts(os: &str) -> Vec<String> {
    match os {
        "windows" => WINDOWS_FONTS,
        "macos" => MACOS_FONTS,
        _ => LINUX_FONTS,
    }
    .iter()
    .map(|f| f.to_string())
    .collect()
}

fn dedupe_fonts(mut fonts: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    fonts.retain(|font| !font.is_empty() && seen.insert(font.clone()));
    fonts
}

fn replace_chrome_major(ua: &str, major: u32) -> String {
    let Some(start) = ua.find("Chrome/") else {
        return ua.to_string();
    };
    let digits_start = start + "Chrome/".len();
    let rest = &ua[digits_start..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    if end == 0 {
        return ua.to_string();
    }
    format!("{}{}{}", &ua[..digits_start], major, &rest[end..])
}

impl DeviceProfile {
    /// Draw the complete, coherent profile for one seed. `os` optionally pins
    /// the operating system ("windows", "macos" | "linux").
    ///
    /// The profile is drawn top-down from the embedded Bayesian network
    /// (weighted sampling conditioned on already-sampled parents), then the
    /// API-surface tables (connection, permissions, mediaDevices, storage,
    /// Intl, plugins, battery, speech voices, WebGL samples, font frequencies,
    /// AudioContext samples) are layered on conditioned on the same OS. The
    /// result is scored by [`coherence_score`](DeviceProfile::coherence_score);
    /// anything below [`MIN_COHERENCE_SCORE`] is rejected and the seed is
    /// advanced deterministically until a coherent machine is drawn.
    pub fn from_seed(seed: u64, os: Option<&str>) -> Result<DeviceProfile, String> {
        if let Some(want) = os {
            if !matches!(want, "windows" | "macos" | "linux") {
                return Err(format!("unknown os profile {want:?}"));
            }
        }
        let mut best_score = -1.0f64;
        for attempt in 0..64u64 {
            let derived = mix_seed(seed, attempt);
            let mut profile = Self::sample_network(derived, os, seed, false)?;
            let score = profile.coherence_score();
            if score > best_score {
                best_score = score;
            }
            if score >= MIN_COHERENCE_SCORE {
                profile.coherence_score = score;
                profile.validate()?;
                return Ok(profile);
            }
        }
        Err(format!(
            "seed {seed}: coherence_score {best_score:.3} < {MIN_COHERENCE_SCORE} after 64 redraws"
        ))
    }

    /// Coherent enterprise machine profile (the `stealth` policy tier): a
    /// Windows/Linux desktop whose GPU is a software renderer (`llvmpipe`),
    /// 4 cores, 8 GB RAM and an enterprise screen. Still drawn from the same
    /// network and gated by the same coherence score.
    pub fn enterprise(seed: u64) -> Result<DeviceProfile, String> {
        let mut rng = Rng::new(mix_seed(seed, 0xE17E_2A15E));
        let os = if rng.below(2) == 0 {
            "windows"
        } else {
            "linux"
        };
        let mut profile = Self::from_seed(seed, Some(os))?;
        const RENDERER: &str = "llvmpipe (LLVM 18.1.8, 256 bits)";
        profile.webgl.vendor = "Mesa".to_string();
        profile.webgl.renderer = RENDERER.to_string();
        profile.webgl.params.insert(
            "UNMASKED_VENDOR_WEBGL".to_string(),
            serde_json::Value::String("Mesa".to_string()),
        );
        profile.webgl.params.insert(
            "UNMASKED_RENDERER_WEBGL".to_string(),
            serde_json::Value::String(RENDERER.to_string()),
        );
        profile.hw_concurrency = 4;
        profile.device_memory = 8;
        const SCREENS: [(u32, u32, f64); 4] = [
            (1366, 768, 1.0),
            (1920, 1080, 1.0),
            (1600, 900, 1.0),
            (1440, 900, 1.0),
        ];
        let (w, h, dpr) = SCREENS[rng.below(SCREENS.len() as u64) as usize];
        profile.screen.w = w;
        profile.screen.h = h;
        profile.screen.avail_w = w;
        profile.screen.avail_h = h.saturating_sub(40);
        profile.screen.avail_left = 0;
        profile.screen.avail_top = 0;
        profile.screen.left = 0;
        profile.screen.top = 0;
        profile.screen.dpr = dpr;
        profile.screen.depth = 24;
        profile.screen.pixel_depth = 24;
        let score = profile.coherence_score();
        profile.coherence_score = score;
        if score < MIN_COHERENCE_SCORE {
            return Err(format!(
                "enterprise seed {seed}: coherence_score {score:.3} < {MIN_COHERENCE_SCORE}"
            ));
        }
        profile.validate()?;
        Ok(profile)
    }

    /// Naive weighted sampler: the UA, GPU, screen, locale, timezone, fonts
    /// and memory are drawn independently from their marginals, so
    /// cross-assembled machines (macOS UA + NVIDIA GPU, Windows UA + Apple
    /// fonts, ...) do occur. The coherence gate rejects them. Used to measure
    /// the rejection rate and the raw coherence distribution.
    pub fn raw_sample(seed: u64, os: Option<&str>) -> Result<DeviceProfile, String> {
        if let Some(want) = os {
            if !matches!(want, "windows" | "macos" | "linux") {
                return Err(format!("unknown os profile {want:?}"));
            }
        }
        let derived = mix_seed(seed, 0);
        let mut profile = Self::sample_network(derived, os, seed, true)?;
        let score = profile.coherence_score();
        profile.coherence_score = score;
        Ok(profile)
    }

    fn sample_network(
        seed: u64,
        os: Option<&str>,
        public_seed: u64,
        naive: bool,
    ) -> Result<DeviceProfile, String> {
        let net = dataset();
        let mut rng = Rng::new(seed);
        let candidates = net.ua_candidates(os);
        if candidates.is_empty() {
            return Err(format!("no user agent candidates for os {os:?}"));
        }
        let ua_values = candidates.iter().map(|(_, p)| *p).collect::<Vec<_>>();
        let ua_indices = candidates
            .iter()
            .map(|(i, _)| *i as u32)
            .collect::<Vec<_>>();
        let ua_index =
            dataset::weighted_pick(&ua_indices, &ua_values, &mut || rng.next_f64()) as usize;
        let sampled = net.sample(|| rng.next_f64(), ua_index);

        let ua_original = net
            .node("userAgent")
            .and_then(|n| n.text(ua_index as u32))
            .ok_or_else(|| "user agent node missing".to_string())?
            .to_string();
        let os_name = dataset::os_of_user_agent(&ua_original).to_string();

        let major = weighted(CHROME_VERSIONS, &mut rng);

        let greedy = |name: &str| -> Option<u32> { sampled.get(name).copied() };
        let text_of = |name: &str| -> Option<String> {
            let idx = greedy(name)?;
            net.node(name).and_then(|n| n.text(idx)).map(str::to_string)
        };

        let platform = text_of("platform")
            .filter(|p| matches_platform(p, &os_name))
            .unwrap_or_else(|| {
                match os_name.as_str() {
                    "windows" => "Win32",
                    "macos" => "MacIntel",
                    _ => "Linux x86_64",
                }
                .to_string()
            });

        let mut arch = text_of("cpu.arch")
            .filter(|a| a == "x86" || a == "arm")
            .unwrap_or_else(|| {
                if os_name == "macos" {
                    "arm".to_string()
                } else {
                    "x86".to_string()
                }
            });
        if os_name != "macos" {
            arch = "x86".to_string();
        }
        let bitness = "64".to_string();

        let platform_version = pick_platform_version(&os_name, &mut rng);
        let build = 7000 + rng.below(800) as u32;
        let patch = 10 + rng.below(220) as u32;
        let claim = WireClaim::generate(
            &ua_original,
            &os_name,
            major,
            build,
            patch,
            &platform_version,
            &arch,
            &bitness,
        );
        let ua = claim.user_agent.clone();
        let sec_ch_ua = claim.hint("Sec-CH-UA").to_string();
        let sec_ch_ua_full_version_list = claim.hint("Sec-CH-UA-Full-Version-List").to_string();
        let quoted_platform = claim.hint("Sec-CH-UA-Platform").to_string();
        let full_version = format!("{major}.0.{build}.{patch}");
        let sec_ch_prefers_color_scheme = claim.hint("Sec-CH-Prefers-Color-Scheme").to_string();
        let sec_ch_prefers_reduced_motion = claim.hint("Sec-CH-Prefers-Reduced-Motion").to_string();
        let sec_ch_prefers_reduced_data = claim.hint("Sec-CH-Prefers-Reduced-Data").to_string();
        let sec_ch_prefers_reduced_transparency = claim
            .hint("Sec-CH-Prefers-Reduced-Transparency")
            .to_string();

        let screen_val = if naive {
            let count = net.node("screen").map(node_len).unwrap_or(0);
            let pick = if count > 0 {
                rng.below(count as u64) as u32
            } else {
                0
            };
            net.node("screen")
                .and_then(|n| n.text(pick))
                .as_deref()
                .and_then(strip_stringified)
                .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
                .unwrap_or(Value::Null)
        } else {
            text_of("screen")
                .as_deref()
                .and_then(strip_stringified)
                .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
                .unwrap_or_else(|| serde_json::json!({}))
        };
        let screen = ScreenProfile {
            w: screen_val
                .get("width")
                .and_then(Value::as_u64)
                .unwrap_or(1920) as u32,
            h: screen_val
                .get("height")
                .and_then(Value::as_u64)
                .unwrap_or(1080) as u32,
            avail_w: screen_val
                .get("availWidth")
                .and_then(Value::as_u64)
                .unwrap_or(1920) as u32,
            avail_h: screen_val
                .get("availHeight")
                .and_then(Value::as_u64)
                .unwrap_or(1040) as u32,
            avail_left: screen_val
                .get("availLeft")
                .and_then(Value::as_i64)
                .unwrap_or(0) as i32,
            avail_top: screen_val
                .get("availTop")
                .and_then(Value::as_i64)
                .unwrap_or(0) as i32,
            left: screen_val.get("left").and_then(Value::as_i64).unwrap_or(0) as i32,
            top: screen_val.get("top").and_then(Value::as_i64).unwrap_or(0) as i32,
            depth: screen_val
                .get("colorDepth")
                .and_then(Value::as_u64)
                .unwrap_or(24) as u32,
            pixel_depth: screen_val
                .get("pixelDepth")
                .and_then(Value::as_u64)
                .unwrap_or(24) as u32,
            dpr: screen_val
                .get("devicePixelRatio")
                .and_then(Value::as_f64)
                .unwrap_or(1.0),
        };

        let languages = text_of("navigator.languages")
            .as_deref()
            .and_then(parse_string_list)
            .filter(|list| !list.is_empty())
            .unwrap_or_else(|| vec!["en-US".to_string()]);

        let mut locale = text_of("intl.locale")
            .as_deref()
            .and_then(normalize_locale)
            .or_else(|| languages.first().cloned())
            .map(|raw| normalize_locale(&raw).unwrap_or(raw))
            .unwrap_or_else(|| "en-US".to_string());
        if naive {
            if let Some(node) = net.node("intl.locale") {
                let count = node_len(node);
                if count > 0 {
                    let pick = rng.below(count as u64) as u32;
                    if let Some(raw) = node.text(pick).and_then(normalize_locale) {
                        locale = raw;
                    }
                }
            }
        }

        let locale_region = locale.rsplit('-').next().unwrap_or("US").to_string();
        let country = if !zones_for_country(&locale_region).is_empty() {
            locale_region.clone()
        } else {
            text_of("location.country")
                .filter(|c| !zones_for_country(c).is_empty())
                .unwrap_or_else(|| "US".to_string())
        };
        let timezone = if naive {
            let region = ALL_REGIONS[rng.below(ALL_REGIONS.len() as u64) as usize];
            let zones = zones_for_country(region);
            zones[rng.below(zones.len() as u64) as usize].to_string()
        } else {
            timezone_for(&country, &locale, &mut rng)
        };

        let mut fonts = text_of("fonts")
            .as_deref()
            .and_then(parse_string_list)
            .map(dedupe_fonts)
            .filter(|list| !list.is_empty())
            .unwrap_or_else(|| fallback_fonts(&os_name));
        if naive {
            let all_os = ["windows", "macos", "linux"];
            let other = all_os[rng.below(all_os.len() as u64) as usize];
            fonts = fallback_fonts(other);
        }
        if fonts.is_empty() {
            fonts = fallback_fonts(&os_name);
        }

        let hw_concurrency = if naive {
            let rows = tables::hardware_concurrency_weights();
            let values = rows.iter().map(|(v, _)| *v).collect::<Vec<_>>();
            let probs = rows.iter().map(|(_, p)| *p).collect::<Vec<_>>();
            dataset::weighted_pick(&values, &probs, &mut || rng.next_f64()).max(2)
        } else {
            text_of("hardwareConcurrency")
                .as_deref()
                .and_then(parse_number)
                .unwrap_or(8)
                .max(2)
        };
        let device_memory = {
            let rows = tables::device_memory_weights();
            let values = rows.iter().map(|(v, _)| *v).collect::<Vec<_>>();
            let probs = rows.iter().map(|(_, p)| *p).collect::<Vec<_>>();
            let sampled_memory = dataset::weighted_pick(&values, &probs, &mut || rng.next_f64());
            if naive {
                sampled_memory
            } else {
                text_of("deviceMemory")
                    .as_deref()
                    .and_then(parse_number)
                    .map(|m| {
                        if m >= 16 {
                            16
                        } else if m >= 8 {
                            8
                        } else {
                            4
                        }
                    })
                    .unwrap_or(sampled_memory)
            }
        };

        let webgl_data = if naive {
            let rows = tables::webgl_samples();
            let values = rows.iter().map(|s| s.index).collect::<Vec<_>>();
            let probs = rows
                .iter()
                .map(|s| s.weight.max(1) as f64)
                .collect::<Vec<_>>();
            let pick = dataset::weighted_pick(&values, &probs, &mut || rng.next_f64());
            rows.iter()
                .find(|s| s.index == pick)
                .cloned()
                .map(|s| WebGlProfile {
                    vendor: s.vendor,
                    renderer: s.renderer,
                    version: s.version,
                    extensions: s.extensions,
                    params: s.params,
                })
        } else {
            let webgl_index = greedy("webgl").unwrap_or(0);
            let webgl_node = net.node("webgl");
            webgl_node
                .and_then(|n| n.webgl(webgl_index))
                .cloned()
                .map(|s| WebGlProfile {
                    vendor: s.vendor,
                    renderer: s.renderer,
                    version: s.version,
                    extensions: s.extensions,
                    params: s.params,
                })
        }
        .ok_or_else(|| "webgl sample table is empty".to_string())?;
        let webgl_params = webgl_data.params.clone();
        let unmasked_vendor = webgl_params
            .get("UNMASKED_VENDOR_WEBGL")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| webgl_data.vendor.clone());
        let unmasked_renderer = webgl_params
            .get("UNMASKED_RENDERER_WEBGL")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| webgl_data.renderer.clone());
        let extensions = if webgl_data.extensions.is_empty() {
            WEBGL_EXTENSIONS.iter().map(|e| e.to_string()).collect()
        } else {
            webgl_data.extensions.clone()
        };

        let do_not_track = text_of("doNotTrack").and_then(|v| {
            if v == "*MISSING_VALUE*" || v.is_empty() {
                None
            } else {
                Some(v)
            }
        });
        let navigator_vendor = text_of("vendor").unwrap_or_else(|| "Google Inc.".to_string());

        let wow64 = if os_name == "windows" {
            Some("?0".to_string())
        } else {
            None
        };

        let hour_cycle = match locale_region.as_str() {
            "US" | "CA" | "AU" | "NZ" | "PH" | "IN" => "h12",
            _ => "h23",
        }
        .to_string();
        let mime_types = CHROME_MIME_TYPES
            .iter()
            .map(|(mime, suffixes, description)| MimeTypeProfile {
                mime_type: (*mime).to_string(),
                suffixes: (*suffixes).to_string(),
                description: (*description).to_string(),
            })
            .collect::<Vec<_>>();
        let plugins = CHROME_PLUGINS
            .iter()
            .map(|(name, filename, description)| PluginProfile {
                name: (*name).to_string(),
                filename: (*filename).to_string(),
                description: (*description).to_string(),
                mime_types: mime_types.clone(),
            })
            .collect::<Vec<_>>();

        let audio_fingerprint = {
            let table = tables::audio_table();
            // macOS has no separate AudioContext measurement in the repo; it
            // reuses the measured Chrome desktop samples (windows).
            let rows = table
                .os
                .get(&os_name)
                .or_else(|| table.os.get("windows"))
                .map(|entry| entry.audio.samples.clone())
                .unwrap_or_default();
            if rows.is_empty() {
                0.0
            } else {
                let indices = (0..rows.len() as u32).collect::<Vec<_>>();
                let weights = rows
                    .iter()
                    .map(|s| s.weight.max(1) as f64)
                    .collect::<Vec<_>>();
                let pick =
                    dataset::weighted_pick(&indices, &weights, &mut || rng.next_f64()) as usize;
                rows[pick].value
            }
        };

        let speech_voices = speech_voices_for(&os_name);

        let profile = DeviceProfile {
            seed: public_seed,
            os: os_name.clone(),
            ua,
            sec_ch_ua,
            sec_ch_ua_mobile: "?0".to_string(),
            sec_ch_ua_platform: quoted_platform,
            sec_ch_ua_platform_version: format!("\"{platform_version}\""),
            sec_ch_ua_arch: format!("\"{arch}\""),
            sec_ch_ua_bitness: format!("\"{bitness}\""),
            sec_ch_ua_model: "\"\"".to_string(),
            sec_ch_ua_full_version: format!("\"{full_version}\""),
            sec_ch_ua_full_version_list,
            sec_ch_ua_form_factors: "\"Desktop\"".to_string(),
            sec_ch_ua_wow64: wow64,
            sec_ch_prefers_color_scheme,
            sec_ch_prefers_reduced_motion,
            sec_ch_prefers_reduced_data,
            sec_ch_prefers_reduced_transparency,
            platform,
            hw_concurrency,
            device_memory,
            screen,
            timezone: timezone.clone(),
            locale: locale.clone(),
            languages,
            fonts,
            canvas_seed: 1 + rng.below(2_147_483_647) as u32,
            audio_seed: 1 + rng.below(2_147_483_647) as u32,
            webgl: WebGlProfile {
                vendor: unmasked_vendor,
                renderer: unmasked_renderer,
                version: webgl_data.version.clone(),
                extensions,
                params: webgl_params,
            },
            do_not_track,
            chrome_major: major,
            navigator_vendor,
            connection: ConnectionProfile {
                effective_type: "4g".to_string(),
                downlink: 10.0,
                rtt: 50,
                save_data: false,
            },
            permissions: PermissionsProfile {
                geolocation: "prompt".to_string(),
                notifications: "prompt".to_string(),
                camera: "prompt".to_string(),
                microphone: "prompt".to_string(),
                clipboard_read: "prompt".to_string(),
            },
            media_devices: MediaDevicesProfile {
                audioinput: 2,
                audiooutput: 1,
                videoinput: 1,
                labels_hidden: true,
            },
            storage: StorageProfile {
                quota_mb: 10240,
                usage: 0,
                persisted: false,
            },
            intl: IntlProfile {
                locale,
                calendar: "gregory".to_string(),
                numbering_system: "latn".to_string(),
                hour_cycle,
                collation: "default".to_string(),
                time_zone: timezone,
            },
            plugins,
            mime_types,
            battery: BatteryProfile {
                charging: true,
                charging_time: 0.0,
                discharging_time: None,
                level: 1.0,
            },
            speech_voices,
            audio_fingerprint,
            coherence_score: 1.0,
        };
        Ok(profile)
    }

    /// Coherence score of the profile in `[0, 1]`. Starts at 1.0 and subtracts
    /// a fixed penalty for every cross-assembled detail (OS/UA mismatch, a GPU
    /// family that does not exist on the OS, a font set from another OS, a
    /// timezone contradicting the locale, and so on). A score below
    /// [`MIN_COHERENCE_SCORE`] means the machine could not exist.
    pub fn coherence_score(&self) -> f64 {
        let mut score = 1.0f64;
        let os = self.os.as_str();
        let marker = match os {
            "windows" => "Windows NT",
            "macos" => "Macintosh",
            _ => "X11; Linux",
        };
        if dataset::os_of_user_agent(&self.ua) != os || !self.ua.contains(marker) {
            score -= 0.45;
        }
        if !self
            .ua
            .contains(&format!("Chrome/{}.0.0.0 Safari/537.36", self.chrome_major))
        {
            score -= 0.2;
        }
        if !CHROME_VERSIONS.iter().any(|(v, _)| *v == self.chrome_major) {
            score -= 0.15;
        }
        if self.platform != expected_platform(os) {
            score -= 0.2;
        }
        if self.sec_ch_ua_platform != format!("\"{}\"", ua_platform_value(os)) {
            score -= 0.2;
        }
        let family = gpu_family_of(&self.webgl.renderer, &self.webgl.vendor);
        match os {
            "macos" => {
                if !matches!(family, Some("Apple") | Some("Intel")) {
                    score -= 0.4;
                }
            }
            _ => {
                if matches!(family, Some("Apple")) {
                    score -= 0.4;
                }
                if self.webgl.renderer.contains("Metal") {
                    score -= 0.25;
                }
                if matches!(family, Some("Software")) && os != "linux" && os != "windows" {
                    score -= 0.3;
                }
            }
        }
        if self.webgl.renderer.contains("Direct3D") && os != "windows" {
            score -= 0.3;
        }
        if self.webgl.renderer.contains("OpenGL") && os == "macos" {
            score -= 0.15;
        }
        if self.screen.w == 0
            || self.screen.h == 0
            || self.screen.avail_w > self.screen.w
            || self.screen.avail_h > self.screen.h
        {
            score -= 0.2;
        }
        if os == "macos" {
            if self.screen.dpr < 2.0 && self.screen.w >= 1440 {
                score -= 0.12;
            }
            if !matches!(self.screen.avail_top, 0 | 25 | 33 | 37) {
                score -= 0.06;
            }
        } else if os == "windows" {
            if !matches!(self.screen.dpr, 1.0 | 1.25 | 1.5) {
                score -= 0.12;
            }
            if !matches!(self.screen.avail_top, 0 | 30 | 33 | 40 | 48) {
                score -= 0.06;
            }
        } else if !matches!(self.screen.dpr, 1.0 | 1.25 | 1.5 | 2.0) {
            score -= 0.1;
        }
        let locale_region = self.locale.rsplit('-').next().unwrap_or("US");
        if !timezone_plausible(&self.timezone, locale_region, &self.locale) {
            score -= 0.35;
        }
        let fonts_ok = tables::font_table()
            .os
            .get(os)
            .map(|table| {
                self.fonts
                    .iter()
                    .all(|font| table.frequency.contains_key(font))
            })
            .unwrap_or(false);
        if !fonts_ok {
            score -= 0.25;
        }
        if !matches!(self.device_memory, 4 | 8 | 16) {
            score -= 0.2;
        }
        if os == "macos" && self.device_memory == 4 {
            score -= 0.08;
        }
        let hw_rows = tables::hardware_concurrency_weights();
        if !hw_rows.is_empty() && !hw_rows.iter().any(|(v, _)| *v == self.hw_concurrency) {
            score -= 0.12;
        }
        if self.plugins.len() != CHROME_PLUGINS.len() {
            score -= 0.15;
        }
        if self.mime_types.len() != CHROME_MIME_TYPES.len() {
            score -= 0.05;
        }
        if self.speech_voices.is_empty() {
            score -= 0.1;
        }
        if !self.battery.charging || self.battery.level < 0.0 || self.battery.level > 1.0 {
            score -= 0.08;
        }
        if self.connection.downlink <= 0.0
            || self.connection.rtt == 0
            || self.connection.effective_type.is_empty()
        {
            score -= 0.06;
        }
        if self.intl.locale != self.locale || self.intl.time_zone != self.timezone {
            score -= 0.08;
        }
        if self.webgl.params.is_empty() || self.webgl.extensions.is_empty() {
            score -= 0.15;
        }
        if self.audio_fingerprint <= 0.0 {
            score -= 0.05;
        }
        score.clamp(0.0, 1.0)
    }

    /// Verify the profile is internally coherent: the UA, platform, hints,
    /// screen, locale/timezone, fonts and WebGL entry all belong to the same
    /// machine.
    pub fn validate(&self) -> Result<(), String> {
        let mut problems = Vec::new();
        if !matches!(self.os.as_str(), "windows" | "macos" | "linux") {
            problems.push(format!("unknown os {:?}", self.os));
        }
        let expected_marker = match self.os.as_str() {
            "windows" => "Windows NT",
            "macos" => "Macintosh",
            _ => "X11; Linux",
        };
        if !self.ua.contains(expected_marker) {
            problems.push("ua does not belong to the os".to_string());
        }
        if dataset::os_of_user_agent(&self.ua) != self.os {
            problems.push("ua os disagrees with profile os".to_string());
        }
        if !self
            .ua
            .contains(&format!("Chrome/{}.0.0.0 Safari/537.36", self.chrome_major))
        {
            problems.push("ua chrome major does not match chrome_major".to_string());
        }
        if !CHROME_VERSIONS.iter().any(|(v, _)| *v == self.chrome_major) {
            problems.push("chrome_major outside the supported Chrome releases".to_string());
        }
        let expected_platform = match self.os.as_str() {
            "windows" => "Win32",
            "macos" => "MacIntel",
            _ => "Linux x86_64",
        };
        if self.platform != expected_platform {
            problems.push("platform does not belong to the os".to_string());
        }
        if self.sec_ch_ua_mobile != "?0" {
            problems.push("sec_ch_ua_mobile must be ?0 for desktop profiles".to_string());
        }
        let expected_ch_platform = format!("\"{}\"", ua_platform_value(&self.os));
        if self.sec_ch_ua_platform != expected_ch_platform {
            problems.push("sec_ch_ua_platform does not belong to the os".to_string());
        }
        let brands = brand_entries(self.chrome_major);
        let brand_versions = brands.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>();
        if self.sec_ch_ua != brand_list(&brands, &brand_versions) {
            problems.push("sec_ch_ua does not match the UA chrome major".to_string());
        }
        let full_version = self.sec_ch_ua_full_version.trim_matches('"').to_string();
        if !full_version.starts_with(&format!("{}.0.", self.chrome_major)) {
            problems.push("sec_ch_ua_full_version does not match the UA chrome major".to_string());
        }
        let full_versions = brands
            .iter()
            .map(|(brand, version)| {
                if brand == "Chromium" || brand == "Google Chrome" {
                    full_version.clone()
                } else {
                    format!("{version}.0.0.0")
                }
            })
            .collect::<Vec<_>>();
        if self.sec_ch_ua_full_version_list != brand_list(&brands, &full_versions) {
            problems.push("sec_ch_ua_full_version_list does not match the brands".to_string());
        }
        let wow64_expected = self.os == "windows";
        if self.sec_ch_ua_wow64.is_some() != wow64_expected {
            problems.push("sec_ch_ua_wow64 presence does not match the os".to_string());
        }
        if self.sec_ch_ua_arch != "\"x86\"" && self.sec_ch_ua_arch != "\"arm\"" {
            problems.push("sec_ch_ua_arch must be x86 or arm".to_string());
        }
        if self.os != "macos" && self.sec_ch_ua_arch != "\"x86\"" {
            problems.push("non-mac profiles must be x86".to_string());
        }
        if self.sec_ch_ua_bitness != "\"64\"" {
            problems.push("sec_ch_ua_bitness must be 64".to_string());
        }
        if self.sec_ch_ua_model != "\"\"" {
            problems.push("sec_ch_ua_model must be empty for desktop profiles".to_string());
        }
        if self.sec_ch_ua_form_factors != "\"Desktop\"" {
            problems.push("sec_ch_ua_form_factors must be Desktop".to_string());
        }
        for (field, expected) in [
            (&self.sec_ch_prefers_color_scheme, PREFERS_HINTS[0].1),
            (&self.sec_ch_prefers_reduced_motion, PREFERS_HINTS[1].1),
            (&self.sec_ch_prefers_reduced_data, PREFERS_HINTS[2].1),
            (
                &self.sec_ch_prefers_reduced_transparency,
                PREFERS_HINTS[3].1,
            ),
        ] {
            if field != expected {
                problems.push("sec_ch_prefers_* does not match the prefers hint table".to_string());
            }
        }
        if !self.sec_ch_ua_platform_version.starts_with('"')
            || !self.sec_ch_ua_platform_version.ends_with('"')
        {
            problems.push("sec_ch_ua_platform_version must be quoted".to_string());
        }

        if self.hw_concurrency == 0 || self.hw_concurrency > 256 {
            problems.push("hw_concurrency out of range".to_string());
        }
        if !matches!(self.device_memory, 4 | 8 | 16) {
            problems.push("device_memory must be 4, 8 or 16".to_string());
        }
        if self.screen.w == 0
            || self.screen.h == 0
            || self.screen.avail_w > self.screen.w
            || self.screen.avail_h > self.screen.h
            || self.screen.avail_h == 0
            || !matches!(self.screen.depth, 24 | 30)
            || self.screen.pixel_depth != self.screen.depth
            || self.screen.dpr <= 0.0
            || self.screen.dpr > 4.0
        {
            problems.push(format!(
                "screen dimensions are incoherent: {:?}",
                self.screen
            ));
        }
        if !self.languages.iter().any(|l| l == &self.locale)
            && !self.locale.is_empty()
            && self.languages.is_empty()
        {
            problems.push("languages must not be empty".to_string());
        }
        if self.languages.is_empty() {
            problems.push("languages empty".to_string());
        }
        let country = self.locale.rsplit('-').next().unwrap_or("US").to_string();
        if self.timezone.is_empty() || !timezone_plausible(&self.timezone, &country, &self.locale) {
            problems.push("timezone does not belong to the locale".to_string());
        }
        if self.fonts.is_empty() {
            problems.push("fonts empty".to_string());
        }
        let mut seen = std::collections::HashSet::new();
        if self.fonts.iter().any(|f| !seen.insert(f)) {
            problems.push("fonts contain duplicates".to_string());
        }
        if !(1..=2_147_483_647).contains(&self.canvas_seed)
            || !(1..=2_147_483_647).contains(&self.audio_seed)
        {
            problems.push("canvas/audio seeds must be positive 31-bit integers".to_string());
        }
        if !self.webgl.renderer.starts_with("ANGLE (")
            && !self.webgl.renderer.contains("Apple")
            && !self.webgl.renderer.contains("Intel")
            && !self.webgl.renderer.contains("AMD")
            && !self.webgl.renderer.contains("NVIDIA")
            && !self.webgl.renderer.contains("llvmpipe")
            && !self.webgl.renderer.contains("SwiftShader")
        {
            problems.push("webgl renderer is not a real GPU renderer".to_string());
        }
        if webgl_vendor_family(&self.webgl.vendor).is_none() {
            problems.push("webgl vendor is not a known GPU vendor".to_string());
        }
        if self.webgl.extensions.is_empty() {
            problems.push("webgl extensions empty".to_string());
        }
        if self.webgl.params.is_empty() {
            problems.push("webgl params empty".to_string());
        }
        if let Some(dnt) = &self.do_not_track {
            if dnt != "1" && dnt != "0" {
                problems.push("do_not_track must be null, 1 or 0".to_string());
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems.join("; "))
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("DeviceProfile serializes")
    }

    pub fn to_pretty_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("DeviceProfile serializes")
    }

    /// Python-side shape consumed by FastInk's existing `device_profile.py`
    /// identity builder: same keys as the Python generator.
    pub fn to_compat_json(&self) -> String {
        let mut hints = serde_json::Map::new();
        hints.insert("Sec-CH-UA".into(), Value::String(self.sec_ch_ua.clone()));
        hints.insert(
            "Sec-CH-UA-Mobile".into(),
            Value::String(self.sec_ch_ua_mobile.clone()),
        );
        hints.insert(
            "Sec-CH-UA-Platform".into(),
            Value::String(self.sec_ch_ua_platform.clone()),
        );
        hints.insert(
            "Sec-CH-UA-Platform-Version".into(),
            Value::String(self.sec_ch_ua_platform_version.clone()),
        );
        hints.insert(
            "Sec-CH-UA-Arch".into(),
            Value::String(self.sec_ch_ua_arch.clone()),
        );
        hints.insert(
            "Sec-CH-UA-Bitness".into(),
            Value::String(self.sec_ch_ua_bitness.clone()),
        );
        hints.insert(
            "Sec-CH-UA-Model".into(),
            Value::String(self.sec_ch_ua_model.clone()),
        );
        hints.insert(
            "Sec-CH-UA-Full-Version".into(),
            Value::String(self.sec_ch_ua_full_version.clone()),
        );
        hints.insert(
            "Sec-CH-UA-Full-Version-List".into(),
            Value::String(self.sec_ch_ua_full_version_list.clone()),
        );
        hints.insert(
            "Sec-CH-UA-Form-Factors".into(),
            Value::String(self.sec_ch_ua_form_factors.clone()),
        );
        if let Some(wow64) = &self.sec_ch_ua_wow64 {
            hints.insert("Sec-CH-UA-WoW64".into(), Value::String(wow64.clone()));
        }
        for (key, value) in [
            (
                "Sec-CH-Prefers-Color-Scheme",
                &self.sec_ch_prefers_color_scheme,
            ),
            (
                "Sec-CH-Prefers-Reduced-Motion",
                &self.sec_ch_prefers_reduced_motion,
            ),
            (
                "Sec-CH-Prefers-Reduced-Data",
                &self.sec_ch_prefers_reduced_data,
            ),
            (
                "Sec-CH-Prefers-Reduced-Transparency",
                &self.sec_ch_prefers_reduced_transparency,
            ),
        ] {
            hints.insert(key.into(), Value::String(value.clone()));
        }
        let screen = serde_json::json!({
            "width": self.screen.w,
            "height": self.screen.h,
            "availWidth": self.screen.avail_w,
            "availHeight": self.screen.avail_h,
            "availLeft": self.screen.avail_left,
            "availTop": self.screen.avail_top,
            "left": self.screen.left,
            "top": self.screen.top,
            "colorDepth": if self.screen.depth == 30 { 24 } else { self.screen.depth },
            "pixelDepth": if self.screen.depth == 30 { 24 } else { self.screen.pixel_depth },
            "dpr": self.screen.dpr,
        });
        let value = serde_json::json!({
            "os": self.os,
            "ua": self.ua,
            "ua_client_hints": Value::Object(hints),
            "platform": self.platform,
            "hardware_concurrency": self.hw_concurrency,
            "device_memory": self.device_memory,
            "screen": screen,
            "timezone": self.timezone,
            "locale": self.locale,
            "languages": self.languages,
            "fonts": self.fonts,
            "webgl_vendor": self.webgl.vendor,
            "webgl_renderer": self.webgl.renderer,
            "webgl_extensions": self.webgl.extensions,
            "canvas_noise_seed": self.canvas_seed,
            "audio_noise_seed": self.audio_seed,
            "do_not_track": self.do_not_track,
            "connection": self.connection,
            "permissions": self.permissions,
            "media_devices": self.media_devices,
            "storage": self.storage,
            "intl": self.intl,
            "plugins": self.plugins,
            "mime_types": self.mime_types,
            "battery": self.battery,
            "speech_voices": self.speech_voices,
            "audio_fingerprint": self.audio_fingerprint,
            "coherence_score": self.coherence_score,
        });
        serde_json::to_string(&value).expect("compat profile serializes")
    }
}

/// Country/region pool used for the zone tables (kept in sync with
/// `zones_for_country`).
const ALL_REGIONS: &[&str] = &[
    "US", "CA", "AU", "BR", "CN", "TW", "HK", "IN", "JP", "KR", "SG", "NZ", "MY", "ID", "PH", "TH",
    "VN", "RU", "UA", "TR", "IL", "AE", "EG", "MA", "DZ", "TN", "KE", "NG", "PK", "BD", "KZ", "GE",
    "BY", "GB", "IE", "DE", "FR", "ES", "PT", "IT", "NL", "BE", "CH", "AT", "SE", "NO", "FI", "PL",
    "CZ", "HU", "RO", "SK", "SI", "LT", "EE", "MX", "CL", "CO", "AR",
];

/// Deterministic sub-seed: attempt 0 is the seed itself, later attempts mix in
/// the attempt index so the coherence gate can redraw without biasing the
/// output across seeds.
fn mix_seed(seed: u64, attempt: u64) -> u64 {
    if attempt == 0 {
        return seed;
    }
    let mut state = seed ^ attempt.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA076_1D64_78BD_642F;
    state = (state ^ (state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    state = (state ^ (state >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    state ^ (state >> 31)
}

fn node_len(node: &dataset::Node) -> usize {
    match &node.values {
        dataset::NodeValues::Text(values) => values.len(),
        dataset::NodeValues::WebGl(values) => values.len(),
    }
}

fn expected_platform(os: &str) -> &'static str {
    match os {
        "windows" => "Win32",
        "macos" => "MacIntel",
        _ => "Linux x86_64",
    }
}

fn gpu_family_of(renderer: &str, vendor: &str) -> Option<&'static str> {
    let joined = format!("{vendor} {renderer}");
    if joined.contains("llvmpipe") || joined.contains("SwiftShader") || joined.contains("Mesa") {
        return Some("Software");
    }
    for family in ["Apple", "Intel", "NVIDIA", "AMD", "Microsoft"] {
        if joined.contains(family) {
            return Some(family);
        }
    }
    None
}

fn matches_platform(platform: &str, os: &str) -> bool {
    match os {
        "windows" => platform == "Win32",
        "macos" => platform == "MacIntel",
        _ => platform == "Linux x86_64",
    }
}

fn webgl_vendor_family(vendor: &str) -> Option<&'static str> {
    if vendor.contains("Mesa") || vendor.contains("llvmpipe") || vendor.contains("SwiftShader") {
        Some("Software")
    } else if vendor.contains("Google Inc. (Apple)") || vendor == "Apple Inc." || vendor == "Apple"
    {
        Some("Apple")
    } else if vendor.contains("Google Inc. (Intel") || vendor.contains("Intel") {
        Some("Intel")
    } else if vendor.contains("Google Inc. (NVIDIA") || vendor.contains("NVIDIA") {
        Some("NVIDIA")
    } else if vendor.contains("Google Inc. (AMD") || vendor.contains("AMD") {
        Some("AMD")
    } else if vendor.contains("Google Inc. (Microsoft") {
        Some("Microsoft")
    } else {
        None
    }
}

fn timezone_plausible(timezone: &str, country: &str, _locale: &str) -> bool {
    let zones = zones_for_country(country);
    if !zones.is_empty() {
        return zones.contains(&timezone);
    }
    // Locale without a two-letter region (for example `es-419`): accept any
    // zone from the shipping pool.
    const REGIONS: &[&str] = &[
        "US", "CA", "AU", "BR", "CN", "TW", "HK", "IN", "JP", "KR", "SG", "NZ", "MY", "ID", "PH",
        "TH", "VN", "RU", "UA", "TR", "IL", "AE", "EG", "MA", "DZ", "TN", "KE", "NG", "PK", "BD",
        "KZ", "GE", "BY", "GB", "IE", "DE", "FR", "ES", "PT", "IT", "NL", "BE", "CH", "AT", "SE",
        "NO", "FI", "PL", "CZ", "HU", "RO", "SK", "SI", "LT", "EE", "MX", "CL", "CO", "AR",
    ];
    REGIONS
        .iter()
        .any(|region| zones_for_country(region).contains(&timezone))
}

/// Convenience wrapper for callers that want JSON in one step.
pub fn generate_json(seed: u64, os: Option<&str>) -> Result<String, String> {
    DeviceProfile::from_seed(seed, os).map(|p| p.to_json())
}

#[cfg(test)]
mod wire_claim_tests {
    use super::*;

    #[test]
    fn wire_claim_matches_the_profile_fields() {
        for seed in 1..=10u64 {
            let profile = DeviceProfile::from_seed(seed, None).expect("coherent profile");
            let claim = wire_claim(&profile);
            assert_eq!(claim.user_agent, profile.ua);
            assert_eq!(claim.chrome_major, profile.chrome_major);
            assert_eq!(claim.hint("Sec-CH-UA"), profile.sec_ch_ua);
            assert_eq!(claim.hint("Sec-CH-UA-Platform"), profile.sec_ch_ua_platform);
            assert_eq!(claim.hint("Sec-CH-Prefers-Color-Scheme"), "\"dark\"");
            assert_eq!(
                claim.hint("Sec-CH-Prefers-Reduced-Motion"),
                "\"no-preference\""
            );
            assert!(claim.user_agent.contains(&format!(
                "Chrome/{}.0.0.0 Safari/537.36",
                claim.chrome_major
            )));
        }
    }

    #[test]
    fn wire_claim_covers_every_claimed_chrome_major() {
        let template = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/100.0.0.0 Safari/537.36";
        for major in 143..=148u32 {
            let claim =
                WireClaim::generate(template, "windows", major, 7512, 100, "15.0.0", "x86", "64");
            assert!(claim
                .user_agent
                .contains(&format!("Chrome/{major}.0.0.0 Safari/537.36")));
            assert!(claim
                .hint("Sec-CH-UA")
                .contains(&format!("\"Google Chrome\";v=\"{major}\"")));
            assert_eq!(claim.hint("Sec-CH-UA-Platform"), "\"Windows\"");
            assert_eq!(claim.hint("Sec-CH-UA-WoW64"), "?0");
            assert_eq!(claim.hint("Sec-CH-Prefers-Color-Scheme"), "\"dark\"");
        }
    }
}
