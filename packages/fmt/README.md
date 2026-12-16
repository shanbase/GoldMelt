# fmt

Formatting helpers in pure Gold: pad strings to a width (left,
right, centred, or with a fill character), print integers with
thousands separators, and render byte counts as human sizes
(`512 B`, `1.5 KB`, `1.0 MB`).

```gold
import fmt

def main():
    print(fmt.fmt_int_commas(1234567))
    print(fmt.fmt_bytes(1536))
    print("[" + fmt.fmt_pad_left("hi", 5) + "]")
```

Output:

```
1,234,567
1.5 KB
[   hi]
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
