# Lesson 1: taking a path apart

`path_dirname` drops the last piece, `path_basename` keeps only it,
and `path_ext`/`path_stem` split the extension off the end (the
*last* dot; a leading dot like `.gitignore` is not an extension):

```gold
import path

def main():
    print(path.path_join("a/b", "c.txt"))
    print(path.path_dirname("a/b/c.txt"))
    print(path.path_dirname("file.txt"))
    print(path.path_basename("a/b/c.txt"))
    print(path.path_ext("a.tar.gz"))
    print(path.path_stem("a.tar.gz"))
    print(path.path_with_ext("a/b.txt", "log"))
    print(path.path_is_absolute("a/b"))
```

Output:

```
a/b/c.txt
a/b
.
c.txt
gz
a.tar
a/b.log
0
```

Things to notice:

- No directory part gives dirname `"."`.
- `path_join("a/b/", "/root")` is `"/root"` — an absolute second
  piece wins outright.
- `path_is_absolute` also accepts drive prefixes like `C:\`.

Next: [../doc/API.md](../doc/API.md).
