# regex

A small regular-expression engine in pure Gold: literals, `.`,
`\d \D \w \W \s \S` escapes, `[a-z]` classes, `* + ?` quantifiers,
and `^`/`$` anchors. Functions: `regex_test`, `regex_full_match`,
`regex_find`, `regex_replace`, `regex_count`.

```gold
import regex

def main():
    print(regex.regex_test("[0-9]+", "abc123"))
    print(regex.regex_find("[aeiou]+", "queueing"))
```

Output:

```
1
ueuei
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
