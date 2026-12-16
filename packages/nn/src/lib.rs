//! Neural-network building blocks for Gold, implemented in Rust.
//!
//! A dense (fully-connected) layer is stored as flat row-major arrays:
//! `w[j * in_dim + i]` connects input `i` to output `j`.
//! Activation codes: 0 = linear, 1 = tanh, 2 = sigmoid, 3 = relu.

#![allow(non_snake_case, dead_code)]

use std::slice;

extern "C" {
    fn __gold_array_new(count: i64, element_size: i64, fill_strings: i64) -> *mut u8;
    fn __gold_drop(value: *mut u8, kind: i64);
    fn __gold_rand_f64() -> f64;
    fn __gold_rand_seed(seed: i64);
    fn __gold_str_alloc(size: i64) -> *mut std::ffi::c_char;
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
unsafe fn new_f64(count: i64) -> *mut u8 {
    __gold_array_new(count, 8, 0)
}

fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z).exp())
}

fn act_forward_impl(code: i64, z: f64) -> f64 {
    match code {
        1 => z.tanh(),
        2 => sigmoid(z),
        3 => {
            if z > 0.0 {
                z
            } else {
                0.0
            }
        }
        _ => z,
    }
}

fn act_backward_impl(code: i64, z: f64, y: f64) -> f64 {
    match code {
        1 => 1.0 - y * y,
        2 => y * (1.0 - y),
        3 => {
            if z > 0.0 {
                1.0
            } else {
                0.0
            }
        }
        _ => 1.0,
    }
}

fn sigmoid_deriv_impl(x: f64) -> f64 {
    let s = sigmoid(x);
    s * (1.0 - s)
}

fn tanh_deriv_impl(x: f64) -> f64 {
    let t = x.tanh();
    1.0 - t * t
}

fn relu_deriv_impl(x: f64) -> f64 {
    if x > 0.0 { 1.0 } else { 0.0 }
}

fn zero_f64_impl(values: *mut u8) {
    unsafe {
        for v in arr_f64(values).iter_mut() {
            *v = 0.0;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn dense_forward_into_impl(
    x: *mut u8,
    w: *mut u8,
    b: *mut u8,
    in_dim: i64,
    out_dim: i64,
    act: i64,
    out: *mut u8,
    z: *mut u8,
) {
    unsafe {
        let xv = arr_f64(x);
        let wv = arr_f64(w);
        let bv = arr_f64(b);
        let ov = arr_f64(out);
        let zv = arr_f64(z);
        let in_dim = in_dim.max(0) as usize;
        let out_dim = out_dim.max(0) as usize;
        for j in 0..out_dim.min(ov.len()).min(zv.len()) {
            let mut sum = bv[j];
            for i in 0..in_dim.min(xv.len()) {
                sum += wv[j * in_dim + i] * xv[i];
            }
            zv[j] = sum;
            ov[j] = act_forward_impl(act, sum);
        }
    }
}

fn dense_forward_impl(
    x: *mut u8,
    w: *mut u8,
    b: *mut u8,
    in_dim: i64,
    out_dim: i64,
    act: i64,
) -> *mut u8 {
    unsafe {
        let out = new_f64(out_dim);
        let z = new_f64(out_dim);
        dense_forward_into_impl(x, w, b, in_dim, out_dim, act, out, z);
        __gold_drop(z, 3);
        out
    }
}

#[allow(clippy::too_many_arguments)]
fn dense_backward_impl(
    dout: *mut u8,
    x: *mut u8,
    z: *mut u8,
    h: *mut u8,
    w: *mut u8,
    in_dim: i64,
    out_dim: i64,
    act: i64,
    gw: *mut u8,
    gb: *mut u8,
    dx: *mut u8,
) {
    unsafe {
        zero_f64_impl(dx);
        let dv = arr_f64(dout);
        let xv = arr_f64(x);
        let zv = arr_f64(z);
        let hv = arr_f64(h);
        let wv = arr_f64(w);
        let gwv = arr_f64(gw);
        let gbv = arr_f64(gb);
        let dxv = arr_f64(dx);
        let in_dim = in_dim.max(0) as usize;
        let out_dim = out_dim.max(0) as usize;
        for j in 0..out_dim {
            let g = dv[j] * act_backward_impl(act, zv[j], hv[j]);
            gbv[j] += g;
            for i in 0..in_dim {
                gwv[j * in_dim + i] += g * xv[i];
                dxv[i] += g * wv[j * in_dim + i];
            }
        }
    }
}

fn sgd_step_impl(param: *mut u8, grad: *mut u8, lr: f64) {
    unsafe {
        let p = arr_f64(param);
        let g = arr_f64(grad);
        let n = p.len().min(g.len());
        for i in 0..n {
            p[i] -= lr * g[i];
        }
    }
}

fn init_weights_impl(w: *mut u8, in_dim: i64) {
    unsafe {
        let scale = (2.0 / in_dim.max(1) as f64).sqrt();
        __gold_rand_seed(11);
        for v in arr_f64(w).iter_mut() {
            *v = (__gold_rand_f64() * 2.0 - 1.0) * scale;
        }
    }
}

fn activation_name_impl(code: i64) -> *mut std::ffi::c_char {
    let text = match code {
        0 => "linear",
        1 => "tanh",
        2 => "sigmoid",
        3 => "relu",
        _ => "unknown",
    };
    unsafe {
        let bytes = text.as_bytes();
        let ptr = __gold_str_alloc(bytes.len() as i64 + 1);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
        *ptr.add(bytes.len()) = 0;
        ptr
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
    nn__act_forward = act_forward_impl (code: i64, z: f64) -> f64;
    nn__act_backward = act_backward_impl (code: i64, z: f64, y: f64) -> f64;
    nn__zero_f64 = zero_f64_impl (values: *mut u8) -> ();
    nn__dense_forward_into = dense_forward_into_impl (x: *mut u8, w: *mut u8, b: *mut u8, in_dim: i64, out_dim: i64, act: i64, out: *mut u8, z: *mut u8) -> ();
    nn__dense_forward = dense_forward_impl (x: *mut u8, w: *mut u8, b: *mut u8, in_dim: i64, out_dim: i64, act: i64) -> *mut u8;
    nn__dense_backward = dense_backward_impl (dout: *mut u8, x: *mut u8, z: *mut u8, h: *mut u8, w: *mut u8, in_dim: i64, out_dim: i64, act: i64, gw: *mut u8, gb: *mut u8, dx: *mut u8) -> ();
    nn__sgd_step = sgd_step_impl (param: *mut u8, grad: *mut u8, lr: f64) -> ();
    nn__init_weights = init_weights_impl (w: *mut u8, in_dim: i64) -> ();
    nn__activation_name = activation_name_impl (code: i64) -> *mut std::ffi::c_char;
    gnn__act_forward = act_forward_impl (code: i64, z: f64) -> f64;
    gnn__act_backward = act_backward_impl (code: i64, z: f64, y: f64) -> f64;
    gnn__zero_f64 = zero_f64_impl (values: *mut u8) -> ();
    gnn__dense_forward_into = dense_forward_into_impl (x: *mut u8, w: *mut u8, b: *mut u8, in_dim: i64, out_dim: i64, act: i64, out: *mut u8, z: *mut u8) -> ();
    gnn__dense_forward = dense_forward_impl (x: *mut u8, w: *mut u8, b: *mut u8, in_dim: i64, out_dim: i64, act: i64) -> *mut u8;
    gnn__dense_backward = dense_backward_impl (dout: *mut u8, x: *mut u8, z: *mut u8, h: *mut u8, w: *mut u8, in_dim: i64, out_dim: i64, act: i64, gw: *mut u8, gb: *mut u8, dx: *mut u8) -> ();
    gnn__sgd_step = sgd_step_impl (param: *mut u8, grad: *mut u8, lr: f64) -> ();
    gnn__init_weights = init_weights_impl (w: *mut u8, in_dim: i64) -> ();
    nn__sigmoid_deriv = sigmoid_deriv_impl (x: f64) -> f64;
    nn__tanh_deriv = tanh_deriv_impl (x: f64) -> f64;
    nn__relu_deriv = relu_deriv_impl (x: f64) -> f64;
}
