# BenchTest

Language benchmarks split by language:

- `gold/` - Gold sources, built with `melt build --release`
- `rust/` - Rust sources, built with `rustc -O`
- `run_bench.py` - builds both sides, runs every pair, checks the
  checksums agree, and prints the comparison table
- `build/` - generated binaries (git-ignored; delete anytime)

## How to run

```sh
cargo build --release -p melt   # once, so the runner can find ../target/release/melt
python3 BenchTest/run_bench.py
python3 BenchTest/run_bench.py --reps 10 --only fib,mandel
python3 BenchTest/run_bench.py --skip-build   # reuse BenchTest/build/
```

The runner prefers `target/release/melt.exe` (or `target/release/melt`
off Windows) relative to the repository root and falls back to `melt`
on `PATH`. Gold programs are built to `BenchTest/build/gold/<name>.exe`
(`.exe` only on Windows) and Rust programs to `BenchTest/build/rust/`
with `rustc -O`. The runner exits 1 if any Gold/Rust checksum pair
differs.

## Output contract

Every benchmark program, in both languages, prints exactly one line
and nothing else:

```
<name> checksum=<i64> elapsed=<seconds with 6 decimal places>
```

Each program times only its own compute region (see the per-pair
notes below) with a monotonic clock - `time.now_seconds()` in Gold,
`std::time::Instant` in Rust - and stops the timer before printing.
The checksum is a deterministic function of the result, so equal
checksums across languages mean both programs computed the same
answer, not merely that they ran for a similar time.

## The pairs

All algorithms below are implemented identically in `gold/<name>.gold`
and `rust/<name>.rs`; only the size constants were normalized to a
single run per execution (the runner supplies the repetitions).

### `fib` - naive recursive Fibonacci

`fib(n) = fib(n-1) + fib(n-2)` with no memoization, `n = 40`.
Timed region: the single `fib(40)` call. Checksum: the result
itself (102334155). This measures raw call/recursion overhead.

### `count` - 1,000,000-iteration checksum loop

`acc = 1`; for `i` in `0..1000000`: `acc = (acc * 1103515245 + i) % 2147483647`.
Timed region: the loop only. Checksum: final `acc`. (An earlier
version printed every count inside the loop, which measured terminal
I/O instead of compute; it now accumulates checksum-only.)

### `bubble` - bubble sort of 5000 reverse-sorted values

Input `5000, 4999, ..., 1` is generated before the timer on both
sides (Gold fills a `new_i64(5000)` array; Rust collects the reversed
range). Timed region: the sort only. Checksum: position-weighted sum
`sum((k+1) * values[k])` computed after the timer stops, which also
verifies the final order because every weight depends on position.

### `matmul` - 500 x 500 i64 matrix multiplication

Flat row-major `C = A * B`, i-k-j loop order, with
`A[i] = (i*31+7) % 89` and `B[i] = (i*17+3) % 83`. Filling A/B and
zeroing C happen before the timer; the timed region is the matmul
only. Checksum: sum of all C elements.

### `sieve` - sieve of Eratosthenes to 10,000,000

Timed region: the whole `sieve()` call on both sides, including the
prime-table allocation and the final counting pass (the allocation
is inside the timed function in both implementations).
Checksum: `prime_count * 1000000007 + prime_sum` packs both results
into the single output value.

### `mandel` - Mandelbrot escape time, 640 x 400, max 200 iterations

For each pixel, `cx = -2.2 + 3.2 * (px / 639.0)` and
`cy = -1.2 + 2.4 * (py / 399.0)`; iterate `z = z*z + c` from `z = 0`
while the iteration count is below 200 and `zr*zr + zi*zi <= 4.0`.
Timed region: the whole pixel loop. Checksum: sum of all escape
counts. The coordinate mapping and each floating-point expression
are written in the same order in both files, so per-pixel iteration
counts match exactly.

### `tokens` - split and hash a paragraph, 200 repetitions

Both files embed the same 202-word paragraph (plain ASCII letters,
spaces, and newlines only, byte-identical in the two sources). Each
repetition splits it into words and hashes every word with
`h = 0`; for each byte `b`: `h = (h * 31 + b) % 1000000007`.
Timed region: all 200 split+hash repetitions (the paragraph literal
is compile-time setup). Checksum: sum of all word hashes.
Word definition: a maximal run separated by ASCII whitespace
(space, tab, newline, carriage return). Gold uses
`text.split_words`; Rust uses `split_whitespace`, which returns the
same words here because the paragraph contains only ASCII spaces
and newlines as separators (Rust's splitter is Unicode-aware in
general, but there is nothing non-ASCII for it to disagree on).

## Recorded results

Measured 2026-12-14 with `python3 BenchTest/run_bench.py`
(defaults: 5 reps per program, averages shown). Speedup is the
slower average divided by the faster average, with the faster side
named. Checksums matched between Gold and Rust for every pair.

| Benchmark | Gold avg (s) | Rust avg (s) | Speedup | Checksum |
| --- | ---: | ---: | --- | ---: |
| fib | 0.406433 | 0.451129 | 1.110x Gold | 102334155 |
| count | 0.005732 | 0.005685 | 1.008x Rust | 434040106 |
| bubble | 0.021284 | 0.009934 | 2.142x Rust | 41679167500 |
| matmul | 0.120098 | 0.119139 | 1.008x Rust | 225498478360 |
| sieve | 0.099042 | 0.093431 | 1.060x Rust | 667782329646409 |
| mandel | 0.050297 | 0.050488 | 1.004x Gold | 11257618 |
| tokens | 0.008619 | 0.001203 | 7.163x Rust | 7506332581600 |

Geometric mean speedup: 1.470x (Gold time / Rust time per benchmark,
averaged geometrically; Rust faster overall).

Toolchain for this run:

- `melt 0.4.4`
- `rustc 1.100.1 (20ddd0171 2026-11-25)`
- `clang version 23.1.7 (https://github.com/llvm/llvm-project 6532c21545b74e8dbc62183785d397da73e2442e)`

Results are machine- and load-dependent; rerun the script to compare
on another system. Programs time themselves, so process startup and
printing are excluded on both sides.

## Removed benchmarks

The old Gold-only `json_bench` benchmark (JSON pretty/compact
timing inside Gold) was removed: it had no comparable Rust pair
measuring the same unit of work, so it could not produce a checksum
pair or a speedup. Its `Gold.toml` manifest went with it, as did the
superseded single-purpose runners `run_fib.py` and `run_sieve.py`
(replaced by `run_bench.py`) and the stale committed build artifacts
(`*.exe`, `*.pdb`); fresh binaries now land in the git-ignored
`build/` directory.
