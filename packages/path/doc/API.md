# path API

Import: `import path` · Version 0.1.0 · Pure-Gold package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `path_last_sep` | `path_last_sep(p: str) -> i64` | — |
| `path_strip_trailing` | `path_strip_trailing(p: str) -> str` | — |
| `path_join` | `path_join(a: str, b: str) -> str` | — |
| `path_dirname` | `path_dirname(p: str) -> str` | — |
| `path_basename` | `path_basename(p: str) -> str` | — |
| `path_ext` | `path_ext(p: str) -> str` | — |
| `path_stem` | `path_stem(p: str) -> str` | — |
| `path_is_absolute` | `path_is_absolute(p: str) -> bool` | — |
| `path_with_ext` | `path_with_ext(p: str, ext: str) -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
