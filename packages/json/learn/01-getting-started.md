# Lesson 1: reading JSON by path

JSON arrives as one big string. The `json` package parses it and
answers questions by path. Paths start at `$` (optional), then `.key`
for objects and `[i]` for arrays.

```gold
import json

def main():
    let doc: str = "{\"users\": [{\"name\": \"Shan\", \"age\": 20}], \"ok\": true}"
    print(json.valid(doc))
    print(json.get_str(doc, "$.users[0].name"))
    print(json.get_i64(doc, "users[0].age"))
    print(json.get_bool(doc, "$.ok"))
    print(json.count_keys(doc, "$"))
    print(json.has(doc, "$.users[1]"))
    print(json.merge_objects("{\"a\":1,\"b\":2}", "{\"b\":3}"))
```

Output:

```
1
Shan
20
1
2
0
{"a":1,"b":3}
```

Things to notice:

- Booleans print as `1`/`0`.
- Missing paths are safe: `has` says `0`, getters return `""`/`0`.
- `merge_objects` is shallow: the second object's keys win, new keys
  are appended. Invalid or non-object input gives `""`.

Next: [../doc/API.md](../doc/API.md), and `examples/json_demo.gold`.
