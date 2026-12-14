# Gold language reference

This reference describes syntax accepted by Melt in this repository. The preferred file extension is `.gold`; `.gld` remains accepted for older source. Tabs are rejected for indentation. Indent with spaces consistently. Blank lines and `#` comments are ignored.

## Files, imports, and functions

A source file can start with zero or more package imports, followed by function declarations. Imports have the form `import package_name` or `import package_name as alias`. Calls to package functions use `alias.function(arguments)`. Imports are top-level and must appear before the first function.

```gold
import math

def main():
    print(math.abs_i64(-4))
```

An imported function file may also import packages listed in its own `Gold.toml`. Sibling modules can be imported by name when they are named `name.gold` or `name/mod.gold`. All functions in an imported package are public; package privacy and selective imports are not implemented.

Function syntax is `def name(parameter: type, ...) -> type:`. The `fn` spelling is also accepted. Omit the arrow and return type for `unit`. `main` must take no arguments and return `unit`. A value-returning function must return on every path. Calls may be recursive.

## Types and variables

The built-in types are `i64`, `f64`, `bool`, `str`, and `unit`, plus mutable arrays `[i64]`, `[f64]`, `[bool]`, and `[str]`. Integer literals are signed 64-bit values and may use `_` separators (`1_000_000`). Floating point literals use decimal notation and may add an exponent (`1.5e2`, `2e6`, `6.02e23`). There is no implicit conversion; call `to_f64(integer)` or `to_i64(float)` to convert explicitly. `to_i64` truncates toward zero. Local bindings are mutable and can be declared with `let name = value`, `let name: type = value`, or `name: type = value`. Assign to an existing variable with `name = value`.

Bindings cannot shadow a name already visible in the current function scope. Variables declared in a branch or loop body are local to that block. A `for` loop variable is an `i64` and is local to its loop body.

## Statements and loops

- `return` returns from a unit function; `return expression` returns a value.
- `print(expression)` writes a number, boolean, or string followed by a newline.
- `if expression:` requires a `bool`; any number of `elif expression:` branches may follow, then an optional `else:` supplies the final branch.
- Compound assignment `name op= value` and `values[index] op= value` (for `op` in `+`, `-`, `*`, `/`, `%`) work exactly like `name = name op value`; string `+=` concatenates like `+`. Note that in the indexed form the array and index expressions are evaluated twice.
- `while expression:` repeats while its `bool` condition is true.
- `break` exits the innermost `while` or `for` loop; `continue` skips to the next iteration. Both are only valid inside a loop body.
- `for item in start..end:` iterates over integer values from `start` inclusive to `end` exclusive, increasing by one. Both bounds are evaluated once before the loop.
- Array literals such as `[2, 4, 6]` infer their element type. Access elements with `values[index]`, update them with `values[index] = value`, and get the number of elements with `len(values)`. Arrays are zero-based and bounds-checked; an invalid index traps the native program. Dynamically sized arrays come from the `new_i64`, `new_f64`, `new_bool`, and `new_str` builtins, which take an `i64` element count; `[str]` arrays start with empty strings.
- Strings support byte indexing (`text[i]` yields the byte as `i64`), `len(text)`, `substr(text, start, count)`, `chr(code)`, and `to_str(number)`.
- `read_file(path)` returns a file's contents as a string (empty when unreadable); `write_file(path, content)` and `append_file(path, content)` return `bool` success. `rand_f64()`, `rand_i64(bound)`, and `rand_seed(value)` provide deterministic randomness.
- A function call may be used as a statement.
- `assert(condition)` requires a `bool` and traps the native program if it is false.

```gold
def sum_to(limit: i64) -> i64:
    total: i64 = 0
    for value in 0..limit:
        total = total + value
    return total
```

## Expressions and operators

Literals include integers, floating-point values, booleans, and double-quoted strings. Names refer to local variables. Calls may be qualified with an imported package alias. Parentheses group expressions. Unary operators are `-` for numbers and `not` for booleans.

| Operators | Meaning |
| --- | --- |
| `or` | Boolean disjunction |
| `and` | Boolean conjunction |
| `==`, `!=` | Equality for matching numbers, booleans, or strings |
| `<`, `<=`, `>`, `>=` | Numeric comparison |
| `+` | Numeric addition or string concatenation |
| `-`, `*`, `/`, `%` | Numeric subtraction, multiplication, division, remainder |

Precedence from low to high is `or`, `and`, equality, comparison, addition/subtraction, multiplication/division/remainder, then unary. Binary operators associate left to right. `and` and `or` short-circuit: `and` skips its right side when the left side is false, and `or` skips it when the left side is true. Boolean literals accept `True`/`False` and the lowercase `true`/`false` spellings. Integer division truncates toward zero. String comparison is case-sensitive and compares UTF-8 text.

Strings support `\\n`, `\\r`, `\\t`, `\\0`, `\\\\`, and `\\"` escapes. Any other escape sequence is a lexer error. Concatenation allocates a new owned string.

## Ownership quick reference

`str` and arrays own heap memory; scalars copy freely. Storing a managed value into a `let`, assignment, `return`, `[i] =`, or array literal *moves* it — the source becomes unusable (error `E0230`) until rebound. Call arguments *borrow*: the caller keeps ownership and the callee cannot move a managed parameter (errors `E0232`/`E0233`). Use `clone(x)` to deep-copy a string or array. See [memory-model.md](memory-model.md) for the full rules.

## Built-in functions

These functions are available in every module without imports; names matching them cannot be redefined.

| Function | Signature | Behavior |
| --- | --- | --- |
| `len` | `(array or str) -> i64` | Element count or string byte length |
| `clone` | `(str or array) -> same type` | Deep copy of a managed value |
| `assert` | `(condition: bool)` | Trap the program when false |
| `to_f64` / `to_i64` | `(number) -> f64 / i64` | Explicit numeric conversion |
| `to_str` | `(i64 or f64) -> str` | Format a number as text |
| `new_i64` / `new_f64` / `new_bool` / `new_str` | `(count: i64) -> [T]` | Allocate a zeroed dynamic array |
| `substr` | `(text: str, start: i64, count: i64) -> str` | Copy a byte range (clamped) |
| `chr` | `(code: i64) -> str` | Encode a Unicode code point as UTF-8 |
| `read_file` / `write_file` / `append_file` | `(path: str, ...) -> str / bool` | File I/O; reads return empty on failure |
| `rand_f64` / `rand_i64` / `rand_seed` | `() -> f64`, `(bound: i64) -> i64`, `(seed: i64)` | Deterministic randomness |
| `sqrt` `sin` `cos` `tan` `asin` `acos` `atan` `ln` `log2` `log10` `floor` `ceil` `round` `trunc` `exp` `tanh` `sigmoid` | `(x: f64) -> f64` | libm math functions (`sigmoid` = `1/(1+e^-x)`) |
| `pow` `atan2` `fmod` | `(x: f64, y: f64) -> f64` | Two-argument math functions |
| `abs` | `(x: i64 or f64) -> same` | Absolute value |
| `min` `max` | `(a: T, b: T) -> T` | Smaller/larger of two `i64` or `f64` values |
| `clamp` | `(value: T, lower: T, upper: T) -> T` | Restrict to inclusive bounds (`i64` or `f64`) |
| `write_f64s` / `read_f64s` | `(path: str, values: [f64]) -> bool`, `(path: str) -> [f64]` | Binary checkpoint I/O: `[i64 count][raw doubles]`; missing files read as empty |
| `input` | `() -> str` | Read one line from stdin (empty string on EOF) |

Names beginning with `__gold` are reserved for Melt intrinsics such as `__gold_time_seconds`, the `__gold_window_*` dialog functions, and the `__gold_gui_*` window/canvas/widget functions backing `gwindow`; third-party code should not call them directly.

## Diagnostics and unsupported syntax

Lexer, parser, import, and type-checking errors show an error code, file path, line, source text, caret, and help where available. Clang errors include the invoked compiler command and its output.

Empty array literals (`[]`), nested arrays, array resizing, structs, enums, methods, ranges as values, references (`&T`/`&mut T`), generics, pattern matching, concurrency, arbitrary native library bindings, and graphical window declarations are not accepted syntax in this version.
