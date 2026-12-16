# file API

Import: `import file` · Version 0.3.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `read_lines` | `read_lines(str) -> [str]` | gfile |
| `write_lines` | `write_lines(str, [str]) -> bool` | gfile |
| `append_lines` | `append_lines(str, [str]) -> bool` | gfile |
| `exists` | `exists(str) -> bool` | — |
| `count_lines` | `count_lines(str) -> i64` | — |
| `append_text` | `append_text(str, str) -> bool` | — |
| `list_names` | `list_names(str) -> str` | — |
| `file_size` | `file_size(str) -> i64` | — |
| `delete_file` | `delete_file(str) -> bool` | — |
| `copy_file` | `copy_file(str, str) -> bool` | — |
| `make_dirs` | `make_dirs(str) -> bool` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
