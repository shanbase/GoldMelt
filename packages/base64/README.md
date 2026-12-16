# base64

RFC 4648 base64 encoding and decoding in pure Gold: standard alphabet
with padding (`b64_encode`/`b64_decode`), URL-safe alphabet without
padding (`b64url_encode`). Decoding ignores whitespace and returns
`""` for invalid input. Encoding works on the bytes of the input
string; decoding is exact for byte values below 128 (ordinary text).

```gold
import base64

def main():
    print(base64.b64_encode("hello"))
    print(base64.b64_decode("aGVsbG8="))
```

Output:

```
aGVsbG8=
hello
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
