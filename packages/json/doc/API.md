# json API

Import: `import json` · Version 0.5.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `valid` | `valid(str) -> bool` | — |
| `pretty` | `pretty(str) -> str` | — |
| `compact` | `compact(str) -> str` | — |
| `kind` | `kind(str, str) -> str` | — |
| `length` | `length(str, str) -> i64` | — |
| `get_str` | `get_str(str, str) -> str` | — |
| `get_i64` | `get_i64(str, str) -> i64` | — |
| `get_f64` | `get_f64(str, str) -> f64` | — |
| `get_bool` | `get_bool(str, str) -> bool` | — |
| `keys_at` | `keys_at(str, str) -> [str]` | — |
| `escape` | `escape(str) -> str` | — |
| `quote` | `quote(str) -> str` | — |
| `array_text` | `array_text([str]) -> str` | — |
| `object_text` | `object_text([str], [str]) -> str` | — |
| `has` | `has(str, str) -> bool` | — |
| `get_raw` | `get_raw(str, str) -> str` | — |
| `count_keys` | `count_keys(str, str) -> i64` | — |
| `merge_objects` | `merge_objects(str, str) -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
