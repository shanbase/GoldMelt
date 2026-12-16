# Lesson 3 — Loops and arrays

Lesson 2 used a `while` loop with a counter. The `for` loop packages that pattern: `for v in start..end:` runs once for each whole number from `start` up to — but **not including** — `end` (a *half-open* range). Both bounds are read **once**, before the loop starts, so changing a bound variable inside cannot extend it:

```gold
def main():
    let n = 3
    for i in 0..n:
        # Changing n does not change the plan: three trips, planned ahead.
        n = n + 10
        print(i)
    print(n)
```

Output:

```text
0
1
2
33
```

The loop printed only `0, 1, 2` even though `n` grew to 33 — the end `3` was decided before the first trip. Two escape hatches steer a loop early: `continue` jumps to the next trip, and `break` leaves entirely:

```gold
def main():
    for k in 0..10:
        if k == 3:
            continue
        if k == 6:
            break
        print(k)
```

Output (no `3` — skipped; nothing from `6` on — stopped):

```text
0
1
2
4
5
```

## Arrays: lists with a fixed size

An **array** is a numbered row of values of one kind: `[i64]` is a row of whole numbers, `[str]` a row of text. Build one with a literal such as `[10, 20, 30]`, or empty with `new_i64(count)` / `new_str(count)` / `new_f64(count)` / `new_bool(count)` — a fixed-size row starting at `0`, `0.0`, `false`, or `""`. Positions are numbered from `0`:

```gold
def main():
    let scores = new_i64(5)
    for i in 0..5:
        scores[i] = (i + 1) * 10
    print(scores[0])
    print(scores[4])
    print(len(scores))
    # The summing pattern: walk the row, keep a running total.
    let total = 0
    let largest = scores[0]
    for j in 0..len(scores):
        total = total + scores[j]
        if scores[j] > largest:
            largest = scores[j]
    print(total)
    print(largest)
    # Guarding an index with len: position 5 does not exist yet.
    let wanted = 5
    if wanted < len(scores):
        print(scores[wanted])
    else:
        print("out of range: " + to_str(wanted))
    let names = new_str(2)
    names[0] = "Ada"
    names[1] = "Grace"
    print(names[1])
```

Output:

```text
10
50
5
150
50
out of range: 5
Grace
```

`len(scores)` is the element count. `scores[j] = ...` *assigns into* a position; there is no growing or shrinking — size is fixed at creation. (Lesson 7 shows the usual trick for a growable list: a big fixed array plus a count of the used part.)

## The bounds trap — stay inside the row

Reading or writing a position outside `0 .. len-1` is the classic array mistake. Gold lets it compile, then the running program **traps** (aborts) — no friendly message, just a crash. The compiler does not check this, so guard with `len` first, as the `wanted` check in the program above does: position `5` (and `3`, in a three-element row) does not exist — positions are `0, 1, 2, ...` up to `len-1`. Try the unguarded version in a scratch file to see the crash, then make the guard a reflex.

## Text is indexable too — by byte

A `str` behaves a little like an array of *bytes* (numbers): `word[0]` is the first byte's number, `len(word)` counts bytes, and `substr(word, start, count)` cuts out a piece. ASCII text is one byte per character, so bytes match familiar character codes (`G` is `71`):

```gold
def main():
    let word = "Gold"
    print(len(word))
    print(word[0])
    print(word[1])
    print(substr(word, 1, 2))
```

Output:

```text
4
71
111
ol
```

`substr` is forgiving about overruns: it returns what is there, or `""`
if you start past the end. Indexing with `[]` is not forgiving — the
same bounds trap applies, so guard string indexes with `len` too.

## Try it

- Print the squares `0, 1, 4, 9, 16` with a `for` loop into a `new_i64(5)` array, then print them back in reverse order.
- Add a `break` that stops the first program after 2 trips by testing `i == 2`; predict the new final `n` before running.
- Guard `scores[wanted]` for `wanted = -1` as well. (Negative indexes are out of bounds too — Gold does not count from the end.)
- Find the smallest score with the same loop pattern as `largest`.

Next: [Lesson 4 — strings and text](04-strings-and-text.md).
