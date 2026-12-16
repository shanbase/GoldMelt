# Lesson 1 — Hello and values

Every Gold file is a list of **functions**. A function starts with the
word `def`, a name, and a colon. The program always starts at a function
named `main`, which takes no arguments:

```gold
def main():
    print("Hello, Gold!")
    print("I am a Gold program.")
```

Save that as `hello.gold` and run `melt run hello.gold`. You should see:

```text
Hello, Gold!
I am a Gold program.
```

`print(...)` shows one value and moves to a new line. Lines whose first
character is `#` are **comments** — notes for humans that Gold ignores.
Use them freely; they never affect the program.

## Values of different kinds

Programs mostly work with four kinds of value. Gold calls the kind a
value's **type**, but think of them as plain kinds of thing:

- `i64` — a whole number, like `42` or `-7`. ("64" just means it can be
  very large; you never need to think about it.)
- `f64` — a decimal number, like `2.5` or `0.001`.
- `bool` — a yes/no answer: `true` or `false`.
- `str` — a piece of text, written between double quotes: `"hello"`.

Give a value a name with `let`. Gold looks at the value and works out
the type for you — this is called *inference*, and it is the way these
lessons write almost everything:

```gold
def main():
    let count = 41 + 1
    let price = 2.5 + 0.5
    let ready = count == 42
    let name = "Gold"
    print(name + " count: " + to_str(count))
    print(price)
    print(ready)
    if name == "Gold":
        print("name matches")
```

Output:

```text
Gold count: 42
3
1
name matches
```

Three surprises in that output, all worth knowing now:

1. `price` is `3.0`, but Gold prints decimals without a trailing `.0`,
   so you see just `3`.
2. `ready` is the `bool` value `true`, but `print` shows booleans as
   `1` (true) and `0` (false).
3. Text plus text joins them: `"Gold" + " count: "` sticks the pieces
   together. This is how you build sentences. To put a number inside
   text you must first turn it into text with `to_str(...)` — Gold
   never converts kinds silently.

`==` asks "are these equal?" and answers with a `bool`. The `if` runs
its indented block only when the answer is `true`. Text can be compared
this way too, as the last line shows.

## Changing kinds on purpose

Sometimes you must convert explicitly, and Gold gives you one function
per direction you will commonly need:

```gold
def main():
    # A typed let: say the type out loud when you want to.
    let score: i64 = 7
    score = score + 3
    print(score)
    # to_i64 cuts off the decimal part (it truncates):
    print(to_i64(9.9))
    # to_f64 turns a whole number into a decimal number:
    print(to_f64(9))
    # to_str turns a number into text so you can join it:
    print(to_str(score) + " points")
```

Output:

```text
10
9
9
10 points
```

Notice `score = score + 3`: a `let` name is not a fixed constant, it is
a named box you may refill. Refilling is called assignment. There is
one firm rule: a name can only be declared once in a function — Gold
has no *shadowing* (no re-declaring the same name in a nested block).
Refill the box instead of declaring a second box with the same name.

## Try it

- Change the greeting in the first program and add a third `print`.
- Make `ready` print `0` by checking `count == 41`, then predict the
  output before running it.
- Add a line that tries `print("count is " + count)` — read the error
  Gold reports, then fix it with `to_str(count)`.
- Print `to_i64(-9.9)` and `to_f64(2) + 0.5`; guess first, then run.

Next: [Lesson 2 — functions and decisions](02-functions-and-decisions.md).
