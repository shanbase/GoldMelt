# Lesson 1: sections and keys

Keys before any `[section]` belong to the root section `""`. Quoted
strings come back without the quotes; bare numbers and bools parse
through the typed getters:

```gold
import toml

def main():
    let doc: str = "title = \"Shan App\"\nversion = 3\ndebug = true\n\n[server]\nhost = \"localhost\"\nport = 8080 # dev port\n"
    print(toml.toml_get(doc, "", "title"))
    print(toml.toml_get_i64(doc, "", "version", 0))
    print(toml.toml_get_bool(doc, "", "debug", False))
    print(toml.toml_get(doc, "server", "host"))
    print(toml.toml_get_i64(doc, "server", "port", 0))
    print(toml.toml_get(doc, "", "missing") == "")
    let secs: [str] = toml.toml_sections(doc)
    print(len(secs))
    print(secs[0])
```

Output:

```
Shan App
3
1
localhost
8080
1
1
server
```

Things to notice:

- Trailing `#` comments on bare values are stripped (`8080 # dev
  port` reads as `8080`).
- `toml_get` returns raw trimmed text for anything else (arrays and
  inline tables come back as written) — this reader covers the
  flat config shape, not full TOML documents.

Next: [../doc/API.md](../doc/API.md).
