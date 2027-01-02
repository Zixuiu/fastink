//! Map a `device-profile` device description straight onto browser_oxide's
//! `StealthProfile`. The device profile is the single source of truth for
//! identity, screen, locale, GPU and canvas/audio seeds; no extra random
//! sampling happens in this adapter.

use browser_oxide::stealth::presets;
use browser_oxide::stealth::StealthProfile;
use device_profile::DeviceProfile;

fn strip_quotes(value: &str) -> String {
    value.trim().trim_matches('"').to_string()
}

fn os_name(os: &str) -> &'static str {
    match os {
        "windows" => "Windows",
        "macos" => "macOS",
        _ => "Linux",
    }
}

fn os_version(dp: &DeviceProfile) -> String {
    let hint = strip_quotes(&dp.sec_ch_ua_platform_version);
    match dp.os.as_str() {
        "windows" => {
            if hint.is_empty() {
                "10.0".to_string()
            } else {
                hint
            }
        }
        _ if hint.is_empty() => "6.0".to_string(),
        _ => hint,
    }
}

fn app_version(ua: &str) -> String {
    ua.strip_prefix("Mozilla/").unwrap_or(ua).to_string()
}

fn browser_version(dp: &DeviceProfile) -> String {
    let full = strip_quotes(&dp.sec_ch_ua_full_version);
    if !full.is_empty() {
        return full;
    }
    format!("{}.0.0.0", dp.chrome_major)
}

fn gpu_profile(dp: &DeviceProfile, base: browser_oxide::stealth::gpu::GpuProfile) -> browser_oxide::stealth::gpu::GpuProfile {
    let mut gpu = base;
    if !dp.webgl.extensions.is_empty() {
        gpu.extensions = dp.webgl.extensions.clone();
    }
    if !dp.webgl.vendor.is_empty() {
        gpu.unmasked_vendor = dp.webgl.vendor.clone();
    }
    if !dp.webgl.renderer.is_empty() {
        gpu.unmasked_renderer = dp.webgl.renderer.clone();
    }
    if !dp.webgl.params.is_empty() {
        gpu.params = dp
            .webgl
            .params
            .iter()
            .filter_map(|(key, value)| key.parse::<u32>().ok().map(|id| (id, value.clone())))
            .collect();
    }
    gpu
}

fn media_devices(dp: &DeviceProfile) -> Vec<browser_oxide::stealth::profile::MediaDeviceInfo> {
    let mut devices = Vec::new();
    let mut push = |kind: &str, label: &str| {
        let index = devices.len() as u64;
        devices.push(browser_oxide::stealth::profile::MediaDeviceInfo {
            device_id: format!("{:016x}{:016x}", dp.seed, index),
            kind: kind.to_string(),
            label: label.to_string(),
            group_id: format!("{:016x}", dp.seed),
        });
    };
    let hidden = dp.media_devices.labels_hidden;
    for _ in 0..dp.media_devices.audioinput {
        push("audioinput", if hidden { "" } else { "Default - Microphone" });
    }
    for _ in 0..dp.media_devices.audiooutput {
        push("audiooutput", if hidden { "" } else { "Default - Speakers" });
    }
    for _ in 0..dp.media_devices.videoinput {
        push("videoinput", if hidden { "" } else { "Integrated Camera" });
    }
    devices
}

pub fn stealth_profile(dp: &DeviceProfile, proxy: Option<&str>) -> StealthProfile {
    let base = match dp.os.as_str() {
        "windows" => presets::chrome_148_windows(),
        "macos" => presets::chrome_148_macos(),
        _ => presets::chrome_148_linux(),
    };
    let screen = &dp.screen;
    let color_depth = if screen.depth == 30 { 30 } else { 24 };
    let gpu = gpu_profile(dp, base.gpu_profile.clone());
    let devices = media_devices(dp);
    StealthProfile {
        enforce_csp: true,
        user_agent: dp.ua.clone(),
        browser_name: "Chrome".to_string(),
        browser_version: browser_version(dp),
        os_name: os_name(&dp.os).to_string(),
        os_version: os_version(dp),
        platform: dp.platform.clone(),
        vendor: dp.navigator_vendor.clone(),
        vendor_sub: String::new(),
        product_sub: "20030107".to_string(),
        app_version: app_version(&dp.ua),

        screen_width: screen.w,
        screen_height: screen.h,
        screen_avail_width: screen.avail_w,
        screen_avail_height: screen.avail_h,
        screen_avail_top: screen.avail_top.max(0) as u32,
        screen_color_depth: color_depth,
        device_pixel_ratio: screen.dpr,
        cpu_cores: dp.hw_concurrency.min(255) as u8,
        device_memory: dp.device_memory.min(255) as u8,
        max_touch_points: 0,

        webgl_vendor: dp.webgl.vendor.clone(),
        webgl_renderer: dp.webgl.renderer.clone(),
        gpu_profile: gpu,

        language: dp.locale.clone(),
        languages: dp.languages.clone(),
        timezone: dp.timezone.clone(),

        cpu_architecture: strip_quotes(&dp.sec_ch_ua_arch),
        cpu_bitness: strip_quotes(&dp.sec_ch_ua_bitness),
        platform_version: strip_quotes(&dp.sec_ch_ua_platform_version),
        ua_model: strip_quotes(&dp.sec_ch_ua_model),
        ua_wow64: strip_quotes(&dp.sec_ch_ua_wow64.as_deref().unwrap_or_default()) == "?1",

        device_class: browser_oxide::stealth::DeviceClass::Desktop,
        tls_impersonate: "chrome_147".to_string(),
        connection_effective_type: dp.connection.effective_type.clone(),
        connection_rtt: dp.connection.rtt,
        connection_downlink: dp.connection.downlink,

        pdf_viewer_enabled: true,
        plugins_count: dp.plugins.len() as u32,
        mime_types_count: dp.mime_types.len() as u32,

        canvas_seed: dp.canvas_seed as u64,
        audio_seed: dp.audio_seed as u64,
        audio_sample_rate: base.audio_sample_rate,

        has_platform_authenticator: base.has_platform_authenticator,
        conditional_mediation: base.conditional_mediation,
        allow_http3: false,

        prefers_color_scheme: base.prefers_color_scheme.clone(),
        color_gamut: base.color_gamut.clone(),
        pointer_type: "fine".to_string(),
        hover_capability: "hover".to_string(),

        inner_width: screen.w,
        inner_height: screen.avail_h.min(screen.h).saturating_sub(72).max(1),
        outer_width: screen.w,
        outer_height: screen.h,

        proxy: proxy.map(str::to_string),
        media_devices: if devices.is_empty() {
            base.media_devices.clone()
        } else {
            devices
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_fields_come_from_device_profile() {
        let dp = DeviceProfile::from_seed(42, Some("windows")).expect("device profile");
        let profile = stealth_profile(&dp, Some("http://127.0.0.1:8080"));
        assert_eq!(profile.user_agent, dp.ua);
        assert_eq!(profile.platform, dp.platform);
        assert_eq!(profile.timezone, dp.timezone);
        assert_eq!(profile.languages, dp.languages);
        assert_eq!(profile.screen_width, dp.screen.w);
        assert_eq!(profile.screen_height, dp.screen.h);
        assert_eq!(profile.device_pixel_ratio, dp.screen.dpr);
        assert_eq!(profile.canvas_seed, dp.canvas_seed as u64);
        assert_eq!(profile.audio_seed, dp.audio_seed as u64);
        assert_eq!(profile.webgl_renderer, dp.webgl.renderer);
        assert_eq!(profile.proxy.as_deref(), Some("http://127.0.0.1:8080"));
        assert_eq!(profile.os_name, "Windows");
    }

    #[test]
    fn identical_seed_yields_identical_profile() {
        let a = DeviceProfile::from_seed(7, None).expect("device profile");
        let b = DeviceProfile::from_seed(7, None).expect("device profile");
        let pa = stealth_profile(&a, None);
        let pb = stealth_profile(&b, None);
        assert_eq!(serde_json::to_value(&pa).unwrap(), serde_json::to_value(&pb).unwrap());
    }
}
