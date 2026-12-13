use serde_json::{json, Value};
use gold_json::benchmark_once;

#[unsafe(no_mangle)]
pub extern "C" fn __gold_str_alloc(size: i64) -> *mut std::ffi::c_char {
    let mut bytes = vec![0u8; size.max(1) as usize].into_boxed_slice();
    let ptr = bytes.as_mut_ptr();
    std::mem::forget(bytes);
    ptr.cast()
}

fn dataset(n: i64) -> String {
    let users: Vec<Value> = (0..n).map(|i| json!({
        "id": i + 1, "username": format!("user_{i:05}"),
        "email": format!("user_{i:05}@example.test"), "age": 18 + i % 63,
        "active": i % 3 != 0,
        "tags": [format!("tag_{}", i % 7), format!("tag_{}", (i+1)%7), format!("tag_{}", (i+2)%7), format!("tag_{}", (i+3)%7), format!("tag_{}", (i+4)%7)],
        "profile": {"city": format!("city_{}", i % 100), "country":"Exampleland", "created_year":2010+i%17}
    })).collect();
    serde_json::to_string(&json!({"metadata":{"version":1,"total_users":n},"users":users})).unwrap()
}

fn main() {
    let source = dataset(10_000);
    let expected = benchmark_once(10_000, &source, 0).0;
    for mode in 0..3u8 {
        let mut total = 0.0;
        for _ in 0..10 {
            let (result, elapsed) = benchmark_once(10_000, &source, mode);
            total += elapsed;
            let meaning = if mode == 0 { result } else { benchmark_once(10_000, &result, 0).0 };
            assert_eq!(meaning, expected, "semantic/result check for mode {mode}");
        }
        println!("{mode} {:.9}", total / 10.0);
    }
    println!("bytes {}", source.len());
    println!("stats {}", expected);
}
