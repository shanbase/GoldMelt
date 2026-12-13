# Gold and Melt

Gold is an indentation-based, statically typed language. Melt is its Rust compiler. This repository contains the first compiler milestone: it parses and checks a documented Gold subset, lowers the typed program to LLVM IR, then invokes Clang to produce a native executable. The resulting program runs without Melt or an interpreter.

## Requirements

- Rust stable (edition 2024)
- LLVM with Clang 16 or newer. Melt searches `MELT_CLANG`, `PATH`, and standard install locations, then offers to install Clang with the available system package manager when it cannot find it.

Clang and LLVM are needed at build time. They are not runtime dependencies of generated programs. A native target linker and the platform C runtime are also needed. Automatic installation may prompt for permission through the system package manager. Set `MELT_CLANG` to a specific Clang executable to override detection.

## Compile a Gold file with GitHub Actions

To compile without installing Rust or Clang locally, commit your `.gld` source file to this repository. Open **Actions → Compile Gold program → Run workflow**, choose the branch containing the file, and enter its repository-relative path (for example, `examples/hello.gld`). The workflow builds and runs the program natively on Windows and Linux, showing its output in each job log. You can also request executable artifacts when repository Actions storage is available.

The workflow accepts committed `.gld` files inside the repository. It does not upload Melt itself; any uploaded executable is the compiled Gold program. The repository's Actions artifact storage is currently at quota, so leave **Upload the native executable as an Actions artifact** unchecked for now; the compile-and-run jobs still work.

## Build and use Melt

```sh
cargo build --release -p melt
melt build examples/hello.gld
melt run examples/arithmetic.gld
melt check examples/countdown.gld
melt clean
```

Melt writes LLVM IR and default executables under `.melt/build/`. Use `melt build FILE --release` to request Clang's `-O2` optimization, `-o PATH` to select an executable path, and `MELT_CLANG` to select a Clang driver.

## Current Gold language subset

Supported syntax includes functions with typed parameters, `i64`, `f64`, `bool`, `str`, and `unit`, typed or inferred local bindings, assignment, arithmetic, comparisons, boolean operators, function calls, `print`, `return`, `if`/`else`, and `while`. Blocks use consistent spaces for indentation. Strings support `\\n`, `\\r`, `\\t`, `\\\\`, and `\\"` escapes. `main` must have no parameters and return `unit`.

Example:

```python
fn add(a: i64, b: i64) -> i64:
    return a + b

fn main():
    result: i64 = add(10, 20)
    print(result)
```

Integer literals have type `i64`. Integer division is signed and truncates toward zero. `and` and `or` evaluate both operands. Variables are mutable in this milestone. Unsupported syntax and type errors are rejected.

## Safety and roadmap

This release does not implement ownership, borrowing, lifetimes, collections, structs, modules, generics, concurrency, or a standard library. Gold programs do not have a memory-safety guarantee yet. See [Plan.md](Plan.md), [the language specification](docs/language-spec.md), and [the compiler architecture](docs/compiler-architecture.md) for implemented behavior and planned work.

The GitHub Actions workflow installs Clang on Linux and Windows, builds the compiler, runs Rust formatting, lint, and unit checks, and compiles and executes Gold examples as native binaries.
