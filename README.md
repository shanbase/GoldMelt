# Gold and Melt

Gold is an indentation-based, statically typed programming language. Melt is its compiler. Melt checks Gold source, lowers it to LLVM IR, and invokes Clang to produce a native executable. The executable does not need Melt or a Gold runtime to run.

The preferred source extension is `.gold`. Existing `.gld` files remain supported. Packages come in two flavors: Gold packages (compiled from source with the program) and Rust packages (compiled to a static library and linked in). The first-party standard library is written in Rust.

## Quick start

Requirements for building Melt are Rust stable (edition 2024) and LLVM/Clang 16 or newer. Clang is only needed when Melt builds a native executable. Melt searches `MELT_CLANG`, `PATH`, and common install locations, then offers to install Clang with the available system package manager if needed.

```powershell
cargo build --release -p melt
melt init hello-project
cd hello-project
melt run
```

Or compile a standalone file:

```powershell
melt check examples/hello.gold
melt build examples/hello.gold
melt run examples/hello.gold
melt run .melt/build/hello.exe
```

`melt build` prints module loading, type checking, LLVM generation, Clang version, elapsed time, and the executable and LLVM IR paths. Add `--release` for Clang's `-O2` optimization. Use `-o PATH` to choose the executable path.

## Gold project and packages

`melt init` creates `Gold.toml` and `src/main.gold`. `melt build`, `melt check`, and `melt run` without a source argument use the manifest entry point.

```toml
[package]
name = "demo"
version = "0.1.0"
entry = "src/main.gold"

[dependencies]
my_math = { path = "../my-math" }
```

Add a local package using `melt add NAME --path PATH`. A Gold package directory contains `Gold.toml` and `src/lib.gold`; a Rust package contains `Gold.toml` with a `[native]` table and `src/lib.rs`. Dependencies can themselves import other packages declared in their manifest. Paths are relative to the manifest that declares them. Package functions are linked into the consuming program; no package runtime is needed.

```gold
import math
import text

fn main():
    distance: i64 = math.abs_i64(-12)
    print(distance)
    print(math.mean2(10.0, 14.0))
```

The compiler includes `math`, `text`, `nn`, `file`, `time`, `term`, and `window` as first-party packages, implemented in Rust under [`packages/`](packages/). They can be imported without adding a dependency; their APIs are in [the package catalog](docs/packages.md). The legacy `g*` names (`gmath`, `gwindow`, ...) remain as aliases with their original function sets. On Windows, `window` opens native windows with canvas drawing and label/button/entry widgets plus message dialogs; on other systems it uses the terminal. External packages come from local paths (`melt add`) or from the Forge Registry: `forge install window` downloads the package into the project's `forge_package/` directory, records it in `Gold.toml` and `forge.lock`, and Melt compiles it with the program. See [Forge](forge.md).

## Language

Gold currently supports `i64`, `f64`, `bool`, `str`, `unit`, and mutable arrays of those value types except `unit`; typed and inferred mutable local variables; array indexing and bounds checks; assignments; functions and recursive calls; explicit numeric conversions; arithmetic and comparisons; `and`, `or`, and `not`; `if`/`else`; `while`; half-open integer `for value in start..end` loops; calls; `return`; and `print`. Strings support `+`, `==`, and `!=` in addition to `\\n`, `\\r`, `\\t`, `\\\\`, and `\\"` escapes.

```gold
fn sum_to(limit: i64) -> i64:
    total: i64 = 0
    for value in 0..limit:
        total = total + value
    return total

fn main():
    message: str = "sum=" + " ready"
    print(message)
    print(sum_to(5))
    values: [i64] = [2, 4, 6]
    print(values[1])
```

The language and command references describe the supported behavior in detail. Structs, generics, references, asynchronous code, arbitrary C libraries, and a full graphical widget/event toolkit are not implemented yet. Managed strings and arrays follow compile-time ownership with `clone` for explicit copies; see the [memory model](docs/memory-model.md). `break`/`continue` are supported in loops. `gterm` provides terminal output helpers.

## Build in GitHub Actions

To compile without a local Rust or Clang setup, commit a `.gold` or `.gld` file to this repository. Open **Actions → Compile Gold program → Run workflow**, choose the branch and source path (for example, `examples/expanded.gold`). The workflow builds and runs the program on Windows and Linux. The regular CI workflow also checks formatting and lint, runs compiler tests, and compiles/runs package examples on both platforms.

## Documentation

- [Getting started and CLI reference](docs/getting-started.md)
- [Full Melt command reference](docs/cli.md)
- [Gold language reference](docs/language-spec.md)
- [Package catalog and API](docs/packages.md)
- [Create and publish a Gold package](docs/package-authoring.md)
- [Forge package manager](docs/forge.md)
- [Compiler architecture](docs/compiler-architecture.md)
- [Memory behavior](docs/memory-model.md)
- [Implementation plan](Plan.md)
