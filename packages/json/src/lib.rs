//! General-purpose JSON for Gold — parse, query, build, and serialize
//! arbitrary JSON values. Pure Rust (no external crates), so the package
//! works both embedded in Melt and installed through Forge.
//!
//! Gold has no struct/map types, so values are addressed by path strings
//! such as `"$.users[0].name"` (the leading `$` is optional). Every
//! lookup takes the JSON text plus a path; missing paths return empty /
//! zero / false results instead of trapping.

#![allow(non_snake_case, dead_code)]

use std::ffi::{CStr, c_char};

unsafe extern "C" {
    fn __gold_str_alloc(size: i64) -> *mut c_char;
}

// ---------------------------------------------------------------------------
// Value model
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

// ---------------------------------------------------------------------------
// Parser (recursive descent over the input bytes)
// ---------------------------------------------------------------------------

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    fn parse(&mut self) -> Result<Value, ()> {
        self.skip_ws();
        let value = self.value()?;
        self.skip_ws();
        if self.pos == self.bytes.len() {
            Ok(value)
        } else {
            Err(())
        }
    }

    fn skip_ws(&mut self) {
        while matches!(self.bytes.get(self.pos), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn value(&mut self) -> Result<Value, ()> {
        match self.peek().ok_or(())? {
            b'n' => self.literal("null", Value::Null),
            b't' => self.literal("true", Value::Bool(true)),
            b'f' => self.literal("false", Value::Bool(false)),
            b'"' => Ok(Value::Str(self.string()?)),
            b'[' => self.array(),
            b'{' => self.object(),
            b'-' | b'0'..=b'9' => self.number(),
            _ => Err(()),
        }
    }

    fn literal(&mut self, text: &str, value: Value) -> Result<Value, ()> {
        if self.bytes[self.pos..].starts_with(text.as_bytes()) {
            self.pos += text.len();
            Ok(value)
        } else {
            Err(())
        }
    }

    fn number(&mut self) -> Result<Value, ()> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(()),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(());
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(());
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        std::str::from_utf8(&self.bytes[start..self.pos])
            .ok()
            .and_then(|text| text.parse::<f64>().ok())
            .map(Value::Num)
            .ok_or(())
    }

    fn string(&mut self) -> Result<String, ()> {
        if self.peek() != Some(b'"') {
            return Err(());
        }
        self.pos += 1;
        let mut out = String::new();
        loop {
            let byte = self.peek().ok_or(())?;
            self.pos += 1;
            match byte {
                b'"' => return Ok(out),
                b'\\' => {
                    let escaped = self.peek().ok_or(())?;
                    self.pos += 1;
                    match escaped {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.hex4()?;
                            if (0xD800..0xDC00).contains(&code) {
                                // High surrogate: expect a low surrogate next.
                                if self.peek() == Some(b'\\')
                                    && self.bytes.get(self.pos + 1) == Some(&b'u')
                                {
                                    self.pos += 2;
                                    let low = self.hex4()?;
                                    if !(0xDC00..0xE000).contains(&low) {
                                        return Err(());
                                    }
                                    let combined =
                                        0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                                    out.push(char::from_u32(combined).ok_or(())?);
                                } else {
                                    return Err(());
                                }
                            } else if (0xDC00..0xE000).contains(&code) {
                                return Err(());
                            } else {
                                out.push(char::from_u32(code).ok_or(())?);
                            }
                        }
                        _ => return Err(()),
                    }
                }
                0x00..=0x1F => return Err(()),
                _ => {
                    // Copy the full UTF-8 sequence starting at this byte.
                    let start = self.pos - 1;
                    let width = utf8_width(byte);
                    if start + width > self.bytes.len() {
                        return Err(());
                    }
                    match std::str::from_utf8(&self.bytes[start..start + width]) {
                        Ok(text) => {
                            out.push_str(text);
                            self.pos = start + width;
                        }
                        Err(_) => return Err(()),
                    }
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, ()> {
        let mut value: u32 = 0;
        for _ in 0..4 {
            let byte = self.peek().ok_or(())?;
            self.pos += 1;
            let digit = match byte {
                b'0'..=b'9' => u32::from(byte - b'0'),
                b'a'..=b'f' => u32::from(byte - b'a') + 10,
                b'A'..=b'F' => u32::from(byte - b'A') + 10,
                _ => return Err(()),
            };
            value = value * 16 + digit;
        }
        Ok(value)
    }

    fn array(&mut self) -> Result<Value, ()> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Value::Arr(items));
        }
        loop {
            self.skip_ws();
            items.push(self.value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Value::Arr(items));
                }
                _ => return Err(()),
            }
        }
    }

    fn object(&mut self) -> Result<Value, ()> {
        self.pos += 1; // '{'
        let mut pairs = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Value::Obj(pairs));
        }
        loop {
            self.skip_ws();
            let key = self.string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(());
            }
            self.pos += 1;
            self.skip_ws();
            let value = self.value()?;
            pairs.push((key, value));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Value::Obj(pairs));
                }
                _ => return Err(()),
            }
        }
    }
}

fn utf8_width(first: u8) -> usize {
    match first {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF7 => 4,
        _ => 1,
    }
}

fn parse(text: &str) -> Result<Value, ()> {
    Parser::new(text).parse()
}

// ---------------------------------------------------------------------------
// Serializer
// ---------------------------------------------------------------------------

fn escape_into(text: &str, out: &mut String) {
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
}

fn format_number(value: f64) -> String {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        format!("{}", value as i64)
    } else if value.is_finite() {
        let text = format!("{value}");
        text
    } else {
        "null".to_owned()
    }
}

fn write_value(value: &Value, pretty: bool, indent: usize, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Num(n) => out.push_str(&format_number(*n)),
        Value::Str(s) => {
            out.push('"');
            escape_into(s, out);
            out.push('"');
        }
        Value::Arr(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                if pretty {
                    out.push('\n');
                    out.push_str(&"  ".repeat(indent + 1));
                }
                write_value(item, pretty, indent + 1, out);
            }
            if pretty {
                out.push('\n');
                out.push_str(&"  ".repeat(indent));
            }
            out.push(']');
        }
        Value::Obj(pairs) => {
            if pairs.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            for (index, (key, item)) in pairs.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                if pretty {
                    out.push('\n');
                    out.push_str(&"  ".repeat(indent + 1));
                }
                out.push('"');
                escape_into(key, out);
                out.push_str(if pretty { "\": " } else { "\":" });
                write_value(item, pretty, indent + 1, out);
            }
            if pretty {
                out.push('\n');
                out.push_str(&"  ".repeat(indent));
            }
            out.push('}');
        }
    }
}

fn serialize(value: &Value, pretty: bool) -> String {
    let mut out = String::new();
    write_value(value, pretty, 0, &mut out);
    out
}

// ---------------------------------------------------------------------------
// Path lookup: "$.users[0].name", "users[0].name", "" and "$" mean the root.
// ---------------------------------------------------------------------------

fn lookup<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    let path = path.strip_prefix('$').unwrap_or(path);
    // Accept a bare leading key ("users[0]") as if it were ".users[0]".
    let normalized;
    let path = match path.as_bytes().first() {
        Some(b'.' | b'[') | None => path,
        _ => {
            normalized = format!(".{path}");
            &normalized
        }
    };
    let bytes = path.as_bytes();
    let mut pos = 0;
    let mut current = root;
    while pos < bytes.len() {
        match bytes[pos] {
            b'.' => {
                pos += 1;
                let start = pos;
                while pos < bytes.len()
                    && (bytes[pos].is_ascii_alphanumeric() || bytes[pos] == b'_')
                {
                    pos += 1;
                }
                if start == pos {
                    return None;
                }
                let key = &path[start..pos];
                current = match current {
                    Value::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v)?,
                    _ => return None,
                };
            }
            b'[' => {
                pos += 1;
                let start = pos;
                while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                    pos += 1;
                }
                if start == pos || bytes.get(pos) != Some(&b']') {
                    return None;
                }
                let index: usize = path[start..pos].parse().ok()?;
                pos += 1;
                current = match current {
                    Value::Arr(items) => items.get(index)?,
                    _ => return None,
                };
            }
            _ => return None,
        }
    }
    Some(current)
}

// ---------------------------------------------------------------------------
// ABI helpers
// ---------------------------------------------------------------------------

unsafe fn ret(s: &str) -> *mut c_char {
    let p = unsafe { __gold_str_alloc(s.len() as i64 + 1) };
    if !p.is_null() {
        unsafe {
            std::ptr::copy_nonoverlapping(s.as_ptr(), p.cast(), s.len());
            *p.add(s.len()) = 0;
        }
    }
    p
}

unsafe fn arg(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

/// Gold `[str]` array layout: `[i64 count][ptr data][ptr elements...]`.
unsafe fn str_array(p: *mut u8) -> Vec<String> {
    if p.is_null() {
        return Vec::new();
    }
    unsafe {
        let count = *(p as *const i64);
        let data = *(p.add(8) as *const *mut *mut c_char);
        let mut out = Vec::new();
        for i in 0..count.max(0) {
            let element = *data.add(i as usize);
            out.push(if element.is_null() {
                String::new()
            } else {
                CStr::from_ptr(element).to_string_lossy().into_owned()
            });
        }
        out
    }
}

unsafe extern "C" {
    fn __gold_array_new(count: i64, element_size: i64, fill_strings: i64) -> *mut u8;
    fn __gold_drop(value: *mut u8, kind: i64);
}

unsafe fn ret_str_array(items: &[String]) -> *mut u8 {
    let array = unsafe { __gold_array_new(items.len() as i64, 8, 1) };
    if array.is_null() {
        return array;
    }
    unsafe {
        let data_ptr = *(array.add(8) as *const *mut *mut c_char);
        for (index, item) in items.iter().enumerate() {
            let slot = data_ptr.add(index);
            __gold_drop(*slot as *mut u8, 1);
            *slot = ret(item);
        }
    }
    array
}

// ---------------------------------------------------------------------------
// Exports: {import-name}__{function} with import name `json`.
// ---------------------------------------------------------------------------

#[unsafe(no_mangle)]
pub extern "C" fn json__valid(p: *const c_char) -> i64 {
    let text = unsafe { arg(p) };
    i64::from(parse(&text).is_ok())
}

#[unsafe(no_mangle)]
pub extern "C" fn json__pretty(p: *const c_char) -> *mut c_char {
    let text = unsafe { arg(p) };
    let out = parse(&text).map(|v| serialize(&v, true)).unwrap_or_default();
    unsafe { ret(&out) }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__compact(p: *const c_char) -> *mut c_char {
    let text = unsafe { arg(p) };
    let out = parse(&text)
        .map(|v| serialize(&v, false))
        .unwrap_or_default();
    unsafe { ret(&out) }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__kind(text_p: *const c_char, path_p: *const c_char) -> *mut c_char {
    let (text, path) = (unsafe { arg(text_p) }, unsafe { arg(path_p) });
    let out = match parse(&text).ok().and_then(|v| lookup(&v, &path).cloned()) {
        Some(Value::Null) => "null",
        Some(Value::Bool(_)) => "bool",
        Some(Value::Num(_)) => "number",
        Some(Value::Str(_)) => "string",
        Some(Value::Arr(_)) => "array",
        Some(Value::Obj(_)) => "object",
        None => "",
    };
    unsafe { ret(out) }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__length(text_p: *const c_char, path_p: *const c_char) -> i64 {
    let (text, path) = (unsafe { arg(text_p) }, unsafe { arg(path_p) });
    match parse(&text).ok().and_then(|v| lookup(&v, &path).cloned()) {
        Some(Value::Arr(items)) => items.len() as i64,
        Some(Value::Obj(pairs)) => pairs.len() as i64,
        Some(Value::Str(s)) => s.chars().count() as i64,
        Some(_) => 0,
        None => -1,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__get_str(text_p: *const c_char, path_p: *const c_char) -> *mut c_char {
    let (text, path) = (unsafe { arg(text_p) }, unsafe { arg(path_p) });
    let out = match parse(&text).ok().and_then(|v| lookup(&v, &path).cloned()) {
        Some(Value::Str(s)) => s,
        Some(Value::Num(n)) => format_number(n),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    };
    unsafe { ret(&out) }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__get_i64(text_p: *const c_char, path_p: *const c_char) -> i64 {
    let (text, path) = (unsafe { arg(text_p) }, unsafe { arg(path_p) });
    match parse(&text).ok().and_then(|v| lookup(&v, &path).cloned()) {
        Some(Value::Num(n)) => n as i64,
        Some(Value::Str(s)) => s.trim().parse::<f64>().map(|n| n as i64).unwrap_or(0),
        Some(Value::Bool(b)) => i64::from(b),
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__get_f64(text_p: *const c_char, path_p: *const c_char) -> f64 {
    let (text, path) = (unsafe { arg(text_p) }, unsafe { arg(path_p) });
    match parse(&text).ok().and_then(|v| lookup(&v, &path).cloned()) {
        Some(Value::Num(n)) => n,
        Some(Value::Str(s)) => s.trim().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__get_bool(text_p: *const c_char, path_p: *const c_char) -> i64 {
    let (text, path) = (unsafe { arg(text_p) }, unsafe { arg(path_p) });
    i64::from(matches!(
        parse(&text).ok().and_then(|v| lookup(&v, &path).cloned()),
        Some(Value::Bool(true))
    ))
}

#[unsafe(no_mangle)]
pub extern "C" fn json__keys_at(text_p: *const c_char, path_p: *const c_char) -> *mut u8 {
    let (text, path) = (unsafe { arg(text_p) }, unsafe { arg(path_p) });
    let keys: Vec<String> = match parse(&text).ok().and_then(|v| lookup(&v, &path).cloned()) {
        Some(Value::Obj(pairs)) => pairs.into_iter().map(|(k, _)| k).collect(),
        _ => Vec::new(),
    };
    unsafe { ret_str_array(&keys) }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__escape(p: *const c_char) -> *mut c_char {
    let text = unsafe { arg(p) };
    let mut out = String::new();
    escape_into(&text, &mut out);
    unsafe { ret(&out) }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__quote(p: *const c_char) -> *mut c_char {
    let text = unsafe { arg(p) };
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    escape_into(&text, &mut out);
    out.push('"');
    unsafe { ret(&out) }
}

/// Build a JSON array text from raw JSON texts; "" if any item is invalid.
#[unsafe(no_mangle)]
pub extern "C" fn json__array_text(items_p: *mut u8) -> *mut c_char {
    let items = unsafe { str_array(items_p) };
    let mut values = Vec::with_capacity(items.len());
    for item in &items {
        match parse(item) {
            Ok(value) => values.push(value),
            Err(()) => return unsafe { ret("") },
        }
    }
    let out = serialize(&Value::Arr(values), false);
    unsafe { ret(&out) }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__has(text_p: *const c_char, path_p: *const c_char) -> i64 {
    let (text, path) = (unsafe { arg(text_p) }, unsafe { arg(path_p) });
    match parse(&text) {
        Ok(v) => i64::from(lookup(&v, &path).is_some()),
        Err(()) => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__get_raw(text_p: *const c_char, path_p: *const c_char) -> *mut c_char {
    let (text, path) = (unsafe { arg(text_p) }, unsafe { arg(path_p) });
    let out = match parse(&text).ok().and_then(|v| lookup(&v, &path).cloned()) {
        Some(v) => serialize(&v, false),
        None => String::new(),
    };
    unsafe { ret(&out) }
}

/// Build a JSON object text from keys and raw JSON value texts; "" if the
/// lengths differ or any value is invalid JSON.
#[unsafe(no_mangle)]
pub extern "C" fn json__object_text(keys_p: *mut u8, values_p: *mut u8) -> *mut c_char {
    let keys = unsafe { str_array(keys_p) };
    let values = unsafe { str_array(values_p) };
    if keys.len() != values.len() {
        return unsafe { ret("") };
    }
    let mut pairs = Vec::with_capacity(keys.len());
    for (key, raw) in keys.into_iter().zip(values.iter()) {
        match parse(raw) {
            Ok(value) => pairs.push((key, value)),
            Err(()) => return unsafe { ret("") },
        }
    }
    let out = serialize(&Value::Obj(pairs), false);
    unsafe { ret(&out) }
}

#[unsafe(no_mangle)]
pub extern "C" fn json__count_keys(text_p: *const c_char, path_p: *const c_char) -> i64 {
    let (text, path) = (unsafe { arg(text_p) }, unsafe { arg(path_p) });
    match parse(&text).ok().and_then(|v| lookup(&v, &path).cloned()) {
        Some(Value::Obj(pairs)) => pairs.len() as i64,
        _ => -1,
    }
}

/// Merge two JSON object texts into one compact object text; keys in the
/// second object win. "" if either input is invalid or not an object.
#[unsafe(no_mangle)]
pub extern "C" fn json__merge_objects(a_p: *const c_char, b_p: *const c_char) -> *mut c_char {
    let (a_text, b_text) = (unsafe { arg(a_p) }, unsafe { arg(b_p) });
    let out = match (parse(&a_text), parse(&b_text)) {
        (Ok(Value::Obj(mut pairs)), Ok(Value::Obj(other))) => {
            for (key, value) in other {
                if let Some(slot) = pairs.iter_mut().find(|(k, _)| *k == key) {
                    slot.1 = value;
                } else {
                    pairs.push((key, value));
                }
            }
            serialize(&Value::Obj(pairs), false)
        }
        _ => String::new(),
    };
    unsafe { ret(&out) }
}
