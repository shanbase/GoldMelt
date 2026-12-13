# Melt compiler architecture

Melt is a Rust ahead-of-time compiler. Its pipeline resolves source files and path dependencies, lexes indentation-sensitive Gold, parses it into an AST, rewrites imported function names into unique symbols, checks names and types across the combined program, checks move/borrow ownership for managed values, emits textual LLVM IR, and invokes Clang to link a native executable together with a small deterministic memory runtime (`compiler/src/runtime/memory.c`). Frontend modules do not depend on LLVM APIs.

`.gold` is the preferred source suffix; `.gld` remains accepted. `Gold.toml` describes project entry points and local path dependencies. Imported package functions are compiled into the consumer binary. The first-party `gmath`, `gstats`, `gterm`, `gvec2`, `gunit`, `garray`, `gtime`, and `gwindow` package source is embedded into Melt and also kept in `packages/` for inspection and local use. `gwindow` maps a small documented intrinsic API to Windows `MessageBoxA`; other targets compile the same API to terminal I/O.

`melt check` stops after semantic analysis. `melt build` emits an executable and reports its stages and artifacts. `melt run` compiles and runs Gold source, or directly launches a non-Gold path as an executable. Generated IR and default executables are placed under `.melt/build/`.

Clang is a build-time tool, not a source-language interpreter or runtime. Opaque pointer IR requires Clang 16 or later. Cross compilation, target selection, object caching, a package registry, native FFI, and platform-specific packaging remain future work.
