# Lesson 1: serve one request at a time

`listen` binds 127.0.0.1 on your port (invalid ports fail cleanly).
`accept` blocks until a client connects, reads the headers plus any
`Content-Length` body, and returns the raw request text. `respond`
writes the status line and body, then closes that connection:

```gold
import httpserver

def main():
    print(httpserver.listen(0))
    print(httpserver.listen(99999))
    print(httpserver.accept() == "")
```

Output:

```
0
0
1
```

With a real port the shape is:

```gold
import httpserver

def main():
    print(httpserver.listen(47831))
    let req: str = httpserver.accept()
    print(httpserver.respond(200, "hello from gold"))
    print(httpserver.close())
```

A client connecting to `http://127.0.0.1:47831/` receives status 200
with body `hello from gold`, and the server prints `1`, the request
text, `1`, `1`. One request per `accept` — wrap accept/respond in a
loop to serve repeatedly.

Next: [../doc/API.md](../doc/API.md), and the `https` package to make
outgoing requests.
