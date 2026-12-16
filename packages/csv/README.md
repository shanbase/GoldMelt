# csv

Single-line CSV records: parse a line into fields (with quoted-field
and doubled-quote handling), join fields back into a line, count
columns, and fetch one column. Pure Gold, no dependencies.

```gold
import csv

def main():
    let fields: [str] = csv.parse_csv_line("a,\"b,c\",d")
    print(len(fields))
    print(fields[1])
    print(csv.join_csv_line(fields))
```

Output:

```
3
b,c
a,"b,c",d
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
