# Getting started with Gold and Melt

## Prerequisites

- **Rust stable** (edition 2024) — only to build Melt itself from source.
- **Clang 16 or newer** (part of LLVM) — required to produce native executables. `melt check` needs no Clang.
- **`rustc`** on PATH — required for native (Rust) packages, which includes the entire standard library.

On Windows you can skip all of this with the [setup package](windows-install.md), which installs Melt, Forge, Clang, and the VS Code extension.

## Build Melt

```sh
cargo build --release -p melt
```

This produces `target/release/melt.exe` and `target/release/forge.exe`. Put them on your PATH (or use the setup package's per-user install) so `melt` and `forge` resolve anywhere. Melt finds Clang via `MELT_CLANG`, then PATH, then common install locations, and can offer to install it with your system package manager (winget/Chocolatey on Windows, apt/dnf/pacman on Linux) when missing.

## Create and run a project

```sh
melt init hello
cd hello
melt run
```

`melt init` creates:

```
hello/
  melt.toml          the project manifest (name, version, entry, dependencies)
  src/
    main.gold        the entry point: def main(): ...
  .gitignore         covers .melt/ and forge_package/
```

From then on, the whole workflow is three commands with no file arguments:

```sh
melt check    # load + type-check only, no Clang needed
melt build    # produce .melt/build/main[.exe]
melt run      # compile if needed, then run
melt clean    # remove .melt/build/ (other .melt/ state is preserved)
```

Melt discovers the project by walking up from the current directory to the nearest `melt.toml` (legacy `Gold.toml` is accepted everywhere; if a directory has both, `melt.toml` wins). `package.entry` is relative to the manifest.

## Standalone files

Projects are optional. Any single `.gold` file (`.gld` is the legacy spelling) builds on its own:

```sh
melt build scratch.gold
melt run scratch.gold --release
melt run .melt/build/scratch.exe
```

`melt run` accepts a source file, a project entry point (no argument), or an existing native executable. Arguments for the program go after `--` and are forwarded verbatim:

```sh
melt run .melt/build/tool.exe -- --input data.txt --verbose
```

If the program exits non-zero, `melt run` prints `compiled program exited with status <n>` to stderr and exits with the same code, so scripts and CI see the real result. Build progress always goes to stderr, so captured stdout is only ever your program's output. `-q` silences progress entirely.

## Build output

```
[melt] hello 0.1.0
[melt] gathering 1 source file(s)
[melt] compiling hello
[melt] checked 1 function(s)
[melt] linking C:\...\hello\.melt\build\main.exe
[melt] done in 1.240s
```

- `--release` switches Clang to `-O2`; the default is `-O0 -g`.
- `-v` / `--verbose` adds `[melt:debug]` lines: load/check/codegen/link timings, the Clang version, and IR/native-library/executable paths.
- Unchanged native Rust packages are reused instead of recompiled.
- Everything generated lives in `.melt/build/`: the executable, `<stem>.ll` LLVM IR, per-program runtime C copies, a PDB on Windows, and `native/<pkg>/` static libraries.

## Packages

The standard library needs no setup — `import math`, `import json`, `import window`, and the rest just work in any file. See the [package catalog](packages.md).

Local packages attach by path; `melt add` reads the import name from the package's own manifest:

```sh
melt add ../geom                 # import name from ../geom's manifest
melt add ../geom --as geometry   # choose the import name
melt add geom --path ../geom     # explicit legacy form, still supported
```

A Gold package is a directory with a manifest (`melt.toml` or `Gold.toml`) and `src/lib.gold`; a Rust package adds `[native]` tables and `src/lib.rs`. Dependencies are declared per-package in each manifest's `[dependencies]`, with paths relative to the manifest that declares them. Details in [package authoring](package-authoring.md).

Registry packages come from [Forge](forge.md):

```sh
forge install window     # into ./forge_package/window, version dep + forge.lock
forge install window --user   # shared per-user store (~/.gold), usable by every project
```

## Editor setup

The [VS Code extension](../vscode-gold/README.md) provides syntax highlighting and IntelliSense backed by the compiler itself (`melt lsp`): completions, hover, signature help, go-to-definition, document symbols, and live diagnostics from `melt check`, including unsaved contents. Everything runs locally.

## GitHub Actions without a local toolchain

Push a Gold file to this repository, then open **Actions → Compile Gold program → Run workflow** and pick the file (default: `examples/expanded.gold`). It builds and runs the program on Windows and Linux runners. The regular CI workflow additionally checks formatting, lint, and the full test suite.

Next: the [language reference](language-spec.md) for the language itself, or [compiler architecture](compiler-architecture.md) if you're extending Melt.
