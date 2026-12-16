# json

A hand-written JSON parser and writer (no external crates). Validate,
pretty-print, and compact JSON text; read values by path
(`$.users[0].name`); count keys; merge objects; build JSON from parts.
Invalid input yields empty/zero/false answers rather than trapping.

```gold
import json

def main():
    let doc: str = "{\"users\": [{\"name\": \"Shan\"}]}"
    print(json.get_str(doc, "$.users[0].name"))
    print(json.count_keys(doc, "$"))
    print(json.merge_objects("{\"a\":1}", "{\"b\":2}"))
```

Output:

```
Shan
1
{"a":1,"b":2}
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
