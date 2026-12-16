# Lesson 1: same string, same number

A hash turns a string into a number that is the same on every run —
use it for cache keys, dedup checks, and quick integrity checks.

```gold
import hash

def main():
    print(hash.fnv1a(""))
    print(hash.fnv1a("a"))
    print(hash.djb2(""))
    print(hash.crc32(""))
    print(hash.crc32("abc"))
    print(hash.fnv1a("abc") == hash.fnv1a("abc"))
    print(hash.fnv1a("abc") == hash.fnv1a("abd"))
```

Output:

```
18652613
1678518572
5381
0
891568578
1
0
```

Things to notice:

- `fnv1a`/`djb2` return the low 31 bits, so results are always
  positive `i64` values (good array indexes after a `%`).
- `crc32("123456789")` is the standard check value `3421780262`
  (0xCBF43926) — if your CRC implementation ever disagrees, it is
  wrong, not this one.

These are not cryptographic hashes. Next: [../doc/API.md](../doc/API.md).
