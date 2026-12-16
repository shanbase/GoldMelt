# Lesson 1: flags from argv

Collect the arguments once, then ask questions about them. Both
`--name value` and `--name=value` are recognised, and a missing flag
falls back to your default:

```gold
import args

def main():
    let argv: [str] = ["prog", "--name", "shan", "--count=3", "--verbose", "file1"]
    print(args.args_has_flag(argv, "--verbose"))
    print(args.args_flag_value(argv, "--name", "FB"))
    print(args.args_flag_value(argv, "--count", "FB"))
    print(args.args_flag_value(argv, "--missing", "FB"))
    print(args.args_count_flag(argv, "--name"))
    let pos: [str] = args.args_positional(argv)
    print(len(pos))
    print(pos[0])
```

Output:

```
1
shan
3
FB
1
3
prog
```

Things to notice:

- Positionals are tokens not starting with `-`, plus everything
  after a `--` separator. Flag *values* (`shan`) therefore also show
  up as positionals in this simple model — filter them out with
  `args_flag_value` if you need strict separation.
- Collecting argv from the core builtins:
  `let argv: [str] = new_str(0)` then loop
  `argv = push_str(argv, arg_at(i))` for `i` in `0..arg_count()`.

Next: [../doc/API.md](../doc/API.md).
