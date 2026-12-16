# Gold and Melt implementation plan

## 0.5.0 release

- Melt and Forge version 0.5.0 (compiler crate only; installer/extension versions unchanged).
- Local source-path resolution for `melt build`/`run`/`check`: exact path first, then extensionless `.gold`/`.gld` and `gold/`/`src/`/`examples/` local lookups. Local filesystem only.
- Friendly syntax (additive, backward compatible): `int`/`float`/`string` type aliases, multi-argument statement `print`, and inclusive `for v in a..=b:` ranges.
- Modularization (no behavior change): `cli.rs` holds the melt CLI with `main.rs` as a shim; Forge lives in `forge/` (`mod`/`registry`/`install`/`lock`) with `bin/forge.rs` as a shim.
- Versioned build output: artifacts live in `.melt/build/<name>-<version>/` (source stem for standalone files), so multiple versions coexist; `melt clean` removes all of `.melt/build/`.
- Language additions: bitwise operators, hex literals, leading-dot floats, string ordering, and `arg_count()`/`arg_at()`/`exit()` builtins.
- Packages: additions across all eight native packages (0.3.0, `json` 0.5.0), four new pure-Gold packages (`csv`, `calendar`, `hash`, `fmt`, 0.1.0), and a `README.md` + `learn/` + `doc/API.md` for every package, mirrored in the Forge registry. Includes a use-after-free fix in `file.read_lines`.

## 0.4.4 release

- Project builds from the manifest alone: `melt.toml` is the preferred manifest (`melt init` creates it, `Gold.toml` still accepted), so plain `melt build` needs no source argument; explicit `melt build file.gold` keeps working for ad-hoc files.
- Melt-voice build logging (`[melt]` gathering/compiling/checked/linking/done phase lines, `[melt:debug]` timings under `-v`).
- Additive package improvements across file/time/term/text/math/json/nn (new names only).

## 0.4.3 release

- Ship `melt lsp` and the languageclient-based VS Code extension.
- Fix GUI canvas rendering (screen-DC bitmap, explicit text length, invalidate on present) and add window file dialogs (window 0.2.0, comdlg32 linked).
- Keep all build artifacts under `.melt/build/`; `melt clean` removes only that subdirectory and preserves other `.melt/` state.

## 0.4.2 release

- Prioritize the active GoldMelt installation on `PATH` so `melt --version` resolves to the installed release even when older Melt copies remain.

## 0.4.1 release

- Make the Windows setup offer an authenticated LLVM/Clang installation by default so new users can build native Gold programs immediately.
- Keep LLVM optional for existing toolchain users, skip it when Clang is found, and preserve per-user installation for Gold and Melt.

## 0.4.0 release

- Prefer Python-style `def` declarations and `True`/`False` literals while keeping the earlier spellings compatible.
- Short-circuit boolean `and` and `or` expressions.
- Add local packages by path and optionally share Forge packages from a per-user store.
- Ship local VS Code IntelliSense and a Windows setup package for Melt, Forge, and the extension.
- Update the examples and user guides to the current syntax and install paths.

## Architecture

Melt is a Rust command line compiler with a lexer, parser, AST, semantic analysis, diagnostics, and LLVM IR backend. It invokes Clang to link native programs; generated executables do not need Melt at runtime. Clang/LLVM is a build-time dependency.

The initial language milestone supports indentation-based functions, `main`, typed and inferred local bindings, `i64`, `f64`, `bool`, `str`, arithmetic and comparisons, calls, `print`, `return`, `if`/`else`, and `while`. Unsupported constructs must produce source-located diagnostics.

## Decisions

- Keep the frontend independent of LLVM by lowering a typed AST to textual LLVM IR.
- Pin Rust dependencies in `Cargo.lock`; use stable Rust and the Clang driver available on each supported build host.
- Run explicit type checking and source-spanned diagnostics before backend lowering.
- Prefer safe Rust and a small dependency set.
- Keep native output for the host platform. Cross compilation is deferred until target toolchains are provisioned and verified.

## Gold language and package milestone

1. Accept `.gold` as the preferred source extension while retaining `.gld` for existing projects. Reject unsupported source extensions with an actionable message.
2. Add `Gold.toml` project manifests, `melt init`, and local path dependencies through `melt add`. A dependency is a Gold package with `Gold.toml` and `src/lib.gold`; package code is type-checked and compiled into the consuming executable.
3. Add `import package` and qualified calls (`package.function(...)`), recursive dependency loading, duplicate/cycle/path validation, and diagnostics that identify imported files.
4. Ship first-party Gold packages as source code and document every exported function. Begin with math, statistics, and terminal utilities. A native graphical window toolkit needs its own cross-platform backend milestone; it must not be presented as implemented before it exists.
5. Improve build output with explicit phases, source/function counts, Clang identification, elapsed time, and compiler warnings/errors. Add complete user, language, CLI, and package-author documentation.

Existing `melt build FILE` and `melt run FILE` stay valid for standalone programs. Project commands use the manifest entry point when no source is supplied.

## Implementation order

1. Establish the Cargo workspace, repository metadata, project plan, and CI workflow.
2. Implement source spans, lexer, indentation tokens, AST, parser, and diagnostics.
3. Add name resolution and type checking for the documented subset.
4. Lower valid programs to LLVM IR and invoke Clang for `build` and `run`.
5. Add `check`, version/help behavior, examples, and user documentation.
6. Use GitHub Actions on Linux and Windows to compile, lint, run unit/integration checks, compile Gold examples, and execute native binaries.
7. Implement `.gold` source handling, package manifests and dependency resolution, first-party packages, and phase-based build reports. Extend the workflow to compile package consumers on both platforms.

## Verification strategy

GitHub Actions is the verification authority for compiler builds. The CI matrix installs Clang on Ubuntu and Windows, runs formatting and Clippy, runs Rust tests, builds sample Gold programs, and checks their output. Package fixtures must cover a standalone `.gold` file, legacy `.gld`, local package dependencies, invalid imports, and readable compiler diagnostics. No local native compilation is required.
