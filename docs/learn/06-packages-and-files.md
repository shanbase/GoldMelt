# Lesson 6 — Packages and files

Gold's core language is deliberately small. Everyday toolboxes live in **packages** you bring in with `import name` at the top of the file — `math`, `text`, `json`, `file`, `time`, `term`, `nn`, `window` — with nothing to install. You already met `text` in Lesson 4; the [package catalog](../packages.md) lists every function, and this lesson does not repeat it.

## math: statistics without hand loops

```gold
import math

def main():
    let values = [4.0, 1.0, 7.0, 1.0]
    print(math.mean_f64(values))
    print(math.median_f64(values))
    print(math.max_of_i64([3, 9, 2]))
    print(math.clamp_i64(99, 0, 10))
    # sqrt and pow are builtins: no import needed.
    print(sqrt(16.0))
    print(pow(2.0, 10.0))
```

Output:

```text
3.25
2.5
9
10
4
1024
```

Note `values` is still usable after `mean_f64(values)` — arguments borrow (Lesson 5). `math` also offers variance, standard deviation, sums, clamping, vector helpers, unit conversions, and a deterministic random generator (`math.seed`, `math.below`).

## json: build documents, ask questions by path

JSON text is just a `str`. Build a document from keys and raw JSON fragments with `json.object_text` (values are JSON *text*, so a string value needs its quotes: `"\"sam\""`), then query it back with paths like `"$.owner"` (the leading `$` is optional). Missing paths never crash: they answer `""` / `0` / `false`, and `json.has` tells you whether a path exists:

```gold
import json

def main():
    let doc = "{\"name\":\"Ada\",\"age\":36}"
    print(json.get_str(doc, "$.name"))
    print(json.get_i64(doc, "$.age"))
    print(json.has(doc, "$.name"))
    print(json.has(doc, "$.missing"))
    let keys = ["owner", "level"]
    let values = ["\"sam\"", "3"]
    let built = json.object_text(keys, values)
    print(built)
    print(json.get_str(built, "$.owner"))
```

Output:

```text
Ada
36
1
0
{"owner":"sam","level":3}
sam
```

`examples/json_demo.gold` goes further: pretty-printing, key lists, `get_raw`, and `assert` checks. Invalid JSON behaves like a missing path everywhere.

## file: write lines, read them back

`file.write_lines(path, lines)` writes a `[str]` array as lines and answers whether it worked; `file.read_lines(path)` reads a file back into a `[str]` (a missing file reads as an empty array). Run this from any scratch folder; it creates `learn_demo.txt` in the current folder — delete that file when done:

```gold
import file
import text

def main():
    let lines = ["first line", "second line"]
    if file.write_lines("learn_demo.txt", lines):
        print("wrote")
    else:
        print("write failed")
    let back = file.read_lines("learn_demo.txt")
    print(to_str(len(back)))
    print(text.trim(back[1]))
```

Output:

```text
wrote
2
second line
```

Two builtin cousins need no import: `write_file(path, text)` writes one raw string (answer: `bool`), `read_file(path)` returns the whole file as one string (`""` when unreadable), and `file.exists(path)` checks presence. Lesson 7's todo program builds a real file-backed app from these pieces.

## time: measure how long things take

`time.now_seconds()` returns a monotonic clock reading in seconds (a decimal whose origin you never need — only differences matter); `time.elapsed_since(start)` shortcuts the subtraction. Elapsed values differ every run, so this program prints only facts that are exactly true:

```gold
import time

def main():
    let start = time.now_seconds()
    let total = 0
    for i in 0..1000:
        total = total + i
    let elapsed = time.elapsed_since(start)
    print(total)
    if elapsed >= 0.0:
        print("timer-ok")
```

Output:

```text
499500
timer-ok
```

To see real timings, print `elapsed` itself — expect a tiny decimal like `0.00123`, different every run. That is normal and correct.

## Exploring further

Each package is one `import` away: `term` prints without fuss, `nn` trains small neural networks (`examples/xor.gold` is a complete tour), and `window` opens real windows on Windows (`examples/gui_widgets.gold`). Browse the catalog, pick one function, and write a ten-line program around it.

## Try it

- Print `math.variance_f64(values)` and `math.stddev_f64(values)` for the Lesson 6 array; guess before running.
- Extend the JSON program: build a document with a nested array and read back `$.items[1]` with `json.get_str`.
- Write three lines with `file.write_lines`, read them back, and print only the middle one. Then delete the scratch file.
- Time a loop of your choosing 100 times larger and print the real
  `elapsed` value. How small is it?

Next: [Lesson 7 — build something](07-build-something.md).
