# Lesson 1: taking a URL apart

A URL is `scheme://host:port/path?query#fragment`. These helpers pull
each piece out by name (userinfo before `@` is skipped, `[v6]` hosts
keep their brackets off):

```gold
import url

def main():
    let u: str = "https://user@example.com:8080/a/b?x=1#frag"
    print(url.url_scheme(u))
    print(url.url_host(u))
    print(url.url_port(u))
    print(url.url_path(u))
    print(url.url_query(u))
    print(url.url_fragment(u))
    print(url.url_port("https://example.com/"))
    print(url.url_is_absolute(u))
```

Output:

```
https
example.com
8080
/a/b
x=1
frag
-1
1
```

Things to notice:

- A missing port is `-1`, not the scheme default — ask for the port
  that was actually written.
- A missing path is `""` (there is no path in
  `https://example.com`).

For building query strings, percent-encode the pieces:
`url_encode("a b&c")` -> `"a%20b%26c"`, and `url_decode` reverses it
(also turning `+` into a space). Bytes at or above 128 decode to the
Unicode code point of that byte value — see the API doc.

Next: [../doc/API.md](../doc/API.md), and the `https` package to fetch
the URL afterwards.
