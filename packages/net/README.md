# net

A small TCP client: `connect(host, port)`, `write(text)`,
`read_line()`, `read_all()`, `close()`. One connection at a time over
`std::net`; text is lossy UTF-8.

```gold
import net

def main():
    print(net.connect("127.0.0.1", 1))
    print(net.close())
```

Output:

```
0
0
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
