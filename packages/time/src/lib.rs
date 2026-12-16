//! Monotonic time in seconds for Gold.

#![allow(non_snake_case, dead_code)]

use std::os::raw::c_char;
use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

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

static START: OnceLock<Instant> = OnceLock::new();

fn now_seconds_impl() -> f64 {
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

fn now_millis_impl() -> i64 {
    (now_seconds_impl() * 1000.0) as i64
}

fn elapsed_since_impl(start: f64) -> f64 {
    now_seconds_impl() - start
}

fn sleep_ms_impl(ms: i64) {
    if ms > 0 {
        std::thread::sleep(Duration::from_millis(ms as u64));
    }
}

fn wall_seconds_impl() -> f64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs_f64(),
        Err(e) => -e.duration().as_secs_f64(),
    }
}

// Howard Hinnant's civil_from_days: days since 1970-01-01 -> (year, month, day)
// on the proleptic Gregorian calendar. The 719468 shift moves the epoch to
// 0000-03-01 so leap days fall at era boundaries.
fn civil_from_days(days_since_epoch: i64) -> (i64, i64, i64) {
    let z = days_since_epoch + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn iso_date_from_unix_impl(secs: i64) -> *mut c_char {
    let (y, m, d) = civil_from_days(secs.div_euclid(86400));
    unsafe { gold_str(&format!("{y:04}-{m:02}-{d:02}")) }
}

fn iso_time_from_unix_impl(secs: i64) -> *mut c_char {
    let tod = secs.rem_euclid(86400);
    let h = tod / 3600;
    let mi = (tod % 3600) / 60;
    let s = tod % 60;
    unsafe { gold_str(&format!("{h:02}:{mi:02}:{s:02}")) }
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
    time__now_seconds = now_seconds_impl () -> f64;
    time__now_millis = now_millis_impl () -> i64;
    time__elapsed_since = elapsed_since_impl (start: f64) -> f64;
    gtime__now_seconds = now_seconds_impl () -> f64;
    time__sleep_ms = sleep_ms_impl (ms: i64) -> ();
    time__wall_seconds = wall_seconds_impl () -> f64;
    time__iso_date_from_unix = iso_date_from_unix_impl (secs: i64) -> *mut c_char;
    time__iso_time_from_unix = iso_time_from_unix_impl (secs: i64) -> *mut c_char;
}
