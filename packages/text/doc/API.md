# text API

Import: `import text` · Version 0.3.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `is_space` | `is_space(i64) -> bool` | gtext, gtoken, gmarkov |
| `upper` | `upper(str) -> str` | gtext |
| `lower` | `lower(str) -> str` | gtext |
| `trim` | `trim(str) -> str` | gtext |
| `contains` | `contains(str, str) -> bool` | gtext |
| `starts_with` | `starts_with(str, str) -> bool` | gtext |
| `ends_with` | `ends_with(str, str) -> bool` | gtext |
| `split_words` | `split_words(str) -> [str]` | gtext |
| `to_int` | `to_int(str) -> i64` | gtext |
| `split` | `split(str) -> [str]` | gtoken, gmarkov |
| `hash` | `hash(str, i64) -> i64` | gtoken |
| `encode` | `encode(str, i64) -> [i64]` | gtoken |
| `normalize` | `normalize(str) -> str` | gtoken |
| `words` | `words(str) -> [str]` | gtoken |
| `table_slots` | `table_slots(i64) -> i64` | gtoken |
| `oov_base` | `oov_base(i64) -> i64` | gtoken |
| `oov_size` | `oov_size(i64) -> i64` | gtoken |
| `probe` | `probe([str], str) -> i64` | gtoken |
| `build_table` | `build_table([str], i64) -> [str]` | gtoken |
| `table_from_lines` | `table_from_lines([str], i64) -> [str]` | gtoken |
| `encode_table` | `encode_table([str], str, i64) -> [i64]` | gtoken |
| `tag_of` | `tag_of(str) -> i64` | gtoken |
| `body_of` | `body_of(str) -> str` | gtoken |
| `word_index` | `word_index([str], i64, str) -> i64` | gmarkov |
| `collect_vocab` | `collect_vocab([str], i64, [str]) -> i64` | gmarkov |
| `train_counts` | `train_counts([str], i64, [str], i64) -> [i64]` | gmarkov |
| `generate` | `generate([i64], [str], i64, i64, i64) -> str` | gmarkov |
| `count_substr` | `count_substr(str, str) -> i64` | — |
| `replace_all` | `replace_all(str, str, str) -> str` | — |
| `repeat` | `repeat(str, i64) -> str` | — |
| `reversed` | `reversed(str) -> str` | — |
| `title_case` | `title_case(str) -> str` | — |
| `word_count` | `word_count(str) -> i64` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
