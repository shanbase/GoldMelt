# path

Split and join file paths: dirname, basename, extension, stem, and
`with_ext`. Both `/` and `\` count as separators when splitting;
joining inserts `/`. Pure Gold.

```gold
import path

def main():
    print(path.path_join("a/b", "c.txt"))
    print(path.path_dirname("a/b/c.txt"))
    print(path.path_basename("a/b/c.txt"))
    print(path.path_ext("a.tar.gz"))
```

Output:

```
a/b/c.txt
a/b
c.txt
gz
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
