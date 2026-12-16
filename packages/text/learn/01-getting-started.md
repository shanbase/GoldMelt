# Lesson 1: shaping text

Strings in Gold are immutable; helpers return new strings. The `text`
package covers the everyday transformations:

```gold
import text

def main():
    print(text.upper("loud"))
    print(text.reversed("abc"))
    print(text.title_case("hELLO wORLD"))
    print(text.word_count("  one two  three "))
    words: [str] = text.split_words("one two")
    print(len(words))
    print(text.replace_all("a-b-c", "-", " + "))
```

Output:

```
LOUD
cba
Hello World
3
2
a + b + c
```

Things to notice:

- `title_case` uppercases the first letter of each word and lowercases
  the rest; spacing is preserved.
- `word_count` counts whitespace-separated words, ignoring extra
  spaces.
- `reversed` works byte by byte, so it is safe for ASCII (non-ASCII
  UTF-8 characters would be scrambled — documented in the API).

Next: [../doc/API.md](../doc/API.md) lists every function.
