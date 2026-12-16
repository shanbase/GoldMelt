//! Math standard library for Gold, implemented in Rust.
//!
//! ABI: i64/f64 pass by value; bool passes as i64 (0/1); str is a
//! NUL-terminated UTF-8 `*const c_char`; arrays are the Melt managed layout
//! `[i64 count][ptr data][elements]` passed as `*mut u8`. Returned str/array
//! values are freshly allocated managed objects owned by the caller.

#![allow(non_snake_case, dead_code)]

use std::os::raw::c_char;
use std::slice;

extern "C" {
    fn __gold_str_alloc(size: i64) -> *mut c_char;
    fn __gold_array_new(count: i64, element_size: i64, fill_strings: i64) -> *mut u8;
    fn __gold_drop(value: *mut u8, kind: i64);
    fn __gold_rand_f64() -> f64;
    fn __gold_rand_i64(bound: i64) -> i64;
    fn __gold_rand_seed(seed: i64);
}

// --- ABI helpers -----------------------------------------------------------

unsafe fn gold_str(text: &str) -> *mut c_char {
    let bytes = text.as_bytes();
    let ptr = __gold_str_alloc(bytes.len() as i64 + 1);
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
    *ptr.add(bytes.len()) = 0;
    ptr
}

#[inline]
unsafe fn arr_len(array: *const u8) -> usize {
    *(array as *const i64) as usize
}

#[inline]
unsafe fn arr_f64(array: *const u8) -> &'static mut [f64] {
    let data = *(array.add(8) as *const *mut f64);
    slice::from_raw_parts_mut(data, arr_len(array))
}

#[inline]
unsafe fn arr_i64(array: *const u8) -> &'static mut [i64] {
    let data = *(array.add(8) as *const *mut i64);
    slice::from_raw_parts_mut(data, arr_len(array))
}

#[inline]
unsafe fn new_f64(count: i64) -> *mut u8 {
    __gold_array_new(count, 8, 0)
}

#[inline]
unsafe fn new_i64(count: i64) -> *mut u8 {
    __gold_array_new(count, 8, 0)
}

unsafe fn copy_f64(src: *const u8) -> *mut u8 {
    let len = arr_len(src);
    let out = new_f64(len as i64);
    std::ptr::copy_nonoverlapping(
        *(src.add(8) as *const *const f64),
        *(out.add(8) as *mut *mut f64),
        len,
    );
    out
}

// --- implementations -------------------------------------------------------

fn abs_i64(value: i64) -> i64 {
    value.wrapping_abs()
}
fn min_i64(left: i64, right: i64) -> i64 {
    left.min(right)
}
fn max_i64(left: i64, right: i64) -> i64 {
    left.max(right)
}
fn clamp_i64(value: i64, lower: i64, upper: i64) -> i64 {
    value.clamp(lower, upper)
}
fn abs_f64(value: f64) -> f64 {
    value.abs()
}
fn lerp(start: f64, finish: f64, amount: f64) -> f64 {
    start + (finish - start) * amount
}
fn relu(value: f64) -> f64 {
    if value > 0.0 { value } else { 0.0 }
}
fn relu_grad(value: f64) -> f64 {
    if value > 0.0 { 1.0 } else { 0.0 }
}

fn softmax(logits: *mut u8) -> *mut u8 {
    unsafe {
        let input = arr_f64(logits);
        let n = input.len();
        if n == 0 {
            return new_f64(0);
        }
        let mx = input.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let out = new_f64(n as i64);
        let outv = arr_f64(out);
        let mut sum = 0.0;
        for i in 0..n {
            outv[i] = (input[i] - mx).exp();
            sum += outv[i];
        }
        for i in 0..n {
            outv[i] /= sum;
        }
        out
    }
}

fn normalize(vector: *mut u8) -> *mut u8 {
    unsafe {
        let input = arr_f64(vector);
        let n = input.len();
        let sq: f64 = input.iter().map(|v| v * v).sum();
        if sq == 0.0 {
            return copy_f64(vector);
        }
        let norm = sq.sqrt();
        let out = new_f64(n as i64);
        let outv = arr_f64(out);
        for i in 0..n {
            outv[i] = input[i] / norm;
        }
        out
    }
}

fn mse(predicted: *mut u8, target: *mut u8) -> f64 {
    unsafe {
        let p = arr_f64(predicted);
        let t = arr_f64(target);
        let n = p.len();
        if n == 0 {
            return 0.0;
        }
        let mut total = 0.0;
        for i in 0..n {
            let d = p[i] - t[i];
            total += d * d;
        }
        total / n as f64
    }
}

fn mse_grad(predicted: *mut u8, target: *mut u8, grad: *mut u8) {
    unsafe {
        let p = arr_f64(predicted);
        let t = arr_f64(target);
        let g = arr_f64(grad);
        let n = p.len() as f64;
        if n == 0.0 {
            return;
        }
        for i in 0..p.len() {
            g[i] = 2.0 * (p[i] - t[i]) / n;
        }
    }
}

fn mean2(first: f64, second: f64) -> f64 {
    (first + second) / 2.0
}

fn median3(first: f64, second: f64, third: f64) -> f64 {
    let mut v = [first, second, third];
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[1]
}

fn percent(part: f64, total: f64) -> f64 {
    if total == 0.0 {
        0.0
    } else {
        part / total * 100.0
    }
}

fn dot2(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    ax * bx + ay * by
}
fn length_squared2(x: f64, y: f64) -> f64 {
    x * x + y * y
}
fn distance_squared2(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax;
    let dy = by - ay;
    dx * dx + dy * dy
}
fn length2(x: f64, y: f64) -> f64 {
    length_squared2(x, y).sqrt()
}
fn distance2(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    distance_squared2(ax, ay, bx, by).sqrt()
}
fn normalize_x2(x: f64, y: f64) -> f64 {
    let l = length2(x, y);
    if l == 0.0 { 0.0 } else { x / l }
}
fn normalize_y2(x: f64, y: f64) -> f64 {
    let l = length2(x, y);
    if l == 0.0 { 0.0 } else { y / l }
}

fn lerp_i64(start: i64, finish: i64, amount: f64) -> i64 {
    (start as f64 + (finish - start) as f64 * amount).round() as i64
}
fn median_i64(first: i64, second: i64, third: i64) -> i64 {
    let mut v = [first, second, third];
    v.sort();
    v[1]
}
fn product_i64(values: *mut u8) -> i64 {
    unsafe {
        arr_i64(values)
            .iter()
            .fold(1i64, |acc, v| acc.wrapping_mul(*v))
    }
}
fn product_f64(values: *mut u8) -> f64 {
    unsafe { arr_f64(values).iter().fold(1.0f64, |acc, v| acc * v) }
}
fn dot3(ax: f64, ay: f64, az: f64, bx: f64, by: f64, bz: f64) -> f64 {
    ax * bx + ay * by + az * bz
}
fn length3(x: f64, y: f64, z: f64) -> f64 {
    (x * x + y * y + z * z).sqrt()
}

fn celsius_to_fahrenheit(value: f64) -> f64 {
    value * 9.0 / 5.0 + 32.0
}
fn fahrenheit_to_celsius(value: f64) -> f64 {
    (value - 32.0) * 5.0 / 9.0
}
fn kilometers_to_miles(value: f64) -> f64 {
    value * 0.621371192237334
}
fn miles_to_kilometers(value: f64) -> f64 {
    value / 0.621371192237334
}
fn degrees_to_radians(value: f64) -> f64 {
    value * std::f64::consts::PI / 180.0
}
fn radians_to_degrees(value: f64) -> f64 {
    value * 180.0 / std::f64::consts::PI
}

fn zeros_f64(count: i64) -> *mut u8 {
    unsafe { new_f64(count) }
}

fn fill_f64(values: *mut u8, value: f64) {
    unsafe {
        for v in arr_f64(values).iter_mut() {
            *v = value;
        }
    }
}

fn fill_random_f64(values: *mut u8, low: f64, high: f64) {
    unsafe {
        for v in arr_f64(values).iter_mut() {
            *v = low + (high - low) * __gold_rand_f64();
        }
    }
}

fn identity_f64(size: i64) -> *mut u8 {
    unsafe {
        let out = new_f64(size * size);
        let data = arr_f64(out);
        for row in 0..size.max(0) as usize {
            data[row * size as usize + row] = 1.0;
        }
        out
    }
}

fn matmul(a: *mut u8, rows_a: i64, cols_a: i64, b: *mut u8, cols_b: i64) -> *mut u8 {
    unsafe {
        let av = arr_f64(a);
        let bv = arr_f64(b);
        let out = new_f64(rows_a * cols_b);
        let ov = arr_f64(out);
        for row in 0..rows_a.max(0) as usize {
            for col in 0..cols_b.max(0) as usize {
                let mut total = 0.0;
                for inner in 0..cols_a.max(0) as usize {
                    total += av[row * cols_a as usize + inner] * bv[inner * cols_b as usize + col];
                }
                ov[row * cols_b as usize + col] = total;
            }
        }
        out
    }
}

fn transpose(a: *mut u8, rows: i64, cols: i64) -> *mut u8 {
    unsafe {
        let av = arr_f64(a);
        let out = new_f64(rows * cols);
        let ov = arr_f64(out);
        for row in 0..rows.max(0) as usize {
            for col in 0..cols.max(0) as usize {
                ov[col * rows as usize + row] = av[row * cols as usize + col];
            }
        }
        out
    }
}

fn multiply(a: *mut u8, b: *mut u8) -> *mut u8 {
    unsafe {
        let av = arr_f64(a);
        let bv = arr_f64(b);
        let n = av.len().min(bv.len());
        let out = new_f64(n as i64);
        let ov = arr_f64(out);
        for i in 0..n {
            ov[i] = av[i] * bv[i];
        }
        out
    }
}

fn sum(values: *mut u8) -> f64 {
    unsafe { arr_f64(values).iter().sum() }
}

// --- grand (RNG) -----------------------------------------------------------

fn seed(value: i64) {
    unsafe { __gold_rand_seed(value) }
}
fn next_f64() -> f64 {
    unsafe { __gold_rand_f64() }
}
fn below(bound: i64) -> i64 {
    unsafe { __gold_rand_i64(bound) }
}
fn between(low: i64, high: i64) -> i64 {
    low + unsafe { __gold_rand_i64(high - low + 1) }
}
fn range_f64(low: f64, high: f64) -> f64 {
    low + (high - low) * unsafe { __gold_rand_f64() }
}
fn chance(probability: f64) -> i64 {
    (unsafe { __gold_rand_f64() } < probability) as i64
}
fn next_bool() -> i64 {
    (unsafe { __gold_rand_i64(2) } == 1) as i64
}

fn shuffle_i64(values: *mut u8) {
    unsafe {
        let v = arr_i64(values);
        let mut index = v.len() as i64 - 1;
        while index > 0 {
            let pick = __gold_rand_i64(index + 1) as usize;
            v.swap(index as usize, pick);
            index -= 1;
        }
    }
}

// --- garray ----------------------------------------------------------------

fn median_f64_impl(values: *mut u8) -> f64 {
    unsafe {
        let n = arr_len(values);
        if n == 0 {
            return 0.0;
        }
        // Copy into a managed temp array and sort it in place; avoids using
        // Rust Vec here (keeps this crate free of alloc instantiations that
        // would duplicate symbols when linked alongside other packages).
        let tmp = copy_f64(values);
        let sorted = arr_f64(tmp);
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let result = if n % 2 == 1 {
            sorted[n / 2]
        } else {
            (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
        };
        __gold_drop(tmp, 3);
        result
    }
}

fn variance_f64_impl(values: *mut u8) -> f64 {
    unsafe {
        let v = arr_f64(values);
        if v.is_empty() {
            return 0.0;
        }
        let mean: f64 = v.iter().sum::<f64>() / v.len() as f64;
        v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / v.len() as f64
    }
}

fn stddev_f64_impl(values: *mut u8) -> f64 {
    variance_f64_impl(values).sqrt()
}

fn clamp_f64_impl(value: f64, lo: f64, hi: f64) -> f64 {
    if value < lo {
        lo
    } else if value > hi {
        hi
    } else {
        value
    }
}

fn gcd_i64_impl(a: i64, b: i64) -> i64 {
    let mut x = a.unsigned_abs() as u64;
    let mut y = b.unsigned_abs() as u64;
    while y != 0 {
        let r = x % y;
        x = y;
        y = r;
    }
    x as i64
}

fn sign_i64_impl(x: i64) -> i64 {
    if x > 0 {
        1
    } else if x < 0 {
        -1
    } else {
        0
    }
}

fn sum_i64(values: *mut u8) -> i64 {
    unsafe { arr_i64(values).iter().sum() }
}
fn sum_f64(values: *mut u8) -> f64 {
    unsafe { arr_f64(values).iter().sum() }
}
fn mean_f64(values: *mut u8) -> f64 {
    unsafe {
        let v = arr_f64(values);
        if v.is_empty() {
            return 0.0;
        }
        v.iter().sum::<f64>() / v.len() as f64
    }
}
fn dot_f64(left: *mut u8, right: *mut u8) -> f64 {
    unsafe {
        let l = arr_f64(left);
        let r = arr_f64(right);
        let n = l.len().min(r.len());
        (0..n).map(|i| l[i] * r[i]).sum()
    }
}
fn add_f64(left: *mut u8, right: *mut u8, result: *mut u8) {
    unsafe {
        let l = arr_f64(left);
        let r = arr_f64(right);
        let o = arr_f64(result);
        let n = l.len().min(r.len()).min(o.len());
        for i in 0..n {
            o[i] = l[i] + r[i];
        }
    }
}
fn scale_f64(values: *mut u8, factor: f64) {
    unsafe {
        for v in arr_f64(values).iter_mut() {
            *v *= factor;
        }
    }
}
fn max_i64_values(values: *mut u8) -> i64 {
    unsafe {
        let v = arr_i64(values);
        if v.is_empty() {
            return 0;
        }
        *v.iter().max().unwrap()
    }
}

// --- exports ----------------------------------------------------------------
// `{import-name}__{function}` symbols. Legacy g* prefixes expose their
// original function sets; `math` exposes the merged namespace.

macro_rules! export {
    ($($name:ident = $target:ident ($($p:ident: $t:ty),*) -> $r:ty;)*) => {$(
        #[no_mangle]
        pub extern "C" fn $name($($p: $t),*) -> $r {
            $target($($p),*)
        }
    )*};
}

export! {
    // gmath + math
    math__abs_i64 = abs_i64 (value: i64) -> i64;
    math__min_i64 = min_i64 (left: i64, right: i64) -> i64;
    math__max_i64 = max_i64 (left: i64, right: i64) -> i64;
    math__clamp_i64 = clamp_i64 (value: i64, lower: i64, upper: i64) -> i64;
    math__abs_f64 = abs_f64 (value: f64) -> f64;
    math__lerp = lerp (start: f64, finish: f64, amount: f64) -> f64;
    math__relu = relu (value: f64) -> f64;
    math__relu_grad = relu_grad (value: f64) -> f64;
    math__softmax = softmax (logits: *mut u8) -> *mut u8;
    math__normalize = normalize (vector: *mut u8) -> *mut u8;
    math__mse = mse (predicted: *mut u8, target: *mut u8) -> f64;
    math__mse_grad = mse_grad (predicted: *mut u8, target: *mut u8, grad: *mut u8) -> ();
    // gstats + math
    math__mean2 = mean2 (first: f64, second: f64) -> f64;
    math__median3 = median3 (first: f64, second: f64, third: f64) -> f64;
    math__percent = percent (part: f64, total: f64) -> f64;
    // gvec2 + math
    math__dot2 = dot2 (ax: f64, ay: f64, bx: f64, by: f64) -> f64;
    math__length_squared2 = length_squared2 (x: f64, y: f64) -> f64;
    math__distance_squared2 = distance_squared2 (ax: f64, ay: f64, bx: f64, by: f64) -> f64;
    math__length2 = length2 (x: f64, y: f64) -> f64;
    math__distance2 = distance2 (ax: f64, ay: f64, bx: f64, by: f64) -> f64;
    math__normalize_x2 = normalize_x2 (x: f64, y: f64) -> f64;
    math__normalize_y2 = normalize_y2 (x: f64, y: f64) -> f64;
    // gunit + math
    math__celsius_to_fahrenheit = celsius_to_fahrenheit (value: f64) -> f64;
    math__fahrenheit_to_celsius = fahrenheit_to_celsius (value: f64) -> f64;
    math__kilometers_to_miles = kilometers_to_miles (value: f64) -> f64;
    math__miles_to_kilometers = miles_to_kilometers (value: f64) -> f64;
    math__degrees_to_radians = degrees_to_radians (value: f64) -> f64;
    math__radians_to_degrees = radians_to_degrees (value: f64) -> f64;
    // gtensor + math
    math__zeros_f64 = zeros_f64 (count: i64) -> *mut u8;
    math__fill_f64 = fill_f64 (values: *mut u8, value: f64) -> ();
    math__identity_f64 = identity_f64 (size: i64) -> *mut u8;
    math__matmul = matmul (a: *mut u8, rows_a: i64, cols_a: i64, b: *mut u8, cols_b: i64) -> *mut u8;
    math__transpose = transpose (a: *mut u8, rows: i64, cols: i64) -> *mut u8;
    math__multiply = multiply (a: *mut u8, b: *mut u8) -> *mut u8;
    math__sum = sum (values: *mut u8) -> f64;
    // grand + math
    math__seed = seed (value: i64) -> ();
    math__next_f64 = next_f64 () -> f64;
    math__below = below (bound: i64) -> i64;
    math__between = between (low: i64, high: i64) -> i64;
    math__range_f64 = range_f64 (low: f64, high: f64) -> f64;
    math__chance = chance (probability: f64) -> i64;
    math__next_bool = next_bool () -> i64;
    math__shuffle_i64 = shuffle_i64 (values: *mut u8) -> ();
    math__fill_random_f64 = fill_random_f64 (values: *mut u8, low: f64, high: f64) -> ();
    // garray + math
    math__sum_i64 = sum_i64 (values: *mut u8) -> i64;
    math__sum_f64 = sum_f64 (values: *mut u8) -> f64;
    math__mean_f64 = mean_f64 (values: *mut u8) -> f64;
    math__dot_f64 = dot_f64 (left: *mut u8, right: *mut u8) -> f64;
    math__add_f64 = add_f64 (left: *mut u8, right: *mut u8, result: *mut u8) -> ();
    math__scale_f64 = scale_f64 (values: *mut u8, factor: f64) -> ();
    math__max_of_i64 = max_i64_values (values: *mut u8) -> i64;
    // math-only additions
    math__median_f64 = median_f64_impl (values: *mut u8) -> f64;
    math__variance_f64 = variance_f64_impl (values: *mut u8) -> f64;
    math__stddev_f64 = stddev_f64_impl (values: *mut u8) -> f64;
    math__clamp_f64 = clamp_f64_impl (value: f64, lo: f64, hi: f64) -> f64;
    math__gcd_i64 = gcd_i64_impl (a: i64, b: i64) -> i64;
    math__sign_i64 = sign_i64_impl (x: i64) -> i64;
}

// Legacy g* prefixes expose their original function sets.
export! {
    gmath__abs_i64 = abs_i64 (value: i64) -> i64;
    gmath__min_i64 = min_i64 (left: i64, right: i64) -> i64;
    gmath__max_i64 = max_i64 (left: i64, right: i64) -> i64;
    gmath__clamp_i64 = clamp_i64 (value: i64, lower: i64, upper: i64) -> i64;
    gmath__abs_f64 = abs_f64 (value: f64) -> f64;
    gmath__lerp = lerp (start: f64, finish: f64, amount: f64) -> f64;
    gmath__relu = relu (value: f64) -> f64;
    gmath__relu_grad = relu_grad (value: f64) -> f64;
    gmath__softmax = softmax (logits: *mut u8) -> *mut u8;
    gmath__normalize = normalize (vector: *mut u8) -> *mut u8;
    gmath__mse = mse (predicted: *mut u8, target: *mut u8) -> f64;
    gmath__mse_grad = mse_grad (predicted: *mut u8, target: *mut u8, grad: *mut u8) -> ();
}
export! {
    gstats__mean2 = mean2 (first: f64, second: f64) -> f64;
    gstats__median3 = median3 (first: f64, second: f64, third: f64) -> f64;
    gstats__percent = percent (part: f64, total: f64) -> f64;
}
export! {
    gvec2__dot2 = dot2 (ax: f64, ay: f64, bx: f64, by: f64) -> f64;
    gvec2__length_squared2 = length_squared2 (x: f64, y: f64) -> f64;
    gvec2__distance_squared2 = distance_squared2 (ax: f64, ay: f64, bx: f64, by: f64) -> f64;
    gvec2__length2 = length2 (x: f64, y: f64) -> f64;
    gvec2__distance2 = distance2 (ax: f64, ay: f64, bx: f64, by: f64) -> f64;
    gvec2__normalize_x2 = normalize_x2 (x: f64, y: f64) -> f64;
    gvec2__normalize_y2 = normalize_y2 (x: f64, y: f64) -> f64;
}
export! {
    gunit__celsius_to_fahrenheit = celsius_to_fahrenheit (value: f64) -> f64;
    gunit__fahrenheit_to_celsius = fahrenheit_to_celsius (value: f64) -> f64;
    gunit__kilometers_to_miles = kilometers_to_miles (value: f64) -> f64;
    gunit__miles_to_kilometers = miles_to_kilometers (value: f64) -> f64;
    gunit__degrees_to_radians = degrees_to_radians (value: f64) -> f64;
    gunit__radians_to_degrees = radians_to_degrees (value: f64) -> f64;
}
export! {
    gtensor__zeros_f64 = zeros_f64 (count: i64) -> *mut u8;
    gtensor__fill_f64 = fill_f64 (values: *mut u8, value: f64) -> ();
    gtensor__identity_f64 = identity_f64 (size: i64) -> *mut u8;
    gtensor__matmul = matmul (a: *mut u8, rows_a: i64, cols_a: i64, b: *mut u8, cols_b: i64) -> *mut u8;
    gtensor__transpose = transpose (a: *mut u8, rows: i64, cols: i64) -> *mut u8;
    gtensor__multiply = multiply (a: *mut u8, b: *mut u8) -> *mut u8;
    gtensor__sum = sum (values: *mut u8) -> f64;
}
export! {
    grand__seed = seed (value: i64) -> ();
    grand__next_f64 = next_f64 () -> f64;
    grand__below = below (bound: i64) -> i64;
    grand__between = between (low: i64, high: i64) -> i64;
    grand__range_f64 = range_f64 (low: f64, high: f64) -> f64;
    grand__chance = chance (probability: f64) -> i64;
    grand__next_bool = next_bool () -> i64;
    grand__fill_f64 = fill_random_f64 (values: *mut u8, low: f64, high: f64) -> ();
    grand__shuffle_i64 = shuffle_i64 (values: *mut u8) -> ();
}
export! {
    garray__sum_i64 = sum_i64 (values: *mut u8) -> i64;
    garray__sum_f64 = sum_f64 (values: *mut u8) -> f64;
    garray__mean_f64 = mean_f64 (values: *mut u8) -> f64;
    garray__dot_f64 = dot_f64 (left: *mut u8, right: *mut u8) -> f64;
    garray__add_f64 = add_f64 (left: *mut u8, right: *mut u8, result: *mut u8) -> ();
    garray__scale_f64 = scale_f64 (values: *mut u8, factor: f64) -> ();
    garray__max_i64 = max_i64_values (values: *mut u8) -> i64;
}
export! {
    math__lerp_i64 = lerp_i64 (start: i64, finish: i64, amount: f64) -> i64;
    math__median_i64 = median_i64 (first: i64, second: i64, third: i64) -> i64;
    math__product_i64 = product_i64 (values: *mut u8) -> i64;
    math__product_f64 = product_f64 (values: *mut u8) -> f64;
    math__dot3 = dot3 (ax: f64, ay: f64, az: f64, bx: f64, by: f64, bz: f64) -> f64;
    math__length3 = length3 (x: f64, y: f64, z: f64) -> f64;
}
