# Melt compiler architecture

Melt is a Rust ahead-of-time compiler. Its pipeline is source loading, custom lexing (including indentation), recursive-descent parsing into a Gold AST, name and type checking, LLVM IR generation, and native linking through the Clang driver. The frontend modules do not depend on LLVM APIs. The backend emits textual LLVM IR, which Clang's LLVM toolchain optimizes and lowers for the host platform.

The initial compiler accepts one `.gld` file and produces one native executable. `melt check` stops after semantic analysis; `melt build` emits an executable; `melt run` builds and launches that executable. Generated IR and outputs are placed under `.melt/build/` by default.

Clang is a build-time tool, not a source-language implementation or runtime interpreter. Cross compilation, target selection, object caching, separate IR optimization passes, and platform-specific packaging remain future work. LLVM IR uses opaque pointers, so Clang 16 or later is required.
