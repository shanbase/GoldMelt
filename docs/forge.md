# Forge — the Gold package manager

Forge is Melt's companion tool for fetching and linking Gold packages. It ships as a second binary next to `melt` (`forge.exe` / `forge`). The Gold language and `melt` compiler are unchanged; Forge only manages dependencies.

## Concepts

- **Registry** — a per-user cache at `~/.forge/packages/<name>` holding fetched package sources. On Windows this is `%USERPROFILE%\.forge\packages`.
- **Vendor directory** — `<project>/vendor/<name>` inside a Gold project. `forge add` copies the registry entry here and registers it as a path dependency in `Gold.toml`, so builds are reproducible offline.

## Commands

### `forge install <name> --git <url> | --path <dir> [--force]`

Fetch a package into the registry without linking it. `--git` runs `git clone --depth 1`; the repository root must contain a `Gold.toml` and `src/lib.gold`. `--path` copies a local package directory. Existing entries are kept unless `--force` is passed.

### `forge add <name> [--git <url> | --path <dir>] [--force]`

Make a package usable by a project: fetch it into the registry when `--git`/`--path` is given (or require an existing registry entry), copy it to `vendor/<name>`, and add a `path` dependency to the nearest `Gold.toml`. `--force` replaces an existing vendor copy.

### `forge remove <name>`

Drop the dependency entry from the nearest `Gold.toml`. Vendored files are left in place so removal is reversible.

### `forge list`

Print the dependencies of the nearest `Gold.toml`.

### `forge registry`

Print the registry directory path.

## Example

```powershell
forge install mylib --git https://github.com/example/mylib
# inside a Gold project:
forge add mylib
forge list          # mylib -> vendor/mylib
melt run            # `import mylib` now resolves
forge remove mylib  # unlink; vendor/mylib files remain
```

## Notes

- Forge validates that fetched sources are Gold packages (`Gold.toml` + `src/lib.gold`) before installing.
- Built-in packages (`math`, `text`, `nn`, `file`, `time`, `term`, `window`) are embedded in `melt` and need no installation — `import text` works anywhere.
- There is no remote registry server or version resolution yet; `--git` clones whatever the default branch contains. Package names must be valid Gold identifiers and cannot shadow built-ins.
