# Getting started

Install Rust stable. From the repository root, build Melt with `cargo build --release -p melt`. Melt searches for LLVM/Clang 16 or newer when building a Gold program and attempts to install it with the available system package manager if it is missing. The package manager may request permission. Then run `melt run examples/hello.gld`. The `melt check FILE` command validates source without linking. To use a specific Clang installation, set `MELT_CLANG` to its executable path.

GitHub Actions verifies Linux and Windows builds, Rust checks, and native compilation and execution of the example programs.
