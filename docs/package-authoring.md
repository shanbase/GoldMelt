# Creating Gold packages

A package is a directory with a manifest — `melt.toml` (preferred) or
`Gold.toml` (legacy, still accepted everywhere). Melt compiles Gold
packages from source into the consuming executable: no package runtime, no
separate build step. Packages can also be implemented in Rust (below).

## Gold packages

```text
my-math/
  melt.toml
  src/
    lib.gold
```

```toml
[package]
name = "my_math"
version = "0.1.0"
entry = "src/lib.gold"

[dependencies]
```

```gold
def square(value: i64) -> i64:
    return value * value

def cube(value: i64) -> i64:
    return value * value * value
```

Rules:

- The entry point is always `src/lib.gold` (legacy `src/lib.gld` accepted).
- Package functions cannot define `main` (E0401). All functions are public.
- A package may import other packages declared in its own `[dependencies]`,
  and may split into sibling modules (`src/helpers.gold`, imported from
  `src/lib.gold` as `import helpers`).
- Paths in `[dependencies]` are relative to the manifest that declares
  them, so a committed project + package tree stays reproducible.

## Using a local package

```sh
# from the consuming project directory
melt add ../my-math              # import name read from my-math's manifest
melt add ../my-math --as math    # or choose the import name
melt add math --path ../my-math  # explicit legacy form
```

This records `my_math = { path = "../my-math" }` in the nearest manifest.
Then:

```gold
import my_math as math

def main():
    print(math.square(7))
```

Melt recursively loads declared dependencies, rejects import cycles and
duplicate aliases, type-checks package code with the consuming program
(diagnostics name the imported file), and compiles every imported function
to native code. Only imported packages are compiled.

Registry packages instead go through [Forge](forge.md): declare
`name = { version = "x.y.z" }` (Forge writes this for you on
`forge install`) and the package resolves from `forge_package/<name>`.

## Rust (native) packages

Implement a package in Rust when Gold's expressiveness is not enough
(system APIs, real data structures). The manifest gains a `[native]` table
and one `[[native.function]]` entry per exported function:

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

`melt build` compiles the Rust to a static library — plain
`rustc --crate-type=staticlib`, or `cargo build --release` when the package
directory contains a `Cargo.toml` — and links it in. Unchanged native
packages are reused on rebuilds instead of recompiled. `rustc` is
auto-detected; override with `MELT_RUSTC`.

### The ABI

Each declared function becomes an `extern "C"` export named
`{import-name}__{function}` — the name used at the `import` site, which is
not necessarily the manifest `name`.

| Gold type | Rust signature | Notes |
| --- | --- | --- |
| `i64` | `i64` | by value |
| `f64` | `f64` | by value |
| `bool` | `i64` | 0/1 at the boundary |
| `str` | `*const c_char` in, `*mut c_char` out | NUL-terminated UTF-8 |
| `[i64]` `[f64]` `[bool]` `[str]` | `*mut u8` | Layout: `[i64 count][ptr data][elements]` |
| `unit` (no `returns`) | `()` | |

Returning a `str` or array transfers ownership to the caller exactly like a
Gold `return` (allocate returns with `__gold_str_alloc`, arrays with
`__gold_array_new`). Mutating an array parameter writes through to the
caller's array — parameters are borrows. Declare the helpers you need:

```rust
extern "C" {
    fn __gold_str_alloc(size: i64) -> *mut c_char;
    fn __gold_array_new(count: i64, element_size: i64, fill_strings: i64) -> *mut u8;
    fn __gold_drop(value: *mut u8, kind: i64);
}
```

`__gold_array_new(count, element_size, fill_strings)`: element size 8 for
i64/f64/str, 1 for bool; `fill_strings = 1` creates a `[str]` array.
`__gold_drop(ptr, kind)` frees a managed value (1 = str, 2–5 = the four
array kinds) — call it on temporaries you create but do not return. See
`packages/math/src/lib.rs` for a complete example, including the
`{prefix}__{fn}` export pattern for multi-namespace packages.

### Namespacing with `names`

By default every function is exposed under the package's import name. The
optional `names` array restricts which import names see a function. The
standard library uses this so merged packages keep legacy signatures (for
example `grand.fill_f64` is a 3-argument random fill while
`gtensor.fill_f64` is a 2-argument constant fill, and `math` renames them
to `fill_random_f64` / `fill_f64`). Every name in `names` needs a matching
exported symbol in the Rust code.

Keep first-party/embedded packages dependency-free (pure `std`): embedded
packages are compiled from single files with plain `rustc`, so external
crates would break them. A `Cargo.toml` is fine for standalone packages.

### Reserved names

Symbols beginning `__gold_` belong to Melt's runtime. Rust packages may
call the documented helpers above plus `__gold_read_file`,
`__gold_write_file`, `__gold_append_file`, the `__gold_rand_*` family, and
the `__gold_gui_*` / `__gold_window_*` GUI entry points — note
`__gold_gui_frame`, `__gold_gui_widget_rect`, and
`__gold_gui_client_size` exist for the window package's Rust code and are
not callable directly from Gold. Prefer your manifest-declared API for
everything else.

## Adding a first-party (embedded) package

1. Create `packages/<name>/{Gold.toml, src/lib.rs}` (dependency-free Rust).
2. Register it in `stdlib_native()` in `compiler/src/project.rs` with its
   import names, including any legacy aliases via `names`.
3. Document it in [docs/packages.md](packages.md).
4. Sync a hosted copy into the forge-registry repository under
   `packages/<name>/` and add/update its index entry `packages/<name>.toml`
   with the same version (see [Forge](forge.md)).

## Publishing to the Forge Registry

The registry is an index, not a source host (except for first-party
packages). Ship your source in your own repo — package at the root or in a
subdirectory — set `package.version` in its manifest, then add an index
file to the registry repo:

```toml
[package]
name = "my_lib"
version = "0.1.0"
repository = "https://github.com/example/my-lib"
description = "What it does"
```

Add `subdir = "path/in/repo"` when the package does not live at the repo
root and `ref = "v0.1.0"` to pin a git ref; for several published versions
use repeated `[[version]]` tables instead of `version`/`ref`. Open a pull
request against the registry repo. Forge refuses installs whose manifest
version disagrees with the index, so bump both together when you release.

## Checklist

- Import name and manifest package name are valid Gold identifiers
  (letters, digits, underscores).
- Manifest (`melt.toml` or `Gold.toml`) plus `src/lib.gold` (Gold) or
  `src/lib.rs` with `[native]` tables (Rust) are present.
- No `main`; every dependency declared in the package's own manifest.
- Examples and API docs included with the source.
- A small consumer from another directory builds and runs against it
  (`melt add` for local, `forge install` for registry).
