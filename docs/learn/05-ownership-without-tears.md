# Lesson 5 — Ownership without tears

Text (`str`) and arrays (`[T]`) live on the heap — in the part of memory
a program manages while it runs — and Gold is strict about who owns
each piece: exactly one owner at a time, freed exactly once. Whole
numbers, decimals, and booleans are plain values that copy freely, so
this lesson is only about `str` and arrays. The good news: Gold checks
every rule at compile time and tells you exactly what it objected to.
You cannot accidentally corrupt memory; at worst, you get a clear error
to fix.

## The move: storing text transfers ownership

This complete program does **not** compile — on purpose:

```text
def main():
    let s = "gold"
    let t = s
    print(s)
```

`let t = s` **moves** the text from `s` into `t`. Afterwards `s` is
empty-handed, and using it is error E0230. Here is the real diagnostic
from `melt check` (your file path will differ):

```text
error[E0230]: use of moved value `s`
 --> moved.gold:4:11
  |
4 |     print(s)
  |           ^
help: the value was moved earlier; use `clone(name)` to copy it or reassign it first
```

Two fixes, both shown by the message. **Fix 1:** make a copy with
`clone(...)` when you need both values. **Fix 2:** refill `s` with a
new value before using it — a moved-out name becomes usable again as
soon as it is assigned a fresh value. This program uses `clone` for
both kinds of heap value:

```gold
def main():
    let s = "gold"
    let t = s
    let copied = clone(t)
    print(t)
    print(copied)
    # Arrays move and clone the same way:
    let a = [1, 2, 3]
    let b = clone(a)
    b[0] = 99
    print(a[0])
    print(b[0])
    print(len(a))
```

Output:

```text
gold
gold
1
99
3
```

`clone(a)` made a second, independent row: changing `b[0]` left `a`
untouched. Think of `clone()` as "photocopy this document" — use it
whenever a move would strand you. It is the escape hatch for nearly
every ownership complaint you will meet.

## Borrowing: calls peek without taking

Passing a value to a function **borrows** it for the duration of the
call; the caller keeps ownership and can use it again afterwards. That
is why this works even though `double_all` changes the array it is
handed — it writes through the borrow, and `main` still owns the row:

```gold
def double_all(values: [f64]):
    for i in 0..len(values):
        values[i] = values[i] * 2.0

def shout(message: str) -> str:
    return message + "!"

def main():
    let scores = [1.0, 2.0, 3.0]
    double_all(scores)
    print(scores[2])
    print(shout("hi"))
    print(scores[0])
    let words = ["one", "two"]
    let first = words[0]
    print(first)
    print(words[0])
```

Output:

```text
6
hi!
2
one
one
```

Two details to notice here. First, `shout` *returns* `message + "!"` —
a brand-new string built from the borrowed parameter; returning the
parameter itself (`return message`) would be a move, and parameters
cannot be moved (error E0232 — `clone(message)` instead). Second,
reading `words[0]` hands you a **clone** of that element, so `first`
is yours and `words[0]` is still there to print afterwards. Reads of a
`[str]` array always copy the element out. Reassuring rule of thumb:
**reading never strands you; storing does.**

## Returning built strings

The most common shape in real Gold code is a helper that builds a new
string and returns it — like `shout` above, but assembled step by step
in a local variable. The local owns the result, `return` moves it to
the caller, and the caller owns it from there:

```gold
def greet(name: str) -> str:
    let result = "Hello, " + name
    result = result + "!"
    return result

def main():
    let g = greet("Ada")
    print(g)
    print(greet("Grace"))
```

Output:

```text
Hello, Ada!
Hello, Grace!
```

Each call borrows its argument, builds a fresh string, and moves that
fresh string back to `main`. Nothing is stranded, nothing is freed
twice, and the compiler verifies all of it before your program runs.
When in doubt, reach for `clone()` — it is always a legal answer.

## Try it

- In the broken program, fix it the second way: after `let t = s`, add
  `s = "fresh"` before printing. Predict, then run.
- Change `b[0] = 99` to write through `a` instead and observe `b`.
- Make `double_all` also work if you pass a literal `[1.0, 2.0]` —
  explain why the caller's "still usable" rule does not apply (there
  is no caller variable holding it).
- Write `identity` the legal way: `return clone(text_value)`.

Next: [Lesson 6 — packages and files](06-packages-and-files.md).
