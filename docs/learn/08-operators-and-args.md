# Lesson 8: operators, ordering, and arguments

You already know `+`, `-`, `*`, and `/`. This lesson adds three small
superpowers: working with individual bits of a whole number, writing
numbers in hex, putting text in alphabetical order — and finally,
reading the words people type after `--` when they run your program.

## Bits and flags

Whole numbers are stored in binary (base 2). Sometimes you only care
about single bits, like switches in a row: bit 0 on/off, bit 1
on/off. Three operators work bit by bit:

- `&` (and): a bit stays on only if it is on in both numbers.
- `|` (or): a bit turns on if it is on in either number.
- `^` (xor, "exclusive or"): a bit turns on if it differs between
  the two numbers — great for toggling switches.
- `~` (not): flips every bit (`~0` is `-1`).
- `<<` and `>>` shift every bit left or right (right shifts keep the
  sign, so `-8 >> 1` is `-4`).

Gold has no binary `0b` literals, so this lesson uses hex (next
section) and plain decimal masks:

```gold
def main():
    print(0xF0 & 0x0F)
    print(1 | 2 & 0)
    print(~0)
    print(6 & 3 | 8 ^ 1)
```

Output:

```
0
1
-1
11
```

`1 | 2 & 0`: `&` binds tighter than `|`, so this is `1 | (2 & 0)`
which is `1`. And `6 & 3 | 8 ^ 1` groups as `(6 & 3) | (8 ^ 1)`
which is `2 | 9 = 11`. Bitwise operators only work on whole numbers
(`i64`); using them on decimals or text is error E0236.

## Hex numbers

Hex is base 16: digits `0-9` then `A-F`. Write it with a `0x` prefix.
Hex is handy for colours (`0xRRGGBB` packs red, green, blue into one
number) and for masks:

```gold
def main():
    print(0xFF)
    print(0x10_00)
    print(0xFF0000 >> 16)
```

Output:

```
255
4096
255
```

Underscores are allowed as separators (`0x10_00` is `4096`). Decimals
can also start with a dot: `.5` is the float `0.5`, so `.5 + .25`
prints `0.75`.

## Putting text in order

Text can be compared with `<`, `<=`, `>`, `>=` as well as `==` and
`!=`. Comparison is byte by byte — alphabetical order for ordinary
ASCII text:

```gold
def main():
    print("apple" < "banana")
    print("abc" <= "abc")
    print("b" > "a")
    print("Zoo" < "apple")
```

Output:

```
1
1
1
1
```

Printing a true/false answer shows `1` or `0`. Note `"Zoo" < "apple"`
is true because capital `Z` (byte 90) comes before lowercase `a`
(byte 97) — computers sort by byte values, capitals first. Comparing
text with a number, or ordering true/false values, is error E0237.

## Words from the command line

When someone runs your program through Melt, words after `--` are
handed to your program. Two builtins read them:

- `arg_count()` — how many arguments there are, counting the program
  itself as argument 0.
- `arg_at(i)` — argument number `i` as text; `""` when `i` is out of
  range.

And `exit(code)` ends the program immediately with a status code
(`melt run` passes the same code on to the shell):

```gold
def main():
    print(arg_count())
    for i in 1..arg_count():
        print(arg_at(i))
    print(arg_at(99) == "")
    exit(0)
```

Run it with:

```sh
melt run args.gold -- hello world
```

Output:

```
3
hello
world
1
```

The count is 3 because argument 0 is the program itself; user words
start at index 1. Try `exit(3)` at the end instead and run
`melt run args.gold -- hello`: Melt prints
`compiled program exited with status 3` on stderr and itself exits
with code 3, so scripts can tell something went wrong.

## Try it yourself

1. Write a flags example: start with `let flags: i64 = 0x0A`, then turn
   bit 0 on with `flags = flags | 1` and toggle bit 4 with
   `flags = flags ^ 16`. Print the result before and after.
2. Sort three names by printing them in alphabetical order using
   `<` comparisons in an `if`/`elif` chain.
3. Extend the args program: if `arg_count()` is only 1 (nobody passed
   a word), print `"hello, world"`; otherwise print
   `"hello, " + arg_at(1)`.

## Membership with `in`

`x in xs` asks whether a value is an element of an array (or a
substring of a string) and answers `bool`:

```gold
def main():
    let xs: [i64] = [10, 20, 30]
    print(20 in xs)
    print(99 in xs)
    print("ell" in "hello")
```

Output:

```
1
0
1
```

Next steps: the complete example programs live in
`examples/operators.gold` and `examples/args_demo.gold`, and the exact
rules are in the [language reference](../language-spec.md).
