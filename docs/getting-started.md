# Getting started

Install Rust stable and LLVM/Clang 16 or newer. From the repository root, build Melt with `cargo build --release -p melt`. Then run `melt run examples/hello.gld`. The `melt check FILE` command validates source without linking. For another Clang installation, set `MELT_CLANG` to its executable path.

GitHub Actions verifies Linux and Windows builds, Rust checks, and native compilation and execution of the example programs.
