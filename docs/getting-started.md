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

Builds print one `Compiling <package>` line per compiled unit (dependencies first, main last) and a final `Finished in <time>s`, all on stderr so `melt run` leaves the program's stdout clean.

## Add and use a package

```sh
melt add ../geom
```

The package must contain a `Gold.toml` manifest and `src/lib.gold`. Melt uses its manifest name as the import name and records a relative dependency path in the current project's manifest. Use `melt add ../geom --as geom` to select a different import name. Import functions with `import geom` and call `geom.function(...)`. See [package authoring](package-authoring.md) for the complete layout and rules. Bundled packages such as `math`, `text`, `time`, and `nn` are available without `melt add` (the legacy `g*` names remain as aliases).

For registry packages, use [Forge](forge.md): `forge install window` downloads the package into the project's `forge_package/` directory, records a version dependency in `Gold.toml` and a checksum in `forge.lock`, and `melt run` / `melt build` compile it with the program.

## GitHub Actions

To compile on GitHub-hosted Windows and Linux runners, push your source file to this repository. Open **Actions → Compile Gold program → Run workflow**, select the branch, and enter its path, such as `examples/expanded.gold`. That workflow builds and runs the native program on both systems. Compiler CI also checks formatting, lint, and package consumer examples.

Read [the Gold language reference](language-spec.md) for syntax and [the compiler architecture](compiler-architecture.md) for implementation details.
