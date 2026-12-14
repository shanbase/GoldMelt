#!/usr/bin/env python3
"""Build and compare the Gold and Rust benchmark pairs in BenchTest/.

Each benchmark program prints exactly one line:

    <name> checksum=<i64> elapsed=<seconds with 6 decimal places>

The runner builds both sides (unless --skip-build is given), runs
each pair --reps times, verifies that the Gold and Rust checksums
match exactly, averages the self-reported elapsed times, and prints
a comparison table plus the geometric mean speedup. It exits 1 if
any checksum differs or any program cannot be built or run.
Standard library only.
"""

import argparse
import math
import re
import shutil
import subprocess
import sys
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
BENCH = ROOT / "BenchTest"
BUILD = BENCH / "build"
NAMES = ["fib", "count", "bubble", "matmul", "sieve", "mandel", "tokens"]
LINE = re.compile(r"^(\S+) checksum=(-?\d+) elapsed=(\d+\.\d{6})$")


def fail(message) -> NoReturn:
    print("FAIL: " + message, file=sys.stderr)
    raise SystemExit(1)


def exe_suffix():
    return ".exe" if sys.platform == "win32" else ""


def find_melt():
    local = ROOT / "target" / "release" / ("melt.exe" if exe_suffix() else "melt")
    if local.is_file():
        return str(local)
    found = shutil.which("melt")
    if not found:
        fail("melt not found - build it with `cargo build --release -p melt` "
             "or put melt on PATH")
    return found


def run_checked(command):
    print("+ " + " ".join(command), flush=True)
    try:
        subprocess.run(command, cwd=str(ROOT), check=True)
    except subprocess.CalledProcessError as error:
        fail("command failed with exit code {}) : {}".format(
            error.returncode, " ".join(command)))
    except OSError as error:
        fail("could not run {}: {}".format(command[0], error))


def gold_exe(name):
    return BUILD / "gold" / (name + exe_suffix())


def rust_exe(name):
    return BUILD / "rust" / (name + exe_suffix())


def build_pair(name, melt, rustc):
    gold_exe(name).parent.mkdir(parents=True, exist_ok=True)
    rust_exe(name).parent.mkdir(parents=True, exist_ok=True)
    run_checked([melt, "build", "--release",
                 str(BENCH / "gold" / (name + ".gold")),
                 "-o", str(gold_exe(name))])
    run_checked([rustc, "-O",
                 str(BENCH / "rust" / (name + ".rs")),
                 "-o", str(rust_exe(name))])


def collect(executable, expected_name):
    try:
        completed = subprocess.run(
            [str(executable)], cwd=str(ROOT), check=True,
            capture_output=True, text=True, timeout=600)
    except subprocess.CalledProcessError as error:
        fail("{} exited with code {}".format(executable, error.returncode))
    except OSError as error:
        fail("could not run {}: {}".format(executable, error))
    lines = [line.strip() for line in completed.stdout.splitlines() if line.strip()]
    if len(lines) != 1:
        fail("{} printed {} non-empty lines, expected exactly 1: {!r}".format(
            executable, len(lines), completed.stdout))
    match = LINE.match(lines[0])
    if not match or match.group(1) != expected_name:
        fail("{} output does not match '<name> checksum=<i64> "
             "elapsed=<seconds>': {!r}".format(executable, lines[0]))
    return int(match.group(2)), float(match.group(3))


def average(values):
    return sum(values) / len(values)


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="Build, run, and compare the BenchTest Gold/Rust pairs.")
    parser.add_argument("--reps", type=int, default=5,
                        help="runs per program (default: 5)")
    parser.add_argument("--only", default=None,
                        help="comma-separated benchmark names to run "
                             "(default: all of {})".format(", ".join(NAMES)))
    parser.add_argument("--skip-build", action="store_true",
                        help="reuse existing binaries under BenchTest/build/")
    args = parser.parse_args(argv)

    if args.reps < 1:
        parser.error("--reps must be at least 1")
    if args.only:
        names = [part.strip() for part in args.only.split(",") if part.strip()]
        unknown = [name for name in names if name not in NAMES]
        if unknown:
            parser.error("unknown benchmark(s): {} (choose from {})".format(
                ", ".join(unknown), ", ".join(NAMES)))
    else:
        names = list(NAMES)

    melt = find_melt()
    rustc = shutil.which("rustc")
    if not rustc:
        fail("rustc not found on PATH")

    if args.skip_build:
        for name in names:
            for executable in (gold_exe(name), rust_exe(name)):
                if not executable.is_file():
                    fail("{} is missing; build first (drop --skip-build)".format(
                        executable))
    else:
        for name in names:
            build_pair(name, melt, rustc)

    print()
    print("benchmark     gold s      rust s   speedup")
    ratios = []
    for name in names:
        gold_runs = [collect(gold_exe(name), name) for _ in range(args.reps)]
        rust_runs = [collect(rust_exe(name), name) for _ in range(args.reps)]
        gold_checksums = {checksum for checksum, _ in gold_runs}
        rust_checksums = {checksum for checksum, _ in rust_runs}
        if len(gold_checksums) != 1 or len(rust_checksums) != 1:
            fail("{} checksums vary between reps: gold={}, rust={}".format(
                name, sorted(gold_checksums), sorted(rust_checksums)))
        gold_checksum = gold_checksums.pop()
        rust_checksum = rust_checksums.pop()
        if gold_checksum != rust_checksum:
            fail("{} checksum mismatch: gold={}, rust={}".format(
                name, gold_checksum, rust_checksum))
        gold_avg = average([elapsed for _, elapsed in gold_runs])
        rust_avg = average([elapsed for _, elapsed in rust_runs])
        if gold_avg == rust_avg:
            speedup_text = "1.000x tie"
        elif gold_avg < rust_avg:
            speedup_text = "{:.3f}x Gold".format(rust_avg / gold_avg)
        else:
            speedup_text = "{:.3f}x Rust".format(gold_avg / rust_avg)
        # Gold time / Rust time per benchmark; > 1 means Rust was faster.
        ratios.append(gold_avg / rust_avg if rust_avg > 0 else 1.0)
        print("{:<12} {:>10.6f}  {:>10.6f}   {}".format(
            name, gold_avg, rust_avg, speedup_text))

    geomean = math.exp(sum(math.log(ratio) for ratio in ratios) / len(ratios))
    if geomean > 1.0:
        overall = "Rust faster overall"
    elif geomean < 1.0:
        overall = "Gold faster overall"
    else:
        overall = "even overall"
    print("Geometric mean speedup: {:.3f}x (Gold time / Rust time "
          "per benchmark, averaged geometrically; {})".format(geomean, overall))
    print("Correctness: Gold and Rust checksums match for every benchmark.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
