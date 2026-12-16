# toml API

Import: `import toml` · Version 0.1.0 · Pure-Gold package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `toml_find_byte` | `toml_find_byte(text: str, byte: i64, start: i64) -> i64` | — |
| `toml_trim` | `toml_trim(s: str) -> str` | — |
| `toml_unquote` | `toml_unquote(value: str) -> str` | — |
| `toml_get` | `toml_get(text: str, section: str, key: str) -> str` | — |
| `toml_get_i64` | `toml_get_i64(text: str, section: str, key: str, fallback: i64) -> i64` | — |
| `toml_get_bool` | `toml_get_bool(text: str, section: str, key: str, fallback: bool) -> bool` | — |
| `toml_sections` | `toml_sections(text: str) -> [str]` | — |
| `toml_keys` | `toml_keys(text: str, section: str) -> [str]` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
