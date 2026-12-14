# Forge — the Gold package manager

Forge installs Gold packages into a project-local `forge_package/` directory. Melt resolves `import <name>` against that directory automatically, so an installed package is compiled into the program on the next `melt run` or `melt build` — no manifest editing needed beyond what Forge does for you.

## Quick start

```sh
melt init my-app
cd my-app
forge install window
# forge_package/window/ now exists, Gold.toml gained a version
# dependency, and forge.lock records the resolved version + checksum.
```

```gold
import window

def main():
    print(window.rgb(255, 128, 0))
```

```sh
melt run     # Compiling window / Compiling main / Finished in ...
melt build   # same resolution; produces .melt/build/main[.exe]
```

## What install does

1. Finds the project root (the nearest ancestor containing `Gold.toml`, otherwise the current directory).
2. Creates `forge_package/` if it does not exist.
3. Looks the package up in the registry index (see below), or uses an explicit `--git`/`--path` source.
4. Clones the package repository (shallow) and, if the index entry names a `subdir`, takes the package from that subdirectory.
5. Verifies the package: it must contain a valid `Gold.toml` whose `package.version` matches the resolved version.
6. Copies the package into `forge_package/<name>/`, recursively installing its own dependencies the same way.
7. Writes `forge.lock` (name, version, source, subdir, checksum, dependencies) and adds `name = { version = "..." }` to `Gold.toml` when a manifest exists.

Re-running `forge install <name>` when the same version is already present and its checksum still matches `forge.lock` is a no-op — nothing is re-downloaded. `--force` always refetches. If the installed files were edited or corrupted (checksum mismatch), Forge reinstalls them automatically.

## Commands

### `forge install <name>[@<version>] [--git URL | --path DIR] [--force]`

Install a package from the registry. With no `@version`, the highest indexed version is used. `--git` and `--path` bypass the registry and take the source directly (explicit sources always refresh the install).

### `forge add <name>[@<version>] [...]`

Alias for `install`, kept for compatibility with older projects.

### `forge remove <name>`

Deletes `forge_package/<name>`, its `forge.lock` entry, and its `Gold.toml` dependency.

### `forge list`

Lists locked/installed packages with versions, plus any manifest dependencies that are declared but not installed.

### `forge info <name>`

Shows lockfile details for an installed package, or the registry entry (repository, versions, description) for one that is not installed.

### `forge search <query>`

Lists registry packages whose name contains the query.

### `forge update [name]`

Reinstalls one package (or every locked package) at its latest registry version and refreshes the manifest and lockfile.

### `forge registry`

Prints the registry URL in use. Override it with `--registry URL` (on any command) or the `FORGE_REGISTRY_URL` environment variable; a local directory path works and is how tests run offline.

## The registry index

The official index is <https://github.com/shanbase/forge-registry>, `packages/<name>.toml` — one small file per package. The first-party packages (`math`, `text`, `nn`, `file`, `time`, `term`, `window`, `json`) are also hosted in that repository under `packages/<name>/`; third-party packages keep their source in their own repository and their index entry points at it:

```toml
[package]
name = "window"
version = "0.1.0"
repository = "https://github.com/shanbase/GoldMelt.git"
subdir = "packages/window"
description = "Native windows, canvas drawing, and widgets"
```

- `repository` (required): where Forge clones the source from.
- `subdir` (optional): subdirectory of that repository containing the package's `Gold.toml`.
- `version` + `ref` (optional): a single published version, optionally pinned to a git branch/tag/commit.
- `[[version]]` entries (optional, repeatable): several published versions, each optionally with its own `ref`. Without a requested version, Forge picks the highest one.

To publish a package, add its index file to the registry repository (a pull request is enough). Keep the indexed version in sync with the `package.version` in your `Gold.toml` — Forge refuses to install when they disagree.

## Import resolution in Melt

For each `import <name>`, Melt checks, in order:

1. The importing package's own `Gold.toml` dependencies — a `path` entry points at a local directory; a `version` entry points at `forge_package/<name>` under that package's project root (and fails with a "run `forge install <name>`" diagnostic when it is missing).
2. `forge_package/<name>` in any enclosing project directory (this is what makes transitive Forge dependencies resolve).
3. The built-in standard library (`math`, `text`, `nn`, `file`, `time`, `term`, `window`, and their legacy `g*` aliases), which is embedded in Melt.
4. A sibling module `<name>.gold` / `<name>/mod.gold` next to the importing file.

Only packages actually imported (directly or transitively) are compiled; unrelated directories in `forge_package/` are ignored.

## Project layout after installing

```text
my-app/
├── Gold.toml          # gained: window = { version = "0.1.0" }
├── forge.lock         # resolved versions + checksums (commit this)
├── forge_package/
│   └── window/
│       ├── Gold.toml
│       └── src/lib.rs
└── src/main.gold
```

`melt init` writes a `.gitignore` covering `.melt/` and `forge_package/`; commit `Gold.toml` and `forge.lock` so other machines reproduce the same resolution with `forge install` (Forge re-downloads anything missing from `forge_package/`).

For a package already on disk, use `melt add ../path/to/package`; Melt reads its package name from `Gold.toml` and records a relative path. Add `--as IMPORT_NAME` to choose a different name in Gold imports. The older explicit form, `melt add IMPORT_NAME --path ../path/to/package`, remains supported. Use `forge install <name>` for registry packages.

## Optional user package store

Forge can install a package once for the current user instead of adding it to the current project's manifest:

```sh
forge install graphics --user
forge list --user
```

Melt checks this store after the current project and before the bundled standard library. On Windows the default root is `%USERPROFILE%\.gold`; on macOS and Linux it is `$HOME/.gold`. Packages and their lockfile are stored under that root's `forge_package/` and `forge.lock`. Set `MELT_USERSPACE` to use a different root. Remove a shared package with `forge remove graphics --user`; update the store with `forge update --user`.
