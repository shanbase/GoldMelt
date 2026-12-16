# file

Line-oriented file I/O plus small filesystem helpers: list a
directory, measure a file, copy it, create folders, delete it.
Missing files read as empty (matching the core `read_file` builtin).

```gold
import file

def main():
    print(file.make_dirs("notes"))
    print(write_file("notes/a.txt", "hello"))
    print(file.file_size("notes/a.txt"))
    print(file.copy_file("notes/a.txt", "notes/b.txt"))
    print(file.list_names("notes"))
```

Output:

```
1
1
5
1
a.txt
b.txt
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
