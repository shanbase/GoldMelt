# Lesson 1: text that travels safely

Base64 rewrites any bytes as plain `A–Z a–z 0–9 + /` characters (with
`=` padding), so text survives systems that only like safe characters
— email, URLs, JSON strings, config files.

```gold
import base64

def main():
    print(base64.b64_encode("hello"))
    print(base64.b64_decode("aGVsbG8="))
    print(base64.b64_encode(""))
    print(base64.b64_decode("aGVsbG8"))
    print(base64.b64url_encode("hello?"))
    print(base64.b64_decode(base64.b64_encode("round trip!")))
```

Output:

```
aGVsbG8=
hello


aGVsbG8_
round trip!
```

Things to notice:

- `"hello"` encodes to `aGVsbG8=` — the trailing `=` is padding to a
  multiple of 4 characters.
- Decoding requires correct padding: `"aGVsbG8"` (7 chars) is invalid
  and decodes to `""`, as does `"!!!"`.
- The URL-safe variant swaps `+`/`/` for `-`/`_` and drops padding:
  `b64url_encode("hello?")` is `aGVsbG8_`.

Next: [../doc/API.md](../doc/API.md).
