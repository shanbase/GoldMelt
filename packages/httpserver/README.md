# httpserver

A minimal HTTP/1.1 server on 127.0.0.1: `listen(port)`, then loop
`accept()` (blocks, returns the raw request text), `respond(status,
body)`, and `close()`. Sequential single-connection handling over
`std::net` — enough for local tools and tests.

```gold
import httpserver

def main():
    print(httpserver.listen(0))
    print(httpserver.listen(99999))
```

Output:

```
0
0
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
