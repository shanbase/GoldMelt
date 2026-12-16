# hash

Small, fast byte-string hashes in pure Gold: FNV-1a and djb2 (returned
as positive 31-bit values, handy for hash tables and checksums) and
CRC-32 IEEE (full unsigned value in `0..4294967295`).

```gold
import hash

def main():
    print(hash.fnv1a("abc"))
    print(hash.djb2("abc"))
    print(hash.crc32("123456789"))
```

Output:

```
440920331
193485963
3421780262
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
