# httpserver API

Import: `import httpserver` · Version 0.1.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `listen` | `listen(i64) -> bool` | — |
| `accept` | `accept() -> str` | — |
| `respond` | `respond(i64, str) -> bool` | — |
| `close` | `close() -> bool` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
