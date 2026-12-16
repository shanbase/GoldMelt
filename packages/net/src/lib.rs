//! TCP client for Gold over `std::net`: one connection at a time.
//! `net_connect` opens the stream, `net_write` sends text,
//! `net_read_line` returns the next line (without its newline, or
//! the remaining buffered text at EOF), `net_read_all` drains to
//! EOF, and `net_close` closes. All text is lossy UTF-8.

#![allow(non_snake_case, dead_code)]

use std::ffi::CStr;
use std::io::{Read, Write};
use std::net::TcpStream;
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

static STREAM: Mutex<Option<TcpStream>> = Mutex::new(None);
static BUFFER: Mutex<String> = Mutex::new(String::new());

fn connect_impl(host: *const c_char, port: i64) -> i64 {
    if !(1..=65535).contains(&port) {
        return 0;
    }
    if STREAM.lock().unwrap().is_some() {
        return 0;
    }
    let h = unsafe { arg(host) };
    match TcpStream::connect((h.as_str(), port as u16)) {
        Ok(stream) => {
            *STREAM.lock().unwrap() = Some(stream);
            BUFFER.lock().unwrap().clear();
            1
        }
        Err(_) => 0,
    }
}

fn write_impl(text: *const c_char) -> i64 {
    let t = unsafe { arg(text) };
    let mut slot = STREAM.lock().unwrap();
    match slot.as_mut() {
        Some(s) => (s.write_all(t.as_bytes()).is_ok() && s.flush().is_ok()) as i64,
        None => 0,
    }
}

fn read_line_impl() -> *mut c_char {
    loop {
        {
            let mut buf = BUFFER.lock().unwrap();
            if let Some(pos) = buf.find('\n') {
                let line: String = buf.drain(..=pos).collect();
                let trimmed = line.trim_end_matches(['\n', '\r']);
                return unsafe { gold_str(trimmed) };
            }
        }
        let mut chunk = [0u8; 4096];
        let n = {
            let mut slot = STREAM.lock().unwrap();
            match slot.as_mut() {
                Some(s) => match s.read(&mut chunk) {
                    Ok(n) => n,
                    Err(_) => 0,
                },
                None => 0,
            }
        };
        if n == 0 {
            let rest = std::mem::take(&mut *BUFFER.lock().unwrap());
            let trimmed = rest.trim_end_matches(['\n', '\r']);
            return unsafe { gold_str(trimmed) };
        }
        BUFFER
            .lock()
            .unwrap()
            .push_str(&String::from_utf8_lossy(&chunk[..n]));
    }
}

fn read_all_impl() -> *mut c_char {
    let mut text = std::mem::take(&mut *BUFFER.lock().unwrap());
    let mut slot = STREAM.lock().unwrap();
    if let Some(s) = slot.as_mut() {
        let mut rest = Vec::new();
        if s.read_to_end(&mut rest).is_ok() {
            text.push_str(&String::from_utf8_lossy(&rest));
        }
    }
    unsafe { gold_str(&text) }
}

fn close_impl() -> i64 {
    let had_pending = STREAM.lock().unwrap().is_some();
    if let Some(s) = STREAM.lock().unwrap().take() {
        let _ = s.shutdown(std::net::Shutdown::Both);
    }
    BUFFER.lock().unwrap().clear();
    had_pending as i64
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
    net__connect = connect_impl (host: *const c_char, port: i64) -> i64;
    net__write = write_impl (text: *const c_char) -> i64;
    net__read_line = read_line_impl () -> *mut c_char;
    net__read_all = read_all_impl () -> *mut c_char;
    net__close = close_impl () -> i64;
}
