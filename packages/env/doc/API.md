# env API

Import: `import env` · Version 0.1.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `get_env` | `get_env(str) -> str` | — |
| `has_env` | `has_env(str) -> bool` | — |
| `set_env` | `set_env(str, str) -> bool` | — |
| `remove_env` | `remove_env(str) -> bool` | — |
| `current_dir` | `current_dir() -> str` | — |
| `home_dir` | `home_dir() -> str` | — |
| `platform` | `platform() -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
