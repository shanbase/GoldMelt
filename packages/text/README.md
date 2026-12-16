# text

Byte-oriented string helpers: case changes, trimming, searching,
splitting, reversing, title-casing, plus a small tokenizer and a
Markov-chain trainer used by the `markov` example. Strings are UTF-8,
but indexing and length are byte-based (exact for ASCII).

```gold
import text

def main():
    print(text.reversed("abc"))
    print(text.title_case("hELLO  wORLD"))
    print(text.word_count("one two three"))
```

Output:

```
cba
Hello  World
3
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
