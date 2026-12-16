# Lesson 1: hashing text

SHA-256 turns any input into a 64-character hex fingerprint. The
empty string and `"abc"` have well-known digests:

```gold
import crypto

def main():
    print(crypto.sha256_hex(""))
    print(crypto.sha256_hex("abc"))
    print(crypto.sha256_hex("The quick brown fox jumps over the lazy dog"))
```

Output:

```
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592
```

Things to notice:

- Hashing is over the string's bytes, so `sha256_file(path)` (which
  is `sha256_hex(read_file(path))`) fingerprints file contents.
- Pure Gold means no native dependency — ideal for small inputs and
  tools; expect modest speed on very large files.

## Random identifiers

`uuid_new()` returns a 36-character hyphenated hex identifier
(version/variant bits set). Bytes come from `rand_i64`, so seed with
`rand_seed(...)` first if uniqueness across runs matters:

```gold
import crypto

def main():
    let id: str = crypto.uuid_new()
    print(len(id))
```

Output:

```
36
```

Next: [../doc/API.md](../doc/API.md).
