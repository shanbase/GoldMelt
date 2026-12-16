# Memory safety, with a text editor

Gold's safety story is easiest to learn from a program that is almost
right. This guide walks through two versions of the same small text
editor:

| Program | Compiles? | What it shows |
| --- | --- | --- |
| [`examples/memorysafety/text_editor.gold`](../examples/memorysafety/text_editor.gold) | Yes — runs to completion | Ownership done right: borrowed buffers, cloned copies, snapshots |
| [`examples/memorysafety/text_editor_unsafe.gold`](../examples/memorysafety/text_editor_unsafe.gold) | **No — rejected by `melt check`** | The same editor with two deliberate ownership mistakes |

The unsafe file will never run. That is the point: in Gold, the entire
class of use-after-move, double-free, and borrowed-parameter bugs is a
*compile error with a location and a fix suggestion*, not a crash you
have to debug.

## Try it

```sh
melt run examples/memorysafety/text_editor.gold
melt check examples/memorysafety/text_editor_unsafe.gold
```

The safe version's real log (build chatter on stderr, program output on
stdout — here in terminal order):

```
[melt] text_editor
[melt] gathering 2 source file(s)
[melt] compiling text
[melt] compiling text_editor
[melt] checked 45 function(s)
[melt] linking .melt\build\text_editor.exe
[melt] done in 2.550s
[melt] running .melt\build\text_editor.exe
lines=8
GoldNote text editor demo!
GoldNote text editor demo
GOLDNOTE TEXT EDITOR DEMO
lines=9
words=42
found=2
after delete=ownership keeps every string safe
restored=GOLDNOTE TEXT EDITOR DEMO
ownership keeps every string safe!
saved=yes
GOLDNOTE TEXT EDITOR DEMO
ownership keeps every string safe!
Ship it
ownership keeps every string safe
clone makes an independent copy
borrowed parameters stay with the caller
dropping happens exactly once
the compiler checks all of this
try breaking it in text_editor_unsafe.gold
done
```

It also writes `editor_snapshot.txt` into the current directory — delete
it whenever; the program recreates it on every run.

## The safe editor, rule by rule

The program keeps its document in a fixed-capacity `[str]` buffer plus a
count (`new_str(64)`), the standard Gold pattern since arrays don't grow.
Every helper takes that buffer as a parameter and mutates elements in
place. That one design exercises all of Gold's ownership rules:

1. **Parameters borrow.** `insert_line(lines, count, at, text)` may write
   `lines[spot] = ...`, but it may not *move* `text` — the caller's string
   is still theirs. So it stores `clone(text)`. Same in `append_line`.
2. **Reading an element clones it.** `[str]` values are heap strings, so
   `item: str = lines[i]` hands the caller an owned copy. Helpers can
   then mutate and store that copy (`make_upper`, `duplicate_line`)
   without touching the buffer behind anyone's back.
3. **Returning built values is moving, and that's fine.** `join_lines`
   builds a fresh string and returns it; `line_at` returns the clone from
   its element read. Both transfer a new owner to the caller.
4. **Snapshots are `clone(lines)`.** A snapshot shares nothing with the
   editor buffer, which is what makes the delete-then-restore demo in
   `main` sound: mutate freely, restore by copying elements back.
5. **Self-assignment is safe.** Index assignment evaluates the right-hand
   side before dropping the old element, so `lines[0] = lines[0]` and
   `lines[1] += "!"` (both near the end of `main`) cannot read freed
   memory. The RHS read clones first; only then is the old value dropped.
6. **Drops happen exactly once, deterministically.** Every local owner is
   dropped at scope exit and on every return path; moved-from slots are
   nulled so nothing is ever freed twice. There is no garbage collector
   to pause, leak, or surprise you — the full model is in
   [memory-model.md](memory-model.md).

## The unsafe twin: two deliberate bugs

`text_editor_unsafe.gold` is byte-for-byte the safe program except in
`preview_line` (and one extra helper below it). Run the check:

```
error[E0230]: use of moved value `draft_v`
 --> examples\memorysafety\text_editor_unsafe.gold:122:11
  |
122 |     print(draft_v)
  |           ^
help: the value was moved earlier; use `clone(name)` to copy it or reassign it first
```

### Reading the diagnostic

- `E0230` — use of moved value. The ownership error family is
  E0230–E0235 (see the [language reference](language-spec.md)).
- Location `122:11` with the caret under `draft_v` — the *use*, not the
  move. The move happened nine lines earlier:
  `moved_v: str = draft_v` transferred ownership of `draft_v` to
  `moved_v` (storing a managed value into a new binding is a move), so
  `draft_v` is dead from that line on.
- The help line is the fix menu: `clone(name)` to copy before moving, or
  reassign a fresh value first.

In the safe program the same function reads:

```gold
def preview_line(lines: [str], idx: i64):
    line_v: str = lines[idx]
    print(line_v + "!")
    print(line_v)
```

`lines[idx]` already clones, so `line_v` is a fresh owner the function
may use twice — printing only borrows. The unsafe version added an
unnecessary extra move (`moved_v: str = draft_v`) and then used the
source. The minimal fix is the one the help suggests:

```gold
moved_v: str = clone(draft_v)
```

### Bug 2 hides behind bug 1

The checker is fail-fast: it reports one error, then stops. Fix bug 1
with the clone above and re-check, and the compiler now reaches the
second deliberate mistake, a helper further down the file:

```
error[E0232]: cannot move borrowed parameter `text`
 --> examples\memorysafety\text_editor_unsafe.gold:129:12
  |
129 |     return text
  |            ^
help: parameters borrow the caller's value; use `clone(name)` to take ownership
```

`broken_return` tries to hand its parameter `text` to the caller. But
parameters are borrows — the caller still owns that string, so returning
it would move something the function doesn't own (E0232; assigning to a
managed parameter itself is the related E0233). The fix is the same
shape: `return clone(text)`. This fix-one-error-reveal-the-next loop is
normal Gold development; each diagnostic names the exact line and the
ownership-respecting rewrite.

## Beyond ownership

A few other edges are hardened in the same spirit, so invalid states are
hard to reach at all:

- **Bounds are checked.** Every index access traps on out-of-bounds
  (including negative indices) instead of reading arbitrary memory.
- **`to_i64` cannot produce poison.** Raw float-to-int casts are
  undefined out of range in LLVM; Gold's conversion saturates to the i64
  bounds and maps NaN to 0. In-range values truncate exactly as before.
- **`chr` cannot mint invalid UTF-8.** Negative codes, surrogates, and
  values above U+10FFFF become U+FFFD, keeping the "strings are valid
  UTF-8" invariant native packages rely on.
- **`print` type-checks fully.** Printing an array or `unit` is rejected
  by `melt check` (E0308/E0301) rather than failing later in codegen.

## Auditing your own Gold code

1. **Search every store of a parameter.** `x = param`, `arr[i] = param`,
   `return param` — each needs `clone(param)` (or a rebuild via
   `substr`/concatenation) for managed types.
2. **Trace each managed local's last use.** If a variable holds a string
   or array and is read after being stored anywhere, that's E0230 waiting
   to happen. Rebind it or clone at the move point.
3. **Loops need rebinding.** A value moved inside a loop body without
   being rebuilt each iteration fails on the checker's second-iteration
   simulation — restructure to rebind or clone inside the loop.
4. **Snapshot before destructive edits.** `clone(buffer)` for undo,
   backups, and "keep using the original after handing a copy out."
5. **Trust the diagnostics.** Gold's errors name the moved value, the
   exact line, and the clone/reassign fix. Fix one, re-check, repeat —
   the compiler will not let a memory-unsafe program link.

Going deeper: [memory model](memory-model.md) for the full rules, and
[lesson 5](learn/05-ownership-without-tears.md) in the learn series for
gentler worked examples.
