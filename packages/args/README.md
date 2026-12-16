# args

Flag helpers for a collected argument list: build the list with
`arg_count()`/`arg_at(i)` plus `push_str`, then `args_has_flag`,
`args_flag_value` (both `--name value` and `--name=value` forms),
`args_count_flag`, and `args_positional`. Pure Gold.

```gold
import args

def main():
    let argv: [str] = ["prog", "--name", "shan", "--verbose"]
    print(args.args_has_flag(argv, "--verbose"))
    print(args.args_flag_value(argv, "--name", "?"))
```

Output:

```
1
shan
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
