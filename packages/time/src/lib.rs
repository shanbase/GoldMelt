//! Monotonic time in seconds for Gold.

#![allow(non_snake_case, dead_code)]

use std::sync::OnceLock;
use std::time::Instant;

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
}
