# Create a Gold package

Melt compiles Gold packages from source into the consuming executable. A package does not need a runtime or a native build step. Packages can also be implemented in **Rust** — see [Rust (native) packages](#rust-native-packages) below.

## Package layout

Create this structure:

```text
my-math/
├── Gold.toml
└── src/
    └── lib.gold
```

`Gold.toml` declares the package name and version. A package entry is always `src/lib.gold`:

```toml
[package]
name = "my_math"
version = "0.1.0"
entry = "src/lib.gold"

[dependencies]
```

Write ordinary Gold functions in `src/lib.gold`:

```gold
def square(value: i64) -> i64:
    return value * value

def cube(value: i64) -> i64:
    return value * value * value
```

Package functions cannot define `main`. All functions are public. Each source file may import another package declared in the same package's `[dependencies]` table. A package can also be split into sibling modules such as `src/helpers.gold` and imported with `import helpers` from `src/lib.gold`.

## Use a local package

From a Gold project directory, add the package by path:

```sh
melt add ../my-math
```

Melt reads the package name from its `Gold.toml`, checks that it contains `src/lib.gold` (or a native source), and records a path relative to the consuming `Gold.toml`:

```toml
[dependencies]
my_math = { path = "../my-math" }
```

If you want a different import name, pass `--as`. The explicit `--path` form is also available when you want to spell out the import name:

```sh
melt add ../my-math --as math
melt add math --path ../my-math
```

Import and call its functions using the name recorded in the dependency table:

```gold
import my_math as math

def main():
    print(math.square(7))
```

Run the normal project commands:

```sh
melt check
melt build
melt run
```

Melt recursively loads package dependencies, rejects import cycles and duplicate aliases, type-checks package functions with the consuming program, and compiles every imported Gold function to native code. Paths are relative to the manifest that declares them, so committing the package and project together keeps dependencies reproducible.

## Rust (native) packages

A package can instead be implemented in Rust when Gold's expressiveness is not enough (callbacks, real data structures, system APIs). The manifest gains a `[native]` table and one `[[native.function]]` entry per exported function:

```toml
[package]
name = "my_math"
version = "0.1.0"

[native]
language = "rust"
source = "src/lib.rs"        # optional; this is the default

[[native.function]]
name = "square"
params = ["i64"]
returns = "i64"

[[native.function]]
name = "greet"
params = ["str"]
returns = "str"
```

`melt build` compiles the Rust source to a static library (plain `rustc --crate-type=staticlib`, or `cargo build --release` when the package directory contains a `Cargo.toml`) and links it into the executable. `rustc` is auto-detected; override with `MELT_RUSTC` if needed.

### The ABI

Each `[[native.function]]` becomes an `extern "C"` export named `{import-name}__{function}` — the name used in `import`/`melt add`, not necessarily the manifest `name`. Supported Gold types map as follows:

| Gold type | Rust signature | Notes |
| --- | --- | --- |
| `i64` | `i64` | by value |
| `f64` | `f64` | by value |
| `bool` | `i64` | `0`/`1` at the boundary |
| `str` | `*const c_char` in, `*mut c_char` out | NUL-terminated UTF-8; allocate returns with the runtime's `__gold_str_alloc` |
| `[i64]`/`[f64]`/`[bool]`/`[str]` | `*mut u8` | Melt array layout: `[i64 count][ptr data][elements]` |
| `unit` (no `returns`) | `()` | |

Returning `str` or an array hands ownership to the caller exactly like a Gold `return`. Mutating an array parameter writes through to the caller's array (parameters are borrows).

Two runtime helpers make string/array returns easy — declare them in an `extern "C"` block:

```rust
extern "C" {
    fn __gold_str_alloc(size: i64) -> *mut c_char;
    fn __gold_array_new(count: i64, element_size: i64, fill_strings: i64) -> *mut u8;
    fn __gold_drop(value: *mut u8, kind: i64);
}
```

`__gold_array_new(count, element_size, fill_strings)`: element size is `8` for `i64`/`f64`/`str`, `1` for `bool`; `fill_strings=1` creates a `[str]` array. `__gold_drop(ptr, kind)` frees a managed value (`1` = str, `2..5` = the four array kinds) — call it on temporary arrays/strings you create but do not return.

See [`packages/math/src/lib.rs`](../packages/math/src/lib.rs) for a complete example, including the `{prefix}__{fn}` export pattern.

### Namespacing and `names`

By default every `[[native.function]]` is exposed under the package's import name. The optional `names` array restricts which import names see a function — the standard library uses it so merged packages keep their legacy signatures (for example `grand.fill_f64` is a 3-argument random fill while `gtensor.fill_f64` is a 2-argument constant fill).

## Supported dependency forms and limits

A dependency is either local — `{ path = "..." }`, resolved relative to the declaring manifest — or a registry version — `{ version = "0.1.0" }`, resolved from the project's `forge_package/<name>` directory (install it with `forge install <name>`; see [Forge](forge.md)). Gold packages must use syntax supported by the current Gold compiler; Rust packages need `rustc` (and `cargo` if they ship a `Cargo.toml`). See [the language reference](language-spec.md) for types and syntax.

## Publishing to the Forge Registry

The registry (<https://github.com/shanbase/forge-registry>) is an index, not a source host: it holds one `packages/<name>.toml` per package pointing at the author's own repository. To publish, keep your source in your own repo (a single package at the root, or in a subdirectory), make sure its `Gold.toml` carries the version you want to publish, and add the index file:

```toml
[package]
name = "my_lib"
version = "0.1.0"
repository = "https://github.com/example/my-lib"
description = "What it does"
```

Add `subdir = "path/in/repo"` when the package does not live at the repository root, and `ref = "v0.1.0"` to pin a git ref. For several published versions, replace `version`/`ref` with repeated `[[version]]` tables. Open a pull request against the registry repo; once merged, anyone can `forge install my_lib`.

Names beginning with `__gold_` are reserved for Melt's runtime. Rust packages may call the documented runtime helpers (`__gold_str_alloc`, `__gold_array_new`, `__gold_drop`, `__gold_read_file`, `__gold_write_file`, `__gold_append_file`, `__gold_rand_*`) and the `__gold_gui_*`/`__gold_window_*` GUI entry points, but should prefer the manifest-declared API for everything else.

## Package checklist

- Keep the import name and manifest package name descriptive and valid as Gold identifiers (letters, digits, and underscores).
- Include `Gold.toml` and `src/lib.gold` (Gold package) or `src/lib.rs` plus a `[native]` table (Rust package) in the package directory.
- Avoid defining `main`; leave program startup to the consumer.
- Declare every package dependency in the package's own `Gold.toml`.
- Include examples and API documentation with the package source.
- Compile and run a small consumer from another directory to verify the path and import work.
