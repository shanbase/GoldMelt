//! Monotonic time in seconds for Gold.

#![allow(non_snake_case, dead_code)]

use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();

fn now_seconds_impl() -> f64 {
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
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
    gtime__now_seconds = now_seconds_impl () -> f64;
}
