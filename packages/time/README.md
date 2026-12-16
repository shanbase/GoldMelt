# time

Two clocks and a calendar: a monotonic clock for measuring elapsed
time (`now_seconds`, `now_millis`, `elapsed_since`, `sleep_ms`), the
wall-clock Unix epoch (`wall_seconds`), and UTC date/time strings
converted from a Unix timestamp.

```gold
import time

def main():
    print(time.iso_date_from_unix(1700000000))
    print(time.iso_time_from_unix(1700000000))
    print(time.iso_date_from_unix(0))
```

Output:

```
2023-11-14
22:13:20
1970-01-01
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
