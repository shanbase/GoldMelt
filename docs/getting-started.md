# Getting started with Gold and Melt

## Build Melt

Install Rust stable and LLVM/Clang 16 or newer, then build the compiler:

```sh
cargo build --release -p melt
```

Clang is required to produce native executables, not to run them. Melt searches `MELT_CLANG`, `PATH`, and common installation directories. If Clang is missing, Melt offers to install it through a system package manager. Set `MELT_CLANG` to the compiler executable to select a particular installation.

## Create and run a project

```sh
melt init hello
cd hello
melt run
```

`melt init` creates `Gold.toml` and `src/main.gold`. Melt discovers the nearest manifest by walking up from the current directory. `melt build`, `melt check`, and `melt run` without a source argument use its `package.entry` path.

Standalone source files are also supported:

```sh
melt check examples/hello.gold
melt build examples/hello.gold
melt build examples/hello.gold --release --output dist/hello
melt run examples/hello.gold
melt run .melt/build/hello.exe
melt clean
```

The compiler accepts `.gold` and legacy `.gld` files. `melt run` compiles a Gold source file and executes it; if given a path that is not a Gold source extension, it executes that existing native program directly.

## Build output

Builds report module loading, type checking, LLVM IR generation, Clang version, elapsed time, executable location, and LLVM IR location. Clang diagnostics are printed when linking fails. `.melt/build/` contains generated build files and can be removed with `melt clean`.

## Add and use a package

```sh
melt add geom --path ../geom
```

The package must contain a `Gold.toml` manifest and `src/lib.gold`. Melt records a relative dependency path in the current project's manifest. Import its functions with `import geom` and call `geom.function(...)`. See [package authoring](package-authoring.md) for the complete layout and rules. Bundled packages such as `math`, `text`, `time`, and `nn` are available without `melt add` (the legacy `g*` names remain as aliases).

For packages from Git or a shared cache, use [Forge](forge.md): `forge install name --git URL` fetches into `~/.forge/packages`, and `forge add name` vendors it into the project and updates `Gold.toml`.

## GitHub Actions

To compile on GitHub-hosted Windows and Linux runners, push your source file to this repository. Open **Actions → Compile Gold program → Run workflow**, select the branch, and enter its path, such as `examples/expanded.gold`. That workflow builds and runs the native program on both systems. Compiler CI also checks formatting, lint, and package consumer examples.

Read [the Gold language reference](language-spec.md) for syntax and [the compiler architecture](compiler-architecture.md) for implementation details.
