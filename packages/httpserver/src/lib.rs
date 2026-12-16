//! Minimal HTTP/1.1 server for Gold over `std::net`: listen on
//! 127.0.0.1, accept one request at a time, respond once.
//!
//! Sequential and single-connection by design: `http_accept` blocks
//! until a client connects, reads the header block plus any
//! `Content-Length` body, and returns the raw request as lossy text
//! (request line, headers, blank line, body — exactly as received).
//! `http_respond` writes the status line, `Content-Length`, and the
//! body, then closes the connection (`Connection: close`).

#![allow(non_snake_case, dead_code)]

use std::ffi::CStr;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::raw::c_char;
use std::sync::Mutex;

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

static LISTENER: Mutex<Option<TcpListener>> = Mutex::new(None);
static PENDING: Mutex<Option<TcpStream>> = Mutex::new(None);

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn listen_impl(port: i64) -> i64 {
    if !(1..=65535).contains(&port) {
        return 0;
    }
    let mut slot = LISTENER.lock().unwrap();
    if slot.is_some() {
        return 0;
    }
    match TcpListener::bind(("127.0.0.1", port as u16)) {
        Ok(listener) => {
            *slot = Some(listener);
            1
        }
        Err(_) => 0,
    }
}

fn accept_impl() -> *mut c_char {
    let listener_guard = LISTENER.lock().unwrap();
    let listener = match listener_guard.as_ref() {
        Some(l) => l,
        None => return unsafe { gold_str("") },
    };
    let (mut stream, _) = match listener.accept() {
        Ok(pair) => pair,
        Err(_) => return unsafe { gold_str("") },
    };
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut header_end: Option<usize> = None;
    while header_end.is_none() && buf.len() <= 65536 {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                header_end = find_subslice(&buf, b"\r\n\r\n")
                    .map(|p| p + 4)
                    .or_else(|| find_subslice(&buf, b"\n\n").map(|p| p + 2));
            }
        }
    }
    if let Some(hdr_end) = header_end {
        let header_text = String::from_utf8_lossy(&buf[..hdr_end]).into_owned();
        let mut need: usize = 0;
        for line in header_text.lines() {
            if let Some((name, value)) = line.split_once(':') {
                if name.trim().eq_ignore_ascii_case("content-length") {
                    need = value.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        let mut have = buf.len() - hdr_end;
        while have < need {
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    have += n;
                }
            }
        }
    }
    let text = String::from_utf8_lossy(&buf).into_owned();
    drop(listener_guard);
    *PENDING.lock().unwrap() = Some(stream);
    unsafe { gold_str(&text) }
}

fn respond_impl(status: i64, body: *const c_char) -> i64 {
    let text = unsafe { arg(body) };
    let mut slot = PENDING.lock().unwrap();
    let stream = match slot.as_mut() {
        Some(s) => s,
        None => return 0,
    };
    let reason = match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        _ => "",
    };
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        text.len(),
        text
    );
    let ok = stream.write_all(response.as_bytes()).is_ok() && stream.flush().is_ok();
    let _ = stream.shutdown(std::net::Shutdown::Both);
    *slot = None;
    ok as i64
}

fn close_impl() -> i64 {
    let had_pending = PENDING.lock().unwrap().take().is_some();
    let had_listener = LISTENER.lock().unwrap().take().is_some();
    (had_pending || had_listener) as i64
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
    httpserver__listen = listen_impl (port: i64) -> i64;
    httpserver__accept = accept_impl () -> *mut c_char;
    httpserver__respond = respond_impl (status: i64, body: *const c_char) -> i64;
    httpserver__close = close_impl () -> i64;
}
