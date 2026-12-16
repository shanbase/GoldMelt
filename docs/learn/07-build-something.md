# Lesson 7 — Build something

You know enough Gold now to read real programs. This capstone walks
through two of them in `examples/` — honestly, including the slightly
awkward parts real code has — and then hands you exercises. Read each
file alongside this lesson; run both programs as you go.

## Tour 1: the guessing game (`examples/guess_number.gold`)

Run it with `melt run examples/guess_number.gold`. Its whole structure
is one `main` function — no helpers — of about forty lines:

- **Setup:** imports `math`, `term`, `text`, `time`. It seeds the
  deterministic random generator from the clock
  (`math.seed(to_i64(time.now_seconds() * 1000.0))`) so each game picks
  a different secret in `1..100` (`math.below(100) + 1`).
- **Loop:** `while true:` asks for a guess with `input()`. Because
  `input()` returns `""` at end of file, the program checks
  `len(answer) == 0` first and says goodbye — that one check is what
  lets the game be driven by a pipe (try it below).
- **Parsing:** `text.trim` tidies the line, `"quit"`/`"q"` gives up,
  and `text.to_int` turns the rest into a whole number (`i64`). An
  out-of-range guess is scolded without costing a guess.
- **Feedback:** `guess < target` / `guess > target` / equal branches
  print "Too low" / "Too high" / the win message. The win and give-up
  messages handle the singular "1 guess" versus plural "guesses" with
  a little suffix variable set inside an `if` — a charming, very
  human detail to look for in the source.

Honest limitations worth noticing: there is no limit on guesses, no
"warm/cold" hints, and the secret is chosen with `* 1000.0` on the
clock, so two launches within the same millisecond could repeat a
secret. All fixable — see the exercises.

## Tour 2: the todo list (`examples/todo.gold`)

Run it from an empty scratch folder (it keeps its data in `todo.txt`
in the current folder — run it inside `examples/` and you will leave
an artifact there, which this repository does not want). From such a
folder, run it by path to this repository's file, for example
`melt run C:/Users/Administrator/Documents/GoldMelt/examples/todo.gold`
on this machine, or the equivalent path on yours.

Its structure is a helper plus `main`:

- **The fixed-size problem, solved:** arrays cannot grow, so the list
  is a 1024-slot `[str]` buffer plus a `count` of used slots
  (Lesson 3's pattern, at work). Loading clones each line from
  `file.read_lines("todo.txt")` into the buffer.
- **`save_todo(items, count)`:** copies the used slots into an
  exact-size array and hands it to `file.write_lines`. It is called
  after every change — and when input ends (EOF) — but not on a plain
  `quit`, because every change already saved.
- **Commands:** `add`, `list`, `done`, `quit` (lower-cased and trimmed,
  so `ADD` works). `done` removes an item by shifting every later
  element one slot left with `clone` — the Lesson 5 move/copy rules,
  in the wild.

## Two mini versions, to make the ideas stick

A guessing game with a *fixed* secret (so its output is checkable):

```gold
import text

def main():
    let secret = 7
    let guesses = 0
    while true:
        let line = input()
        if len(line) == 0:
            print("no more guesses - the number was " + to_str(secret))
            return
        let guess = text.to_int(text.trim(line))
        guesses = guesses + 1
        if guess < secret:
            print("too low")
        elif guess > secret:
            print("too high")
        else:
            print("correct in " + to_str(guesses) + " guesses")
            return
```

Pipe in `5`, `9`, `7` and you get:

```text
too low
too high
correct in 3 guesses
```

And the todo idea in memory only — a buffer
and a count, no file:

```gold
import text

def main():
    let items = new_str(16)
    let count = 0
    while true:
        let command = text.lower(text.trim(input()))
        if command == "quit" or len(command) == 0:
            print("bye")
            return
        elif command == "add":
            print("item: " + to_str(count + 1))
            items[count] = text.trim(input())
            count = count + 1
        elif command == "list":
            for i in 0..count:
                print(to_str(i + 1) + ". " + items[i])
```

Pipe in `add`, `milk`, `add`, `eggs`, `list`, `quit` and you get:

```text
item: 1
item: 2
1. milk
2. eggs
bye
```

Adding file saving to this skeleton
is exactly what `todo.gold` does — compare them line by line.

## Exercises

Extend `guess_number.gold`:

1. Give the player at most 7 guesses; print the secret when they run out.
2. Add distance hints: within 5 of the secret, say "very close!".
3. Track guesses used before the first valid guess and report invalid
   entries separately.

Extend `todo.gold`:

1. Add a `count` command that prints how many items remain.
2. Add a `search` command that lists only items containing a word.
3. Instead of removing on `done`, keep the item but prefix it with
   `"[x] "`; add that prefix when listing.

## Where to go next

Re-read any lesson, then browse `examples/` — each file now carries a
short header saying what it shows and which ideas it uses. The
[language reference](../language-spec.md) is your dictionary, and the
[package catalog](../packages.md) your toolbox index. Happy building.
