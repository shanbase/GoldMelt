# regex API

Import: `import regex` · Version 0.1.0 · Pure-Gold package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `regex_escape_matches` | `regex_escape_matches(code: i64, ch: i64) -> bool` | — |
| `regex_class_matches` | `regex_class_matches(pat: str, pi: i64, ch: i64) -> bool` | — |
| `regex_atom_end` | `regex_atom_end(pat: str, pi: i64) -> i64` | — |
| `regex_atom_matches` | `regex_atom_matches(pat: str, pi: i64, ch: i64) -> bool` | — |
| `regex_rec` | `regex_rec(pat: str, pi: i64, text: str, si: i64, want_end: i64) -> bool` | — |
| `regex_search_from` | `regex_search_from(pattern: str, text: str, start: i64) -> [i64]` | — |
| `regex_test` | `regex_test(pattern: str, text: str) -> bool` | — |
| `regex_full_match` | `regex_full_match(pattern: str, text: str) -> bool` | — |
| `regex_find` | `regex_find(pattern: str, text: str) -> str` | — |
| `regex_replace` | `regex_replace(pattern: str, text: str, replacement: str) -> str` | — |
| `regex_count` | `regex_count(pattern: str, text: str) -> i64` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
