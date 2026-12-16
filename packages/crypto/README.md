# crypto

SHA-256 (FIPS 180-4) of a string's bytes, as lowercase hex, plus
`sha256_file` for hashing a file's contents. Pure Gold; correct for
ordinary payloads and files (messages of 512 MiB or more are not
supported — the length field's high word is written as zero).
`uuid_new()` returns a random hyphenated identifier.

```gold
import crypto

def main():
    print(crypto.sha256_hex("abc"))
```

Output:

```
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
