#!/usr/bin/env python3
"""Build and compare the Gold and Rust recursive Fibonacci benchmarks."""

from pathlib import Path
import shutil
import subprocess
import sys


ROOT = Path(__file__).resolve().parent.parent
BENCH = ROOT / "BenchTest"
INPUTS = range(30, 41, 2)
REPS = 5
EXPECTED = {
    30: 832040,
    32: 2178309,
    34: 5702887,
    36: 14930352,
    38: 39088169,
    40: 102334155,
}


def run(command):
    subprocess.run(command, cwd=ROOT, check=True)


def collect(executable):
    output = subprocess.check_output([str(executable)], cwd=ROOT, text=True)
    rows = {}
    for line in output.splitlines():
        n_text, result_text, seconds_text = line.split()
        n, result, seconds = int(n_text), int(result_text), float(seconds_text)
        rows.setdefault(n, []).append((result, seconds))
    for n in INPUTS:
        if n not in rows or len(rows[n]) != REPS:
            raise RuntimeError(f"{executable}: expected {REPS} runs for fib({n})")
        if any(result != EXPECTED[n] for result, _ in rows[n]):
            raise RuntimeError(f"{executable}: incorrect result for fib({n})")
    return rows


def main():
    local_melt = ROOT / "target" / "release" / ("melt.exe" if sys.platform == "win32" else "melt")
    melt = str(local_melt) if local_melt.is_file() else shutil.which("melt")
    rustc = shutil.which("rustc")
    if not melt or not rustc:
        raise SystemExit("Both melt and rustc must be available on PATH.")

    gold_exe = BENCH / "gold" / ("fib.exe" if sys.platform == "win32" else "fib")
    rust_exe = BENCH / "rust" / ("fib.exe" if sys.platform == "win32" else "fib")
    run([melt, "build", "--release", str(BENCH / "gold" / "fib.gold"), "-o", str(gold_exe)])
    run([rustc, "-O", str(BENCH / "rust" / "fib.rs"), "-o", str(rust_exe)])

    gold, rust = collect(gold_exe), collect(rust_exe)
    print("Input   Gold avg (s)   Rust avg (s)   Speedup")
    gold_means, rust_means = [], []
    for n in INPUTS:
        if [r for r, _ in gold[n]] != [r for r, _ in rust[n]]:
            raise RuntimeError(f"Gold and Rust results differ for fib({n})")
        gold_avg = sum(t for _, t in gold[n]) / REPS
        rust_avg = sum(t for _, t in rust[n]) / REPS
        gold_means.append(gold_avg)
        rust_means.append(rust_avg)
        ratio = max(gold_avg, rust_avg) / min(gold_avg, rust_avg)
        faster = "Rust" if rust_avg < gold_avg else "Gold"
        print(f"fib({n:<2}) {gold_avg:>12.6f}   {rust_avg:>12.6f}   {ratio:.3f}x {faster}")

    gold_overall = sum(gold_means) / len(gold_means)
    rust_overall = sum(rust_means) / len(rust_means)
    faster_avg, slower_avg = sorted((gold_overall, rust_overall))
    faster = "Gold" if gold_overall < rust_overall else "Rust"
    difference = (slower_avg - faster_avg) / slower_avg * 100
    print(f"Mean across inputs: Gold {gold_overall:.6f}s, Rust {rust_overall:.6f}s")
    print(f"{faster} used {difference:.2f}% less time on the mean ({slower_avg / faster_avg:.3f}x speedup).")
    print("Correctness: all five results per input match the expected Fibonacci value.")


if __name__ == "__main__":
    main()
