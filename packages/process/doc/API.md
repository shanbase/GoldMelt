# process API

Import: `import process` · Version 0.1.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `capture` | `capture(str) -> str` | — |
| `status` | `status(str) -> i64` | — |
| `which` | `which(str) -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
