# hash API

Import: `import hash` · Version 0.1.0 · Pure-Gold package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `fnv1a` | `fnv1a(text: str) -> i64` | — |
| `djb2` | `djb2(text: str) -> i64` | — |
| `crc32` | `crc32(text: str) -> i64` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
