# Forge — the Gold package manager

Forge installs Gold packages from a registry index into a project's
`forge_package/` directory. Melt resolves those imports automatically, so
an installed package compiles into the program on the next `melt build`
with no other configuration.

```sh
melt init my-app
cd my-app
forge install window
melt run
```

```gold
import window

def main():
    print(window.rgb(255, 128, 0))
```

## What install does

1. Finds the project root (nearest ancestor manifest, else the current directory).
2. Creates `forge_package/` if needed.
3. Resolves the package in the registry index — or takes an explicit `--git`/`--path` source.
4. Clones shallow; if the index entry names a `subdir`, takes the package from there.
5. Verifies a valid manifest whose `package.version` matches the resolved version; refuses on mismatch.
6. Copies the package to `forge_package/<name>/` and recursively installs its dependencies the same way.
7. Writes `forge.lock` (name, version, source, subdir, SHA-256 checksum, dependencies) and adds `name = { version = "..." }` to the project manifest's `[dependencies]` (project mode).

Re-running `forge install <name>` at the same version with a matching checksum is a no-op. Edited/corrupted installs (checksum mismatch) reinstall automatically. `--force` always refetches; explicit `--git`/`--path` sources always refresh.

## Commands

- `forge install <name>[@<version>] [--git URL | --path DIR] [--force] [--user]` — install from the registry (highest indexed version when unpinned), an explicit git repo, or a local directory. `forge add` is an alias.
- `forge remove <name> [--user]` — delete files, lock entry, and manifest dependency.
- `forge list [--user]` — locked/installed packages plus declared-but-missing dependencies.
- `forge info <name> [--user]` — lockfile details, or the registry entry (repository, versions, description) if not installed.
- `forge search <query>` — registry packages whose name contains the query.
- `forge update [name] [--user]` — reinstall one (or every locked) package at its latest registry version, refreshing manifest and lockfile.
- `forge registry` — print the registry URL in effect: `--registry` flag, else `FORGE_REGISTRY_URL`, else `https://github.com/shanbase/forge-registry.git`. A local directory path works and is how tests run offline.

## The user store

`--user` installs a package once for your account instead of into one project:

```sh
forge install graphics --user
forge list --user
forge remove graphics --user
```

The store root is `~/.gold` (`%USERPROFILE%\.gold` on Windows), overridable with `MELT_USERSPACE`. It mirrors a project layout: `forge_package/<name>/` plus its own `forge.lock` under the root. Melt checks it after the current project's `forge_package/` and before the built-in standard library, so shared packages are usable from any project without a manifest entry.

## The registry index

The official index lives at <https://github.com/shanbase/forge-registry>:
one `packages/<name>.toml` per package.

```toml
[package]
name = "window"
version = "0.2.0"
repository = "https://github.com/shanbase/forge-registry.git"
subdir = "packages/window"
description = "Native windows, canvas drawing, and widgets"
```

- `repository` (required): where Forge clones the source from.
- `subdir` (optional): subdirectory inside that repository holding the package manifest.
- `version` + optional `ref`: a single published version, optionally pinned to a branch/tag/commit.
- Repeated `[[version]]` entries (each with optional `ref`): several published versions; unpinned installs pick the highest.

First-party packages (`math`, `text`, `nn`, `file`, `time`, `term`, `window`, `json`) are hosted in the registry repository itself under `packages/<name>/` with index entries pointing at those subdirectories — their source of truth is the `packages/` tree in the GoldMelt repository, synced over with a minor version bump whenever their APIs change. Third-party packages keep source in their own repository; only the index entry lives in the registry.

Publishing a third-party package: keep the source in your repo (root or a subdirectory), set `package.version` in its manifest to the version you want, add `packages/<your-name>.toml` to the registry repo (a pull request is enough), and keep the indexed version in sync with the manifest — Forge refuses to install when they disagree.

## How Melt resolves imports

For each `import <name>`, Melt checks, in order:

1. The importing package's own manifest `[dependencies]` — `path` → that directory (relative to its manifest); `version` → `forge_package/<name>` under that package's project root, failing with a "run `forge install <name>`" diagnostic (E0403) when missing.
2. `forge_package/<name>` in any enclosing project directory (this is what makes transitive Forge dependencies resolve).
3. The per-user store (`~/.gold/forge_package/<name>`).
4. The built-in standard library embedded in Melt.
5. A sibling `<name>.gold` / `<name>/mod.gold` next to the importing file.

Only packages actually imported (directly or transitively) are compiled; unrelated directories in `forge_package/` are ignored.

## Project layout after installing

```text
my-app/
  melt.toml       # gained: window = { version = "0.2.0" }  (or Gold.toml)
  forge.lock      # resolved versions + checksums — commit this
  forge_package/
    window/
      melt.toml   # or Gold.toml
      src/lib.rs
  src/main.gold
```

`melt init` writes a `.gitignore` covering `.melt/` and `forge_package/`. Commit the manifest and `forge.lock`; anyone else recreates `forge_package/` with `forge install` (Forge re-downloads anything missing). For a package already on disk, `melt add ../path` records a relative path dependency instead — see [package authoring](package-authoring.md).
