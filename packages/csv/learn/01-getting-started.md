# Lesson 1: one line of CSV in, one line out

CSV's only real rule is quoting: a field containing a comma (or a
quote) is wrapped in double quotes, and a quote inside a quoted field
is written twice.

```gold
import csv

def main():
    let line: str = "a,\"b,c\",\"d\"\"e\",,f"
    let fields: [str] = csv.parse_csv_line(line)
    print(len(fields))
    print(fields[1])
    print(fields[2])
    print(fields[3] == "")
    print(csv.csv_column(line, 4))
    print(csv.join_csv_line(fields) == line)
```

Output:

```
5
b,c
d"e
1
f
1
```

Things to notice:

- The empty field between the two commas parses to `""` — it still
  counts as a field.
- `join_csv_line(parse_csv_line(x)) == x` for well-formed input:
  joining re-quotes only the fields that need it.

This package is line-based: a newline inside a quoted field is not
supported. Split your file into lines first (see the `file` package).

Next: [../doc/API.md](../doc/API.md).
