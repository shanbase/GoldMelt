# Gold examples

Small, self-contained programs that show one language or package feature
each. Run any of them directly from the repository root:

```sh
melt run examples/hello.gold
melt build --release examples/hello.gold -o hello && ./hello
```

"Interactive" below means the program waits for keyboard input or a
window event loop; everything else runs to completion on its own.
Window examples open a real window on Windows (the window package is a
stub with terminal fallbacks elsewhere), so build those with
`melt build` and run them on a desktop session.

| File | Shows | Interactive? |
| --- | --- | --- |
| `hello.gold` | Smallest possible program: `print` a string | No |
| `arithmetic.gld` | Defining a function and integer/float arithmetic | No |
| `countdown.gld` | Mutating loop variable with `while` | No |
| `branches.gld` | `if`/`else` and returning from both branches | No |
| `expanded.gold` | Short-circuit booleans, string compare/concat, ranges, `math` and `term` packages | No |
| `ownership.gold` | Moves, `clone()`, borrowing call arguments, `[str]` arrays | No |
| `break_continue.gold` | `break` and `continue` in nested `while`/`for` loops | No |
| `dynamic.gold` | `new_*` arrays, string indexing/`substr`/`chr`, seeded randomness, `text` package | No |
| `json_demo.gold` | `json` package: build, pretty-print, query by path (`has`/`get_raw` checked with `assert`) | No |
| `regression.gold` | Gradient descent learning `y = 3x + 7` from noisy samples | No |
| `xor.gold` | Training a 2-8-1 neural network on XOR with the `nn` package | No |
| `markov.gold` | Markov text generation with `text.collect_vocab`/`train_counts`/`generate` (seeded, deterministic) | No |
| `wordfreq.gold` | Word frequency report: `text.split_words`, parallel count arrays, selection sort | No |
| `csv_stats.gold` | Parsing embedded CSV by byte-scanning lines/fields, then `math` mean/median/variance/stddev/min/max | No |
| `guess_number.gold` | Terminal guessing game with `term.say`, `input()`, and RNG seeding (EOF quits) | Yes - stdin |
| `todo.gold` | File-backed todo list with the `file` package (`todo.txt` in the current folder; add/list/done/quit) | Yes - stdin |
| `life.gold` | Conway's Game of Life in a window: seeded glider + blinker, `poll`/`sleep_ms`, Esc quits | Yes - window |
| `snake.gold` | Full real-time snake game: canvas drawing, HUD, keyboard input | Yes - window |
| `gui_widgets.gold` | Native widgets (label/entry/button/frame) with stacked layout helpers | Yes - window |
| `window.gold` | Window dialogs: `show_info` and `ask_yes_no` | Yes - dialog |
| `window_link.gold` | Minimal program proving the native `window` import links | No |
| `packaged/src/main.gold` | A project entry point using a local package dependency | No |
| `localmath/src/lib.gold` | A tiny library package (`square`, `double_square`) used by `packaged/` | Library (no `main`) |

Notes on the interactive stdin examples:

- `guess_number.gold` - type guesses followed by Enter; `quit` gives up
  and closing stdin (EOF) exits cleanly, so it can be driven with a pipe.
- `todo.gold` - commands are `add`, `list`, `done`, `quit`; changes are
  saved to `todo.txt` after every edit, and a missing file starts empty.
