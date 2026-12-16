# args API

Import: `import args` · Version 0.1.0 · Pure-Gold package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `args_starts_with` | `args_starts_with(text: str, prefix: str) -> bool` | — |
| `args_has_flag` | `args_has_flag(argv: [str], flag: str) -> bool` | — |
| `args_count_flag` | `args_count_flag(argv: [str], flag: str) -> i64` | — |
| `args_flag_value` | `args_flag_value(argv: [str], flag: str, fallback: str) -> str` | — |
| `args_positional` | `args_positional(argv: [str]) -> [str]` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
