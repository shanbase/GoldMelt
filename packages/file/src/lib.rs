//! Line-oriented file helpers for Gold, implemented in Rust.
//!
//! Built on the Melt runtime file intrinsics (`__gold_read_file`,
//! `__gold_write_file`, `__gold_append_file`). A missing file reads as an
//! empty string, which yields zero lines.

#![allow(non_snake_case, dead_code)]

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::slice;

extern "C" {
    fn __gold_str_alloc(size: i64) -> *mut c_char;
    fn __gold_array_new(count: i64, element_size: i64, fill_strings: i64) -> *mut u8;
    fn __gold_drop(value: *mut u8, kind: i64);
    fn __gold_read_file(path: *const c_char) -> *mut c_char;
    fn __gold_write_file(path: *const c_char, content: *const c_char) -> i64;
    fn __gold_append_file(path: *const c_char, content: *const c_char) -> i64;
}

unsafe fn gold_bytes(text: &[u8]) -> *mut c_char {
    let ptr = __gold_str_alloc(text.len() as i64 + 1);
    std::ptr::copy_nonoverlapping(text.as_ptr(), ptr as *mut u8, text.len());
    *ptr.add(text.len()) = 0;
    ptr
}

#[inline]
unsafe fn cbytes(ptr: *const c_char) -> &'static [u8] {
    CStr::from_ptr(ptr).to_bytes()
}

#[inline]
unsafe fn arr_len(array: *const u8) -> usize {
    *(array as *const i64) as usize
}

#[inline]
unsafe fn arr_strs(array: *const u8) -> &'static mut [*mut c_char] {
    let data = *(array.add(8) as *const *mut *mut c_char);
    slice::from_raw_parts_mut(data, arr_len(array))
}

#[inline]
unsafe fn new_str(count: i64) -> *mut u8 {
    __gold_array_new(count, 8, 1)
}

unsafe fn set_str(array: *mut u8, index: usize, bytes: &[u8]) {
    let slot = arr_strs(array).as_mut_ptr().add(index);
    __gold_drop(*slot as *mut u8, 1);
    *slot = gold_bytes(bytes);
}

fn read_lines_impl(path: *const c_char) -> *mut u8 {
    unsafe {
        let text = __gold_read_file(path);
        let bytes = cbytes(text);

        // Count lines exactly like the Gold implementation: each iteration
        // consumes one line including its terminator.
        let mut count = 0i64;
        let mut index = 0usize;
        while index < bytes.len() {
            count += 1;
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            index += 1;
        }

        let lines = new_str(count);
        let mut slot = 0usize;
        let mut start = 0usize;
        let mut index = 0usize;
        while index < bytes.len() {
            if bytes[index] == b'\n' {
                let mut end = index;
                if end > start && bytes[end - 1] == b'\r' {
                    end -= 1;
                }
                set_str(lines, slot, &bytes[start..end]);
                slot += 1;
                index += 1;
                start = index;
            } else {
                index += 1;
            }
        }
        if start < bytes.len() {
            let mut end = bytes.len();
            if bytes[end - 1] == b'\r' {
                end -= 1;
            }
            set_str(lines, slot, &bytes[start..end]);
        }
        // `text` owns the buffer `bytes` borrows; drop it only now that
        // every line has been copied into the result array.
        __gold_drop(text as *mut u8, 1);
        lines
    }
}

fn joined_lines(lines: *const u8) -> CString {
    unsafe {
        let entries = arr_strs(lines as *mut u8);
        let mut text: Vec<u8> = Vec::new();
        for entry in entries.iter() {
            if !entry.is_null() {
                text.extend_from_slice(cbytes(*entry));
            }
            text.push(b'\n');
        }
        CString::new(text).unwrap_or_default()
    }
}

fn exists_impl(path: *const c_char) -> i64 {
    unsafe {
        let text = String::from_utf8_lossy(cbytes(path)).into_owned();
        std::path::Path::new(&text).exists() as i64
    }
}

fn count_lines_impl(path: *const c_char) -> i64 {
    unsafe {
        let lines = read_lines_impl(path);
        let count = arr_len(lines) as i64;
        __gold_drop(lines, 5);
        count
    }
}

fn append_text_impl(path: *const c_char, content: *const c_char) -> i64 {
    unsafe { __gold_append_file(path, content) }
}

fn write_lines_impl(path: *const c_char, lines: *mut u8) -> i64 {
    unsafe {
        let text = joined_lines(lines);
        __gold_write_file(path, text.as_ptr())
    }
}

fn append_lines_impl(path: *const c_char, lines: *mut u8) -> i64 {
    unsafe {
        let text = joined_lines(lines);
        __gold_append_file(path, text.as_ptr())
    }
}

fn list_names_impl(path: *const c_char) -> *mut c_char {
    unsafe {
        let dir = String::from_utf8_lossy(cbytes(path)).into_owned();
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_) => return gold_bytes(&[]),
        };
        let mut names: Vec<String> = Vec::new();
        for entry in entries.flatten() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        gold_bytes(names.join("\n").as_bytes())
    }
}

fn file_size_impl(path: *const c_char) -> i64 {
    unsafe {
        let text = String::from_utf8_lossy(cbytes(path)).into_owned();
        match std::fs::metadata(&text) {
            Ok(meta) if meta.is_file() => meta.len() as i64,
            _ => -1,
        }
    }
}

fn delete_file_impl(path: *const c_char) -> i64 {
    unsafe {
        let text = String::from_utf8_lossy(cbytes(path)).into_owned();
        std::fs::remove_file(&text).is_ok() as i64
    }
}

fn copy_file_impl(src: *const c_char, dst: *const c_char) -> i64 {
    unsafe {
        let from = String::from_utf8_lossy(cbytes(src)).into_owned();
        let to = String::from_utf8_lossy(cbytes(dst)).into_owned();
        std::fs::copy(&from, &to).is_ok() as i64
    }
}

fn make_dirs_impl(path: *const c_char) -> i64 {
    unsafe {
        let text = String::from_utf8_lossy(cbytes(path)).into_owned();
        std::fs::create_dir_all(&text).is_ok() as i64
    }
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
    file__read_lines = read_lines_impl (path: *const c_char) -> *mut u8;
    file__write_lines = write_lines_impl (path: *const c_char, lines: *mut u8) -> i64;
    file__append_lines = append_lines_impl (path: *const c_char, lines: *mut u8) -> i64;
    file__exists = exists_impl (path: *const c_char) -> i64;
    file__count_lines = count_lines_impl (path: *const c_char) -> i64;
    file__append_text = append_text_impl (path: *const c_char, content: *const c_char) -> i64;
    gfile__read_lines = read_lines_impl (path: *const c_char) -> *mut u8;
    gfile__write_lines = write_lines_impl (path: *const c_char, lines: *mut u8) -> i64;
    gfile__append_lines = append_lines_impl (path: *const c_char, lines: *mut u8) -> i64;
    file__list_names = list_names_impl (path: *const c_char) -> *mut c_char;
    file__file_size = file_size_impl (path: *const c_char) -> i64;
    file__delete_file = delete_file_impl (path: *const c_char) -> i64;
    file__copy_file = copy_file_impl (src: *const c_char, dst: *const c_char) -> i64;
    file__make_dirs = make_dirs_impl (path: *const c_char) -> i64;
}
