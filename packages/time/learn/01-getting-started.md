# Lesson 1: measuring time and reading dates

`now_seconds()` is a stopwatch: it counts up from when the program
started, perfect for timing work. `wall_seconds()` is the real-world
clock (seconds since 1970-01-01 UTC), and the ISO helpers turn any
such timestamp into a date or time string.

```gold
import time

def main():
    let start: f64 = time.now_seconds()
    time.sleep_ms(10)
    print(time.elapsed_since(start) >= 0.0)
    print(time.iso_date_from_unix(0))
    print(time.iso_time_from_unix(0))
    print(time.iso_date_from_unix(951782400))
    print(time.iso_time_from_unix(-1))
```

Output:

```
1
1970-01-01
00:00:00
2000-02-29
23:59:59
```

Things to notice:

- Negative timestamps work: `-1` is one second before the epoch.
- Dates use the proleptic Gregorian calendar (leap year rules applied
  uniformly), in UTC.

Next: [../doc/API.md](../doc/API.md).
