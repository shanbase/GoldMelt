# Gold language reference

This reference describes syntax accepted by Melt in this repository. The preferred file extension is `.gold`; `.gld` remains accepted for older source. Tabs are rejected for indentation. Indent with spaces consistently. Blank lines and `#` comments are ignored.

## Files, imports, and functions

A source file can start with zero or more package imports, followed by function declarations. Imports have the form `import package_name` or `import package_name as alias`. Calls to package functions use `alias.function(arguments)`. Imports are top-level and must appear before the first function.

```gold
import gmath as math

fn main():
    print(math.abs_i64(-4))
```

An imported function file may also import packages listed in its own `Gold.toml`. Sibling modules can be imported by name when they are named `name.gold` or `name/mod.gold`. All functions in an imported package are public; package privacy and selective imports are not implemented.

Function syntax is `fn name(parameter: type, ...) -> type:`. Omit the arrow and return type for `unit`. `main` must take no arguments and return `unit`. A value-returning function must return on every path. Calls may be recursive.

## Types and variables

The built-in types are `i64`, `f64`, `bool`, `str`, and `unit`, plus mutable arrays `[i64]`, `[f64]`, `[bool]`, and `[str]`. Integer literals are signed 64-bit values. Floating point literals use decimal notation. There is no implicit conversion; call `to_f64(integer)` or `to_i64(float)` to convert explicitly. `to_i64` truncates toward zero. Local bindings are mutable and can be declared with `let name = value`, `let name: type = value`, or `name: type = value`. Assign to an existing variable with `name = value`.

Bindings cannot shadow a name already visible in the current function scope. Variables declared in a branch or loop body are local to that block. A `for` loop variable is an `i64` and is local to its loop body.

## Statements and loops

- `return` returns from a unit function; `return expression` returns a value.
- `print(expression)` writes a number, boolean, or string followed by a newline.
- `if expression:` requires a `bool`; an optional `else:` supplies the other branch.
- `while expression:` repeats while its `bool` condition is true.
- `for item in start..end:` iterates over integer values from `start` inclusive to `end` exclusive, increasing by one. Both bounds are evaluated once before the loop.
- Array literals such as `[2, 4, 6]` infer their element type. Access elements with `values[index]`, update them with `values[index] = value`, and get the number of elements with `len(values)`. Arrays are zero-based and bounds-checked; an invalid index traps the native program.
- A function call may be used as a statement.
- `assert(condition)` requires a `bool` and traps the native program if it is false.

```gold
fn sum_to(limit: i64) -> i64:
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

Precedence from low to high is `or`, `and`, equality, comparison, addition/subtraction, multiplication/division/remainder, then unary. Binary operators associate left to right. `and` and `or` eagerly evaluate both operands. Integer division truncates toward zero. String comparison is case-sensitive and compares UTF-8 text.

Strings support `\\n`, `\\r`, `\\t`, `\\\\`, and `\\"` escapes. Concatenation allocates memory managed for the lifetime of the process; Melt does not yet provide ownership, garbage collection, or a memory-safety guarantee.

## Diagnostics and unsupported syntax

Lexer, parser, import, and type-checking errors show an error code, file path, line, source text, caret, and help where available. Clang errors include the invoked compiler command and its output.

Empty array literals, nested arrays, array resizing, structs, enums, methods, ranges as values, `break`/`continue`, generics, pattern matching, ownership, borrowing, concurrency, arbitrary native library bindings, and graphical window declarations are not accepted syntax in this version.
