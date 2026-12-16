# Lesson 1: fetching a URL

`get_text` performs a GET request and returns the body as text;
`get_status` performs the same request and returns only the HTTP
status code (`200`, `404`, ...). `post_text`/`post_status` add a body
and a content type. Any failure — bad URL, no network, non-Windows —
gives status `-1` and an empty body, never a trap. This lesson sticks
to offline-safe calls:

```gold
import https

def main():
    print(https.valid_url("https://example.com/x?y=1"))
    print(https.valid_url("ftp://example.com"))
    print(https.get_status("not a url"))
    print(https.get_text("not a url") == "")
```

Output:

```
1
0
-1
1
```

With a real URL and a network connection, the same calls return the
live answer — for example `get_status("https://example.com")` prints
`200`, and `get_text(...)` returns the page body (decoded as lossy
UTF-8). Each call re-requests: `get_status` followed by `get_text`
fetches twice.

Things to notice:

- `valid_url` only checks shape (`http://`/`https://` with a host) —
  it does not touch the network.
- POST sends `Content-Type` exactly as given, e.g.
  `post_text(url, "a=1", "application/x-www-form-urlencoded")`.

Next: [../doc/API.md](../doc/API.md). For splitting URLs into parts,
see the `url` package.
