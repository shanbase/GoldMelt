# base64 API

Import: `import base64` · Version 0.1.0 · Pure-Gold package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `b64_alphabet` | `b64_alphabet() -> str` | — |
| `b64_encode` | `b64_encode(text: str) -> str` | — |
| `b64_value` | `b64_value(byte: i64) -> i64` | — |
| `b64_decode` | `b64_decode(text: str) -> str` | — |
| `b64url_encode` | `b64url_encode(text: str) -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
