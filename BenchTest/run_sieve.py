#!/usr/bin/env python3
"""Build, benchmark, and validate the Gold and Rust sieve programs."""

from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
BENCH = ROOT / "BenchTest"
SIZES = [100_000, 1_000_000, 5_000_000, 10_000_000, 25_000_000, 50_000_000]
REPS = 5


def run(command):
    subprocess.run(command, cwd=ROOT, check=True)


def collect(executable):
    output = subprocess.check_output([str(executable)], cwd=ROOT, text=True)
    rows = {n: [] for n in SIZES}
    for line in output.splitlines():
        n, count, total, elapsed = line.split()
        rows[int(n)].append((int(count), int(total), float(elapsed)))
    if any(len(rows[n]) != REPS for n in SIZES):
        raise RuntimeError(f"{executable}: expected {REPS} runs per size")
    return rows


def main():
    melt_local = ROOT / "target" / "release" / ("melt.exe" if sys.platform == "win32" else "melt")
    melt = str(melt_local) if melt_local.is_file() else shutil.which("melt")
    rustc = shutil.which("rustc")
    if not melt or not rustc:
        raise SystemExit("Both melt and rustc must be available (build melt --release first).")

    gold_exe = BENCH / "gold" / ("sieve.exe" if sys.platform == "win32" else "sieve")
    rust_exe = BENCH / "rust" / ("sieve.exe" if sys.platform == "win32" else "sieve")
    run([melt, "build", "--release", str(BENCH / "gold" / "sieve.gold"), "-o", str(gold_exe)])
    run([rustc, "-O", str(BENCH / "rust" / "sieve.rs"), "-o", str(rust_exe)])

    gold, rust = collect(gold_exe), collect(rust_exe)
    print("N         Gold avg (s)   Rust avg (s)   Speedup")
    gold_avgs, rust_avgs = [], []
    for n in SIZES:
        gold_answers = [(count, total) for count, total, _ in gold[n]]
        rust_answers = [(count, total) for count, total, _ in rust[n]]
        if gold_answers != rust_answers:
            raise RuntimeError(f"Gold/Rust results differ at N={n}: {gold_answers} vs {rust_answers}")
        gold_avg = sum(t for _, _, t in gold[n]) / REPS
        rust_avg = sum(t for _, _, t in rust[n]) / REPS
        gold_avgs.append(gold_avg)
        rust_avgs.append(rust_avg)
        faster = "Gold" if gold_avg < rust_avg else "Rust"
        ratio = max(gold_avg, rust_avg) / min(gold_avg, rust_avg)
        count, total = gold_answers[0]
        print(f"{n:<9} {gold_avg:>12.6f}   {rust_avg:>12.6f}   {ratio:.3f}x {faster}")
        print(f"  primes={count}, sum={total}")

    gold_mean = sum(gold_avgs) / len(gold_avgs)
    rust_mean = sum(rust_avgs) / len(rust_avgs)
    quicker, slower = sorted((gold_mean, rust_mean))
    winner = "Gold" if gold_mean < rust_mean else "Rust"
    print(f"Mean of six per-size averages: Gold {gold_mean:.6f}s, Rust {rust_mean:.6f}s")
    print(f"{winner} used {(slower - quicker) / slower * 100:.2f}% less time ({slower / quicker:.3f}x).")
    print("Correctness: all repetitions returned identical counts and sums.")


if __name__ == "__main__":
    main()
