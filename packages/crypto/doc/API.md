# crypto API

Import: `import crypto` · Version 0.1.0 · Pure-Gold package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `sha256_rotr` | `sha256_rotr(x: i64, n: i64) -> i64` | — |
| `sha256_hex32` | `sha256_hex32(value: i64) -> str` | — |
| `sha256_hex` | `sha256_hex(text: str) -> str` | — |
| `sha256_file` | `sha256_file(path: str) -> str` | — |
| `uuid_new` | `uuid_new() -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
