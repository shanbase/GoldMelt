# net API

Import: `import net` · Version 0.1.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `connect` | `connect(str, i64) -> bool` | — |
| `write` | `write(str) -> bool` | — |
| `read_line` | `read_line() -> str` | — |
| `read_all` | `read_all() -> str` | — |
| `close` | `close() -> bool` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
