# Gold memory model

Gold uses deterministic, compile-time-checked ownership. There is no garbage collector and no tracing runtime: every heap object has exactly one owner, is freed exactly once, and ownership moves explicitly through the language. The compiler enforces these rules before code generation, so use-after-free, double-free, and leaks of managed values are compile errors or impossible by construction.

## Managed types

`str` and the four array types (`[i64]`, `[f64]`, `[bool]`, `[str]`) own heap memory. Scalars (`i64`, `f64`, `bool`) and `unit` are plain values that copy freely. String literals are static constants and never allocate or free.

## Ownership and moves

A managed value has one owner: the variable, parameter slot, array element, or temporary that currently holds it. Ownership transfers — a *move* — when a managed value is stored into a new binding:

- `let y = x` and `y = x` move `x` into `y`.
- `return x` moves `x` to the caller.
- `a[i] = x` moves `x` into the array element.
- `[x, y]` moves each managed element into the new array.

After a move the source variable is dead. Reading, assigning from, or otherwise consuming it is error `E0230` ("use of moved value"). Rebinding the name with a fresh value makes it live again. Moves are tracked across `if` branches (a variable moved on either path is moved afterwards) and across loop iterations (a move inside a loop body is treated as carrying into the next iteration).

## Borrowing

Two positions *borrow* instead of move, leaving the source live:

- **Call arguments.** `f(x)` lends `x` to `f` for the duration of the call. The callee may read and mutate through the borrow — `garray.scale_f64(values, 2.0)` updates the caller's array — but cannot take ownership of it.
- **Reads.** Indexing, `len`, comparisons, arithmetic, `print`, `assert`, and conditions borrow their operands.

Because borrows cannot escape, a managed parameter cannot be moved: `return param`, `let y = param`, `a[i] = param`, or `[param]` are errors `E0232` suggesting `clone(param)`. Assigning to a managed parameter itself is error `E0233`; declare a local instead. Scalar parameters are ordinary local copies and may be reassigned freely.

## clone

`clone(x)` deep-copies a managed value and returns a new owner. The original is untouched. Use it whenever a value must be used after a move position or passed somewhere ownership is required. `clone` on a scalar is an error; scalars already copy.

## Deterministic cleanup

The compiler emits a small C runtime (`compiler/src/runtime/memory.c`, linked into every executable) with three entry points:

- `__gold_str_alloc` allocates a heap string behind a 16-byte magic header.
- `__gold_clone` deep-copies strings and arrays (`[str]` arrays clone each element).
- `__gold_drop` frees a value exactly once: strings check the magic header so static literals are never freed, `[str]` arrays release their element strings first, and every array frees its single backing block.

Drops are inserted at well-defined points: overwriting a variable or `[str]` element drops the old value, temporaries produced in borrow positions (concatenation, call results, `[str]` indexing) are dropped immediately after use, and every function drops its remaining local owners on every exit path, including early `return`. Managed slots are null-initialized and nulled on move, so dropping all of them is always safe.

## Guarantees and limits

- No leaks of managed values on normal control flow; every owner frees its object on overwrite, move-out, or scope exit.
- No double-free: moves null the source, borrows never own, and each heap object has one owner.
- No use-after-free: the compiler rejects use of moved values and borrows cannot outlive their call.
- Arrays are dynamically sizable through the `new_*` builtins and support bounds-checked indexing and in-place element assignment; there are no references (`&T`), no destructors, and no interior mutability rules beyond what index assignment already allows. Sharing a large array across functions therefore requires `clone`, which copies it.
