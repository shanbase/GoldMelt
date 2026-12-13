# First-party Gold packages

These packages are implemented in Gold source under [`packages/`](../packages/). Melt embeds the same source into its binary for built-in imports. Calls are type-checked and compiled into the program like local functions.

## `gmath`

Scalar math helpers. Integer operations use `i64`; floating-point operations use `f64`.

| Function | Signature | Behavior |
| --- | --- | --- |
| `abs_i64` | `(value: i64) -> i64` | Absolute value |
| `min_i64` | `(left: i64, right: i64) -> i64` | Smaller integer |
| `max_i64` | `(left: i64, right: i64) -> i64` | Larger integer |
| `clamp_i64` | `(value: i64, lower: i64, upper: i64) -> i64` | Restricts a value to the inclusive bounds |
| `abs_f64` | `(value: f64) -> f64` | Absolute value |
| `lerp` | `(start: f64, finish: f64, amount: f64) -> f64` | Linear interpolation; `amount` is not restricted to 0 through 1 |
| `relu` / `relu_grad` | `(value: f64) -> f64` | Rectified linear unit and its derivative |
| `softmax` | `(logits: [f64]) -> [f64]` | Stable softmax (max-subtracted) probability vector |
| `normalize` | `(vector: [f64]) -> [f64]` | Scale to unit L2 length; zero vector returned unchanged |
| `mse` | `(predicted: [f64], target: [f64]) -> f64` | Mean squared error |
| `mse_grad` | `(predicted: [f64], target: [f64], grad: [f64])` | Accumulates `2*(pred-target)/n` into `grad` |

Example: `gmath.clamp_i64(-5, 0, 10)` returns `0`. For everyday math prefer the builtins (`sqrt`, `pow`, `min`, `clamp`, ...); `gmath` covers the helpers that need Gold code, like `softmax` and `normalize`.

## `gstats`

Small statistics helpers that take scalar samples. Use `garray` for operations over numeric arrays.

| Function | Signature | Behavior |
| --- | --- | --- |
| `mean2` | `(first: f64, second: f64) -> f64` | Arithmetic mean of two values |
| `median3` | `(first: f64, second: f64, third: f64) -> f64` | Middle of three values |
| `percent` | `(part: f64, total: f64) -> f64` | `part / total * 100`; returns `0.0` when total is zero |

## `gterm`

Typed convenience functions for newline-terminated terminal output. These wrap Gold's `print` statement.

| Function | Signature | Behavior |
| --- | --- | --- |
| `say` | `(message: str)` | Print a string |
| `show_i64` | `(value: i64)` | Print an integer |
| `show_f64` | `(value: f64)` | Print a floating-point number |
| `show_bool` | `(value: bool)` | Print a boolean (`0` or `1`) |
| `blank_line` | `()` | Print an empty line |

## `gvec2`

Two-dimensional vector helpers use separate `f64` coordinates because Gold does not have tuple or vector types. `length2` and `distance2` compute square roots with Newton iteration.

| Function | Signature | Behavior |
| --- | --- | --- |
| `dot2` | `(ax: f64, ay: f64, bx: f64, by: f64) -> f64` | Dot product |
| `length_squared2` | `(x: f64, y: f64) -> f64` | Squared vector length |
| `distance_squared2` | `(ax: f64, ay: f64, bx: f64, by: f64) -> f64` | Squared distance |
| `length2` | `(x: f64, y: f64) -> f64` | Vector length |
| `distance2` | `(ax: f64, ay: f64, bx: f64, by: f64) -> f64` | Distance between points |
| `normalize_x2`, `normalize_y2` | `(x: f64, y: f64) -> f64` | X or Y coordinate of a unit vector; returns zero for the zero vector |

## `gunit`

Common scalar conversions. These helpers do not carry units in the type system.

| Function | Signature | Behavior |
| --- | --- | --- |
| `celsius_to_fahrenheit`, `fahrenheit_to_celsius` | `(value: f64) -> f64` | Temperature conversion |
| `kilometers_to_miles`, `miles_to_kilometers` | `(value: f64) -> f64` | Distance conversion |
| `degrees_to_radians`, `radians_to_degrees` | `(value: f64) -> f64` | Angle conversion |

## `garray`

Numeric operations over mutable, zero-based `[i64]` and `[f64]` arrays. `len(array)` reports the element count. Array indexing is bounds-checked and traps on an invalid index. `add_f64` and `scale_f64` mutate the supplied result or input array.

| Function | Signature | Behavior |
| --- | --- | --- |
| `sum_i64` | `(values: [i64]) -> i64` | Sum of integer elements |
| `sum_f64` | `(values: [f64]) -> f64` | Sum of floating-point elements |
| `mean_f64` | `(values: [f64]) -> f64` | Arithmetic mean |
| `dot_f64` | `(left: [f64], right: [f64]) -> f64` | Dot product; asserts that arrays have equal lengths |
| `add_f64` | `(left: [f64], right: [f64], result: [f64])` | Elementwise sum into `result`; asserts that all arrays have equal lengths |
| `scale_f64` | `(values: [f64], factor: f64)` | Multiply each element in place |
| `max_i64` | `(values: [i64]) -> i64` | Largest integer element |

## `gwindow`

Simple native dialogs for small desktop programs. On Windows, Melt uses the native Windows message box API. On Linux and macOS, the same functions use terminal output; `ask_yes_no` reads one character and accepts `y` or `Y`.

| Function | Signature | Behavior |
| --- | --- | --- |
| `show_message` | `(title: str, message: str)` | Show a plain message |
| `show_info` | `(title: str, message: str)` | Show an informational message |
| `show_warning` | `(title: str, message: str)` | Show a warning |
| `show_error` | `(title: str, message: str)` | Show an error |
| `ask_yes_no` | `(title: str, message: str) -> bool` | Return `true` only when the user selects Yes or enters `y`/`Y` |

Example:

```gold
import gwindow

fn main():
    gwindow.show_info("Gold", "Hello from a native dialog.")
    if gwindow.ask_yes_no("Confirm", "Continue?"):
        print("yes")
    else:
        print("no")
```

## `gtime`

Monotonic timing for measuring elapsed durations. The clock value has no meaningful epoch; subtract two readings to get elapsed seconds.

| Function | Signature | Behavior |
| --- | --- | --- |
| `now_seconds` | `() -> f64` | Return the current monotonic clock reading in seconds |

```gold
import gtime

fn main():
    start: f64 = gtime.now_seconds()
    # Work to measure goes here.
    elapsed: f64 = gtime.now_seconds() - start
    print(elapsed)
```

## `grand`

Deterministic pseudo-random helpers backed by the Melt runtime RNG (xorshift64*). The sequence is fixed until `seed` is called, which makes tests reproducible.

| Function | Signature | Behavior |
| --- | --- | --- |
| `seed` | `(value: i64)` | Seed the generator |
| `next_f64` | `() -> f64` | Uniform float in `[0, 1)` |
| `below` | `(bound: i64) -> i64` | Integer in `[0, bound)` |
| `between` | `(low: i64, high: i64) -> i64` | Integer in `[low, high]` |
| `range_f64` | `(low: f64, high: f64) -> f64` | Float in `[low, high)` |
| `chance` | `(p: f64) -> bool` | True with probability `p` |
| `next_bool` | `() -> bool` | Random boolean |
| `fill_f64` | `(values: [f64], low: f64, high: f64)` | Fill an array with random floats |
| `shuffle_i64` | `(values: [i64])` | Fisher–Yates shuffle in place |

## `gtensor`

Dense tensor helpers. Tensors are flat row-major `[f64]` arrays; pass dimensions explicitly because Gold arrays carry only a length.

| Function | Signature | Behavior |
| --- | --- | --- |
| `zeros_f64` | `(count: i64) -> [f64]` | New zeroed array |
| `fill_f64` | `(values: [f64], value: f64)` | Set every element |
| `identity_f64` | `(size: i64) -> [f64]` | `size x size` identity matrix |
| `matmul` | `(a, rows_a, cols_a, b, cols_b) -> [f64]` | Matrix product `A * B` |
| `transpose` | `(a, rows, cols) -> [f64]` | Transposed matrix |
| `multiply` | `(a, b) -> [f64]` | Element-wise product |
| `sum` | `(values: [f64]) -> f64` | Sum of elements |

## `gtext`

Byte-oriented text helpers for ASCII/UTF-8 strings. Indexing is by byte (`s[i]` yields an `i64`), and `substr` extracts pieces.

| Function | Signature | Behavior |
| --- | --- | --- |
| `upper` / `lower` | `(text: str) -> str` | ASCII case conversion |
| `trim` | `(text: str) -> str` | Strip leading/trailing whitespace |
| `contains` | `(haystack, needle: str) -> bool` | Substring search |
| `starts_with` / `ends_with` | `(text, affix: str) -> bool` | Prefix/suffix check |
| `split_words` | `(text: str) -> [str]` | Split on ASCII whitespace |
| `to_int` | `(text: str) -> i64` | Parse a signed decimal integer |

## `gfile`

Line-oriented file helpers built on the `read_file`/`write_file`/`append_file` builtins. Missing files read as empty.

| Function | Signature | Behavior |
| --- | --- | --- |
| `read_lines` | `(path: str) -> [str]` | Read a file into lines (strips `\r`) |
| `write_lines` | `(path: str, lines: [str]) -> bool` | Write lines with `\n` separators |
| `append_lines` | `(path: str, lines: [str]) -> bool` | Append lines to a file |

## `gnn`

Dense (fully-connected) neural-network layers on flat row-major `[f64]` arrays: `w[j * in_dim + i]` connects input `i` to output `j`. Activation codes: `0` = linear, `1` = tanh, `2` = sigmoid, `3` = relu. See `examples/xor.gold` for a complete two-layer trainer.

| Function | Signature | Behavior |
| --- | --- | --- |
| `act_forward` / `act_backward` | `(code: i64, z/pre-activation: f64, ...) -> f64` | Apply activation or its derivative |
| `zero_f64` | `(values: [f64])` | Fill an array with `0.0` |
| `dense_forward_into` | `(x, w, b, in_dim, out_dim, act, out, z)` | Forward pass into caller buffers (post- and pre-activation) |
| `dense_forward` | `(x, w, b, in_dim, out_dim, act) -> [f64]` | Forward pass returning a fresh vector |
| `dense_backward` | `(dout, x, z, h, w, in_dim, out_dim, act, gw, gb, dx)` | Accumulate weight/bias grads into `gw`/`gb`, write `dx` |
| `sgd_step` | `(param: [f64], grad: [f64], lr: f64)` | `param -= lr * grad` elementwise |
| `init_weights` | `(w: [f64], in_dim: i64)` | He-style uniform init, `sqrt(2/in_dim)` scale |

## Importing

```gold
import gmath as math
import gstats
import gterm
import gvec2 as vector
import gunit
import garray
import gwindow
import gtime
import grand
import gtensor
import gtext
import gfile
import gnn

fn main():
    gterm.say("Gold statistics")
    print(math.abs_i64(-9))
    print(gstats.mean2(3.0, 9.0))
    print(vector.length2(3.0, 4.0))
    print(gunit.celsius_to_fahrenheit(0.0))
    samples: [f64] = [3.0, 6.0, 9.0]
    print(garray.mean_f64(samples))
```

Built-in package names are reserved for these embedded package sources. You can also inspect or copy the package directories and use them as local path dependencies.

## Current limits

`garray` supplies basic 1-D numerical routines and `gtensor` adds small dense matrix helpers; neither provides broadcasting, views, GPU offload, or vectorized operators, so large-scale numeric work is still limited. `gwindow` provides message dialogs, not a full widget, layout, or event-loop toolkit like Tkinter. The built-in packages cover local path dependencies; `forge` adds git and registry-free installs — arbitrary C/ABI libraries and remote package registries are still not implemented.
