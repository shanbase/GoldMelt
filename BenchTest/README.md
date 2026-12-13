# BenchTest

Language benchmarks, split by language:

- `gold/` — Gold sources, built with `melt build --release`
- `rust/` — Rust sources, built with `rustc -O`

## `count` — loop to 1,000,000

Each program counts to one million with a serial multiply-add-mix per
iteration (chosen so LLVM cannot constant-fold the loop), printing every
count (`1` through `1000000`), times itself, and prints
`Finished in <seconds> seconds` plus a checksum.

Build and run:

```sh
melt build --release BenchTest/gold/count.gold -o BenchTest/gold/count.exe
rustc -O BenchTest/rust/count.rs -o BenchTest/rust/count.exe
./BenchTest/gold/count.exe
./BenchTest/rust/count.exe
```

Or directly with the improved runner:

```sh
melt run --release --quiet BenchTest/gold/count.gold
```

## `bubble` — bubble sort of 5,000 reverse-sorted values

Same algorithm in both languages; prints elapsed seconds and verifies
the array is sorted.

## `matmul` — CPU matrix multiplication

Flat row-major `i64` matrices, `C = A * B` with the i-k-j loop order.
Sizes 250/500/750/1000, five timed reps each; initialization and
checksumming are excluded from the measured time. Deterministic fill:
`A[i] = (i*31+7) % 89`, `B[i] = (i*17+3) % 83`.

```sh
melt build --release BenchTest/gold/matmul.gold -o BenchTest/gold/matmul.exe
rustc -O BenchTest/rust/matmul.rs -o BenchTest/rust/matmul.exe
./BenchTest/gold/matmul.exe
./BenchTest/rust/matmul.exe
```

## `fib` — naive recursive Fibonacci

`fib(n) = fib(n-1) + fib(n-2)`, no memoization. Inputs 30–40, five timed
reps each; only the `fib` call is timed. Measures raw call/recursion
overhead — both compilers lower i64 recursion to essentially the same
LLVM IR, so results are expected to be near parity.

```sh
melt build --release BenchTest/gold/fib.gold -o BenchTest/gold/fib.exe
rustc -O BenchTest/rust/fib.rs -o BenchTest/rust/fib.exe
./BenchTest/gold/fib.exe
./BenchTest/rust/fib.exe
```

To rebuild both programs, run all five repetitions per input, check each
answer, and print average timings and speedups:

```sh
python BenchTest/run_fib.py
```

The runner uses the release `melt` at `target/release` when present (otherwise
`melt` on `PATH`) and compiles Rust with `rustc -O`. Each program uses `i64`
and the monotonic high-resolution clock (`time.now_seconds()` in Gold and
`Instant` in Rust). Timer calls surround only `fib(n)`; output and startup are
outside the timed interval.

### Recorded run

Five runs per input, averaged. Times are seconds; speedup is the ratio of the
slower time to the faster time. Gold was faster in this run.

| Input | Gold avg (s) | Rust avg (s) | Speedup |
| --- | ---: | ---: | ---: |
| fib(30) | 0.003310 | 0.004093 | 1.237× Gold |
| fib(32) | 0.008736 | 0.009202 | 1.053× Gold |
| fib(34) | 0.022629 | 0.024011 | 1.061× Gold |
| fib(36) | 0.058633 | 0.062979 | 1.074× Gold |
| fib(38) | 0.153448 | 0.165717 | 1.080× Gold |
| fib(40) | 0.401038 | 0.435200 | 1.085× Gold |

Across the six input averages, Gold took 0.107966 s and Rust took 0.116867 s;
Gold used 7.62% less mean execution time than Rust (1.082× speedup). Runtime
grows exponentially:
each increase of two in `n` took about 2.6× as long in the larger cases, as
expected for naive recursive Fibonacci. All five results for every input
matched the known Fibonacci value in both implementations.

Recorded with Rust 1.100.1 and Clang 23.1.7 on Windows x86-64. Results are
machine- and load-dependent; rerun the script to compare on another system.
