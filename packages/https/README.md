# https

A small HTTP(S) client: GET/POST a URL and read the response body as
text, or just the status code. Redirects (301/302/303/307/308) are
followed up to 5 hops. Implemented over WinHTTP on Windows
(loaded at runtime — no extra link libraries), with clean-failure
stubs on other platforms: every request returns status `-1` and an
empty body instead of trapping.

```gold
import https

def main():
    print(https.valid_url("https://example.com/x?y=1"))
    print(https.get_status("not a url"))
```

Output:

```
1
-1
```

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
