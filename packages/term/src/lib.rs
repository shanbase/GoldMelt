//! Terminal output helpers for Gold, implemented in Rust.
//!
//! These print through the C runtime's `printf` so output shares the same
//! stdio buffer (and ordering) as Gold's own `print` statement. Formats
//! match codegen exactly: `%lld` for i64, `%g` for f64, `%d` for bool
//! (which prints 0/1), `%s` for strings — each followed by a newline.

#![allow(non_snake_case, dead_code)]

use std::os::raw::c_char;

extern "C" {
    fn printf(format: *const c_char, ...) -> i32;
    fn fflush(stream: *mut std::ffi::c_void) -> i32;
    fn __gold_str_alloc(size: i64) -> *mut c_char;
}

unsafe fn gold_str(text: &str) -> *mut c_char {
    let bytes = text.as_bytes();
    let ptr = __gold_str_alloc(bytes.len() as i64 + 1);
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
    *ptr.add(bytes.len()) = 0;
    ptr
}

const SAY_FMT: &[u8] = b"%s\n\0";
const I64_FMT: &[u8] = b"%lld\n\0";
const F64_FMT: &[u8] = b"%g\n\0";
const BOOL_FMT: &[u8] = b"%d\n\0";
const NL_FMT: &[u8] = b"\n\0";
const CLEAR_FMT: &[u8] = b"\x1b[2J\x1b[H\0";

fn say_impl(message: *const c_char) {
    unsafe {
        printf(SAY_FMT.as_ptr() as *const c_char, message);
    }
}
fn show_i64_impl(value: i64) {
    unsafe {
        printf(I64_FMT.as_ptr() as *const c_char, value);
    }
}
fn show_f64_impl(value: f64) {
    unsafe {
        printf(F64_FMT.as_ptr() as *const c_char, value);
    }
}
fn show_bool_impl(value: i64) {
    unsafe {
        printf(BOOL_FMT.as_ptr() as *const c_char, value as i32);
    }
}
fn blank_line_impl() {
    unsafe {
        printf(NL_FMT.as_ptr() as *const c_char);
    }
}
fn blank_lines_impl(count: i64) {
    unsafe {
        let mut i = 0i64;
        while i < count {
            printf(NL_FMT.as_ptr() as *const c_char);
            i += 1;
        }
        fflush(std::ptr::null_mut());
    }
}
fn clear_screen_impl() {
    unsafe {
        printf(CLEAR_FMT.as_ptr() as *const c_char);
        fflush(std::ptr::null_mut());
    }
}

fn color_text_impl(text: *const c_char, code: i64) -> *mut c_char {
    unsafe {
        let s = std::ffi::CStr::from_ptr(text).to_str().unwrap_or("");
        let wrapped = format!("\u{1b}[{code}m{s}\u{1b}[0m");
        gold_str(&wrapped)
    }
}

fn red_text_impl(text: *const c_char) -> *mut c_char {
    color_text_impl(text, 31)
}
fn green_text_impl(text: *const c_char) -> *mut c_char {
    color_text_impl(text, 32)
}
fn yellow_text_impl(text: *const c_char) -> *mut c_char {
    color_text_impl(text, 33)
}
fn blue_text_impl(text: *const c_char) -> *mut c_char {
    color_text_impl(text, 34)
}
fn bold_text_impl(text: *const c_char) -> *mut c_char {
    color_text_impl(text, 1)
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
    term__say = say_impl (message: *const c_char) -> ();
    term__show_i64 = show_i64_impl (value: i64) -> ();
    term__show_f64 = show_f64_impl (value: f64) -> ();
    term__show_bool = show_bool_impl (value: i64) -> ();
    term__blank_line = blank_line_impl () -> ();
    term__blank_lines = blank_lines_impl (count: i64) -> ();
    term__clear_screen = clear_screen_impl () -> ();
    gterm__say = say_impl (message: *const c_char) -> ();
    gterm__show_i64 = show_i64_impl (value: i64) -> ();
    gterm__show_f64 = show_f64_impl (value: f64) -> ();
    gterm__show_bool = show_bool_impl (value: i64) -> ();
    gterm__blank_line = blank_line_impl () -> ();
    term__color_text = color_text_impl (text: *const c_char, code: i64) -> *mut c_char;
    term__red_text = red_text_impl (text: *const c_char) -> *mut c_char;
    term__green_text = green_text_impl (text: *const c_char) -> *mut c_char;
    term__yellow_text = yellow_text_impl (text: *const c_char) -> *mut c_char;
    term__blue_text = blue_text_impl (text: *const c_char) -> *mut c_char;
    term__bold_text = bold_text_impl (text: *const c_char) -> *mut c_char;
}
