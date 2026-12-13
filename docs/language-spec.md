# Gold subset specification (Melt 0.1)

This document specifies the syntax implemented by the initial Melt compiler. Syntax not listed here is rejected.

## Source structure

Files contain one or more function declarations. Indentation is significant and uses spaces; tabs are rejected. Blank lines and `#` line comments are ignored. A function is `fn name(parameter: type, ... ) -> type:` followed by an indented block. The return annotation may be omitted for `unit`. Exactly one `fn main():` with no parameters is required.

Supported types are `i64`, `f64`, `bool`, `str`, and `unit`. Integer literals are signed 64-bit values (unary `-` supplies the sign). Floating-point literals use decimal notation. Strings use double quotes and support newline, carriage-return, tab, quote, and backslash escapes.

## Statements

- `let name = expression` or `let name: type = expression`
- `name: type = expression`
- `name = expression` to update an existing variable
- `return` in a unit function or `return expression` in a value-returning function
- `print(expression)`
- `if expression:` with an optional `else:` block
- `while expression:`
- A function call as an expression statement

Every non-unit function must return on every control path. Conditions must be `bool`. Bindings cannot shadow names already visible in the same lexical scope. Branch-local bindings are scoped to that branch.

## Expressions and semantics

Expressions include literals, local names, parenthesized expressions, calls, unary `-` and `not`, arithmetic `+ - * / %`, comparisons `== != < <= > >=`, and boolean `and`/`or`. Precedence from low to high is `or`, `and`, equality, comparison, addition/subtraction, multiplication/division/remainder, then unary operators. Binary operators are left associative. Operand types must match. Arithmetic accepts `i64` and `f64`; comparisons accept matching numeric operands; equality accepts matching supported types.

`print` writes one line to standard output. Strings and booleans are supported along with numbers. Integer division truncates toward zero. Boolean `and`/`or` eagerly evaluate both operands. There is no implicit numeric conversion.

## Not implemented

The syntax has no arrays, loops over ranges, structs, enums, imports, generics, methods, pattern matching, ownership or borrowing annotations, `Option`/`Result`, concurrency, or unsafe blocks. No memory-safety guarantee is made.
