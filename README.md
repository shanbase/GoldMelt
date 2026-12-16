# Gold and Melt

Gold is an indentation-based, statically typed programming language. Melt is its compiler: it checks Gold source, lowers it to LLVM IR, and invokes Clang to produce a native executable that needs no Gold runtime to run.

```gold
def sum_to(limit: i64) -> i64:
    total: i64 = 0
    for value in 0..limit:
        total = total + value
    return total

def main():
    print("sum=" + to_str(sum_to(5)))
```

## Quick start

You need Rust (stable, edition 2024) to build Melt itself, and Clang 16 or newer (LLVM) to build Gold programs. Native Rust packages — including the whole standard library — also need `rustc` on PATH.

```sh
cargo build --release -p melt
melt init hello
cd hello
melt run
```

Or compile a single file, no project needed:

```sh
melt check examples/hello.gold
melt build examples/hello.gold
melt run examples/hello.gold
melt run .melt/build/hello/hello.exe
```

On Windows, the [GoldMelt setup](docs/windows-install.md) installs `melt` and `forge` per-user, puts them first on your PATH, and can install Clang and the VS Code extension for you.

## Projects

`melt init` creates a `melt.toml` manifest (legacy `Gold.toml` is still accepted everywhere), `src/main.gold`, and a `.gitignore`. The manifest is the whole project description:

```toml
[package]
name = "hello"
version = "0.1.0"
entry = "src/main.gold"

[dependencies]
geom = { path = "../geom" }
window = { version = "0.2.0" }
```

`melt build`, `melt run`, and `melt check` with no source argument use the nearest manifest's entry point, so a project build is always just `melt build`. Explicit files still work for ad-hoc programs: `melt build scratch.gold`.

Builds speak in Melt's own voice on stderr (your program's stdout stays clean):

```
[melt] goldnote 0.1.0
[melt] gathering 3 source file(s)
[melt] compiling window
[melt] compiling goldnote
[melt] checked 103 function(s)
[melt] linking C:\...\GoldNote\.melt\build\main.exe
[melt] done in 3.172s
```

Artifacts (executable, LLVM IR, runtime copies, native libraries) always land in `.melt/build/<name>-<version>/` — one folder per project version, so bumping the version never overwrites the previous build. `melt clean` removes all of `.melt/build/`; `.melt/` itself is Melt's per-project state folder and is preserved. `-q` silences the log, `-v` adds `[melt:debug]` phase timings and artifact paths, `--release` switches Clang from `-O0 -g` to `-O2`.

## Language in brief

Types are `i64`, `f64`, `bool`, `str`, `unit`, and mutable arrays of the scalar/string types. There are no implicit conversions (`to_i64`/`to_f64` are explicit), no structs or generics, and no top-level statements — a file is imports followed by functions. `def` is the canonical spelling (legacy `fn` works), locals need no marker or a `let`, and `and`/`or` short-circuit.

Strings and arrays are heap values with compile-time ownership: storing a value moves it, call arguments borrow it, and `clone()` makes an explicit copy. The checker rejects use-after-move and double-free before any code is generated.

```gold
import math

def main():
    scores: [f64] = new_f64(3)
    scores[0] = math.mean2(2.0, 4.0)
    print(scores[0])
    print("ready")
```

Full rules: [language reference](docs/language-spec.md) and [memory model](docs/memory-model.md).

## Packages

The standard library is eight Rust packages — `math`, `text`, `json`, `nn`, `file`, `time`, `term`, `window` — embedded in Melt, so `import math` needs no installation. Legacy `g*` names (`gmath`, `gtext`, ...) keep their original function sets. Real windows exist on Windows; other platforms get terminal fallbacks. The full catalog is in [docs/packages.md](docs/packages.md).

Third-party and pinned packages come from the [Forge registry](https://github.com/shanbase/forge-registry): `forge install <name>` drops the package into `forge_package/`, records a checksum in `forge.lock`, and adds a version dependency to your manifest. Local packages attach with `melt add <dir>`. See [Forge](docs/forge.md) and [package authoring](docs/package-authoring.md).

## Tooling

- **VS Code**: syntax highlighting plus a local language server (`melt lsp`) for completions, hover, signature help, go-to-definition, outline, and live diagnostics. See [vscode-gold/README.md](vscode-gold/README.md).
- **Benchmarks**: Gold-vs-Rust comparisons with one runner live in [BenchTest/](BenchTest/README.md).
- **Examples**: a guided tour in [examples/README.md](examples/README.md).

## Documentation

| Guide | What it covers |
| --- | --- |
| [Getting started](docs/getting-started.md) | Build Melt, create and run projects, packages, editor setup |
| [Learn series](docs/learn/README.md) | Beginner lessons: values, functions, loops, text, ownership, packages, and a capstone |
| [Language reference](docs/language-spec.md) | Syntax, types, operators, builtins, diagnostics |
| [Memory model](docs/memory-model.md) | Ownership, moves, borrows, deterministic cleanup |
| [Memory safety](docs/memory-safety.md) | A worked safe/unsafe editor pair with real compiler logs |
| [Package catalog](docs/packages.md) | Every standard-library function, by package |
| [CLI reference](docs/cli.md) | Every `melt` and `forge` command and flag |
| [Forge](docs/forge.md) | Registry installs, lockfiles, the user package store |
| [Package authoring](docs/package-authoring.md) | Gold and Rust packages, the native ABI, publishing |
| [Compiler architecture](docs/compiler-architecture.md) | Pipeline and module map for Melt itself |
| [Windows install](docs/windows-install.md) | Setup package, portable build, LLVM |

## Building Melt from source

```sh
cargo build --release -p melt   # produces target/release/melt.exe and forge.exe
cargo test -p melt              # native integration tests (compile + run real programs)
cargo clippy --workspace --all-targets -- -D warnings
```

CI gates on formatting, clippy, the release build, and the test suite on Ubuntu and Windows. To compile a Gold file without a local toolchain, use the **Compile Gold program** workflow in GitHub Actions.

License: MIT.
