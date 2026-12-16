# toml

Read the TOML subset your configs actually use: `[section]` headers,
`key = value` lines, `#` comments, quoted strings, integers, and
bools. Values come back unquoted/trimmed; missing keys read as `""`
or your fallback. Pure Gold line parser.

```gold
import toml

def main():
    let doc: str = "port = 8080\n"
    print(toml.toml_get_i64(doc, "", "port", 0))
```

Output:

```
8080
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
