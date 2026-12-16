# Lesson 4 — Strings and text

Text in Gold is built the way you build a sentence on paper: start with
an empty string `""` and keep joining pieces with `+`. That one idea —
*concatenation* — plus the `substr` and `chr` helpers from Lesson 3
gets you surprisingly far. Here is a word reversed by walking its
bytes backwards, and new text built from character codes (`chr(65)` is
the text `"A"`):

```gold
def main():
    let word = "Gold"
    let reversed = ""
    let i = len(word) - 1
    while i >= 0:
        reversed = reversed + substr(word, i, 1)
        i = i - 1
    print(reversed)
    let letters = ""
    for code in 65..68:
        letters = letters + chr(code)
    print(letters)
    # substr clamps instead of complaining:
    print(substr(word, 3, 10))
    print("[" + substr(word, 10, 2) + "]")
```

Output:

```text
dloG
ABC
d
[]
```

Note the loop shape: `reversed` starts empty, each trip appends one
character, and `i` counts down. The same "start empty, append in a
loop" pattern builds reports, greetings, and file contents.

## The text package: ready-made helpers

Handy text operations ship in the `text` package. Import it by name at
the top of the file, then call helpers as `text.trim(...)` and so on.
Here is a small tour — the [package catalog](../packages.md) lists the
rest (`lower`, `replace_all`, `repeat`, `count_substr`, and more):

```gold
import text

def main():
    let line = "  Hello GOLD world  "
    print(text.trim(line))
    print(text.upper("gold"))
    print(text.contains("gold compiler", "comp"))
    print(text.starts_with("gold", "go"))
    let words = text.split_words(line)
    print(len(words))
    print(words[0])
    print(words[2])
```

Output:

```text
Hello GOLD world
GOLD
1
1
3
Hello
world
```

`trim` removes spaces from both ends; `upper`/`lower` change ASCII case;
`contains` and `starts_with` answer `bool` (printed `1`/`0`, as in
Lesson 1); `split_words` breaks text into a `[str]` array of words,
skipping runs of whitespace. Reading `words[0]` gives you that word as
your own copy — Lesson 5 explains why that detail matters.

## Reading lines with input()

`input()` reads one line from the keyboard (or from a stream being
piped in) and hands it back as a `str` without the trailing newline.
At end of input it returns `""`, which is the standard signal to stop.

```gold
import text

def main():
    while true:
        let line = input()
        if len(line) == 0:
            print("done")
            return
        let trimmed = text.trim(line)
        if trimmed == "quit":
            print("bye")
            return
        print("words: " + to_str(len(text.split_words(trimmed))))
```

Run it with `melt run wordcount.gold` and type:

```text
hello brave new world
one
quit
```

Output:

```text
words: 4
words: 1
bye
```

The same program works non-interactively when its input is piped:
`printf 'hello brave\nquit\n' | melt run -q wordcount.gold` prints
`words: 2` then `bye`. Piping is also the easiest way to test your own
interactive programs — and how this lesson's version was verified.

## Try it

- Reverse `"stressed"` and print the result. (You may recognise it.)
- Count the words in your own name and a sentence about your day.
- Use `text.upper` and `text.lower` on the same word and compare.
- Make the word counter also print the first word of each line with
  `words[0]` — but only after checking the line had at least one word,
  or the bounds trap from Lesson 3 will bite.

Next: [Lesson 5 — ownership without tears](05-ownership-without-tears.md).
