# calendar

Proleptic Gregorian calendar arithmetic in pure Gold: leap years,
days in a month, day of week, and conversions between dates and day
counts since 1970-01-01 (Howard Hinnant's algorithms — they round-trip
for every date, including before 1970).

```gold
import calendar

def main():
    print(calendar.is_leap_year(2024))
    print(calendar.days_in_month(2024, 2))
    print(calendar.day_of_week(1970, 1, 1))
    print(calendar.days_from_civil(2000, 2, 29))
```

Output:

```
1
29
4
11016
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
