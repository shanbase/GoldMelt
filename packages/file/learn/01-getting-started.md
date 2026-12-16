# Lesson 1: files and folders

The core builtins read and write whole files. The `file` package adds
the filesystem around them. Booleans print as `1`/`0`.

```gold
import file

def main():
    print(file.make_dirs("notes"))
    print(write_file("notes/todo.txt", "one\ntwo\n"))
    print(file.count_lines("notes/todo.txt"))
    print(file.file_size("notes/todo.txt"))
    print(file.copy_file("notes/todo.txt", "notes/backup.txt"))
    print(file.list_names("notes"))
    print(file.delete_file("notes/backup.txt"))
    print(file.exists("notes/backup.txt"))
    print(file.file_size("notes/missing.txt"))
```

Output:

```
1
1
2
8
1
backup.txt
todo.txt
1
0
-1
```

Things to notice:

- `list_names` returns names sorted, joined by newlines.
- `file_size` returns `-1` for missing files (and for directories).
- Every helper returns a safe answer instead of trapping: missing
  input gives `""`, `0`, or `-1` depending on the function.

Next: [../doc/API.md](../doc/API.md).
