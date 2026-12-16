# https API

Import: `import https` · Version 0.1.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `get_text` | `get_text(str) -> str` | — |
| `get_status` | `get_status(str) -> i64` | — |
| `post_text` | `post_text(str, str, str) -> str` | — |
| `post_status` | `post_status(str, str, str) -> i64` | — |
| `valid_url` | `valid_url(str) -> bool` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
