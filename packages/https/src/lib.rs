//! HTTP(S) client for Gold, implemented over WinHTTP on Windows
//! (loaded at runtime from winhttp.dll, so no extra link libraries
//! are needed) and stubbed elsewhere (every request fails cleanly
//! with status -1 and an empty body).
//!
//! Only plain requests are supported: no redirects are followed
//! automatically by this layer beyond what WinHTTP does, no cookies,
//! no custom headers beyond Content-Type on POST. Response bodies
//! are decoded as lossy UTF-8 text.

#![allow(non_snake_case, dead_code)]

use std::ffi::{CStr, c_void};
use std::os::raw::c_char;

extern "C" {
    fn __gold_str_alloc(size: i64) -> *mut c_char;
}

unsafe fn gold_str(text: &str) -> *mut c_char {
    let bytes = text.as_bytes();
    let ptr = __gold_str_alloc(bytes.len() as i64 + 1);
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
    *ptr.add(bytes.len()) = 0;
    ptr
}

#[inline]
unsafe fn cbytes(ptr: *const c_char) -> &'static [u8] {
    CStr::from_ptr(ptr).to_bytes()
}

unsafe fn arg(p: *const c_char) -> String {
    String::from_utf8_lossy(cbytes(p)).into_owned()
}

struct ParsedUrl {
    host: String,
    port: u16,
    path: String,
    secure: bool,
}

fn parse_url(url: &str) -> Option<ParsedUrl> {
    let (scheme, rest) = url.split_once("://")?;
    let secure = match scheme.to_ascii_lowercase().as_str() {
        "https" => true,
        "http" => false,
        _ => return None,
    };
    let (authority, raw_path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if authority.is_empty() {
        return None;
    }
    let path = raw_path.split('#').next().unwrap_or(raw_path).to_owned();
    let hostport = match authority.rfind('@') {
        Some(at) => &authority[at + 1..],
        None => authority,
    };
    let default_port: u16 = if secure { 443 } else { 80 };
    let (host, port) = if let Some(stripped) = hostport.strip_prefix('[') {
        let end = stripped.find(']')?;
        let after = &stripped[end + 1..];
        let port = match after.strip_prefix(':') {
            Some(p) => p.parse::<u16>().ok()?,
            None if after.is_empty() => default_port,
            None => return None,
        };
        (&stripped[..end], port)
    } else if let Some(colon) = hostport.rfind(':') {
        (&hostport[..colon], hostport[colon + 1..].parse::<u16>().ok()?)
    } else {
        (hostport, default_port)
    };
    if host.is_empty() {
        return None;
    }
    Some(ParsedUrl {
        host: host.to_owned(),
        port,
        path,
        secure,
    })
}

#[cfg(windows)]
mod winhttp {
    use std::ffi::{c_char, c_void, CString};

    pub type Handle = *mut c_void;
    pub type WinHttpOpenFn =
        unsafe extern "system" fn(*const u16, u32, *const u16, *const u16, u32) -> Handle;
    pub type WinHttpConnectFn =
        unsafe extern "system" fn(Handle, *const u16, u16, u32) -> Handle;
    pub type WinHttpOpenRequestFn = unsafe extern "system" fn(
        Handle,
        *const u16,
        *const u16,
        *const u16,
        *const u16,
        *const *const u16,
        u32,
    ) -> Handle;
    pub type WinHttpSendRequestFn = unsafe extern "system" fn(
        Handle,
        *const u16,
        u32,
        *mut c_void,
        u32,
        u32,
        usize,
    ) -> i32;
    pub type WinHttpReceiveResponseFn = unsafe extern "system" fn(Handle, *mut c_void) -> i32;
    pub type WinHttpQueryHeadersFn = unsafe extern "system" fn(
        Handle,
        u32,
        *const u16,
        *mut c_void,
        *mut u32,
        *mut u32,
    ) -> i32;
    pub type WinHttpQueryDataAvailableFn = unsafe extern "system" fn(Handle, *mut u32) -> i32;
    pub type WinHttpReadDataFn =
        unsafe extern "system" fn(Handle, *mut c_void, u32, *mut u32) -> i32;
    pub type WinHttpCloseHandleFn = unsafe extern "system" fn(Handle) -> i32;

    extern "system" {
        fn LoadLibraryA(name: *const c_char) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    pub struct Api {
        pub open: WinHttpOpenFn,
        pub connect: WinHttpConnectFn,
        pub open_request: WinHttpOpenRequestFn,
        pub send_request: WinHttpSendRequestFn,
        pub receive_response: WinHttpReceiveResponseFn,
        pub query_headers: WinHttpQueryHeadersFn,
        pub query_data_available: WinHttpQueryDataAvailableFn,
        pub read_data: WinHttpReadDataFn,
        pub close_handle: WinHttpCloseHandleFn,
    }

    pub fn load() -> Option<Api> {
        unsafe {
            let dll = CString::new("winhttp.dll").ok()?;
            let module = LoadLibraryA(dll.as_ptr());
            if module.is_null() {
                return None;
            }
            macro_rules! sym {
                ($name:literal, $ty:ty) => {{
                    let proc_name = CString::new($name).ok()?;
                    let proc = GetProcAddress(module, proc_name.as_ptr());
                    if proc.is_null() {
                        return None;
                    }
                    std::mem::transmute::<*mut c_void, $ty>(proc)
                }};
            }
            Some(Api {
                open: sym!("WinHttpOpen", WinHttpOpenFn),
                connect: sym!("WinHttpConnect", WinHttpConnectFn),
                open_request: sym!("WinHttpOpenRequest", WinHttpOpenRequestFn),
                send_request: sym!("WinHttpSendRequest", WinHttpSendRequestFn),
                receive_response: sym!("WinHttpReceiveResponse", WinHttpReceiveResponseFn),
                query_headers: sym!("WinHttpQueryHeaders", WinHttpQueryHeadersFn),
                query_data_available: sym!("WinHttpQueryDataAvailable", WinHttpQueryDataAvailableFn),
                read_data: sym!("WinHttpReadData", WinHttpReadDataFn),
                close_handle: sym!("WinHttpCloseHandle", WinHttpCloseHandleFn),
            })
        }
    }

    pub fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }
}

#[cfg(windows)]
#[allow(unused_assignments)] // handles start null so cleanup can read them on early exits
fn request_once(
    url: &str,
    method: &str,
    body: Option<&str>,
    content_type: Option<&str>,
) -> (i64, String, Option<String>) {
    use winhttp::*;
    let parsed = match parse_url(url) {
        Some(p) => p,
        None => return (-1, String::new(), None),
    };
    let api = match winhttp::load() {
        Some(a) => a,
        None => return (-1, String::new(), None),
    };
    unsafe {
        let mut session: Handle = std::ptr::null_mut();
        let mut connect: Handle = std::ptr::null_mut();
        let mut request: Handle = std::ptr::null_mut();
        let mut status: i64 = -1;
        let mut text = String::new();
        let mut location: Option<String> = None;
        'outer: {
            let agent = wide("GoldMelt/1.0");
            session = (api.open)(agent.as_ptr(), 1, std::ptr::null(), std::ptr::null(), 0);
            if session.is_null() {
                break 'outer;
            }
            let host = wide(&parsed.host);
            connect = (api.connect)(session, host.as_ptr(), parsed.port, 0);
            if connect.is_null() {
                break 'outer;
            }
            let verb = wide(method);
            let path = wide(&parsed.path);
            let flags: u32 = if parsed.secure { 0x0080_0000 } else { 0 };
            request = (api.open_request)(
                connect,
                verb.as_ptr(),
                path.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                flags,
            );
            if request.is_null() {
                break 'outer;
            }
            let headers: Vec<u16> = match (method, content_type) {
                ("POST", Some(ct)) => wide(&format!("Content-Type: {ct}\r\n")),
                _ => Vec::new(),
            };
            let body_text = body.unwrap_or("");
            let body_bytes = body_text.as_bytes();
            let (headers_ptr, headers_len): (*const u16, u32) = if headers.is_empty() {
                (std::ptr::null(), 0)
            } else {
                (headers.as_ptr(), (headers.len() - 1) as u32)
            };
            let (body_ptr, body_len): (*mut c_void, u32) = if body_bytes.is_empty() {
                (std::ptr::null_mut(), 0)
            } else {
                (
                    body_bytes.as_ptr() as *mut c_void,
                    body_bytes.len() as u32,
                )
            };
            if (api.send_request)(
                request,
                headers_ptr,
                headers_len,
                body_ptr,
                body_len,
                body_len,
                0,
            ) == 0
            {
                break 'outer;
            }
            if (api.receive_response)(request, std::ptr::null_mut()) == 0 {
                break 'outer;
            }
            let mut status_code: u32 = 0;
            let mut size: u32 = 4;
            if (api.query_headers)(
                request,
                19 | 0x2000_0000,
                std::ptr::null(),
                &mut status_code as *mut u32 as *mut c_void,
                &mut size,
                std::ptr::null_mut(),
            ) != 0
            {
                status = status_code as i64;
            }
            // Location header (WINHTTP_QUERY_LOCATION = 30), for redirects.
            let mut needed: u32 = 0;
            let _ = (api.query_headers)(
                request,
                30,
                std::ptr::null(),
                std::ptr::null_mut(),
                &mut needed,
                std::ptr::null_mut(),
            );
            if needed > 0 {
                let mut wide_buf = vec![0u16; (needed as usize / 2) + 1];
                let mut size2: u32 = (wide_buf.len() * 2) as u32;
                if (api.query_headers)(
                    request,
                    30,
                    std::ptr::null(),
                    wide_buf.as_mut_ptr() as *mut c_void,
                    &mut size2,
                    std::ptr::null_mut(),
                ) != 0
                {
                    let units = &wide_buf[..((size2 as usize / 2).min(wide_buf.len()))];
                    let raw = String::from_utf16_lossy(units);
                    let trimmed = raw.trim_matches('\0').trim();
                    if !trimmed.is_empty() {
                        location = Some(trimmed.to_owned());
                    }
                }
            }
            loop {
                let mut available: u32 = 0;
                if (api.query_data_available)(request, &mut available) == 0 || available == 0 {
                    break;
                }
                let mut buf = vec![0u8; available as usize];
                let mut read: u32 = 0;
                if (api.read_data)(request, buf.as_mut_ptr() as *mut c_void, available, &mut read)
                    == 0
                {
                    break;
                }
                buf.truncate(read as usize);
                text.push_str(&String::from_utf8_lossy(&buf));
            }
        }
        if !request.is_null() {
            (api.close_handle)(request);
        }
        if !connect.is_null() {
            (api.close_handle)(connect);
        }
        if !session.is_null() {
            (api.close_handle)(session);
        }
        (status, text, location)
    }
}

fn resolve_redirect(current: &str, location: &str) -> Option<String> {
    if location.starts_with("http://") || location.starts_with("https://") {
        return Some(location.to_owned());
    }
    let parsed = parse_url(current)?;
    let host_display = if parsed.host.contains(':') {
        format!("[{}]", parsed.host)
    } else {
        parsed.host.clone()
    };
    let origin = format!(
        "{}://{}:{}",
        if parsed.secure { "https" } else { "http" },
        host_display,
        parsed.port
    );
    if location.starts_with('/') {
        return Some(format!("{origin}{location}"));
    }
    let dir_end = parsed.path.rfind('/')?;
    Some(format!("{origin}{}{location}", &parsed.path[..dir_end + 1]))
}

#[cfg(windows)]
fn request_impl(
    method: &str,
    url: &str,
    body: Option<&str>,
    content_type: Option<&str>,
) -> (i64, String) {
    let mut current_url = url.to_owned();
    let mut current_method = method.to_owned();
    let mut current_body: Option<String> = body.map(|b| b.to_owned());
    let mut redirects_left: u32 = 5;
    loop {
        let (status, text, location) =
            request_once(&current_url, &current_method, current_body.as_deref(), content_type);
        let is_redirect = matches!(status, 301 | 302 | 303 | 307 | 308);
        if !is_redirect || redirects_left == 0 {
            return (status, text);
        }
        let Some(loc) = location else {
            return (status, text);
        };
        let Some(next) = resolve_redirect(&current_url, &loc) else {
            return (status, text);
        };
        redirects_left -= 1;
        current_url = next;
        if status == 303 && current_method != "GET" {
            current_method = "GET".to_owned();
            current_body = None;
        }
    }
}

#[cfg(not(windows))]
fn request_impl(
    _method: &str,
    _url: &str,
    _body: Option<&str>,
    _content_type: Option<&str>,
) -> (i64, String) {
    (-1, String::new())
}

fn get_text_impl(url: *const c_char) -> *mut c_char {
    let u = unsafe { arg(url) };
    let (_, body) = request_impl("GET", &u, None, None);
    unsafe { gold_str(&body) }
}

fn get_status_impl(url: *const c_char) -> i64 {
    let u = unsafe { arg(url) };
    request_impl("GET", &u, None, None).0
}

fn post_text_impl(url: *const c_char, body: *const c_char, content_type: *const c_char) -> *mut c_char {
    let u = unsafe { arg(url) };
    let b = unsafe { arg(body) };
    let ct = unsafe { arg(content_type) };
    let (_, text) = request_impl("POST", &u, Some(&b), Some(&ct));
    unsafe { gold_str(&text) }
}

fn post_status_impl(url: *const c_char, body: *const c_char, content_type: *const c_char) -> i64 {
    let u = unsafe { arg(url) };
    let b = unsafe { arg(body) };
    let ct = unsafe { arg(content_type) };
    request_impl("POST", &u, Some(&b), Some(&ct)).0
}

fn valid_url_impl(url: *const c_char) -> i64 {
    let u = unsafe { arg(url) };
    parse_url(&u).is_some() as i64
}

macro_rules! export {
    ($($name:ident = $target:ident ($($p:ident: $t:ty),*) -> $r:ty;)*) => {$(
        #[no_mangle]
        pub extern "C" fn $name($($p: $t),*) -> $r {
            $target($($p),*)
        }
    )*};
}

export! {
    https__get_text = get_text_impl (url: *const c_char) -> *mut c_char;
    https__get_status = get_status_impl (url: *const c_char) -> i64;
    https__post_text = post_text_impl (url: *const c_char, body: *const c_char, content_type: *const c_char) -> *mut c_char;
    https__post_status = post_status_impl (url: *const c_char, body: *const c_char, content_type: *const c_char) -> i64;
    https__valid_url = valid_url_impl (url: *const c_char) -> i64;
}
