# Lesson 1: running a command

`status` runs a program and gives its exit code; `capture` runs it
and reads stdout. A program that cannot start gives status `-1` and
empty capture text. This lesson uses `cmd` (Windows); on any system,
any console program on PATH works the same way:

```gold
import process

def main():
    print(process.status("cmd /C exit 7"))
    print(process.status("no-such-program-xyz-123"))
    print(len(process.capture("cmd /C echo hello")))
    print(len(process.which("cmd")) > 0)
```

Output:

```
7
-1
7
1
```

Things to notice:

- Quotes group arguments containing spaces:
  `capture("mytool \"two words\"")` passes `two words` as one argument.
- `which` searches PATH (trying `.exe`/`.cmd`/`.bat` suffixes on
  Windows) and returns `""` when not found.

Next: [../doc/API.md](../doc/API.md).
