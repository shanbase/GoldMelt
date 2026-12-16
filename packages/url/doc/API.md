# url API

Import: `import url` · Version 0.1.0 · Pure-Gold package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `url_find` | `url_find(text: str, marker: str) -> i64` | — |
| `url_scheme` | `url_scheme(url: str) -> str` | — |
| `url_is_absolute` | `url_is_absolute(url: str) -> bool` | — |
| `url_rest` | `url_rest(url: str) -> str` | — |
| `url_authority` | `url_authority(url: str) -> str` | — |
| `url_hostport_of` | `url_hostport_of(auth: str) -> str` | — |
| `url_host` | `url_host(url: str) -> str` | — |
| `url_port` | `url_port(url: str) -> i64` | — |
| `url_path` | `url_path(url: str) -> str` | — |
| `url_query` | `url_query(url: str) -> str` | — |
| `url_fragment` | `url_fragment(url: str) -> str` | — |
| `url_encode` | `url_encode(text: str) -> str` | — |
| `url_hex_value` | `url_hex_value(byte: i64) -> i64` | — |
| `url_decode` | `url_decode(text: str) -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
