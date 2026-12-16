# url

Split URLs into scheme, host, port, path, query, and fragment, and
percent-encode/decode text for query strings. Pure Gold string
scanning; missing pieces come back as `""` (port: `-1`).

```gold
import url

def main():
    let u: str = "https://example.com:8080/a?x=1#top"
    print(url.url_host(u))
    print(url.url_port(u))
    print(url.url_query(u))
```

Output:

```
example.com
8080
x=1
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
