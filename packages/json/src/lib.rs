//! JSON package for Gold, backed by serde_json. Dataset fields and traversal
//! are intentionally fixed to the benchmark schema.
use serde_json::{json, Value};
use std::{ffi::{CStr, c_char}, time::Instant};

unsafe extern "C" {
    fn __gold_str_alloc(size: i64) -> *mut c_char;
}

fn dataset(n: i64) -> Value {
    let users: Vec<Value> = (0..n).map(|i| json!({
        "id": i + 1,
        "username": format!("user_{i:05}"),
        "email": format!("user_{i:05}@example.test"),
        "age": 18 + (i % 63),
        "active": i % 3 != 0,
        "tags": [format!("tag_{}", i % 7), format!("tag_{}", (i + 1) % 7), format!("tag_{}", (i + 2) % 7), format!("tag_{}", (i + 3) % 7), format!("tag_{}", (i + 4) % 7)],
        "profile": {"city": format!("city_{}", i % 100), "country": "Exampleland", "created_year": 2010 + (i % 17)}
    })).collect();
    json!({"metadata":{"version":1,"total_users":n},"users":users})
}

fn analyze_value(v: &Value) -> Result<String, ()> {
    let users = v["users"].as_array().ok_or(())?;
    let mut active = 0i64;
    let mut id_sum = 0i64;
    let mut checksum = 0i64;
    let mut tag_bytes = 0i64;
    for user in users {
        let id = user["id"].as_i64().ok_or(())?;
        let age = user["age"].as_i64().ok_or(())?;
        let year = user["profile"]["created_year"].as_i64().ok_or(())?;
        let is_active = user["active"].as_bool().ok_or(())?;
        if is_active { active += 1; }
        id_sum += id;
        checksum = checksum.wrapping_add(id * 31 + age * 17 + year + is_active as i64);
        for tag in user["tags"].as_array().ok_or(())? {
            tag_bytes += tag.as_str().ok_or(())?.len() as i64;
        }
        let _ = user["username"].as_str().ok_or(())?;
        let _ = user["email"].as_str().ok_or(())?;
        let _ = user["profile"]["city"].as_str().ok_or(())?;
        let _ = user["profile"]["country"].as_str().ok_or(())?;
    }
    Ok(format!("{} {} {} {} {}", users.len(), active, id_sum, checksum, tag_bytes))
}

unsafe fn ret(s: &str) -> *mut c_char {
    let p = unsafe { __gold_str_alloc(s.len() as i64 + 1) };
    if !p.is_null() { unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p.cast(), s.len()); *p.add(s.len()) = 0; } }
    p
}
unsafe fn arg(p: *const c_char) -> String {
    if p.is_null() { return String::new(); }
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}
fn input(n: i64) -> String { serde_json::to_string(&dataset(n)).unwrap() }

#[unsafe(no_mangle)] pub extern "C" fn json__make_dataset(n: i64) -> *mut c_char { unsafe { ret(&input(n)) } }
#[unsafe(no_mangle)] pub extern "C" fn json__analyze(p: *const c_char) -> *mut c_char {
    let s = unsafe { arg(p) };
    let result = serde_json::from_str::<Value>(&s).map_err(|_| ()).and_then(|v| analyze_value(&v)).unwrap_or_else(|_| "invalid".into());
    unsafe { ret(&result) }
}
#[unsafe(no_mangle)] pub extern "C" fn json__serialize_dataset(n: i64) -> *mut c_char { unsafe { ret(&input(n)) } }
#[unsafe(no_mangle)] pub extern "C" fn json__roundtrip(p: *const c_char) -> *mut c_char {
    let s = unsafe { arg(p) };
    let out = serde_json::from_str::<Value>(&s).and_then(|v| serde_json::to_string(&v)).unwrap_or_default();
    unsafe { ret(&out) }
}

pub fn benchmark_once(n: i64, source: &str, mode: u8) -> (String, f64) {
    let start = Instant::now();
    let output = match mode {
        0 => analyze_value(&serde_json::from_str::<Value>(source).unwrap()).unwrap(),
        1 => serde_json::to_string(&dataset(n)).unwrap(),
        _ => serde_json::to_string(&serde_json::from_str::<Value>(source).unwrap()).unwrap(),
    };
    (output, start.elapsed().as_secs_f64())
}
