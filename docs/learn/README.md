# Learn Gold, lesson by lesson

Welcome! This series teaches Gold by writing small, complete programs you
can run yourself. No prior programming experience is assumed, and no
lesson in the series needs anything beyond what the earlier lessons teach.

## Who this is for

- People who have never written code, or who wrote a little code a long
  time ago and want a gentle, modern on-ramp.
- Readers who prefer plain English first: every technical word (like a
  type name) is explained in everyday words before it is used for real.

If you already program in another language, skim lesson 1 and 5 — Gold's
ownership rules in lesson 5 are the part most likely to surprise you.

## What you need

- The `melt` compiler, built or installed. From the repository root:

  ```sh
  cargo build --release -p melt
  ```

  Put `target/release` on your PATH, or use the
  [Windows setup](../windows-install.md) to install `melt` per-user.
- Clang 16 or newer on your PATH, but only to *run* programs.
  `melt check` (type-checking) needs no Clang, so you can follow every
  lesson and check your code even before Clang is installed.

## How to run a snippet

Copy a lesson's program into a file, say `hello.gold`, then from the
folder containing it:

```sh
melt check hello.gold    # check only: report mistakes, run nothing
melt run hello.gold      # check, compile, and run it
```

`melt run` prints Gold's own build progress to stderr but keeps your
program's stdout clean, so the output you see is exactly the output the
lesson shows. Progress lines like `[melt] done in 1.2s` may appear
around the program output; `-q` silences them (`melt run -q hello.gold`).

Every program in this series was verified by actually running it with
`melt run -q` and comparing the output line by line.

## The lessons, in order

| Lesson | You will learn |
| --- | --- |
| [1. Hello and values](01-hello-and-values.md) | Printing, text, whole numbers, decimals, true/false, names for values, changing values into other kinds |
| [2. Functions and decisions](02-functions-and-decisions.md) | Writing your own functions, choosing with `if`, repeating with `while`, functions that call themselves |
| [3. Loops and arrays](03-loops-and-arrays.md) | `for` ranges, `break`/`continue`, lists of values (arrays), and staying safely in bounds |
| [4. Strings and text](04-strings-and-text.md) | Building text piece by piece, reversing words, handy text helpers, reading lines from the keyboard |
| [5. Ownership without tears](05-ownership-without-tears.md) | Gold's one-owner rule for text and lists, copying on purpose with `clone()`, and borrowing |
| [6. Packages and files](06-packages-and-files.md) | Ready-made toolboxes you import by name: `math`, `text`, `json`, `file`, `time` |
| [7. Build something](07-build-something.md) | A guided tour of two real programs in `examples/` — a guessing game and a todo list — plus exercises |
| [8. Operators and arguments](08-operators-and-args.md) | Bitwise operators and flags, hex numbers, alphabetical text ordering, reading command-line arguments with `arg_count`/`arg_at`, and `exit` codes |
| [9. Collections and interpolation](09-collections-and-interpolation.md) | Looping over arrays and strings with `for x in ...:`, comparing and joining arrays, and dropping values into text with `{...}` interpolation |

## After the lessons

- [`examples/`](../../examples/README.md) — short, complete programs that
  each show one feature. Start with `hello.gold`, `countdown.gld`, and
  `arithmetic.gld`.
- [Getting started](../getting-started.md) — projects, packages, editor setup.
- [Language reference](../language-spec.md) — the complete rules, once the
  plain-English versions here feel familiar.

## A note on style in the lessons

Lessons use `let name = value` (Gold works out the type) wherever the
type is obvious from the value. Functions still write their parameter
and return types out loud — `def add(a: i64, b: i64) -> i64:` — because
there is no value to infer them from. Type names are always translated
into plain words the first time they appear.
