# Standard library catalog

The standard library is twenty-four packages under `packages/`. Thirteen are
implemented in Rust; Melt embeds each native package's manifest and source
into its binary, so they import by name with no installation, no manifest
entry, and no network. The other eleven (`csv`, `calendar`, `hash`, `fmt`,
`url`, `base64`, `path`, `args`, `crypto`, `toml`, `regex`)
are pure Gold: attach them by path (`melt add packages/csv`) or install
them with Forge. Calls are type-checked like ordinary Gold functions, and
managed values (`str`, arrays) cross the boundary under the same ownership
rules as Gold-to-Gold calls (arguments borrow; returns transfer ownership).

Every package also answers to legacy `g*` import names where they existed.
Legacy names expose **exactly their original function sets** — functions
added later exist only under the new name. The new names expose merged
namespaces where noted.

Versions: `file`, `math`, `nn`, `term`, `text`, `time`, `window` are 0.3.0;
`json` is 0.5.0; `env`, `https`, `httpserver`, `process`, `net`, `csv`,
`calendar`, `hash`, `fmt`, `url`, `base64`, `path`, `args`, `crypto`,
`toml`, `regex` are 0.1.0.

## `math` — merged gmath, gstats, gvec2, gunit, gtensor, grand, garray

### Scalar helpers (was `gmath`)

| Function | Signature | Behavior |
| --- | --- | --- |
| `abs_i64` / `min_i64` / `max_i64` | `(i64) -> i64`, `(i64, i64) -> i64` | Absolute value, smaller, larger |
| `clamp_i64` | `(v, lo, hi: i64) -> i64` | Clamp to inclusive bounds |
| `abs_f64` | `(f64) -> f64` | Absolute value |
| `clamp_f64` | `(v, lo, hi: f64) -> f64` | Float clamp (new in 0.2.0, `math` only) |
| `lerp` | `(a, b, t: f64) -> f64` | Linear interpolation |
| `lerp_i64` | `(a, b: i64, t: f64) -> i64` | Whole-number interpolation, rounded (`math` only) |
| `relu` / `relu_grad` | `(f64) -> f64` | Rectified linear unit and derivative |
| `gcd_i64` | `(a, b: i64) -> i64` | Non-negative gcd; `gcd_i64(0, 0) = 0` |
| `sign_i64` | `(i64) -> i64` | -1, 0, or 1 |

### Statistics (was `gstats`) and reducers

| Function | Signature | Behavior |
| --- | --- | --- |
| `mean2` | `(f64, f64) -> f64` | Mean of two values |
| `median3` | `(f64, f64, f64) -> f64` | Median of three |
| `percent` | `(part, total: f64) -> f64` | `part/total*100`; 0 when total is 0 |
| `median_f64` | `([f64]) -> f64` | Median (sorted copy; even count averages the middle two; empty → 0.0) |
| `variance_f64` | `([f64]) -> f64` | Population variance; empty → 0.0 |
| `stddev_f64` | `([f64]) -> f64` | Population standard deviation |
| `sum_i64` / `sum_f64` | `([i64]) -> i64` / `([f64]) -> f64` | Element sums (was `garray`) |
| `mean_f64` | `([f64]) -> f64` | Arithmetic mean |
| `max_of_i64` | `([i64]) -> i64` | Largest element (`math` name; `garray` calls it `max_i64`) |
| `median_i64` | `(a, b, c: i64) -> i64` | Median of three whole numbers (`math` only) |
| `product_i64` / `product_f64` | `([i64]) -> i64` / `([f64]) -> f64` | Element products; empty array → 1 (`math` only) |

### Vectors and units (was `gvec2`, `gunit`)

Coordinates are separate `f64` values: `dot2`, `length_squared2`,
`distance_squared2`, `length2`, `distance2`, `normalize_x2`, `normalize_y2`
(all `(f64, ...) -> f64` over 2 or 4 coordinates), plus the 3-coordinate
`dot3` / `length3` (`math` only). Unit conversions, all
`(f64) -> f64`: `celsius_to_fahrenheit`, `fahrenheit_to_celsius`,
`kilometers_to_miles`, `miles_to_kilometers`, `degrees_to_radians`,
`radians_to_degrees`.

### Tensors (was `gtensor`) — flat row-major `[f64]`, explicit dimensions

| Function | Signature | Behavior |
| --- | --- | --- |
| `zeros_f64` | `(count: i64) -> [f64]` | New zeroed array |
| `fill_f64` | `(values: [f64], value: f64)` | Constant-fill every element |
| `identity_f64` | `(size: i64) -> [f64]` | size×size identity |
| `matmul` | `(a, rows_a, cols_a, b, cols_b) -> [f64]` | Matrix product |
| `transpose` | `(a, rows, cols) -> [f64]` | Transpose |
| `multiply` | `(a, b: [f64]) -> [f64]` | Element-wise product |
| `sum` | `([f64]) -> f64` | Element sum |

### Random (was `grand`) — deterministic xorshift64*, fixed until seeded

`seed(i64)`, `next_f64() -> f64` in [0,1), `below(bound) -> i64` in
[0,bound), `between(lo, hi) -> i64` inclusive, `range_f64(lo, hi) -> f64`,
`chance(p) -> bool`, `next_bool() -> bool`, `shuffle_i64(values)` in place.
Name collisions resolved by namespace: under `grand`, the 3-argument
`fill_f64(values, lo, hi)` is the random fill; under `math` that function
is `fill_random_f64` and `fill_f64` is the constant fill above.

### Activations, loss, array ops

`softmax([f64]) -> [f64]` (numerically stable), `normalize([f64]) -> [f64]`
(unit L2 length), `mse(predicted, target) -> f64`,
`mse_grad(predicted, target, grad)` writes `2*(pred-target)/n` into `grad`,
`dot_f64(a, b) -> f64`, `add_f64(a, b, result)`, `scale_f64(values, factor)`
in place.

## `text` — merged gtext, gtoken, gmarkov

Byte-oriented and ASCII-focused throughout: indexing and lengths are bytes,
routines are safe on whole UTF-8 substrings. `is_space(code: i64) -> bool`
is shared by all three legacy names.

String helpers (was `gtext`): `upper`/`lower` (ASCII case), `trim`,
`contains(haystack, needle)`, `starts_with`/`ends_with`, `split_words`,
`to_int` (signed decimal parse), `count_substr(haystack, needle) -> i64`
(non-overlapping occurrences; empty needle → 0), `replace_all(text, from,
to) -> str` (empty `from` returns a copy of `text`), `repeat(text, count)
-> str` (`count <= 0` → `""`). The last three are `text`-only additions.
`reversed(str) -> str` (byte-wise; ASCII-safe), `title_case(str) -> str`
(first letter of each word up, rest down, ASCII), and
`word_count(str) -> i64` were added in 0.3.0, also `text`-only.

Tokenizer (was `gtoken`): `split` (whitespace words, shared with gmarkov),
`hash(word, vocab) -> i64` (polynomial hash into `[0, vocab)`),
`encode(text, vocab) -> [i64]`, `normalize`, `words`, `table_slots`/
`oov_base`/`oov_size` (vocab layout), `probe(table, word)`, `build_table`/
`table_from_lines`, `encode_table`, `tag_of`/`body_of` (parse
`label<TAB>text` lines). Training and inference must use the same `vocab`.

Markov (was `gmarkov`), a dense bigram model over a fixed vocabulary:
`word_index(vocab, count, word) -> i64` (-1 when absent),
`collect_vocab(lines, n, vocab) -> i64`, `train_counts(lines, n, vocab,
count) -> [i64]` (a `(count+1)²` matrix; row `count` is the start token),
`generate(counts, vocab, count, start, steps) -> str`. See
`examples/markov.gold`.

## `nn` (was `gnn`)

Dense layers on flat row-major `[f64]` (`w[j*in_dim + i]` connects input
`i` to output `j`). Activation codes: 0 linear, 1 tanh, 2 sigmoid, 3 relu.

| Function | Signature | Behavior |
| --- | --- | --- |
| `act_forward` / `act_backward` | `(code: i64, z: f64) -> f64`, `(code, z, grad: f64) -> f64` | Activation and derivative |
| `activation_name` | `(code: i64) -> str` | `"linear"`/`"tanh"`/`"sigmoid"`/`"relu"`/`"unknown"` |
| `zero_f64` | `([f64])` | Fill with 0.0 |
| `dense_forward_into` | `(x, w, b, in, out, act, out_buf, z_buf)` | Forward into caller buffers |
| `dense_forward` | `(x, w, b, in, out, act) -> [f64]` | Forward to a fresh vector |
| `dense_backward` | `(dout, x, z, h, w, in, out, act, gw, gb, dx)` | Accumulate weight/bias grads, write `dx` |
| `sgd_step` | `(param, grad: [f64], lr: f64)` | `param -= lr * grad` |
| `init_weights` | `(w: [f64], in_dim: i64)` | He-style uniform init |
| `sigmoid_deriv` / `tanh_deriv` / `relu_deriv` | `(x: f64) -> f64` | Activation derivative at pre-activation `x` (`nn` only, 0.3.0) |

See `examples/xor.gold` for a complete training loop.

## `json` (generaliserd JSON, pure Rust, no crates)

Values are addressed by path strings: `"$.users[0].name"` (leading `$`
optional; `""` and `"$"` mean the root). Missing paths return
empty/zero/false, except `length`, which returns -1. Invalid JSON input
behaves like a missing path everywhere.

| Function | Signature | Behavior |
| --- | --- | --- |
| `valid` | `(text: str) -> bool` | Well-formed JSON? |
| `pretty` / `compact` | `(text: str) -> str` | Reformat (2-space indent / minified); `""` when invalid |
| `kind` | `(text, path: str) -> str` | `"null" "bool" "number" "string" "array" "object"`, or `""` |
| `length` | `(text, path: str) -> i64` | Array/object member count or string character count; -1 if missing |
| `has` | `(text, path: str) -> bool` | Path resolves (an explicit `null` counts) |
| `get_str` | `(text, path: str) -> str` | String value; numbers/bools formatted; else `""` |
| `get_i64` / `get_f64` | `(text, path: str) -> i64 / f64` | Numeric value (truncating); 0 if absent |
| `get_bool` | `(text, path: str) -> bool` | Boolean value |
| `get_raw` | `(text, path: str) -> str` | Compact JSON text of the value at the path |
| `keys_at` | `(text, path: str) -> [str]` | Object keys in document order |
| `escape` / `quote` | `(text: str) -> str` | JSON-escaped content / quoted JSON string |
| `array_text` | `([str]) -> str` | JSON array from raw JSON texts; `""` if any is invalid |
| `object_text` | `(keys, values: [str]) -> str` | JSON object from keys and raw JSON value texts |
| `count_keys` | `(text, path: str) -> i64` | Member count of the object at the path; -1 if missing or not an object (0.5.0) |
| `merge_objects` | `(a, b: str) -> str` | Shallow-merge two object texts (compact; `b` wins); `""` if either is invalid or not an object (0.5.0) |

See `examples/json_demo.gold`.

## `file` (was `gfile`), `time` (was `gtime`), `term` (was `gterm`)

| Function | Signature | Behavior |
| --- | --- | --- |
| `file.read_lines` | `(path: str) -> [str]` | Lines of a file, `\r` stripped; missing → empty |
| `file.write_lines` | `(path: str, lines: [str]) -> bool` | Write lines joined with `\n` |
| `file.append_lines` | `(path: str, lines: [str]) -> bool` | Append lines |
| `file.exists` | `(path: str) -> bool` | `file`-only |
| `file.count_lines` | `(path: str) -> i64` | Line count (missing → 0) |
| `file.append_text` | `(path, content: str) -> bool` | Append raw text |
| `file.list_names` | `(path: str) -> str` | Entry names sorted, joined by `\\n`; `""` if missing/not a dir (0.3.0) |
| `file.file_size` | `(path: str) -> i64` | Byte size; -1 if missing or not a file (0.3.0) |
| `file.delete_file` | `(path: str) -> bool` | Delete a file (0.3.0) |
| `file.copy_file` | `(src, dst: str) -> bool` | Copy a file (0.3.0) |
| `file.make_dirs` | `(path: str) -> bool` | Create directory path recursively (0.3.0) |
| `time.now_seconds` | `() -> f64` | Monotonic seconds (QPC/clock_gettime origin) |
| `time.now_millis` | `() -> i64` | Monotonic milliseconds |
| `time.elapsed_since` | `(start: f64) -> f64` | `now_seconds() - start` |
| `time.sleep_ms` | `(ms: i64)` | Sleep; negative treated as 0 (0.3.0) |
| `time.wall_seconds` | `() -> f64` | Unix epoch seconds (wall clock) (0.3.0) |
| `time.iso_date_from_unix` | `(secs: i64) -> str` | UTC `YYYY-MM-DD` for a Unix timestamp (0.3.0) |
| `time.iso_time_from_unix` | `(secs: i64) -> str` | UTC `HH:MM:SS` for a Unix timestamp (0.3.0) |
| `term.say` | `(str)` | Print a string + newline |
| `term.show_i64` / `show_f64` / `show_bool` | `(i64)` / `(f64)` / `(bool)` | Typed prints (%lld / %g / 0 or 1) |
| `term.blank_line` / `blank_lines` | `()` / `(count: i64)` | One / many empty lines |
| `term.clear_screen` | `()` | ANSI clear + home, flushed |
| `term.color_text` | `(text: str, code: i64) -> str` | Wrap in `ESC[<code>m … ESC[0m` (0.3.0) |
| `term.red_text` / `green_text` / `yellow_text` / `blue_text` / `bold_text` | `(text: str) -> str` | Colour/bold shortcuts, codes 31/32/33/34/1 (0.3.0) |

All `term` output goes through the C runtime, so it interleaves correctly
with `print`.

## `window` (was `gwindow`) — native windows, canvas, widgets, dialogs

Real Win32 windows on Windows (double-buffered GDI, native child controls);
terminal fallbacks and stubs elsewhere (geometry queries return 0). Handles
are `i64`; `0` means failure.

Dialogs: `show_message(title, msg)`, `show_info`, `show_warning`,
`show_error`, `ask_yes_no(title, msg) -> bool` (true only on Yes / y).

File dialogs (Windows Explorer pickers):

| Function | Signature | Behavior |
| --- | --- | --- |
| `open_file_dialog` | `(title, initial: str) -> str` | Chosen file path, or `""` on cancel |
| `save_file_dialog` | `(title, initial: str) -> str` | Chosen save path (overwrite prompt built in), or `""` |

`initial` pre-fills the dialog (a suggested path for save, the current file
for open). Filters default to text files first, any file second.

Windows and events: `open_window(title, w, h) -> i64`, `close_window`,
`window_is_open -> bool`, `set_title(win, title)`, `window_width/height`,
`sleep_ms(ms)`. Also (0.3.0): `set_window_title(win, title) -> bool` by
handle, and the system clipboard via `set_clipboard_text(text) -> bool` /
`get_clipboard_text() -> str`. The event loop is `poll(win, events) -> kind` with
`events = new_i64(8)` filled in six slots read by `event_x`, `event_y`,
`event_key`, `event_button`, `event_mods` (1 shift, 2 ctrl, 4 alt), and
`event_widget`. Kinds come from `event_none`, `event_quit`,
`event_key_down/up`, `event_mouse_down/up/move`, `event_resize`,
`event_command` (button clicks and entry edits; `event_widget` identifies
the control), `event_char` (typed character code, codes ≥ 32 — Enter,
Backspace, and Tab arrive as key-down instead), and `event_wheel`.
`key_down(win, vk)` and `modifiers(win)` query live key state; helpers
`vk_left/up/right/down/enter/escape/backspace/space`, `key_w/a/s/d/r`
return the codes (letters are uppercase ASCII).

Canvas (client-area pixels, colors `0xRRGGBB` via `rgb(r, g, b)`, drawn
into a back buffer until `present`): `clear(win, color)`, `fill_rect`,
`draw_rect` (with thickness), `draw_line`, `draw_circle` (filled flag),
`draw_text(win, x, y, text, color, size_px)`.

Widgets (native child controls): `label(win, text, x, y, w, h) -> i64`,
`button(...)`, `entry(win, x, y, w, h)` (single-line only), `frame(...)`,
`widget_move`, `widget_text -> str`, `widget_set_text`,
`widget_set_enabled(widget, 0|1)`, `widget_focus`, plus geometry
`widget_x/y/width/height`. Layout helpers stack widgets readably without
absolute coordinates: `place_below(w, anchor, gap)`, `place_right(...)`,
`center_in_window(w, win)`. See `examples/gui_widgets.gold`,
`examples/snake.gold`, and `examples/life.gold`. Prefer canvas-drawn UI
when widgets and canvas must coexist — see the compiler architecture doc
for the present/invalidate details.

## `https` — HTTP(S) client (WinHTTP)

`get_text(url) -> str` and `get_status(url) -> i64` perform a GET;
`post_text(url, body, content_type) -> str` and `post_status(...)` a
POST with that `Content-Type`. `valid_url(url) -> bool` checks shape
offline (`http://`/`https://` plus a host). Redirects (301/302/303/307/308)
are followed up to 5 hops (303 switches to GET), resolving relative
`Location` values against the current URL. Every failure — bad URL,
no network, non-Windows — returns status `-1` and an empty body;
bodies decode as lossy UTF-8. WinHTTP is loaded at runtime on
Windows, so no extra link libraries are needed. Each call performs
its own request. See the `url` package for splitting URLs into parts
and percent-encoding query pieces.

## `env` — environment and directories

| Function | Signature | Notes |
| --- | --- | --- |
| `get_env` | `(name: str) -> str` | `""` when unset |
| `has_env` | `(name: str) -> bool` | Whether the variable is set |
| `set_env` | `(name, value: str) -> bool` | Process-local; `false` for empty/`=` names |
| `remove_env` | `(name: str) -> bool` | Whether it was set |
| `current_dir` | `() -> str` | Working directory (`""` on error) |
| `home_dir` | `() -> str` | `USERPROFILE`, else `HOME`, else `""` |
| `platform` | `() -> str` | `"windows"`, `"linux"`, or `"macos"` |

## `httpserver` — minimal HTTP server (std::net)

`listen(port) -> bool` binds 127.0.0.1; `accept() -> str` blocks for
one client, reads headers plus any `Content-Length` body, and returns
the raw request text; `respond(status, body) -> bool` writes the
response and closes the connection; `close() -> bool` releases the
listener. Sequential and single-connection by design — wrap
accept/respond in a loop to serve repeatedly.

## `process` — run external programs

`capture(command) -> str` returns stdout (lossy text, `""` when the
program cannot start); `status(command) -> i64` the exit code (`-1`
when it cannot start); `which(program) -> str` the PATH-resolved
location (`""` when missing). Commands split on whitespace with
double-quote grouping; no shell pipes/redirects — invoke a shell
explicitly (`cmd /C ...` on Windows) when you need them. Each call
runs the program separately.

## `net` — TCP client (std::net)

`connect(host, port) -> bool`, `write(text) -> bool`,
`read_line() -> str` (next line without its newline; buffered
remainder at EOF), `read_all() -> str`, `close() -> bool`. One
connection at a time; failures are clean `0`/`""` results.

## Pure-Gold packages: `csv`, `calendar`, `hash`, `fmt`, `url`, `base64`, `path`, `args`, `crypto`, `toml`, `regex`

Eleven first-party packages written in Gold itself (0.1.0). They are not
embedded in melt — attach them from a local checkout
(`melt add ../GoldMelt/packages/csv` or a `{ path = "..." }` dependency)
or install them with Forge (`forge install csv`). Each ships a
`README.md`, a beginner lesson under `learn/`, and generated signatures
under `doc/API.md`.

- `csv` — single-line records: `parse_csv_line(line) -> [str]` (quoted
  fields, `""` escapes, trailing comma yields a final empty field),
  `join_csv_line(fields) -> str` (quotes only when needed),
  `csv_col_count(line)`, `csv_column(line, index)` (`""` out of range).
  Line-based: no newlines inside quoted fields.
- `calendar` — proleptic Gregorian arithmetic (Hinnant's algorithms):
  `is_leap_year(y)`, `days_in_month(y, m)` (0 for bad month),
  `day_of_week(y, m, d)` (0 = Sunday), `days_from_civil(y, m, d)` (days
  since 1970-01-01), `civil_from_days(z) -> [i64]` (`[year, month, day]`;
  exact inverses, including negative day counts).
- `hash` — `fnv1a(text)` and `djb2(text)` return positive 31-bit values;
  `crc32(text)` returns the full unsigned CRC-32 (IEEE) in
  `0..4294967295` (`crc32("123456789") == 3421780262`). Not cryptographic.
- `fmt` — `fmt_pad_left` / `fmt_pad_right` / `fmt_center(text, width)`,
  `fmt_pad_left_fill(text, width, fill)`, `fmt_int_commas(n)`, and
  `fmt_bytes(n)` (`512 B`, `1.5 KB`, one decimal, 1024-based).
- `url` — split URLs into `url_scheme` / `url_host` / `url_port`
  (-1 when absent) / `url_path` / `url_query` / `url_fragment`, plus
  `url_encode` / `url_decode` percent-coding (decode maps `%XX` to that
  byte's code point; `+` decodes to a space) and `url_is_absolute`.
- `base64` — RFC 4648 `b64_encode` / `b64_decode` (whitespace ignored,
  `""` on invalid input; exact below byte 128) and `b64url_encode`
  (URL-safe alphabet, padding dropped).
- `path` — `path_join` / `path_dirname` (`.` when none) /
  `path_basename` / `path_ext` (last dot; dotfiles have none) /
  `path_stem` / `path_with_ext` / `path_is_absolute` (`/`-prefixed or
  drive-prefixed). Both separators split; joining inserts `/`.
- `args` — over a collected `[str]` argv: `args_has_flag`,
  `args_count_flag`, `args_flag_value(argv, flag, fallback)` for both
  `--name value` and `--name=value`, and `args_positional` (tokens not
  starting with `-`, plus everything after `--`).
- `crypto` — `sha256_hex(text)` and `sha256_file(path)` (FIPS 180-4,
  lowercase hex; messages ≥ 512 MiB unsupported).
- `toml` — flat-config TOML subset: `toml_get` (section `""` is the
  root), `toml_get_i64`/`toml_get_bool` with fallbacks,
  `toml_sections`, `toml_keys`. Quoted strings unquote; bare values
  return trimmed text with trailing comments stripped.
- `regex` — backtracking engine: literals, `.`, `\d\D\w\W\s\S`,
  `[a-z]`/`[^...]` classes, `* + ?` quantifiers, `^`/`$` anchors.
  `regex_test` / `regex_full_match` / `regex_find` / `regex_replace`
  / `regex_count`. No groups or alternation.

## Importing

```gold
import math
import text
import json
import nn
import file
import time
import term
import window

def main():
    term.say("Gold statistics")
    print(math.abs_i64(-9))
    print(math.median_f64([3.0, 1.0, 2.0]))
    print(json.get_str("{\"users\":[{\"name\":\"Ada\"}]}", "$.users[0].name"))
```

Legacy names keep working with their original sets: `gmath`, `gstats`,
`gvec2`, `gunit`, `gtensor`, `grand`, `garray`, `gtext`, `gtoken`,
`gmarkov`, `gnn`, `gfile`, `gtime`, `gterm`, `gwindow`. Pure-Gold packages
import the same way once attached or installed: `import csv`, then
`csv.parse_csv_line(...)`.

## Limits

`math` is scalar/dense-array numerics: no broadcasting, views, GPU, or
sparse formats. `text` is byte-oriented and ASCII-focused. `window` layout
is manual (helpers above, no retained widget tree or focus traversal) and
Windows-only as a real GUI. `json` returns empty/zero instead of erroring;
there is no streaming parser. Packages can also be installed and pinned via
[Forge](forge.md) or attached from local paths.
