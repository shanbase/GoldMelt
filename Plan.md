# Gold and Melt implementation plan

## Initial architecture

Melt is a Rust command line compiler with separate lexer, parser, AST, semantic analysis, diagnostics, and LLVM IR backend modules. The first release supports an intentionally small, documented Gold subset. It emits textual LLVM IR and invokes the system Clang driver to optimize, code-generate, and link native executables. Generated programs do not need Melt at runtime. Clang/LLVM is a build-time dependency.

The initial subset includes indentation-based functions, `main`, typed and inferred local bindings, `i64`, `f64`, `bool`, and `str`, arithmetic and comparisons, calls, `print`, `return`, `if`/`else`, and `while`. Unsupported constructs produce errors; ownership, borrowing, collections, imports, and concurrency remain future work and are not claimed as implemented.

## Decisions

- Keep the frontend independent of LLVM by lowering a typed AST through a small backend interface to LLVM IR.
- Pin Rust dependencies in `Cargo.lock`; use stable Rust and the Clang driver available on each supported build host.
- Use explicit type checking and source-spanned diagnostics before backend lowering.
- Prefer safe Rust and a small dependency set (`clap` for CLI parsing and `thiserror` for internal errors).
- Keep native output for the host platform. Cross compilation is deferred until target toolchains are provisioned and verified.

## Implementation order

1. Establish the Cargo workspace, repository metadata, project plan, and CI workflow.
2. Implement source spans, lexer, indentation tokens, AST, parser, and diagnostics.
3. Add name resolution and type checking for the documented subset.
4. Lower valid programs to LLVM IR and invoke Clang for `build` and `run`.
5. Add `check`, `version`, and help behavior, examples, and user documentation.
6. Use GitHub Actions on Linux and Windows to compile, lint, run unit tests, compile Gold examples to native executables, and execute those binaries.

## Verification strategy

GitHub Actions is the source of truth for builds and tests. The CI matrix installs Clang on Ubuntu and Windows, runs formatting and Clippy, runs Rust unit tests, builds the sample Gold programs, and checks their output. No local native compilation is required. Later work can add macOS and ARM runners when available.
