# Lesson 1: making numbers and text line up

Tables look better when columns align. The `fmt` package pads text to
a width and formats numbers for humans:

```gold
import fmt

def main():
    print("[" + fmt.fmt_pad_left("hi", 5) + "]")
    print("[" + fmt.fmt_pad_right("hi", 5) + "]")
    print("[" + fmt.fmt_center("hi", 5) + "]")
    print(fmt.fmt_pad_left_fill("hi", 5, "*"))
    print(fmt.fmt_int_commas(-1234567))
    print(fmt.fmt_bytes(512))
    print(fmt.fmt_bytes(1048576))
    print(fmt.fmt_bytes(1073741824))
```

Output:

```
[   hi]
[hi   ]
[ hi  ]
***hi
-1,234,567
512 B
1.0 MB
1.0 GB
```

Things to notice:

- Widths count bytes (like `len`), exact for ASCII.
- Centring puts the extra odd space on the right.
- `fmt_bytes` is 1024-based and always shows one decimal above the
  byte range; negative counts clamp to `0 B`.

Next: [../doc/API.md](../doc/API.md).
