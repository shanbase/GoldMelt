//! Run external programs from Gold and capture what they print.
//!
//! Commands are given as one string and split on whitespace, with
//! double quotes grouping (no shell escapes, pipes, or redirects —
//! invoke your shell explicitly when you need those, e.g.
//! `status("cmd /C exit 7")` on Windows). `capture` returns stdout
//! decoded as lossy text (`""` when the program cannot start);
//! `status` returns the exit code (`-1` when it cannot start).
//! Each call runs the program separately.

#![allow(non_snake_case, dead_code)]

use std::ffi::CStr;
use std::os::raw::c_char;
use std::process::{Command, Stdio};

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

fn split_command(line: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has_token = false;
    for ch in line.chars() {
        if in_quotes {
            if ch == '"' {
                in_quotes = false;
            } else {
                cur.push(ch);
            }
        } else if ch == '"' {
            in_quotes = true;
            has_token = true;
        } else if ch.is_whitespace() {
            if has_token {
                out.push(std::mem::take(&mut cur));
                has_token = false;
            }
        } else {
            cur.push(ch);
            has_token = true;
        }
    }
    if has_token {
        out.push(cur);
    }
    out
}

fn run_output(line: &str) -> Option<std::process::Output> {
    let parts = split_command(line);
    let (prog, args) = parts.split_first()?;
    Command::new(prog)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()
}

fn capture_impl(command: *const c_char) -> *mut c_char {
    let line = unsafe { arg(command) };
    match run_output(&line) {
        Some(output) => unsafe { gold_str(&String::from_utf8_lossy(&output.stdout)) },
        None => unsafe { gold_str("") },
    }
}

fn status_impl(command: *const c_char) -> i64 {
    let line = unsafe { arg(command) };
    match run_output(&line) {
        Some(output) => output.status.code().map(i64::from).unwrap_or(-1),
        None => -1,
    }
}

fn which_impl(program: *const c_char) -> *mut c_char {
    let needle = unsafe { arg(program) };
    let empty = || unsafe { gold_str("") };
    if needle.is_empty() {
        return empty();
    }
    if needle.contains('/') || needle.contains('\\') {
        return if std::path::Path::new(&needle).exists() {
            unsafe { gold_str(&needle) }
        } else {
            empty()
        };
    }
    let Some(path_var) = std::env::var_os("PATH") else {
        return empty();
    };
    for dir in std::env::split_paths(&path_var) {
        for ext in ["", ".exe", ".cmd", ".bat", ".com"] {
            let candidate = dir.join(format!("{needle}{ext}"));
            if candidate.is_file() {
                return unsafe { gold_str(&candidate.to_string_lossy()) };
            }
        }
    }
    empty()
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
    process__capture = capture_impl (command: *const c_char) -> *mut c_char;
    process__status = status_impl (command: *const c_char) -> i64;
    process__which = which_impl (program: *const c_char) -> *mut c_char;
}
