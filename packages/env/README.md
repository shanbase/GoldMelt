# env

Environment variables, the current and home directories, and the
host platform name — backed by `std::env`, no setup needed. Missing
variables read as `""` instead of trapping.

```gold
import env

def main():
    print(env.set_env("MY_VAR", "42"))
    print(env.get_env("MY_VAR"))
    print(env.has_env("MY_VAR"))
    print(env.remove_env("MY_VAR"))
    print(env.platform())
```

Output (platform line depends on your OS):

```
1
42
1
1
windows
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
