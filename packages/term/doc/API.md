# term API

Import: `import term` · Version 0.3.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `say` | `say(str) -> unit` | gterm |
| `show_i64` | `show_i64(i64) -> unit` | gterm |
| `show_f64` | `show_f64(f64) -> unit` | gterm |
| `show_bool` | `show_bool(bool) -> unit` | gterm |
| `blank_line` | `blank_line() -> unit` | gterm |
| `blank_lines` | `blank_lines(i64) -> unit` | — |
| `clear_screen` | `clear_screen() -> unit` | — |
| `color_text` | `color_text(str, i64) -> str` | — |
| `red_text` | `red_text(str) -> str` | — |
| `green_text` | `green_text(str) -> str` | — |
| `yellow_text` | `yellow_text(str) -> str` | — |
| `blue_text` | `blue_text(str) -> str` | — |
| `bold_text` | `bold_text(str) -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
