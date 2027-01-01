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
pub mod noise;
#[cfg(feature = "v8-bindings")]
pub mod native_bindings;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use dataset::dataset;

pub const CHROME_VERSIONS: &[(u32, u32)] = &[(143, 10), (144, 18), (145, 28), (146, 26), (147, 18)];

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
    "Arial", "Arial Black", "Bahnschrift", "Calibri", "Cambria", "Cambria Math",
    "Candara", "Comic Sans MS", "Consolas", "Constantia", "Corbel", "Courier New",
    "Ebrima", "Franklin Gothic Medium", "Gabriola", "Gadugi", "Georgia",
    "Impact", "Ink Free", "Javanese Text", "Leelawadee UI", "Lucida Console",
    "Lucida Sans Unicode", "Microsoft Himalaya", "Microsoft Yi Baiti",
    "Mongolian Baiti", "MV Boli", "Myanmar Text", "Nirmala UI", "Palatino Linotype",
    "Segoe Print", "Segoe Script", "Segoe UI", "Sitka", "Sylfaen", "Symbol",
    "Tahoma", "Times New Roman", "Trebuchet MS", "Verdana", "Webdings", "Wingdings",
];
const MACOS_FONTS: &[&str] = &[
    "American Typewriter", "Andale Mono", "Apple Braille", "Apple Color Emoji",
    "Arial", "Arial Black", "Arial Hebrew", "Arial Unicode MS", "Avenir",
    "Avenir Next", "Baskerville", "Chalkboard", "Cochin", "Comic Sans MS",
    "Copperplate", "Courier", "Courier New", "Didot", "Futura", "Geneva",
    "Georgia", "Helvetica", "Helvetica Neue", "Herculanum", "Hiragino Sans",
    "Impact", "Lucida Grande", "Menlo", "Monaco", "Optima", "Palatino", "Papyrus",
    "SF Pro Text", "Skia", "Snell Roundhand", "Tahoma", "Times", "Times New Roman",
    "Trebuchet MS", "Verdana", "Zapfino",
];
const LINUX_FONTS: &[&str] = &[
    "Arial", "Cantarell", "DejaVu Sans", "DejaVu Sans Mono", "DejaVu Serif",
    "FreeMono", "FreeSans", "FreeSerif", "Liberation Mono", "Liberation Sans",
    "Liberation Serif", "Noto Color Emoji", "Noto Mono", "Noto Sans", "Noto Serif",
    "Open Sans", "Roboto", "Ubuntu", "Ubuntu Condensed", "Ubuntu Mono",
    "Times New Roman", "Courier New", "Verdana", "Georgia",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenProfile {
    pub w: u32,
    pub h: u32,
    pub avail_w: u32,
    pub avail_h: u32,
    pub depth: u32,
    pub pixel_depth: u32,
    pub dpr: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebGlProfile {
    pub vendor: String,
    pub renderer: String,
    pub version: String,
    pub extensions: Vec<String>,
    pub params: BTreeMap<String, Value>,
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
        "macos" => &[(15, 2, 0, 35), (14, 5, 0, 35), (13, 6, 0, 20), (15, 0, 0, 10)],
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
        "US" => &["America/New_York", "America/Chicago", "America/Denver", "America/Los_Angeles"],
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
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    if end == 0 {
        return ua.to_string();
    }
    format!("{}{}{}", &ua[..digits_start], major, &rest[end..])
}

impl DeviceProfile {
    /// Draw the complete, coherent profile for one seed. `os` optionally pins
    /// the operating system ("windows", "macos", "linux").
    pub fn from_seed(seed: u64, os: Option<&str>) -> Result<DeviceProfile, String> {
        if let Some(want) = os {
            if !matches!(want, "windows" | "macos" | "linux") {
                return Err(format!("unknown os profile {want:?}"));
            }
        }
        let net = dataset();
        let mut rng = Rng::new(seed);
        let candidates = net.ua_candidates(os);
        if candidates.is_empty() {
            return Err(format!("no user agent candidates for os {os:?}"));
        }
        let ua_values = candidates.iter().map(|(_, p)| *p).collect::<Vec<_>>();
        let ua_indices = candidates.iter().map(|(i, _)| *i as u32).collect::<Vec<_>>();
        let ua_index = dataset::weighted_pick(&ua_indices, &ua_values, &mut || rng.next_f64()) as usize;
        let sampled = net.sample(|| rng.next_f64(), ua_index);

        let ua_original = net
            .node("userAgent")
            .and_then(|n| n.text(ua_index as u32))
            .ok_or_else(|| "user agent node missing".to_string())?
            .to_string();
        let os_name = dataset::os_of_user_agent(&ua_original).to_string();

        let major = weighted(CHROME_VERSIONS, &mut rng);
        let ua = replace_chrome_major(&ua_original, major);

        let greedy = |name: &str| -> Option<u32> { sampled.get(name).copied() };
        let text_of = |name: &str| -> Option<String> {
            let idx = greedy(name)?;
            net.node(name).and_then(|n| n.text(idx)).map(str::to_string)
        };

        let platform = text_of("platform").filter(|p| matches_platform(p, &os_name)).unwrap_or_else(|| {
            match os_name.as_str() {
                "windows" => "Win32",
                "macos" => "MacIntel",
                _ => "Linux x86_64",
            }
            .to_string()
        });

        let mut arch = text_of("cpu.arch")
            .filter(|a| a == "x86" || a == "arm")
            .unwrap_or_else(|| if os_name == "macos" { "arm".to_string() } else { "x86".to_string() });
        if os_name != "macos" {
            arch = "x86".to_string();
        }
        let bitness = "64".to_string();

        let platform_version = pick_platform_version(&os_name, &mut rng);
        let build = 7000 + rng.below(800) as u32;
        let patch = 10 + rng.below(220) as u32;
        let full_version = format!("{major}.0.{build}.{patch}");

        let brands = brand_entries(major);
        let brand_versions = brands.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>();
        let sec_ch_ua = brand_list(&brands, &brand_versions);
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
        let sec_ch_ua_full_version_list = brand_list(&brands, &full_versions);
        let quoted_platform = format!("\"{}\"", ua_platform_value(&os_name));

        let screen_val = text_of("screen")
            .as_deref()
            .and_then(strip_stringified)
            .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
            .unwrap_or_else(|| serde_json::json!({}));
        let screen = ScreenProfile {
            w: screen_val.get("width").and_then(Value::as_u64).unwrap_or(1920) as u32,
            h: screen_val.get("height").and_then(Value::as_u64).unwrap_or(1080) as u32,
            avail_w: screen_val.get("availWidth").and_then(Value::as_u64).unwrap_or(1920) as u32,
            avail_h: screen_val.get("availHeight").and_then(Value::as_u64).unwrap_or(1040) as u32,
            depth: screen_val.get("colorDepth").and_then(Value::as_u64).unwrap_or(24) as u32,
            pixel_depth: screen_val.get("pixelDepth").and_then(Value::as_u64).unwrap_or(24) as u32,
            dpr: screen_val.get("devicePixelRatio").and_then(Value::as_f64).unwrap_or(1.0),
        };

        let languages = text_of("navigator.languages")
            .as_deref()
            .and_then(parse_string_list)
            .filter(|list| !list.is_empty())
            .unwrap_or_else(|| vec!["en-US".to_string()]);

        let locale = text_of("intl.locale")
            .as_deref()
            .and_then(normalize_locale)
            .or_else(|| languages.first().cloned())
            .map(|raw| normalize_locale(&raw).unwrap_or(raw))
            .unwrap_or_else(|| "en-US".to_string());

        let locale_region = locale.rsplit('-').next().unwrap_or("US").to_string();
        let country = if !zones_for_country(&locale_region).is_empty() {
            locale_region
        } else {
            text_of("location.country")
                .filter(|c| !zones_for_country(c).is_empty())
                .unwrap_or_else(|| "US".to_string())
        };
        let timezone = timezone_for(&country, &locale, &mut rng);

        let mut fonts = text_of("fonts")
            .as_deref()
            .and_then(parse_string_list)
            .map(dedupe_fonts)
            .filter(|list| !list.is_empty())
            .unwrap_or_else(|| fallback_fonts(&os_name));

        if fonts.is_empty() {
            fonts = fallback_fonts(&os_name);
        }

        let hw_concurrency = text_of("hardwareConcurrency")
            .as_deref()
            .and_then(parse_number)
            .unwrap_or(8)
            .max(2);
        let device_memory = text_of("deviceMemory")
            .as_deref()
            .and_then(parse_number)
            .map(|m| m.min(8))
            .unwrap_or(8);

        let mut webgl_index = greedy("webgl").unwrap_or(0);
        let webgl_node = net.node("webgl");
        let mut webgl_data = webgl_node.and_then(|n| n.webgl(webgl_index)).cloned();
        if webgl_data.is_none() {
            for step in 1..8u32 {
                if let Some(data) = webgl_node.and_then(|n| n.webgl((webgl_index + step) % 183)) {
                    webgl_data = Some(data.clone());
                    webgl_index = (webgl_index + step) % 183;
                    break;
                }
            }
        }
        let webgl_data = webgl_data.ok_or_else(|| "webgl node has no data".to_string())?;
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
        let _ = webgl_index;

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
        let profile = DeviceProfile {
            seed,
            os: os_name,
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
            platform,
            hw_concurrency,
            device_memory,
            screen,
            timezone,
            locale,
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
        };
        profile.validate()?;
        Ok(profile)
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
        if !self.ua.contains(&format!("Chrome/{}.0.0.0 Safari/537.36", self.chrome_major)) {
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
        if !self.sec_ch_ua_platform_version.starts_with('"')
            || !self.sec_ch_ua_platform_version.ends_with('"')
        {
            problems.push("sec_ch_ua_platform_version must be quoted".to_string());
        }

        if self.hw_concurrency == 0 || self.hw_concurrency > 256 {
            problems.push("hw_concurrency out of range".to_string());
        }
        if self.device_memory != 4 && self.device_memory != 8 {
            problems.push("device_memory must be 4 or 8".to_string());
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
            problems.push(format!("screen dimensions are incoherent: {:?}", self.screen));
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
        hints.insert("Sec-CH-UA-Mobile".into(), Value::String(self.sec_ch_ua_mobile.clone()));
        hints.insert("Sec-CH-UA-Platform".into(), Value::String(self.sec_ch_ua_platform.clone()));
        hints.insert(
            "Sec-CH-UA-Platform-Version".into(),
            Value::String(self.sec_ch_ua_platform_version.clone()),
        );
        hints.insert("Sec-CH-UA-Arch".into(), Value::String(self.sec_ch_ua_arch.clone()));
        hints.insert("Sec-CH-UA-Bitness".into(), Value::String(self.sec_ch_ua_bitness.clone()));
        hints.insert("Sec-CH-UA-Model".into(), Value::String(self.sec_ch_ua_model.clone()));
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
        let screen = serde_json::json!({
            "width": self.screen.w,
            "height": self.screen.h,
            "availWidth": self.screen.avail_w,
            "availHeight": self.screen.avail_h,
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
        });
        serde_json::to_string(&value).expect("compat profile serializes")
    }
}

fn matches_platform(platform: &str, os: &str) -> bool {
    match os {
        "windows" => platform == "Win32",
        "macos" => platform == "MacIntel",
        _ => platform == "Linux x86_64",
    }
}

fn webgl_vendor_family(vendor: &str) -> Option<&'static str> {
    if vendor.contains("Google Inc. (Apple)") || vendor == "Apple Inc." || vendor == "Apple" {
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
        "US", "CA", "AU", "BR", "CN", "TW", "HK", "IN", "JP", "KR", "SG", "NZ",
        "MY", "ID", "PH", "TH", "VN", "RU", "UA", "TR", "IL", "AE", "EG", "MA",
        "DZ", "TN", "KE", "NG", "PK", "BD", "KZ", "GE", "BY", "GB", "IE", "DE",
        "FR", "ES", "PT", "IT", "NL", "BE", "CH", "AT", "SE", "NO", "FI", "PL",
        "CZ", "HU", "RO", "SK", "SI", "LT", "EE", "MX", "CL", "CO", "AR",
    ];
    REGIONS.iter().any(|region| zones_for_country(region).contains(&timezone))
}

/// Convenience wrapper for callers that want JSON in one step.
pub fn generate_json(seed: u64, os: Option<&str>) -> Result<String, String> {
    DeviceProfile::from_seed(seed, os).map(|p| p.to_json())
}
