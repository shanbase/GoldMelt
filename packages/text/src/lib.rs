//! Text standard library for Gold, implemented in Rust.
//!
//! Like the Gold originals these routines are byte-oriented: strings are
//! UTF-8 but indexing/length are byte-based, which is correct for ASCII
//! text and safe for whole-substring use on UTF-8.

#![allow(non_snake_case, dead_code)]

use std::ffi::CStr;
use std::os::raw::c_char;
use std::slice;

extern "C" {
    fn __gold_str_alloc(size: i64) -> *mut c_char;
    fn __gold_array_new(count: i64, element_size: i64, fill_strings: i64) -> *mut u8;
    fn __gold_drop(value: *mut u8, kind: i64);
    fn __gold_rand_f64() -> f64;
}

// --- ABI helpers -----------------------------------------------------------

unsafe fn gold_bytes(text: &[u8]) -> *mut c_char {
    let ptr = __gold_str_alloc(text.len() as i64 + 1);
    std::ptr::copy_nonoverlapping(text.as_ptr(), ptr as *mut u8, text.len());
    *ptr.add(text.len()) = 0;
    ptr
}

unsafe fn gold_str(text: &str) -> *mut c_char {
    gold_bytes(text.as_bytes())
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
unsafe fn arr_i64(array: *const u8) -> &'static mut [i64] {
    let data = *(array.add(8) as *const *mut i64);
    slice::from_raw_parts_mut(data, arr_len(array))
}

#[inline]
unsafe fn new_str(count: i64) -> *mut u8 {
    __gold_array_new(count, 8, 1)
}

#[inline]
unsafe fn new_i64(count: i64) -> *mut u8 {
    __gold_array_new(count, 8, 0)
}

unsafe fn set_str(array: *mut u8, index: usize, bytes: &[u8]) {
    let slot = arr_strs(array).as_mut_ptr().add(index);
    __gold_drop(*slot as *mut u8, 1);
    *slot = gold_bytes(bytes);
}

// --- shared helpers ---------------------------------------------------------

fn is_space(code: i64) -> i64 {
    matches!(code, 32 | 9 | 10 | 13) as i64
}

fn split_bytes(text: &[u8]) -> Vec<&[u8]> {
    let mut words = Vec::new();
    let mut start: Option<usize> = None;
    for (i, &b) in text.iter().enumerate() {
        if is_space(b as i64) != 0 {
            if let Some(s) = start.take() {
                words.push(&text[s..i]);
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }
    if let Some(s) = start {
        words.push(&text[s..]);
    }
    words
}

fn split_impl(text: *const c_char) -> *mut u8 {
    unsafe {
        let words = split_bytes(cbytes(text));
        let out = new_str(words.len() as i64);
        for (i, word) in words.iter().enumerate() {
            set_str(out, i, word);
        }
        out
    }
}

// --- gtext ------------------------------------------------------------------

fn upper_impl(text: *const c_char) -> *mut c_char {
    unsafe {
        let bytes = cbytes(text);
        let mut out = Vec::with_capacity(bytes.len());
        for &b in bytes {
            out.push(if (b'a'..=b'z').contains(&b) { b - 32 } else { b });
        }
        gold_bytes(&out)
    }
}

fn lower_impl(text: *const c_char) -> *mut c_char {
    unsafe {
        let bytes = cbytes(text);
        let mut out = Vec::with_capacity(bytes.len());
        for &b in bytes {
            out.push(if (b'A'..=b'Z').contains(&b) { b + 32 } else { b });
        }
        gold_bytes(&out)
    }
}

fn trim_impl(text: *const c_char) -> *mut c_char {
    unsafe {
        let bytes = cbytes(text);
        let is_sp = |b: u8| is_space(b as i64) != 0;
        let start = bytes.iter().position(|&b| !is_sp(b)).unwrap_or(bytes.len());
        let end = bytes
            .iter()
            .rposition(|&b| !is_sp(b))
            .map(|i| i + 1)
            .unwrap_or(start);
        gold_bytes(&bytes[start..end.max(start)])
    }
}

fn contains_impl(haystack: *const c_char, needle: *const c_char) -> i64 {
    unsafe {
        let h = cbytes(haystack);
        let n = cbytes(needle);
        if n.is_empty() {
            return 1;
        }
        if n.len() > h.len() {
            return 0;
        }
        h.windows(n.len()).any(|w| w == n) as i64
    }
}

fn starts_with_impl(text: *const c_char, prefix: *const c_char) -> i64 {
    unsafe {
        let t = cbytes(text);
        let p = cbytes(prefix);
        (p.len() <= t.len() && &t[..p.len()] == p) as i64
    }
}

fn ends_with_impl(text: *const c_char, suffix: *const c_char) -> i64 {
    unsafe {
        let t = cbytes(text);
        let s = cbytes(suffix);
        (s.len() <= t.len() && &t[t.len() - s.len()..] == s) as i64
    }
}

fn split_words_impl(text: *const c_char) -> *mut u8 {
    split_impl(text)
}

fn reversed_impl(text: *const c_char) -> *mut c_char {
    unsafe {
        let bytes = cbytes(text);
        let out: Vec<u8> = bytes.iter().rev().copied().collect();
        gold_bytes(&out)
    }
}

fn title_case_impl(text: *const c_char) -> *mut c_char {
    unsafe {
        let bytes = cbytes(text);
        let mut out = Vec::with_capacity(bytes.len());
        let mut word_start = true;
        for &b in bytes {
            if is_space(b as i64) != 0 {
                out.push(b);
                word_start = true;
            } else if word_start {
                out.push(if (b'a'..=b'z').contains(&b) { b - 32 } else { b });
                word_start = false;
            } else {
                out.push(if (b'A'..=b'Z').contains(&b) { b + 32 } else { b });
            }
        }
        gold_bytes(&out)
    }
}

fn word_count_impl(text: *const c_char) -> i64 {
    unsafe { split_bytes(cbytes(text)).len() as i64 }
}

fn count_substr_impl(haystack: *const c_char, needle: *const c_char) -> i64 {
    unsafe {
        let h = cbytes(haystack).to_vec();
        let n = cbytes(needle).to_vec();
        if n.is_empty() || n.len() > h.len() {
            return 0;
        }
        let mut count: i64 = 0;
        let mut i = 0usize;
        while i + n.len() <= h.len() {
            if &h[i..i + n.len()] == n.as_slice() {
                count += 1;
                i += n.len();
            } else {
                i += 1;
            }
        }
        count
    }
}

fn replace_all_impl(text: *const c_char, from_text: *const c_char, to_text: *const c_char) -> *mut c_char {
    unsafe {
        let src = cbytes(text).to_vec();
        let from_b = cbytes(from_text).to_vec();
        let to_b = cbytes(to_text).to_vec();
        if from_b.is_empty() {
            return gold_bytes(&src);
        }
        let mut out: Vec<u8> = Vec::new();
        let mut i = 0usize;
        while i < src.len() {
            if i + from_b.len() <= src.len() && &src[i..i + from_b.len()] == from_b.as_slice() {
                out.extend_from_slice(&to_b);
                i += from_b.len();
            } else {
                out.push(src[i]);
                i += 1;
            }
        }
        gold_bytes(&out)
    }
}

fn repeat_impl(text: *const c_char, count: i64) -> *mut c_char {
    unsafe {
        if count <= 0 {
            return gold_bytes(b"");
        }
        let bytes = cbytes(text).to_vec();
        let mut out: Vec<u8> = Vec::new();
        let mut i = 0i64;
        while i < count {
            out.extend_from_slice(&bytes);
            i += 1;
        }
        gold_bytes(&out)
    }
}

fn to_int_impl(text: *const c_char) -> i64 {
    unsafe {
        let bytes = cbytes(text);
        let mut index = 0usize;
        let mut negative = false;
        if !bytes.is_empty() && bytes[0] == b'-' {
            negative = true;
            index = 1;
        }
        let mut value: i64 = 0;
        while index < bytes.len() {
            let code = bytes[index];
            if !(b'0'..=b'9').contains(&code) {
                break;
            }
            value = value.wrapping_mul(10).wrapping_add((code - b'0') as i64);
            index += 1;
        }
        if negative {
            value.wrapping_neg()
        } else {
            value
        }
    }
}

// --- gtoken -----------------------------------------------------------------

fn hash_impl(word: *const c_char, vocab: i64) -> i64 {
    unsafe {
        let bytes = cbytes(word);
        let mut h: i64 = 0;
        for &b in bytes {
            h = h.wrapping_mul(31).wrapping_add(b as i64);
        }
        let mut h = h % vocab;
        if h < 0 {
            h += vocab;
        }
        h
    }
}

fn encode_impl(text: *const c_char, vocab: i64) -> *mut u8 {
    unsafe {
        let words = split_bytes(cbytes(text));
        let out = new_i64(words.len() as i64);
        let data = arr_i64(out);
        for (i, word) in words.iter().enumerate() {
            data[i] = hash_bytes(word, vocab);
        }
        out
    }
}

fn hash_bytes(word: &[u8], vocab: i64) -> i64 {
    let mut h: i64 = 0;
    for &b in word {
        h = h.wrapping_mul(31).wrapping_add(b as i64);
    }
    let mut h = h % vocab;
    if h < 0 {
        h += vocab;
    }
    h
}

fn normalize_impl(text: *const c_char) -> *mut c_char {
    unsafe {
        let bytes = cbytes(text);
        let mut out = Vec::with_capacity(bytes.len());
        for &b in bytes {
            if (b'A'..=b'Z').contains(&b) {
                out.push(b + 32);
            } else if (b'a'..=b'z').contains(&b) || (b'0'..=b'9').contains(&b) {
                out.push(b);
            } else {
                out.push(b' ');
            }
        }
        gold_bytes(&out)
    }
}

fn words_impl(text: *const c_char) -> *mut u8 {
    unsafe {
        let normalized = normalize_impl(text);
        let result = split_impl(normalized);
        __gold_drop(normalized as *mut u8, 1);
        result
    }
}

fn table_slots_impl(vocab: i64) -> i64 {
    vocab - vocab / 8
}
fn oov_base_impl(vocab: i64) -> i64 {
    table_slots_impl(vocab)
}
fn oov_size_impl(vocab: i64) -> i64 {
    vocab / 8
}

unsafe fn str_eq_at(array: *const u8, index: usize, word: &[u8]) -> bool {
    let slot = *arr_strs(array).get_unchecked(index);
    !slot.is_null() && cbytes(slot) == word
}

fn probe_impl(table: *mut u8, word: *const c_char) -> i64 {
    unsafe {
        let size = arr_len(table) as i64;
        if size <= 0 {
            return 0;
        }
        let wb = cbytes(word);
        let start = hash_bytes(wb, size);
        for probes in 0..size {
            let mut slot = start + probes;
            if slot >= size {
                slot -= size;
            }
            let entry = *arr_strs(table).get_unchecked(slot as usize);
            if entry.is_null() || cbytes(entry).is_empty() || cbytes(entry) == wb {
                return slot;
            }
        }
        start
    }
}

fn build_table_impl(corpus_words: *mut u8, vocab: i64) -> *mut u8 {
    unsafe {
        let size = table_slots_impl(vocab);
        let table = new_str(size);
        for i in 0..size.max(0) as usize {
            set_str(table, i, b"");
        }
        let words = arr_strs(corpus_words);
        for i in 0..words.len() {
            let word = cbytes(words[i]);
            let owned = gold_bytes(word);
            let slot = probe_impl(table, owned) as usize;
            __gold_drop(owned as *mut u8, 1);
            let entry = *arr_strs(table).get_unchecked(slot);
            if entry.is_null() || cbytes(entry).is_empty() {
                set_str(table, slot, word);
            }
        }
        table
    }
}

fn table_from_lines_impl(lines: *mut u8, vocab: i64) -> *mut u8 {
    unsafe {
        let size = table_slots_impl(vocab);
        let table = new_str(size);
        for i in 0..size.max(0) as usize {
            set_str(table, i, b"");
        }
        let src = arr_strs(lines);
        let limit = src.len().min(size.max(0) as usize);
        for i in 0..limit {
            set_str(table, i, cbytes(src[i]));
        }
        table
    }
}

fn encode_table_impl(table: *mut u8, text: *const c_char, vocab: i64) -> *mut u8 {
    unsafe {
        let normalized = normalize_impl(text);
        let tokens = split_impl(normalized);
        __gold_drop(normalized as *mut u8, 1);
        let toks = arr_strs(tokens);
        let out = new_i64(toks.len() as i64);
        let data = arr_i64(out);
        let base = oov_base_impl(vocab);
        let span = oov_size_impl(vocab);
        for (i, tok) in toks.iter().enumerate() {
            let slot = probe_impl(table, *tok);
            let word = cbytes(*tok);
            if str_eq_at(table, slot as usize, word) {
                data[i] = slot;
            } else {
                data[i] = base + hash_bytes(word, span);
            }
        }
        __gold_drop(tokens as *mut u8, 5);
        out
    }
}

fn tag_of_impl(line: *const c_char) -> i64 {
    unsafe {
        let bytes = cbytes(line);
        let tab = bytes.iter().position(|&b| b == 9).unwrap_or(bytes.len());
        let mut value: i64 = 0;
        for &b in &bytes[..tab] {
            if !(b'0'..=b'9').contains(&b) {
                break;
            }
            value = value.wrapping_mul(10).wrapping_add((b - b'0') as i64);
        }
        value
    }
}

fn body_of_impl(line: *const c_char) -> *mut c_char {
    unsafe {
        let bytes = cbytes(line);
        let tab = bytes.iter().position(|&b| b == 9).unwrap_or(bytes.len());
        let start = (tab + 1).min(bytes.len());
        gold_bytes(&bytes[start..])
    }
}

// --- gmarkov ---------------------------------------------------------------

fn word_index_impl(vocab: *mut u8, count: i64, word: *const c_char) -> i64 {
    unsafe {
        let wb = cbytes(word);
        let entries = arr_strs(vocab);
        for i in 0..(count.max(0) as usize).min(entries.len()) {
            if cbytes(entries[i]) == wb {
                return i as i64;
            }
        }
        -1
    }
}

fn collect_vocab_impl(lines: *mut u8, n: i64, vocab: *mut u8) -> i64 {
    unsafe {
        let lns = arr_strs(lines);
        let limit = (n.max(0) as usize).min(lns.len());
        let mut count = 0i64;
        for i in 0..limit {
            let line = lns[i];
            if line.is_null() {
                continue;
            }
            for word in split_bytes(cbytes(line)) {
                let tmp = gold_bytes(word);
                let found = word_index_impl(vocab, count, tmp);
                __gold_drop(tmp as *mut u8, 1);
                if found < 0 {
                    set_str(vocab, count as usize, word);
                    count += 1;
                }
            }
        }
        count
    }
}

fn train_counts_impl(lines: *mut u8, n: i64, vocab: *mut u8, count: i64) -> *mut u8 {
    unsafe {
        let width = count + 1;
        let out = new_i64(width * width);
        let data = arr_i64(out);
        let lns = arr_strs(lines);
        let limit = (n.max(0) as usize).min(lns.len());
        for i in 0..limit {
            let line = lns[i];
            if line.is_null() {
                continue;
            }
            let mut prev = count;
            for word in split_bytes(cbytes(line)) {
                let tmp = gold_bytes(word);
                let next = word_index_impl(vocab, count, tmp);
                __gold_drop(tmp as *mut u8, 1);
                if next >= 0 {
                    data[(prev * width + next) as usize] += 1;
                    prev = next;
                }
            }
        }
        out
    }
}

fn generate_impl(counts: *mut u8, vocab: *mut u8, count: i64, start: i64, steps: i64) -> *mut c_char {
    unsafe {
        let width = count + 1;
        let cdata = arr_i64(counts);
        let mut prev = count;
        if start >= 0 && start < count {
            prev = start;
        }
        let mut result: Vec<u8> = Vec::new();
        for _ in 0..steps.max(0) {
            let row = (prev * width) as usize;
            let mut total: i64 = 0;
            for k in 0..width.max(0) as usize {
                total += cdata[row + k];
            }
            if total <= 0 {
                prev = count;
                continue;
            }
            let pick = __gold_rand_f64() * total as f64;
            let mut acc = 0.0f64;
            let mut next = -1i64;
            for k in 0..width.max(0) as usize {
                acc += cdata[row + k] as f64;
                if next < 0 && pick < acc {
                    next = k as i64;
                }
            }
            if next < 0 || next == count {
                next = count;
            }
            if next != count {
                if !result.is_empty() {
                    result.push(b' ');
                }
                let word = cbytes(*arr_strs(vocab).get_unchecked(next as usize));
                result.extend_from_slice(word);
                prev = next;
            }
        }
        gold_bytes(&result)
    }
}

// --- exports ----------------------------------------------------------------

macro_rules! export {
    ($($name:ident = $target:ident ($($p:ident: $t:ty),*) -> $r:ty;)*) => {$(
        #[no_mangle]
        pub extern "C" fn $name($($p: $t),*) -> $r {
            $target($($p),*)
        }
    )*};
}

export! {
    // shared
    gtext__is_space = is_space (code: i64) -> i64;
    gtoken__is_space = is_space (code: i64) -> i64;
    gmarkov__is_space = is_space (code: i64) -> i64;
    text__is_space = is_space (code: i64) -> i64;
    // gtext
    gtext__upper = upper_impl (text: *const c_char) -> *mut c_char;
    gtext__lower = lower_impl (text: *const c_char) -> *mut c_char;
    gtext__trim = trim_impl (text: *const c_char) -> *mut c_char;
    gtext__contains = contains_impl (haystack: *const c_char, needle: *const c_char) -> i64;
    gtext__starts_with = starts_with_impl (text: *const c_char, prefix: *const c_char) -> i64;
    gtext__ends_with = ends_with_impl (text: *const c_char, suffix: *const c_char) -> i64;
    gtext__split_words = split_words_impl (text: *const c_char) -> *mut u8;
    gtext__to_int = to_int_impl (text: *const c_char) -> i64;
    // gtoken
    gtoken__split = split_impl (text: *const c_char) -> *mut u8;
    gtoken__hash = hash_impl (word: *const c_char, vocab: i64) -> i64;
    gtoken__encode = encode_impl (text: *const c_char, vocab: i64) -> *mut u8;
    gtoken__normalize = normalize_impl (text: *const c_char) -> *mut c_char;
    gtoken__words = words_impl (text: *const c_char) -> *mut u8;
    gtoken__table_slots = table_slots_impl (vocab: i64) -> i64;
    gtoken__oov_base = oov_base_impl (vocab: i64) -> i64;
    gtoken__oov_size = oov_size_impl (vocab: i64) -> i64;
    gtoken__probe = probe_impl (table: *mut u8, word: *const c_char) -> i64;
    gtoken__build_table = build_table_impl (corpus_words: *mut u8, vocab: i64) -> *mut u8;
    gtoken__table_from_lines = table_from_lines_impl (lines: *mut u8, vocab: i64) -> *mut u8;
    gtoken__encode_table = encode_table_impl (table: *mut u8, text: *const c_char, vocab: i64) -> *mut u8;
    gtoken__tag_of = tag_of_impl (line: *const c_char) -> i64;
    gtoken__body_of = body_of_impl (line: *const c_char) -> *mut c_char;
    // gmarkov
    gmarkov__split = split_impl (text: *const c_char) -> *mut u8;
    gmarkov__word_index = word_index_impl (vocab: *mut u8, count: i64, word: *const c_char) -> i64;
    gmarkov__collect_vocab = collect_vocab_impl (lines: *mut u8, n: i64, vocab: *mut u8) -> i64;
    gmarkov__train_counts = train_counts_impl (lines: *mut u8, n: i64, vocab: *mut u8, count: i64) -> *mut u8;
    gmarkov__generate = generate_impl (counts: *mut u8, vocab: *mut u8, count: i64, start: i64, steps: i64) -> *mut c_char;
    // text (merged namespace)
    text__upper = upper_impl (text: *const c_char) -> *mut c_char;
    text__lower = lower_impl (text: *const c_char) -> *mut c_char;
    text__trim = trim_impl (text: *const c_char) -> *mut c_char;
    text__contains = contains_impl (haystack: *const c_char, needle: *const c_char) -> i64;
    text__starts_with = starts_with_impl (text: *const c_char, prefix: *const c_char) -> i64;
    text__ends_with = ends_with_impl (text: *const c_char, suffix: *const c_char) -> i64;
    text__split_words = split_words_impl (text: *const c_char) -> *mut u8;
    text__to_int = to_int_impl (text: *const c_char) -> i64;
    text__split = split_impl (text: *const c_char) -> *mut u8;
    text__hash = hash_impl (word: *const c_char, vocab: i64) -> i64;
    text__encode = encode_impl (text: *const c_char, vocab: i64) -> *mut u8;
    text__normalize = normalize_impl (text: *const c_char) -> *mut c_char;
    text__words = words_impl (text: *const c_char) -> *mut u8;
    text__table_slots = table_slots_impl (vocab: i64) -> i64;
    text__oov_base = oov_base_impl (vocab: i64) -> i64;
    text__oov_size = oov_size_impl (vocab: i64) -> i64;
    text__probe = probe_impl (table: *mut u8, word: *const c_char) -> i64;
    text__build_table = build_table_impl (corpus_words: *mut u8, vocab: i64) -> *mut u8;
    text__table_from_lines = table_from_lines_impl (lines: *mut u8, vocab: i64) -> *mut u8;
    text__encode_table = encode_table_impl (table: *mut u8, text: *const c_char, vocab: i64) -> *mut u8;
    text__tag_of = tag_of_impl (line: *const c_char) -> i64;
    text__body_of = body_of_impl (line: *const c_char) -> *mut c_char;
    text__word_index = word_index_impl (vocab: *mut u8, count: i64, word: *const c_char) -> i64;
    text__collect_vocab = collect_vocab_impl (lines: *mut u8, n: i64, vocab: *mut u8) -> i64;
    text__train_counts = train_counts_impl (lines: *mut u8, n: i64, vocab: *mut u8, count: i64) -> *mut u8;
    text__generate = generate_impl (counts: *mut u8, vocab: *mut u8, count: i64, start: i64, steps: i64) -> *mut c_char;
    text__count_substr = count_substr_impl (haystack: *const c_char, needle: *const c_char) -> i64;
    text__replace_all = replace_all_impl (text: *const c_char, from_text: *const c_char, to_text: *const c_char) -> *mut c_char;
    text__repeat = repeat_impl (text: *const c_char, count: i64) -> *mut c_char;
    text__reversed = reversed_impl (text: *const c_char) -> *mut c_char;
    text__title_case = title_case_impl (text: *const c_char) -> *mut c_char;
    text__word_count = word_count_impl (text: *const c_char) -> i64;
}
