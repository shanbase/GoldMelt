# time API

Import: `import time` · Version 0.3.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `now_seconds` | `now_seconds() -> f64` | gtime |
| `now_millis` | `now_millis() -> i64` | — |
| `elapsed_since` | `elapsed_since(f64) -> f64` | — |
| `sleep_ms` | `sleep_ms(i64) -> unit` | — |
| `wall_seconds` | `wall_seconds() -> f64` | — |
| `iso_date_from_unix` | `iso_date_from_unix(i64) -> str` | — |
| `iso_time_from_unix` | `iso_time_from_unix(i64) -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
