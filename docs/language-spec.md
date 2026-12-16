# Gold language reference

This reference describes the syntax Melt accepts, as implemented in
`compiler/src/{lexer,parser,semantic,codegen}.rs`. Source files use `.gold`
(preferred) or `.gld` (legacy). Indentation is spaces only — a tab used for
indentation is error E0001. Blank lines and `#` comments are ignored anywhere
outside a string literal. Lines starting with `///` are doc comments:
consecutive lines immediately above a function attach to it and show in
editor hover (see the language server).

## Files, imports, functions

A file is zero or more imports followed by one or more functions. There are
no top-level statements, globals, or standalone blocks. Imports must come
before the first function:

```gold
import math
import text as txt

def main():
    print(math.abs_i64(-4))
```

`import name as alias` renames the package. Dotted import paths
(`import a.b`) are not accepted (E0107). A sibling module — `name.gold` or
`name/mod.gold` next to the importing file — can be imported by name with no
manifest entry. All functions in an imported package are public; there is
no privacy or selective import.

```gold
def add(a: i64, b: i64) -> i64:
    return a + b
```

- `def name(p: T, ...) -> T:` declares a function; the `fn` spelling is
  accepted everywhere as a legacy equivalent. Omitting `-> T` means `unit`.
- `main` must take no arguments and return `unit` (E0202). Duplicate
  function names are E0200; a missing `main` in the merged program is E0201.
  Packages may not define `main` (E0401).
- A value-returning function must return on every path (E0204). An `if`
  terminates only when both branches terminate; loops never terminate a
  function. A statement after `return`/`break`/`continue` in the same block
  is unreachable and rejected (E0205).
- Blocks are `:` followed by an indented suite. Empty blocks (E0102) and
  one-line suites are not accepted. There are no braces or semicolons.
- Calls may be recursive. There are no closures, function values, default
  arguments, overloads, or variadics.

## Types and literals

Built-in types: `i64`, `f64`, `bool`, `str`, `unit`, and arrays `[i64]`,
`[f64]`, `[bool]`, `[str]`. `[unit]` and nested arrays are rejected (E0109).

`int`, `float`, and `string` are pure aliases for `i64`, `f64`, and `str`:
they name exactly the same types (including inside arrays, e.g. `[string]`
is `[str]`), so code mixing the two spellings type-checks identically.
Unknown type names are still E0101.

| Literal | Rules |
| --- | --- |
| Integers | Decimal or hex (`0xFF`, `0Xff`), `_` separators allowed (`1_000_000`, `0x10_00`); signed 64-bit, overflow or malformed hex is E0004. No octal/binary. |
| Floats | `1.5`, `.5`, `2e6`, `6.02e23`, optional `e`/`E` exponent with sign; `_` separators allowed. No suffixes. Invalid floats are E0003. |
| Booleans | `True`/`False` and `true`/`false`. |
| Strings | Double-quoted, single-line. Escapes are strict: `\n \r \t \0 \\ \" \{ \}` only — anything else is E0007, unterminated is E0005. `{expr}` holes interpolate `str`/`i64`/`f64`/`bool` values (E0239 otherwise; holes are full expressions starting with a name, number, `(`, or `-` — a `{` that does not start a valid hole is literal text, so JSON stays a plain string; nest interpolation through a helper function); `{{` is a literal brace (a lone `}` is plain text). |
| Arrays | `[1, 2, 3]` infers the element type from the first element. Empty `[]` is always an error (E0219), even with an annotation. A trailing comma is allowed in array literals only — nowhere else in the language. |
| Maps | `{"a": 1, "b": 2}` infers `{str: T}` from the first value's type; keys are `str`, values one homogeneous `i64`/`f64`/`bool`/`str` type (E0243 otherwise). Empty `{}` is always an error (E0241) — start empty with `map_new_i64()` and friends. Indexing a missing key yields the zero value (`0`, `0.0`, `false`, `""`); `m[k] = v` inserts or replaces. `len(m)` counts entries; `for k in m:` iterates keys in insertion order. `map_has_*` / `map_get_*` (with fallback) / `map_set_*` (returns whether the key was newly inserted) / `map_keys_*` come in per-value-type suffixed forms (E0244 on a mismatched map). Maps cannot be printed directly or compared. |

There are no implicit conversions. Assigning an `i64` literal to an `f64`
variable is a type error; use `to_f64(x)` / `to_i64(x)` (the latter
truncates toward zero).

Identifiers are ASCII letters, digits, and `_`, starting with a letter or
`_`. Names beginning with `__gold` are reserved (defining one is E0229).

## Variables

```gold
let inferred = 42
let typed: i64 = 42
bare: i64 = 42
```

All three declaration forms are accepted. Variables are mutable; reassign
with `name = expr`. **There is no shadowing at all** — declaring a name that
is visible anywhere in the function, including in an outer block, is E0206
(for a loop variable, E0217). Branch and loop locals do not leak out of
their block. Reading an undeclared name is E0209, assigning one is E0215,
and storing a `unit` value is E0216. Parameter names colliding with builtin
*function* names is fine; only function definitions are reserved (E0234).

## Statements

- `return` / `return expr` — bare `return` in a value function is E0208;
  returning a value from a `unit` function is E0207.
- `print(expr, ...)` — a statement, not a function. One or more arguments:
  each value is printed, separated by a single space, followed by a newline
  after the last one (`print("sum", total, 2.5)` prints `sum 22 2.5`).
  A single argument behaves exactly as before. `print` is not a reserved
  name: you may define your own `print`, but statement-position `print(x)`
  always means the statement. Printing an array or `unit` is rejected at
  check time (E0308/E0301).
- `if cond:` / `elif cond:` / `else:` — `cond` must be `bool`. There is no
  `else if`; use `elif`.
- `while cond:` — repeats while `cond` is true.
- `for v in start..end:` — half-open integer range, `v` is `i64` local to
  the body, both bounds evaluated once. `for v in start..=end:` is the
  inclusive form: `v` also takes the end value (e.g. `1..=4` yields
  1, 2, 3, 4). An inclusive range ending at the maximum `i64` still
  terminates: the final increment is skipped rather than wrapping.
- `for v in collection:` — foreach over an array or a string. For
  arrays `v` is each element (for `[str]`, a per-iteration copy you may
  keep); for strings `v` is each byte as `i64`. The length is re-read
  each iteration, so growing the collection extends the loop. Iterating
  anything else is E0238.
- `break` / `continue` — innermost loop only; outside a loop is E0228.
- Assignment `name = expr`, indexed `arr[i] = expr`, and compound forms
  `+= -= *= /= %=` on both, including string `+=`. The indexed compound
  form desugars to `a[i] = a[i] op e`: array and index expressions evaluate
  **twice**. (For `[str]` the old element is dropped before the RHS is
  evaluated — clone to a temporary first; see the memory model.)
- Any expression may be a statement; the value is discarded.

A statement must end at a newline (E0103 otherwise).

## Expressions and operators

Precedence, low to high (all binary operators left-associative):

| Level | Operators |
| --- | --- |
| 1 | `or` |
| 2 | `and` |
| 3 | `==` `!=` |
| 4 | `<` `<=` `>` `>=` |
| 5 | `\|` |
| 6 | `^` |
| 7 | `&` |
| 8 | `<<` `>>` |
| 9 | `+` `-` |
| 10 | `*` `/` `%` |
| 11 | unary `-`, `not`, `~` |
| 12 | indexing `a[i]` |

`and`/`or` **short-circuit**: the right side runs only when needed. Semantic
checking still type-checks both sides. Integer division truncates toward
zero (`-7 / 2 == -3`, `-7 % 2 == -1`).

Type rules (violations are E0211/E0210):

- `+ - * / %` — both operands the same numeric type; `+` also concatenates
  `str + str` and same-element-type arrays (`[i64] + [i64]`, elements
  copied — `[str]` elements are cloned). String `+=` concatenates too.
- `==` / `!=` — same type, one of `i64`/`f64`/`bool`/`str`, or two arrays
  of the same element type (elementwise comparison). `unit` cannot be
  compared.
- `< <= > >=` — two `i64`, two `f64`, or two `str` operands (strings compare
  byte by byte); anything else is E0237.
- `needle in haystack` — membership: an element value `in` an array of the
  same element type, or a substring `in` a string; result `bool` (E0240
  otherwise).
- `& | ^ << >>` and unary `~` — `i64` operands only, result `i64` (E0236
  otherwise). `>>` is arithmetic (sign-extending), so `-8 >> 1 == -4`.
  Bitwise-not is `~x` (so `~0 == -1`).
- `and`/`or` — `bool` operands. `not` negates `bool`; unary `-` negates
  numbers.
- Indexing `arr[i]` / `text[i]` — index must be `i64` (E0221 otherwise);
  `text[i]` yields the byte as `i64`. Out-of-bounds traps at runtime.
  A call result may be indexed (`f()[0]`), but calling a call result
  (`f()()`) does not parse.
- Qualified names `a.b.c` are only legal as a call target; a bare dotted
  name is E0108.

Exact type equality is required everywhere (E0214) — no implicit numeric
promotion in assignments, arguments, or returns.

## Builtins

Available everywhere without imports. Defining any of these builtin names is
E0234. Arity errors are E0227 generally (with specific codes for `len`,
`to_i64`/`to_f64`, `assert` — see diagnostics below). (`print` is not a
builtin function: it is the print statement described under Statements,
which accepts one or more space-separated arguments.)

| Function | Signature | Notes |
| --- | --- | --- |
| `len` | `(str \| [T]) -> i64` | Bytes for strings, elements for arrays (E0222/E0223) |
| `clone` | `(str \| [T]) -> same` | Deep copy; error on scalars (E0231) |
| `assert` | `(bool) -> unit` | Traps the program when false (E0225) |
| `to_i64` / `to_f64` | `(f64) -> i64` / `(i64) -> f64` | Explicit conversion; `to_i64` truncates in range, saturates to the i64 bounds out of range, and maps NaN to 0 (E0224) |
| `to_str` | `(i64 \| f64 \| bool) -> str` | Format a number, or `true`/`false` for a bool (E0235 otherwise) |
| `new_i64` etc. | `(count: i64) -> [T]` | Zero-filled dynamic array; `[str]` starts as empty strings |
| `substr` | `(s: str, start, count: i64) -> str` | Byte range, clamped |
| `split_str` | `(s, sep: str) -> [str]` | Every occurrence splits (empty parts kept: `"a,"` → `["a", ""]`); empty `sep` splits into one-byte strings |
| `join_str` | `(parts: [str], sep: str) -> str` | Elements joined with `sep` between them |
| `chr` | `(code: i64) -> str` | Unicode code point as UTF-8; negative, surrogate, and > U+10FFFF codes become U+FFFD |
| `read_file` | `(path: str) -> str` | Whole file, `""` when unreadable |
| `write_file` / `append_file` | `(path, content: str) -> bool` | Success flag |
| `write_f64s` / `read_f64s` | `(path, [f64]) -> bool` / `(path) -> [f64]` | Binary `[i64 count][raw doubles]`; missing file reads empty |
| `input` | `() -> str` | One stdin line, `""` on EOF |
| `arg_count` | `() -> i64` | Command-line argument count including the program name; arguments follow `--` in `melt run` |
| `arg_at` | `(index: i64) -> str` | Command-line argument by index (0 is the program), `""` when out of range |
| `exit` | `(code: i64) -> unit` | Terminates the program with the given status code; never returns |
| `push_i64` / `push_f64` / `push_bool` / `push_str` | `([T], T) -> [T]` | New array with the element appended; the original is unchanged |
| `pop_i64` / `pop_f64` / `pop_bool` / `pop_str` | `([T]) -> [T]` | New array without the last element (empty stays empty) |
| `rand_f64` / `rand_i64` / `rand_seed` | `() -> f64`, `(bound) -> i64`, `(seed) -> unit` | Deterministic xorshift; same seed, same sequence |
| `sqrt sin cos tan asin acos atan ln log2 log10 floor ceil round trunc exp tanh sigmoid` | `(f64) -> f64` | libm unary math; `sigmoid(x) = 1/(1+e^-x)` |
| `pow` `atan2` `fmod` | `(f64, f64) -> f64` | Two-argument math |
| `abs` / `min` / `max` / `clamp` | `(T) -> T`, `(T, T) -> T`, `(T, T, T) -> T` | `T` is `i64` or `f64`, same type throughout (E0235) |

## Ownership in one paragraph

`str` and arrays are heap values with exactly one owner. Storing into a
binding, returning, index-assigning, or building an array literal *moves*
a managed value — the source is dead after (E0230) until rebound. Call
arguments and reads *borrow*: parameters cannot be moved (E0232 — use
`clone(p)`) or assigned (E0233), but array parameters can be mutated
through indexing. Full rules in the [memory model](memory-model.md).

## Diagnostics

Errors are fail-fast (the first error wins) and always carry a code, a
`path:line:col` location, the source line with a caret, and a help hint
when one exists:

```
error[E0214]: expected i64, found str
 --> src/main.gold:3:14
3 |     count: i64 = "oops"
  |              ^^^^^^
help: ...
```

Code ranges: E0001–E0007 lexer, E0100–E0112 parser, E0200–E0239 semantic
(ownership E0230–E0235), E0300–E0314 codegen (mostly internal invariants;
E0301/E0305/E0307/E0308 are user-reachable), E0400–E0406 project/import
(E0401 `main` in a package, E0403 missing Forge package). Clang failures
print the executed command, exit status, and Clang output.

## Not implemented

Structs, tuples, enums, generics, closures, methods, overloading, default
or variadic arguments, references/pointers, pattern matching,
ranges as values, array resizing,
`++`/`--`,
multiline strings, comments other than `#`, semicolons, one-line or empty
blocks, trailing commas outside array literals, and cross-compilation.
