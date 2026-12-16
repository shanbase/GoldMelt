# Lesson 1: variables your program can see

Programs inherit *environment variables* from the shell that launched
them — things like `PATH` or `HOME`. The `env` package reads and
changes them:

```gold
import env

def main():
    print(env.set_env("GREETING", "hi"))
    print(env.get_env("GREETING"))
    print(env.has_env("GREETING"))
    print(env.remove_env("GREETING"))
    print(env.has_env("GREETING"))
    print(env.get_env("GREETING") == "")
    print(len(env.current_dir()) > 0)
    print(len(env.home_dir()) > 0)
```

Output:

```
1
hi
1
1
0
1
1
1
```

Things to notice:

- Setting is process-local: it affects this program (and anything it
  launches), not your shell after the program exits.
- `set_env` refuses empty names and names containing `=` (returns `0`).
- `platform()` answers `"windows"`, `"linux"`, or `"macos"` — handy
  for branching in your own tools.

Next: [../doc/API.md](../doc/API.md).
