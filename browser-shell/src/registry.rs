use std::ffi::c_void;
use std::ptr;

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegCreateKeyExW(
        hkey: isize,
        subkey: *const u16,
        reserved: u32,
        class: *const u16,
        options: u32,
        sam: u32,
        security: *mut c_void,
        result: *mut isize,
        disposition: *mut u32,
    ) -> i32;
    fn RegSetValueExW(hkey: isize, name: *const u16, reserved: u32, ty: u32, data: *const u8, cb: u32)
        -> i32;
    fn RegDeleteTreeW(hkey: isize, subkey: *const u16) -> i32;
    fn RegDeleteValueW(hkey: isize, name: *const u16) -> i32;
    fn RegOpenKeyExW(
        hkey: isize,
        subkey: *const u16,
        options: u32,
        sam: u32,
        result: *mut isize,
    ) -> i32;
    fn RegCloseKey(hkey: isize) -> i32;
}

pub const HKCU: isize = 0x8000_0001u32 as i32 as isize;
pub const HKLM: isize = 0x8000_0002u32 as i32 as isize;
const REG_SZ: u32 = 1;
const KEY_WRITE: u32 = 0x0002_0006;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn create(root: isize, subkey: &str) -> Result<isize, String> {
    let key_w = wide(subkey);
    let mut handle: isize = 0;
    let mut disp: u32 = 0;
    let rc = unsafe {
        RegCreateKeyExW(
            root,
            key_w.as_ptr(),
            0,
            ptr::null(),
            0,
            KEY_WRITE,
            ptr::null_mut(),
            &mut handle,
            &mut disp,
        )
    };
    if rc != 0 {
        return Err(format!("RegCreateKeyExW {subkey} 失败: {rc}"));
    }
    Ok(handle)
}

pub fn set_string(root: isize, subkey: &str, name: Option<&str>, value: &str) -> Result<(), String> {
    let handle = create(root, subkey)?;
    let name_w = name.map(wide);
    let value_w = wide(value);
    let bytes = unsafe {
        std::slice::from_raw_parts(value_w.as_ptr() as *const u8, value_w.len() * 2)
    };
    let rc = unsafe {
        RegSetValueExW(
            handle,
            name_w.as_ref().map_or(ptr::null(), |v| v.as_ptr()),
            0,
            REG_SZ,
            bytes.as_ptr(),
            bytes.len() as u32,
        )
    };
    unsafe { RegCloseKey(handle) };
    if rc != 0 {
        return Err(format!("RegSetValueExW {subkey}\\{} 失败: {rc}", name.unwrap_or("(default)")));
    }
    Ok(())
}

pub fn delete_tree(root: isize, subkey: &str) {
    let key_w = wide(subkey);
    unsafe { RegDeleteTreeW(root, key_w.as_ptr()) };
}

pub fn delete_value(root: isize, subkey: &str, name: &str) {
    let sub = wide(subkey);
    let mut handle: isize = 0;
    let rc = unsafe { RegOpenKeyExW(root, sub.as_ptr(), 0, KEY_WRITE, &mut handle) };
    if rc != 0 {
        return;
    }
    let name_w = wide(name);
    unsafe { RegDeleteValueW(handle, name_w.as_ptr()) };
    unsafe { RegCloseKey(handle) };
}
