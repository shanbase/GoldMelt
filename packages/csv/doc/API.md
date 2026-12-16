# csv API

Import: `import csv` · Version 0.1.0 · Pure-Gold package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `csv_needs_quotes` | `csv_needs_quotes(field: str) -> bool` | — |
| `csv_quote_field` | `csv_quote_field(field: str) -> str` | — |
| `parse_csv_line` | `parse_csv_line(line: str) -> [str]` | — |
| `join_csv_line` | `join_csv_line(fields: [str]) -> str` | — |
| `csv_col_count` | `csv_col_count(line: str) -> i64` | — |
| `csv_column` | `csv_column(line: str, index: i64) -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
