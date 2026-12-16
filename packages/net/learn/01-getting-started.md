# Lesson 1: one connection at a time

Connect, write, read, close. Failures are clean: a refused or
invalid connection returns `0`, and reads with no connection return
`""`:

```gold
import net

def main():
    print(net.connect("127.0.0.1", 1))
    print(net.write("x"))
    print(net.close())
```

Output:

```
0
0
0
```

Against a real server the shape is:

```gold
import net

def main():
    print(net.connect("127.0.0.1", 47831))
    print(net.write("GET / HTTP/1.0\r\n\r\n"))
    print(len(net.read_line()) > 0)
    print(net.close())
```

`read_line` returns the next newline-terminated line without the
newline (leftover buffered text at EOF still counts as a line);
`read_all` drains everything to EOF. The `httpserver` package is the
built-in way to run the other end.

Next: [../doc/API.md](../doc/API.md).
