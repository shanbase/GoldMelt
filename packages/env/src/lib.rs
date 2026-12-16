//! Environment access for Gold: variables, working directory, home
//! directory, and the host platform name. Implemented with
//! `std::env` only.

#![allow(non_snake_case, dead_code)]

use std::ffi::CStr;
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

fn get_env_impl(name: *const c_char) -> *mut c_char {
    let key = unsafe { arg(name) };
    let value = std::env::var(&key).unwrap_or_default();
    unsafe { gold_str(&value) }
}

fn has_env_impl(name: *const c_char) -> i64 {
    let key = unsafe { arg(name) };
    std::env::var_os(&key).is_some() as i64
}

fn set_env_impl(name: *const c_char, value: *const c_char) -> i64 {
    let key = unsafe { arg(name) };
    let val = unsafe { arg(value) };
    if key.is_empty() || key.contains('=') || key.contains('\0') || val.contains('\0') {
        return 0;
    }
    std::env::set_var(&key, &val);
    1
}

fn remove_env_impl(name: *const c_char) -> i64 {
    let key = unsafe { arg(name) };
    let had = std::env::var_os(&key).is_some();
    std::env::remove_var(&key);
    had as i64
}

fn current_dir_impl() -> *mut c_char {
    match std::env::current_dir() {
        Ok(path) => unsafe { gold_str(&path.to_string_lossy()) },
        Err(_) => unsafe { gold_str("") },
    }
}

fn home_dir_impl() -> *mut c_char {
    for var in ["USERPROFILE", "HOME"] {
        if let Ok(value) = std::env::var(var) {
            if !value.is_empty() {
                return unsafe { gold_str(&value) };
            }
        }
    }
    unsafe { gold_str("") }
}

fn platform_impl() -> *mut c_char {
    unsafe { gold_str(std::env::consts::OS) }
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
    env__get_env = get_env_impl (name: *const c_char) -> *mut c_char;
    env__has_env = has_env_impl (name: *const c_char) -> i64;
    env__set_env = set_env_impl (name: *const c_char, value: *const c_char) -> i64;
    env__remove_env = remove_env_impl (name: *const c_char) -> i64;
    env__current_dir = current_dir_impl () -> *mut c_char;
    env__home_dir = home_dir_impl () -> *mut c_char;
    env__platform = platform_impl () -> *mut c_char;
}
