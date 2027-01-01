use std::collections::{BTreeSet, HashSet};
use std::ffi::{CStr, CString};

use device_profile::ffi::{
    device_profile_compat_json_alloc, device_profile_json, device_profile_json_alloc,
    device_profile_string_free, device_profile_version,
};
use device_profile::DeviceProfile;
use serde_json::Value;

const EXPECTED_FIELDS: &[&str] = &[
    "seed",
    "os",
    "ua",
    "sec_ch_ua",
    "sec_ch_ua_mobile",
    "sec_ch_ua_platform",
    "sec_ch_ua_platform_version",
    "sec_ch_ua_arch",
    "sec_ch_ua_bitness",
    "sec_ch_ua_model",
    "sec_ch_ua_full_version",
    "sec_ch_ua_full_version_list",
    "sec_ch_ua_form_factors",
    "sec_ch_ua_wow64",
    "platform",
    "hw_concurrency",
    "device_memory",
    "screen",
    "timezone",
    "locale",
    "languages",
    "fonts",
    "canvas_seed",
    "audio_seed",
    "webgl",
    "do_not_track",
];

#[test]
fn same_seed_is_idempotent() {
    for seed in [0u64, 1, 42, 7_777_777, u64::MAX / 3] {
        let a = DeviceProfile::from_seed(seed, None).unwrap();
        let b = DeviceProfile::from_seed(seed, None).unwrap();
        assert_eq!(a, b, "seed {seed} must be reproducible");
        assert_eq!(a.to_json(), b.to_json());
        assert_eq!(a.seed, seed);
    }
}

#[test]
fn one_thousand_seeds_are_coherent_and_distinct() {
    let mut os_counts = std::collections::BTreeMap::new();
    let mut hashes = HashSet::new();
    let mut windows_rtx3060 = 0usize;
    let mut win_1080_enus = 0usize;
    let mut screen_1080 = 0usize;

    for seed in 0..1000u64 {
        let profile = DeviceProfile::from_seed(seed, None)
            .unwrap_or_else(|err| panic!("seed {seed}: {err}"));
        profile
            .validate()
            .unwrap_or_else(|err| panic!("seed {seed}: {err}"));
        *os_counts.entry(profile.os.clone()).or_insert(0usize) += 1;
        assert!(
            hashes.insert(profile.to_json()),
            "seed {seed} duplicated another seed's profile"
        );

        // No cross-assembly: every field must match the OS tables.
        match profile.os.as_str() {
            "windows" => {
                assert!(profile.ua.contains("Windows NT 10.0; Win64; x64"));
                assert_eq!(profile.platform, "Win32");
                assert!(profile.sec_ch_ua_wow64.is_some());
                assert!(!profile.webgl.renderer.contains("Metal"));
                assert!(!profile.webgl.renderer.contains("OpenGL"));
            }
            "macos" => {
                assert!(profile.ua.contains("Intel Mac OS X 10_15_7"));
                assert_eq!(profile.platform, "MacIntel");
                assert!(profile.sec_ch_ua_wow64.is_none());
                assert!(!profile.webgl.renderer.contains("Direct3D11"));
            }
            "linux" => {
                assert!(profile.ua.contains("X11; Linux x86_64"));
                assert_eq!(profile.platform, "Linux x86_64");
                assert!(profile.sec_ch_ua_wow64.is_none());
                assert!(!profile.webgl.renderer.contains("Direct3D11"));
                assert!(!profile.webgl.renderer.contains("Metal"));
                assert_eq!(profile.sec_ch_ua_arch, "\"x86\"");
            }
            other => panic!("unexpected os {other}"),
        }

        if profile.os == "windows" && profile.webgl.renderer.contains("RTX 3060") {
            windows_rtx3060 += 1;
        }
        if profile.screen.w == 1920 && profile.screen.h == 1080 {
            screen_1080 += 1;
            if profile.os == "windows" && profile.locale == "en-US" {
                win_1080_enus += 1;
            }
        }
    }

    assert_eq!(os_counts.len(), 3, "all three desktop OSes must appear: {os_counts:?}");
    for (os, count) in &os_counts {
        assert!(*count > 20, "os {os} appears too rarely: {count}");
    }
    assert!(windows_rtx3060 > 0, "RTX 3060 Windows profile must be reachable");
    assert!(screen_1080 > 0, "1920x1080 screen must be reachable");
    assert!(win_1080_enus > 0, "Windows 1920x1080 en-US profile must be reachable");
}

#[test]
fn os_pinning_keeps_every_field_in_that_os() {
    for os in ["windows", "macos", "linux"] {
        for seed in 0..50u64 {
            let profile = DeviceProfile::from_seed(seed, Some(os)).unwrap();
            assert_eq!(profile.os, os);
            profile.validate().unwrap();
        }
    }
}

#[test]
fn unknown_os_is_rejected() {
    assert!(DeviceProfile::from_seed(1, Some("beos")).is_err());
}

#[test]
fn json_contains_every_profile_field() {
    let profile = DeviceProfile::from_seed(145, Some("windows")).unwrap();
    let value: Value = serde_json::from_str(&profile.to_json()).unwrap();
    let object = value.as_object().unwrap();
    for field in EXPECTED_FIELDS {
        assert!(object.contains_key(*field), "missing field {field}");
    }
    assert_eq!(value["os"], "windows");
    assert_eq!(value["platform"], "Win32");
    assert_eq!(value["sec_ch_ua_mobile"], "?0");
    assert_eq!(value["sec_ch_ua_form_factors"], "\"Desktop\"");
    assert!(value["sec_ch_ua"].as_str().unwrap().contains("Google Chrome"));
    let screen = value["screen"].as_object().unwrap();
    for key in ["w", "h", "avail_w", "avail_h", "depth", "pixel_depth", "dpr"] {
        assert!(screen.contains_key(key), "missing screen.{key}");
    }
    let webgl = value["webgl"].as_object().unwrap();
    for key in ["vendor", "renderer", "version", "extensions", "params"] {
        assert!(webgl.contains_key(key), "missing webgl.{key}");
    }
    let params = webgl["params"].as_object().unwrap();
    assert!(params.len() >= 20, "webgl params table truncated: {}", params.len());
    assert!(params.contains_key("MAX_TEXTURE_SIZE"));
    assert!(params.contains_key("UNMASKED_RENDERER_WEBGL"));
    assert!(!profile.fonts.is_empty());
    assert!(!profile.languages.is_empty());
}

#[test]
fn compat_json_matches_python_profile_shape() {
    let profile = DeviceProfile::from_seed(9, None).unwrap();
    let value: Value = serde_json::from_str(&profile.to_compat_json()).unwrap();
    let object = value.as_object().unwrap();
    for key in [
        "os", "ua", "ua_client_hints", "platform", "hardware_concurrency",
        "device_memory", "screen", "timezone", "locale", "languages", "fonts",
        "webgl_vendor", "webgl_renderer", "webgl_extensions", "canvas_noise_seed",
        "audio_noise_seed", "do_not_track",
    ] {
        assert!(object.contains_key(key), "compat profile missing {key}");
    }
    let hints = object["ua_client_hints"].as_object().unwrap();
    for key in [
        "Sec-CH-UA", "Sec-CH-UA-Mobile", "Sec-CH-UA-Platform",
        "Sec-CH-UA-Platform-Version", "Sec-CH-UA-Arch", "Sec-CH-UA-Bitness",
        "Sec-CH-UA-Model", "Sec-CH-UA-Full-Version", "Sec-CH-UA-Full-Version-List",
        "Sec-CH-UA-Form-Factors",
    ] {
        assert!(hints.contains_key(key), "missing client hint {key}");
    }
    if profile.os == "windows" {
        assert!(hints.contains_key("Sec-CH-UA-WoW64"));
    } else {
        assert!(!hints.contains_key("Sec-CH-UA-WoW64"));
    }
}

#[test]
fn ffi_writes_profile_json_into_caller_buffer() {
    let mut buf = vec![0u8; 65536];
    let needed = device_profile_json(
        42,
        std::ptr::null(),
        buf.as_mut_ptr() as *mut std::ffi::c_char,
        buf.len(),
    );
    assert!(needed > 100 && needed <= buf.len());
    let text = unsafe { CStr::from_ptr(buf.as_ptr() as *const std::ffi::c_char) }
        .to_str()
        .unwrap();
    assert_eq!(buf[needed - 1], 0);
    let parsed: DeviceProfile = serde_json::from_str(text).unwrap();
    assert_eq!(parsed, DeviceProfile::from_seed(42, None).unwrap());
    // Sizing query: a 1-byte buffer still reports the full requirement.
    let small = device_profile_json(
        42,
        std::ptr::null(),
        buf.as_mut_ptr() as *mut std::ffi::c_char,
        1,
    );
    assert_eq!(small, needed);
}

#[test]
fn ffi_os_pointer_and_alloc_paths() {
    let os = CString::new("macos").unwrap();
    let ptr = device_profile_json_alloc(7, os.as_ptr());
    assert!(!ptr.is_null());
    let text = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_string();
    device_profile_string_free(ptr);
    let profile: DeviceProfile = serde_json::from_str(&text).unwrap();
    assert_eq!(profile.os, "macos");

    let compat = device_profile_compat_json_alloc(7, os.as_ptr());
    assert!(!compat.is_null());
    let compat_text = unsafe { CStr::from_ptr(compat) }.to_str().unwrap().to_string();
    device_profile_string_free(compat);
    let value: Value = serde_json::from_str(&compat_text).unwrap();
    assert_eq!(value["os"], "macos");

    device_profile_string_free(std::ptr::null_mut());
    assert_eq!(device_profile_version(), 1);

    let bad_os = CString::new("beos").unwrap();
    assert!(device_profile_json_alloc(1, bad_os.as_ptr()).is_null());
}

#[test]
fn different_seeds_do_not_collapse_to_one_identity() {
    let distinct = (0..200u64)
        .map(|seed| DeviceProfile::from_seed(seed, None).unwrap().ua)
        .collect::<BTreeSet<_>>();
    assert!(distinct.len() > 5, "user agents collapsed to {}", distinct.len());
    let webgl_distinct = (0..200u64)
        .map(|seed| {
            DeviceProfile::from_seed(seed, None)
                .unwrap()
                .webgl
                .renderer
        })
        .collect::<BTreeSet<_>>();
    assert!(webgl_distinct.len() > 10, "GPU pool collapsed to {}", webgl_distinct.len());
}
