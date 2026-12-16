# Gold memory model

Gold uses deterministic, compile-time-checked ownership. There is no
garbage collector and no tracing runtime: every heap object has exactly
one owner, is freed exactly once, and ownership moves explicitly through
the language. The compiler enforces these rules before code generation, so
use-after-free, double-free, and leaks of managed values are compile errors
or impossible by construction.

## Managed types

`str` and the four array types (`[i64]`, `[f64]`, `[bool]`, `[str]`) own
heap memory. Scalars (`i64`, `f64`, `bool`) and `unit` are plain values
that copy freely. String literals are static constants and never allocate
or free.

## Moves

A managed value has one owner: the variable, parameter slot, array
element, or temporary that currently holds it. Ownership transfers — a
*move* — when a managed value is stored into a new binding:

- `let y = x` and `y = x` move `x` into `y`.
- `return x` moves `x` to the caller.
- `a[i] = x` moves `x` into the array element.
- `[x, y]` moves each managed element into the new array.

After a move the source variable is dead. Reading, assigning from, or
otherwise consuming it is error E0230 ("use of moved value"). Rebinding
the name with a fresh value makes it live again.

Moves are tracked precisely:

- **Branches:** after an `if`, a variable moved on *either* path counts as
  moved afterwards (union of both branches' moved sets).
- **Loops:** moves inside a loop body do **not** propagate past the loop
  (the body may run zero times). But the checker re-simulates a second
  iteration with first-iteration moves pre-seeded: moving a pre-loop
  managed variable inside the body without rebinding it dies on simulated
  iteration 2 (E0230). If a value must survive across iterations, rebind
  it inside the body or `clone()` it.

## Borrowing

Two positions *borrow* instead of move, leaving the source live:

- **Call arguments.** `f(x)` lends `x` to `f` for the duration of the call.
  This applies to user, native, builtin, and intrinsic calls alike. The
  callee may read and mutate through the borrow — `math.scale_f64(values,
  2.0)` updates the caller's array — but cannot take ownership of it.
  A temporary argument (a concatenation, `clone(p)`, a `[str]` element)
  is dropped by the caller right after the call.
- **Reads.** Indexing, `len`, comparisons, arithmetic, `print`, `assert`,
  and conditions borrow their operands. Reading a `[str]` element hands
  you an owned clone of that element.

Because borrows cannot escape, a managed **parameter** cannot be moved:
`return param`, `let y = param`, `a[i] = param`, and `[param]` are errors
(E0232) suggesting `clone(param)`. Assigning to a managed parameter itself
is error E0233 — declare a local instead. Scalar parameters are ordinary
local copies and may be reassigned freely. What works: `return param +
"!"`, `let copy = clone(param)`, `len(param)`, `param[i] = v` through a
borrowed array parameter, passing the parameter onward to another call.

## clone

`clone(x)` deep-copies a managed value and returns a new owner; the
original is untouched. Use it whenever a value must be used after a move
position or passed somewhere ownership is required. `clone` on a scalar
is an error (E0231) — scalars already copy.

## Deterministic cleanup

The linked C runtime (`compiler/src/runtime/memory.c`) provides:

- `__gold_str_alloc` — heap string behind a 16-byte magic header.
- `__gold_clone` — deep copy of strings and arrays (`[str]` clones each
  element).
- `__gold_drop` — frees a value exactly once, by kind tag: strings check
  the magic header so static literals are never freed, `[str]` arrays
  release their element strings first, and every array frees its single
  backing block.

The compiler inserts drops at well-defined points: overwriting a variable
or `[str]` element drops the old value, temporaries produced in borrow
positions (concatenation results, call results, `[str]` indexing) are
dropped immediately after use, and every function drops its remaining
local owners on every exit path, including early `return`. Managed slots
are null-initialized and nulled on move, so dropping all of them is always
safe. Managed parameters are never dropped by the callee — the caller owns
them.

Index assignment evaluates the right-hand side before dropping the old
`[str]` element, so `a[i] = a[i]` and `a[i] += e` are safe: the RHS read
clones the element, then the old value is dropped and the new one stored.
(Compound assignment still evaluates the array and index expressions
twice, as documented in the language reference.)

## Guarantees and limits

- No leaks of managed values on normal control flow: every owner frees its
  object on overwrite, move-out, or scope exit.
- No double-free: moves null the source, borrows never own, and each heap
  object has one owner.
- No use-after-free: the compiler rejects use of moved values, borrows
  cannot outlive their call, and `[str]` element reads hand out clones.

Limits: there are no references (`&T`), no destructors, and no interior
mutability beyond what index assignment already allows. Sharing a large
array across functions therefore requires `clone`, which copies it.
Arrays are fixed-size once allocated (`new_*` builtins); growable buffers
are built from capacity-plus-count patterns in Gold code (see
`examples/` and `packages/`).
