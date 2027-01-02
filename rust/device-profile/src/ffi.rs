//! C ABI for the device-profile crate.
//!
//! Callers on the Python/service side can either copy the JSON into their own
//! buffer with `device_profile_json` (snprintf-style return: bytes needed,
//! including the NUL terminator) or take ownership of an allocated string with
//! `device_profile_json_alloc` and release it with `device_profile_string_free`.

use std::ffi::{c_char, CStr, CString};

use crate::DeviceProfile;

fn os_from_ptr(os: *const c_char) -> Result<Option<&'static str>, String> {
    if os.is_null() {
        return Ok(None);
    }
    let raw = unsafe { CStr::from_ptr(os) }
        .to_str()
        .map_err(|_| "os is not valid utf-8".to_string())?;
    if raw.is_empty() {
        return Ok(None);
    }
    match raw {
        "windows" => Ok(Some("windows")),
        "macos" => Ok(Some("macos")),
        "linux" => Ok(Some("linux")),
        other => Err(format!("unknown os profile {other:?}")),
    }
}

fn build_json(seed: u64, os: *const c_char, compat: bool) -> Result<CString, String> {
    let os = os_from_ptr(os)?;
    let profile = DeviceProfile::from_seed(seed, os)?;
    let json = if compat {
        profile.to_compat_json()
    } else {
        profile.to_json()
    };
    CString::new(json).map_err(|_| "profile json contains nul byte".to_string())
}

/// Write the profile JSON for `seed` into `buf` (capacity `buf_len`, including
/// the NUL terminator). Returns the number of bytes required including the NUL
/// terminator; 0 on error. When `buf` is null or too small nothing is written
/// past the buffer and the required size is returned.
#[no_mangle]
pub extern "C" fn device_profile_json(
    seed: u64,
    os: *const c_char,
    buf: *mut c_char,
    buf_len: usize,
) -> usize {
    let Ok(json) = build_json(seed, os, false) else {
        return 0;
    };
    write_out(json, buf, buf_len)
}

/// Same as `device_profile_json` but serializes the Python-compatible shape
/// consumed by FastInk's `device_profile.py`.
#[no_mangle]
pub extern "C" fn device_profile_compat_json(
    seed: u64,
    os: *const c_char,
    buf: *mut c_char,
    buf_len: usize,
) -> usize {
    let Ok(json) = build_json(seed, os, true) else {
        return 0;
    };
    write_out(json, buf, buf_len)
}

fn write_out(json: CString, buf: *mut c_char, buf_len: usize) -> usize {
    let bytes = json.as_bytes_with_nul();
    let needed = bytes.len();
    if !buf.is_null() && buf_len >= needed {
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf as *mut u8, needed);
        }
    }
    needed
}

/// Allocate the profile JSON with `malloc`-compatible storage; the caller owns
/// it and must release it with `device_profile_string_free`. Returns null on
/// error.
#[no_mangle]
pub extern "C" fn device_profile_json_alloc(seed: u64, os: *const c_char) -> *mut c_char {
    match build_json(seed, os, false) {
        Ok(json) => json.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn device_profile_compat_json_alloc(seed: u64, os: *const c_char) -> *mut c_char {
    match build_json(seed, os, true) {
        Ok(json) => json.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Release a string returned by `device_profile_json_alloc` or
/// `device_profile_compat_json_alloc`. Null is a no-op.
#[no_mangle]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn device_profile_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            drop(CString::from_raw(ptr));
        }
    }
}

/// Version of the compiled profile tables. Bump when the data or sampler
/// changes so service callers can detect a stale linked library.
#[no_mangle]
pub extern "C" fn device_profile_version() -> u32 {
    1
}
