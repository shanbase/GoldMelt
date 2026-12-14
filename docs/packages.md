# First-party packages

The standard library is eight packages implemented in **Rust** under [`packages/`](../packages/). Melt embeds each package's manifest and Rust source into its binary; `melt build` compiles the Rust to a static library and links it into the executable. Calls are type-checked like ordinary Gold functions, and managed values (`str`, arrays) cross the boundary with the same ownership rules as Gold-to-Gold calls.

Every package also answers to its legacy `g*` name (`gmath`, `gtext`, ...), which exposes exactly the functions that package used to provide. The new names expose the merged namespace. For example `import gmath` gives the twelve original `gmath` functions, while `import math` gives all math-family functions.

## `math`

Scalar math, statistics, 2-D vectors, unit conversion, dense tensors, RNG, and array operations — the merge of `gmath`, `gstats`, `gvec2`, `gunit`, `gtensor`, `grand`, and `garray`.

### Scalar helpers (was `gmath`)

| Function | Signature | Behavior |
| --- | --- | --- |
| `abs_i64` | `(value: i64) -> i64` | Absolute value |
| `min_i64` / `max_i64` | `(left: i64, right: i64) -> i64` | Smaller / larger integer |
| `clamp_i64` | `(value: i64, lower: i64, upper: i64) -> i64` | Restrict to inclusive bounds |
| `abs_f64` | `(value: f64) -> f64` | Absolute value |
| `lerp` | `(start: f64, finish: f64, amount: f64) -> f64` | Linear interpolation |
| `relu` / `relu_grad` | `(value: f64) -> f64` | Rectified linear unit and derivative |
| `softmax` | `(logits: [f64]) -> [f64]` | Stable softmax probability vector |
| `normalize` | `(vector: [f64]) -> [f64]` | Scale to unit L2 length |
| `mse` | `(predicted: [f64], target: [f64]) -> f64` | Mean squared error |
| `mse_grad` | `(predicted: [f64], target: [f64], grad: [f64])` | Writes `2*(pred-target)/n` into `grad` |

### Statistics (was `gstats`)

| Function | Signature | Behavior |
| --- | --- | --- |
| `mean2` | `(first: f64, second: f64) -> f64` | Mean of two values |
| `median3` | `(first: f64, second: f64, third: f64) -> f64` | Middle of three values |
| `percent` | `(part: f64, total: f64) -> f64` | `part / total * 100`; `0.0` when total is zero |

### 2-D vectors (was `gvec2`)

Coordinates are separate `f64` values.

| Function | Signature | Behavior |
| --- | --- | --- |
| `dot2` | `(ax, ay, bx, by: f64) -> f64` | Dot product |
| `length_squared2` / `distance_squared2` | `(...) -> f64` | Squared length / distance |
| `length2` / `distance2` | `(...) -> f64` | Length / distance |
| `normalize_x2` / `normalize_y2` | `(x, y: f64) -> f64` | Unit-vector components |

### Unit conversion (was `gunit`)

`celsius_to_fahrenheit`, `fahrenheit_to_celsius`, `kilometers_to_miles`, `miles_to_kilometers`, `degrees_to_radians`, `radians_to_degrees` — all `(value: f64) -> f64`.

### Tensors (was `gtensor`)

Flat row-major `[f64]` arrays; dimensions are passed explicitly.

| Function | Signature | Behavior |
| --- | --- | --- |
| `zeros_f64` | `(count: i64) -> [f64]` | New zeroed array |
| `fill_f64` | `(values: [f64], value: f64)` | Set every element to a constant |
| `fill_random_f64` | `(values: [f64], low: f64, high: f64)` | Fill with uniform random values (the old `grand.fill_f64`) |
| `identity_f64` | `(size: i64) -> [f64]` | `size x size` identity matrix |
| `matmul` | `(a, rows_a, cols_a, b, cols_b) -> [f64]` | Matrix product |
| `transpose` | `(a, rows, cols) -> [f64]` | Transposed matrix |
| `multiply` | `(a, b) -> [f64]` | Element-wise product |
| `sum` | `(values: [f64]) -> f64` | Sum of elements |

### Random numbers (was `grand`)

Deterministic xorshift64* RNG; the sequence is fixed until `seed` is called.

| Function | Signature | Behavior |
| --- | --- | --- |
| `seed` | `(value: i64)` | Seed the generator |
| `next_f64` | `() -> f64` | Uniform float in `[0, 1)` |
| `below` | `(bound: i64) -> i64` | Integer in `[0, bound)` |
| `between` | `(low: i64, high: i64) -> i64` | Integer in `[low, high]` |
| `range_f64` | `(low: f64, high: f64) -> f64` | Float in `[low, high)` |
| `chance` | `(p: f64) -> bool` | True with probability `p` |
| `next_bool` | `() -> bool` | Random boolean |
| `shuffle_i64` | `(values: [i64])` | Fisher–Yates shuffle in place |

Under `import grand`, `fill_f64(values, low, high)` keeps its original random-fill meaning; under `math` that function is `fill_random_f64` while `fill_f64` is the constant fill.

### Array operations (was `garray`)

| Function | Signature | Behavior |
| --- | --- | --- |
| `sum_i64` / `sum_f64` | `(values) -> i64 / f64` | Sum of elements |
| `mean_f64` | `(values: [f64]) -> f64` | Arithmetic mean |
| `dot_f64` | `(left, right: [f64]) -> f64` | Dot product |
| `add_f64` | `(left, right, result: [f64])` | Element-wise sum into `result` |
| `scale_f64` | `(values: [f64], factor: f64)` | Multiply in place |
| `max_of_i64` | `(values: [i64]) -> i64` | Largest element |

Under `import garray`, the array maximum is `max_i64(values)`; `math` keeps `max_i64(a, b)` as the two-scalar form and names the array reducer `max_of_i64`.

## `text`

Byte-oriented string helpers (was `gtext`), a word-level tokenizer with hashing-trick encoding (was `gtoken`), and a bigram Markov text generator (was `gmarkov`).

### String helpers (was `gtext`)

Indexing is by byte (`s[i]` yields an `i64`); routines are ASCII-focused and safe on whole substrings of UTF-8.

| Function | Signature | Behavior |
| --- | --- | --- |
| `is_space` | `(code: i64) -> bool` | ASCII whitespace check (shared with the tokenizer) |
| `upper` / `lower` | `(text: str) -> str` | ASCII case conversion |
| `trim` | `(text: str) -> str` | Strip leading/trailing whitespace |
| `contains` | `(haystack, needle: str) -> bool` | Substring search |
| `starts_with` / `ends_with` | `(text, affix: str) -> bool` | Prefix/suffix check |
| `split_words` | `(text: str) -> [str]` | Split on ASCII whitespace |
| `to_int` | `(text: str) -> i64` | Parse a signed decimal integer |

### Tokenizer (was `gtoken`)

`encode` splits on ASCII whitespace and maps each word to a bucket id via polynomial hashing. Training and inference must use the same `vocab`.

| Function | Signature | Behavior |
| --- | --- | --- |
| `split` | `(text: str) -> [str]` | Whitespace word splitting (shared with `gmarkov`) |
| `hash` | `(word: str, vocab: i64) -> i64` | Polynomial hash into `[0, vocab)` |
| `encode` | `(text: str, vocab: i64) -> [i64]` | Tokenize into bucket ids |
| `normalize` / `words` | `(text: str) -> str / [str]` | Lowercase, keep `[a-z0-9]`, then split |
| `table_slots` / `oov_base` / `oov_size` | `(vocab: i64) -> i64` | Vocabulary table layout |
| `probe` | `(table: [str], word: str) -> i64` | Linear-probe slot lookup |
| `build_table` / `table_from_lines` | `(...) -> [str]` | Build/load an open-addressing vocabulary |
| `encode_table` | `(table, text, vocab) -> [i64]` | Tokenize against a trained table |
| `tag_of` / `body_of` | `(line: str) -> i64 / str` | Parse `label<TAB>text` data lines |

### Markov generation (was `gmarkov`)

Dense bigram count matrix over a fixed vocabulary; row `count` is the virtual start token.

| Function | Signature | Behavior |
| --- | --- | --- |
| `word_index` | `(vocab: [str], count: i64, word: str) -> i64` | Vocabulary lookup (`-1` when absent) |
| `collect_vocab` | `(lines: [str], n: i64, vocab: [str]) -> i64` | Fill `vocab` with unique words |
| `train_counts` | `(lines: [str], n: i64, vocab: [str], count: i64) -> [i64]` | Build the `(count+1)²` count matrix |
| `generate` | `(counts, vocab, count, start, steps) -> str` | Sample a `steps`-word sentence |

## `nn`

Dense neural-network layers on flat row-major `[f64]` arrays (`w[j * in_dim + i]` connects input `i` to output `j`). Activation codes: `0` = linear, `1` = tanh, `2` = sigmoid, `3` = relu. See `examples/xor.gold`.

| Function | Signature | Behavior |
| --- | --- | --- |
| `act_forward` / `act_backward` | `(code: i64, z, ...) -> f64` | Activation or its derivative |
| `zero_f64` | `(values: [f64])` | Fill with `0.0` |
| `dense_forward_into` | `(x, w, b, in_dim, out_dim, act, out, z)` | Forward pass into caller buffers |
| `dense_forward` | `(x, w, b, in_dim, out_dim, act) -> [f64]` | Forward pass returning a fresh vector |
| `dense_backward` | `(dout, x, z, h, w, in_dim, out_dim, act, gw, gb, dx)` | Accumulate grads, write `dx` |
| `sgd_step` | `(param: [f64], grad: [f64], lr: f64)` | `param -= lr * grad` |
| `init_weights` | `(w: [f64], in_dim: i64)` | He-style uniform init |

## `file`

Line-oriented file helpers built on the `read_file`/`write_file`/`append_file` builtins. Missing files read as empty.

| Function | Signature | Behavior |
| --- | --- | --- |
| `read_lines` | `(path: str) -> [str]` | Read a file into lines (strips `\r`) |
| `write_lines` | `(path: str, lines: [str]) -> bool` | Write lines with `\n` separators |
| `append_lines` | `(path: str, lines: [str]) -> bool` | Append lines to a file |

## `time`

Monotonic clock in seconds for measuring elapsed durations; subtract two readings.

| Function | Signature | Behavior |
| --- | --- | --- |
| `now_seconds` | `() -> f64` | Current monotonic reading in seconds |

## `json`

General-purpose JSON: parse, query, build, and serialize arbitrary JSON documents. Values are addressed by path strings such as `"$.users[0].name"` (leading `$` optional; `""`/`"$"` is the root). Missing paths return empty/zero/false, except `length`, which returns `-1` for a missing path.

| Function | Signature | Behavior |
| --- | --- | --- |
| `valid` | `(text: str) -> bool` | Whether the text is well-formed JSON |
| `pretty` | `(text: str) -> str` | Reformat with 2-space indent (`""` when invalid) |
| `compact` | `(text: str) -> str` | Minified JSON (`""` when invalid) |
| `kind` | `(text, path: str) -> str` | `"null"`, `"bool"`, `"number"`, `"string"`, `"array"`, `"object"`, or `""` |
| `length` | `(text, path: str) -> i64` | Array/object member count or string character count |
| `get_str` | `(text, path: str) -> str` | String value at path (numbers/bools formatted, else `""`) |
| `get_i64` / `get_f64` | `(text, path: str) -> i64 / f64` | Numeric value at path (truncating, `0` when absent) |
| `get_bool` | `(text, path: str) -> bool` | Boolean value at path |
| `keys_at` | `(text, path: str) -> [str]` | Object keys at path, in document order |
| `escape` / `quote` | `(text: str) -> str` | JSON-escaped content / quoted JSON string |
| `array_text` | `(items: [str]) -> str` | JSON array built from raw JSON texts (`""` if any is invalid) |
| `object_text` | `(keys: [str], values: [str]) -> str` | JSON object built from keys and raw JSON value texts |

## `term`

Typed convenience functions for newline-terminated terminal output. They print through the C runtime so output interleaves correctly with `print`.

| Function | Signature | Behavior |
| --- | --- | --- |
| `say` | `(message: str)` | Print a string |
| `show_i64` | `(value: i64)` | Print an integer |
| `show_f64` | `(value: f64)` | Print a float (`%g`) |
| `show_bool` | `(value: bool)` | Print `0` or `1` |
| `blank_line` | `()` | Print an empty line |

## `window`

Native dialogs plus a windowed GUI toolkit: real windows, an immediate-mode canvas, and label/button/entry widgets. On Windows, windows are native Win32 windows with double-buffered GDI drawing; on Linux and macOS the window functions are stubs and the dialog functions fall back to terminal output.

### Dialogs

| Function | Signature | Behavior |
| --- | --- | --- |
| `show_message` | `(title: str, message: str)` | Show a plain message |
| `show_info` | `(title: str, message: str)` | Show an informational message |
| `show_warning` | `(title: str, message: str)` | Show a warning |
| `show_error` | `(title: str, message: str)` | Show an error |
| `ask_yes_no` | `(title: str, message: str) -> bool` | `true` only on Yes / `y`/`Y` |

### Windows and events

| Function | Signature | Behavior |
| --- | --- | --- |
| `open_window` | `(title: str, width: i64, height: i64) -> i64` | Open a window; `0` on failure |
| `close_window` | `(window: i64)` | Destroy a window |
| `window_is_open` | `(window: i64) -> bool` | Whether the window is still open |
| `set_title` | `(window: i64, title: str)` | Change the title bar text |
| `poll` | `(window: i64, events: [i64]) -> i64` | Pump the OS queue, return next event kind (`0` = none) |
| `key_down` | `(window: i64, virtual_key: i64) -> bool` | Whether a key is held |
| `modifiers` | `(window: i64) -> i64` | Bitmask: 1 shift, 2 ctrl, 4 alt |
| `sleep_ms` | `(milliseconds: i64)` | Sleep the calling thread |

`poll` fills `events` (allocate with `new_i64(8)`) with six slots read via `event_x`, `event_y`, `event_key`, `event_button`, `event_mods`, and `event_widget`. Event kinds come from `event_none`, `event_quit`, `event_key_down`, `event_key_up`, `event_mouse_down`, `event_mouse_up`, `event_mouse_move`, `event_resize`, `event_command`, `event_char`, and `event_wheel`. `event_command` fires for button clicks and entry changes; `event_widget` identifies the control. Key events carry Windows virtual-key codes — use the `vk_*`/`key_*` helpers or uppercase ASCII for letters.

### Canvas drawing

All coordinates are client-area pixels; colors are `0xRRGGBB` built with `rgb(r, g, b)`. Draw calls render into a back buffer; call `present` to show the frame.

| Function | Signature | Behavior |
| --- | --- | --- |
| `clear` | `(window, color)` | Fill the whole canvas |
| `fill_rect` | `(window, x, y, w, h, color)` | Filled rectangle |
| `draw_rect` | `(window, x, y, w, h, color, thickness)` | Rectangle outline |
| `draw_line` | `(window, x0, y0, x1, y1, color, thickness)` | Line segment |
| `draw_circle` | `(window, cx, cy, radius, color, filled)` | Circle; `filled` nonzero fills it |
| `draw_text` | `(window, x, y, text, color, size)` | UTF-8 text, `size` in pixels |
| `present` | `(window)` | Copy the back buffer to the window |

### Widgets

Native child controls placed in client pixels; they report clicks/typing through `event_command`.

| Function | Signature | Behavior |
| --- | --- | --- |
| `label` | `(window, text, x, y, w, h) -> i64` | Static text |
| `button` | `(window, text, x, y, w, h) -> i64` | Push button |
| `entry` | `(window, x, y, w, h) -> i64` | Single-line text field |
| `frame` | `(window, x, y, w, h) -> i64` | Etched border panel behind other widgets |
| `widget_move` | `(widget, x, y, w, h)` | Reposition/resize |
| `widget_text` | `(widget) -> str` | Read widget text |
| `widget_set_text` | `(widget, text)` | Set widget text |
| `widget_set_enabled` | `(widget, enabled)` | Enable (`1`) or disable (`0`) |
| `widget_focus` | `(widget)` | Give keyboard focus |

### Layout helpers

Widgets report their rectangle (`widget_x`, `widget_y`, `widget_width`, `widget_height`, in parent client coordinates) and windows report their client size (`window_width`, `window_height`). On top of that, three placement helpers stack widgets relative to each other so form code reads top-to-bottom instead of tracking absolute coordinates (see `examples/gui_widgets.gold`):

| Function | Signature | Behavior |
| --- | --- | --- |
| `place_below` | `(widget, anchor, gap: i64)` | Move widget just below anchor, keeping its size |
| `place_right` | `(widget, anchor, gap: i64)` | Move widget just right of anchor, keeping its size |
| `center_in_window` | `(widget, window)` | Center widget in the window, keeping its size |

```gold
title: i64 = window.label(win, "Settings", 32, 32, 300, 32)
name_box: i64 = window.entry(win, 0, 0, 240, 28)
window.place_below(name_box, title, 12)
ok: i64 = window.button(win, "OK", 0, 0, 110, 36)
window.place_below(ok, name_box, 12)
```

Canvas example (see `examples/snake.gold` for a complete game):

```gold
import window

def main():
    win: i64 = window.open_window("Demo", 640, 480)
    events: [i64] = new_i64(8)
    while window.window_is_open(win):
        kind: i64 = window.poll(win, events)
        while kind != window.event_none():
            if kind == window.event_quit():
                window.close_window(win)
            kind = window.poll(win, events)
        window.clear(win, window.rgb(20, 20, 30))
        window.draw_text(win, 20, 20, "Hello, Gold!", window.rgb(255, 255, 255), 24)
        window.present(win)
        window.sleep_ms(16)
```

## Importing

```gold
import math
import text
import nn
import file
import time
import term
import window

def main():
    term.say("Gold statistics")
    print(math.abs_i64(-9))
    print(math.mean2(3.0, 9.0))
    print(math.length2(3.0, 4.0))
    print(math.celsius_to_fahrenheit(0.0))
    samples: [f64] = [3.0, 6.0, 9.0]
    print(math.mean_f64(samples))
```

Legacy names (`gmath`, `gstats`, `gvec2`, `gunit`, `gtensor`, `grand`, `garray`, `gtext`, `gtoken`, `gmarkov`, `gnn`, `gfile`, `gtime`, `gterm`, `gwindow`) keep working with their original function sets.

## Current limits

`math` supplies basic 1-D numerical routines and dense matrix helpers; it provides no broadcasting, views, GPU offload, or vectorized operators. `window` layout is manual (absolute positioning) with no retained widget tree, focus traversal, or cross-platform GUI backend — Linux and macOS window calls are stubs. Packages can be Gold or Rust; install registry packages with `forge install <name>` (see [Forge](forge.md)) or share them across projects with `forge install <name> --user`. Add a local package with `melt add <dir>`.
