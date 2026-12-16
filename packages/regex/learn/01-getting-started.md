# Lesson 1: patterns that search

`regex_test` answers whether a pattern matches anywhere in the text;
add `^`/`$` to anchor it, or use `regex_full_match` for the whole
string. `regex_find` returns the leftmost match (longest at that
position):

```gold
import regex

def main():
    print(regex.regex_test("[0-9]+", "abc123"))
    print(regex.regex_test("^abc$", "abc"))
    print(regex.regex_find("[aeiou]+", "queueing"))
    print(regex.regex_full_match("\\d\\d\\d", "042"))
    print(regex.regex_replace("[0-9]", "a1b2c3", "*"))
    print(regex.regex_count("a.c", "abc axc aac"))
```

Output:

```
1
1
ueuei
1
a*b*c*
3
```

Things to notice:

- `.` matches any byte except newline; `*`/`+`/`?` apply to the
  single preceding atom (a class or escape counts as one atom).
- Backslash escapes in Gold strings: write `"\\d"` in source to get
  the two-character pattern `\d`.
- This is a backtracking engine without groups or alternation —
  plenty for validation and extraction, exponential only on
  pathological patterns like nested quantifiers.

Next: [../doc/API.md](../doc/API.md).
