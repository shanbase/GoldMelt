# calendar API

Import: `import calendar` · Version 0.1.0 · Pure-Gold package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `is_leap_year` | `is_leap_year(year: i64) -> bool` | — |
| `days_in_month` | `days_in_month(year: i64, month: i64) -> i64` | — |
| `day_of_week` | `day_of_week(year: i64, month: i64, day: i64) -> i64` | — |
| `days_from_civil` | `days_from_civil(year: i64, month: i64, day: i64) -> i64` | — |
| `civil_from_days` | `civil_from_days(days: i64) -> [i64]` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
