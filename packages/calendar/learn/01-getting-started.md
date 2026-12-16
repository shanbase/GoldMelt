# Lesson 1: dates as day counts

The trick every calendar library uses: turn a date into a plain day
number (days since 1970-01-01), do arithmetic, turn it back. Adding
days becomes ordinary addition.

```gold
import calendar

def main():
    print(calendar.is_leap_year(2000))
    print(calendar.is_leap_year(1900))
    print(calendar.days_from_civil(1970, 1, 1))
    print(calendar.days_from_civil(1969, 12, 31))
    let parts: [i64] = calendar.civil_from_days(11016)
    print(parts[0])
    print(parts[1])
    print(parts[2])
    print(calendar.day_of_week(2024, 1, 1))
```

Output:

```
1
0
0
-1
2000
2
29
1
```

Things to notice:

- 2000 is a leap year, 1900 is not (divisible by 100 but not 400).
- `day_of_week` returns 0 for Sunday: 2024-01-01 was a Monday (`1`),
  and 1970-01-01 was a Thursday (`4`).
- `civil_from_days(days_from_civil(y, m, d))` always gives back
  `[y, m, d]` — including negative day counts before 1970.

Next: [../doc/API.md](../doc/API.md).
