# Create a Gold package

Melt compiles Gold packages from source into the consuming executable. A package does not need a runtime or a native build step.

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
fn square(value: i64) -> i64:
    return value * value

fn cube(value: i64) -> i64:
    return value * value * value
```

Package functions cannot define `main`. All functions are public. Each source file may import another package declared in the same package's `[dependencies]` table. A package can also be split into sibling modules such as `src/helpers.gold` and imported with `import helpers` from `src/lib.gold`.

## Use a local package

From a Gold project directory, add the package by path:

```sh
melt add my_math --path ../my-math
```

Melt checks that the path contains `Gold.toml` and `src/lib.gold`, then records a path relative to the consuming `Gold.toml`:

```toml
[dependencies]
my_math = { path = "../my-math" }
```

Import and call its functions:

```gold
import my_math as math

fn main():
    print(math.square(7))
```

Run the normal project commands:

```sh
melt check
melt build
melt run
```

Melt recursively loads package dependencies, rejects import cycles and duplicate aliases, type-checks package functions with the consuming program, and compiles every imported Gold function to native code. Paths are relative to the manifest that declares them, so committing the package and project together keeps dependencies reproducible.

## Supported dependency forms and limits

This release supports local directory paths only. A dependency uses `{ path = "..." }`; remote registries, remote Git URLs, version ranges, lockfiles, package publishing, native C libraries, and precompiled binary packages are not implemented. Packages must use syntax supported by the current Gold compiler. See [the language reference](language-spec.md) for types and syntax.

Ordinary packages should be written entirely in Gold. Melt's first-party `gwindow` package uses compiler-provided host functions internally; names beginning with `__gold_` are reserved for Melt and are not a supported extension API for third-party packages.

## Package checklist

- Keep the import name and manifest package name descriptive and valid as Gold identifiers (letters, digits, and underscores).
- Include `Gold.toml` and `src/lib.gold` in the package directory.
- Avoid defining `main`; leave program startup to the consumer.
- Declare every package dependency in the package's own `Gold.toml`.
- Include examples and API documentation with the package source.
- Compile and run a small consumer from another directory to verify the path and import work.
