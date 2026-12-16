# fmt API

Import: `import fmt` · Version 0.1.0 · Pure-Gold package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `fmt_pad_left` | `fmt_pad_left(text: str, width: i64) -> str` | — |
| `fmt_pad_right` | `fmt_pad_right(text: str, width: i64) -> str` | — |
| `fmt_center` | `fmt_center(text: str, width: i64) -> str` | — |
| `fmt_pad_left_fill` | `fmt_pad_left_fill(text: str, width: i64, fill: str) -> str` | — |
| `fmt_int_commas` | `fmt_int_commas(value: i64) -> str` | — |
| `fmt_bytes` | `fmt_bytes(count: i64) -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
