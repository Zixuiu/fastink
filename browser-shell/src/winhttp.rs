use std::ffi::c_void;
use std::ptr;

#[link(name = "winhttp")]
unsafe extern "system" {
    fn WinHttpOpen(
        agent: *const u16,
        access_type: u32,
        proxy: *const u16,
        proxy_bypass: *const u16,
        flags: u32,
    ) -> *mut c_void;
    fn WinHttpConnect(session: *mut c_void, server: *const u16, port: u16, reserved: u32) -> *mut c_void;
    fn WinHttpOpenRequest(
        connect: *mut c_void,
        verb: *const u16,
        object: *const u16,
        version: *const u16,
        referrer: *const u16,
        accept_types: *const *const u16,
        flags: u32,
    ) -> *mut c_void;
    fn WinHttpSetTimeouts(h: *mut c_void, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
    fn WinHttpSendRequest(
        request: *mut c_void,
        headers: *const u16,
        headers_len: u32,
        optional: *mut c_void,
        optional_len: u32,
        total_len: u32,
        context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(request: *mut c_void, reserved: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(
        request: *mut c_void,
        info_level: u32,
        name: *const u16,
        buffer: *mut c_void,
        buffer_len: *mut u32,
        index: *mut u32,
    ) -> i32;
    fn WinHttpQueryDataAvailable(request: *mut c_void, available: *mut u32) -> i32;
    fn WinHttpReadData(request: *mut c_void, buffer: *mut c_void, to_read: u32, read: *mut u32) -> i32;
    fn WinHttpCloseHandle(h: *mut c_void) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn MultiByteToWideChar(
        codepage: u32,
        flags: u32,
        src: *const u8,
        src_len: i32,
        dst: *mut u16,
        dst_len: i32,
    ) -> i32;
}

const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 1; // no proxy (direct connection)
const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
const QUERY_STATUS_CODE: u32 = 19 | 0x2000_0000;
const QUERY_CONTENT_TYPE: u32 = 1;
const MAX_BODY: usize = 2 * 1024 * 1024;

pub struct Fetched {
    pub status: u32,
    pub content_type: String,
    pub body: Vec<u8>,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

pub fn fetch(url: &str, timeout_ms: i32) -> Result<Fetched, String> {
    let (secure, host, port, path) = split_url(url)?;
    unsafe {
        let agent = wide("FastInkBrowser/0.1");
        let session = Handle(WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        ));
        if session.0.is_null() {
            return Err("WinHttpOpen 失败".into());
        }
        WinHttpSetTimeouts(session.0, 4000, 6000, 6000, timeout_ms);

        let host_w = wide(&host);
        let connect = Handle(WinHttpConnect(session.0, host_w.as_ptr(), port, 0));
        if connect.0.is_null() {
            return Err(format!("无法连接 {host}"));
        }

        let verb = wide("GET");
        let path_w = wide(&path);
        let flags = if secure { WINHTTP_FLAG_SECURE } else { 0 };
        let request = Handle(WinHttpOpenRequest(
            connect.0,
            verb.as_ptr(),
            path_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            flags | 0x0000_0100, // WINHTTP_FLAG_REFRESH
        ));
        if request.0.is_null() {
            return Err("WinHttpOpenRequest 失败".into());
        }

        let headers = wide(
            "Accept: text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8\r\n\
             Accept-Language: zh-CN,zh;q=0.9,en;q=0.8\r\n\
             User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36\r\n",
        );
        if WinHttpSendRequest(request.0, headers.as_ptr(), u32::MAX, ptr::null_mut(), 0, 0, 0) == 0 {
            return Err("请求发送失败".into());
        }
        if WinHttpReceiveResponse(request.0, ptr::null_mut()) == 0 {
            return Err("接收响应失败".into());
        }

        let mut status: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            QUERY_STATUS_CODE,
            ptr::null(),
            (&mut status as *mut u32).cast(),
            &mut status_len,
            ptr::null_mut(),
        );

        let mut ctype_buf = [0u16; 256];
        let mut ctype_len = (ctype_buf.len() * 2) as u32;
        let mut content_type = String::new();
        if WinHttpQueryHeaders(
            request.0,
            QUERY_CONTENT_TYPE,
            ptr::null(),
            ctype_buf.as_mut_ptr().cast(),
            &mut ctype_len,
            ptr::null_mut(),
        ) != 0
        {
            let n = (ctype_len as usize / 2).min(ctype_buf.len());
            let text = String::from_utf16_lossy(&ctype_buf[..n]);
            content_type = text.trim_end_matches('\0').to_string();
        }

        let mut body = Vec::new();
        loop {
            let mut available: u32 = 0;
            if WinHttpQueryDataAvailable(request.0, &mut available) == 0 {
                break;
            }
            if available == 0 {
                break;
            }
            let chunk = available.min(64 * 1024) as usize;
            let mut buf = vec![0u8; chunk];
            let mut read: u32 = 0;
            if WinHttpReadData(request.0, buf.as_mut_ptr().cast(), chunk as u32, &mut read) == 0 {
                break;
            }
            if read == 0 {
                break;
            }
            buf.truncate(read as usize);
            let room = MAX_BODY.saturating_sub(body.len());
            if room == 0 {
                break;
            }
            if buf.len() > room {
                buf.truncate(room);
            }
            body.extend_from_slice(&buf);
            if body.len() >= MAX_BODY {
                break;
            }
        }

        Ok(Fetched {
            status,
            content_type,
            body,
        })
    }
}

fn split_url(url: &str) -> Result<(bool, String, u16, String), String> {
    let lower = url.to_ascii_lowercase();
    let (secure, rest) = if let Some(r) = lower.strip_prefix("https://") {
        (true, &url[url.len() - r.len()..])
    } else if let Some(r) = lower.strip_prefix("http://") {
        (false, &url[url.len() - r.len()..])
    } else {
        return Err(format!("不支持的地址: {url}"));
    };
    let (authority, path) = match rest.find(['/', '?', '#']) {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match authority.rfind(':') {
        Some(i) if !authority.contains(']') || authority[i..].find(']').is_none() => {
            let host = &authority[..i];
            let port = authority[i + 1..].parse::<u16>().ok();
            match port {
                Some(p) if !host.is_empty() => (host.to_string(), p),
                _ => (authority.to_string(), if secure { 443 } else { 80 }),
            }
        }
        _ => (authority.to_string(), if secure { 443 } else { 80 }),
    };
    if host.is_empty() {
        return Err(format!("无效的主机: {url}"));
    }
    let path = if path.starts_with('/') {
        path.split('#').next().unwrap_or("/").to_string()
    } else if path.starts_with('?') {
        format!("{}{}", "/", path.split('#').next().unwrap_or(""))
    } else {
        "/".to_string()
    };
    Ok((secure, host, port, path))
}

pub fn charset_of(content_type: &str) -> Option<String> {
    let lower = content_type.to_ascii_lowercase();
    let idx = lower.find("charset=")?;
    let rest = &lower[idx + 8..];
    let value = rest
        .split([';', ' ', '\t', '"', '\''])
        .next()
        .unwrap_or("")
        .trim_matches('"')
        .to_string();
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

pub fn decode_text(bytes: &[u8], content_type: &str) -> String {
    let mut charset = charset_of(content_type);
    if charset.is_none() {
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(2048)]).to_ascii_lowercase();
        if let Some(i) = head.find("charset=") {
            let rest = &head[i + 8..];
            let value: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if !value.is_empty() {
                charset = Some(value);
            }
        }
    }
    let label = charset.unwrap_or_default();
    if label.is_empty() || label == "utf-8" || label == "utf8" {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let codepage: u32 = match label.as_str() {
        "gbk" | "gb2312" | "gb18030" | "x-gbk" => 936,
        "big5" | "big5-hkscs" => 950,
        "shift_jis" | "sjis" | "shift-jis" => 932,
        "euc-kr" | "ks_c_5601-1987" => 949,
        "windows-1252" | "iso-8859-1" | "latin1" => 1252,
        "windows-1251" => 1251,
        _ => return String::from_utf8_lossy(bytes).into_owned(),
    };
    unsafe {
        let needed = MultiByteToWideChar(codepage, 0, bytes.as_ptr(), bytes.len() as i32, ptr::null_mut(), 0);
        if needed <= 0 {
            return String::from_utf8_lossy(bytes).into_owned();
        }
        let mut buf = vec![0u16; needed as usize];
        let written = MultiByteToWideChar(codepage, 0, bytes.as_ptr(), bytes.len() as i32, buf.as_mut_ptr(), needed);
        buf.truncate(written.max(0) as usize);
        String::from_utf16_lossy(&buf)
    }
}
