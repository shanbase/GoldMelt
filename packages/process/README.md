# process

Run external programs and capture what they print: `capture(command)`
returns stdout as text, `status(command)` the exit code, and
`which(program)` finds a program on PATH. Commands split on
whitespace with double-quote grouping; no shell features (pipes,
redirects) — invoke your shell explicitly when you need them.

```gold
import process

def main():
    print(process.status("cmd /C exit 7"))
```

Output (Windows example):

```
7
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
