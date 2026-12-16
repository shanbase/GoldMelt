# CLI reference

`melt --help`, `melt <command> --help`, and `forge <command> --help` print
the authoritative summaries. This page explains behavior the help text
doesn't. Sources are `.gold` (preferred) or `.gld` (legacy).

Both tools print progress and diagnostics to stderr (except command results
noted below), so piping stdout never captures build noise.

## `melt init [DIRECTORY]`

Creates `melt.toml`, `src/main.gold`, and `.gitignore` (`.melt/`,
`forge_package/`) in the directory (current directory if omitted). Refuses
to overwrite when either `melt.toml` or `Gold.toml` already exists.
Prints `[melt] initialized Gold project in <dir>` and `[melt] next: melt run`
to stdout.

## `melt build [SOURCE] [--release] [-o PATH] [-q] [-v]`

Compiles to a native executable with LLVM IR beside it.

- No source = the nearest manifest's `package.entry`. With a source, the
  nearest ancestor manifest still supplies dependencies.
- Default output: the project root's
  `.melt/build/<name>-<version>/<stem>[.exe]` (just `<name>` when the
  manifest has no version; `./.melt/build/<stem>/` for a standalone file
  outside any project, named after the source file). Each project version
  gets its own folder, so older versions' artifacts stay put when the
  version is bumped. `-o` overrides.
- Default flags are `-O0 -g`; `--release` is `-O2`.
- Progress on stderr, in Melt's voice: a `[melt] <name> <version>` header
  (manifest identity, or the file stem for standalone files),
  `[melt] gathering <n> source file(s)`, one `[melt] compiling <unit>` per
  compiled unit (dependencies first, entry module last), `[melt] checked
  <m> function(s)`, `[melt] linking <executable>`, and `[melt] done in
  <seconds>s`. Unchanged native Rust packages are reused, not recompiled.
- `-v` adds `[melt:debug]` lines: load/check/codegen/link timings, Clang
  version, LLVM IR path, native library paths, executable path.
- `-q` suppresses all progress. On Clang failure, the executed command,
  exit status, and Clang output are printed and the exit code is 1.

## `melt run [SOURCE_OR_EXECUTABLE] [--release] [-q] [-v] [-- <ARGS>...]`

Compiles (when the argument is a `.gold`/`.gld` source) and runs, printing
`[melt] running <exe>` to stderr first unless quiet. With no argument it
uses the manifest entry. A non-Gold path is executed directly as an
existing native binary — handy for running a previously built program
through Melt.

- Everything after `--` is forwarded verbatim to the program
  (`melt run app.gold -- --flag value`). Gold programs cannot read argv yet
  (`main` takes no arguments); forwarding exists for native executables and
  future-proofing.
- If the program exits non-zero, Melt prints `compiled program exited with
  status <n>` to stderr and exits with the same code (clamped to 1 when the
  code is out of `u8` range), so scripts see the real result.
- `-q` shows only the program's own output: compiler progress is suppressed
  and the `[melt] running` line is omitted.

## `melt check [SOURCE]`

Loads the full program (imports and dependencies) and type-checks it
without invoking Clang. On success it prints one line to stdout:
`Checked <source>: <n> Gold source file(s), <m> function(s), no errors`.
Diagnostics use the format in the [language reference](language-spec.md).

## `melt add <PATH> [--as NAME]` / `melt add <NAME> --path <DIR>`

Attaches a local Gold package to the nearest manifest, writing
`name = { path = "<relative path>" }` into whichever of `melt.toml` /
`Gold.toml` discovery finds. With a bare directory argument the import name
comes from that package's manifest (`--as` overrides); the explicit
`NAME --path DIR` form is still accepted. Built-in package names are
reserved by Melt itself and need no `add`. Prints
`[melt] added Gold dependency ...` to stdout.

## `melt clean`

Removes `<project-root>/.melt/build/` (or `./.melt/build/` with no
project) — every `<name>-<version>` folder inside it — including IR and
native libraries. Everything else under
`.melt/` — Melt's per-project state folder — is preserved. Prints
`[melt] cleaned .melt/build` to stdout.

## `melt lsp`

Starts the language server on stdio (used by the VS Code extension; see
[vscode-gold/README.md](../vscode-gold/README.md)). Capabilities:
completion (triggers `.`, `(`, `:`), hover (including `///` doc comments
attached to functions), definition (functions and local variables),
signature help, document symbols, full-document sync, and
publish-diagnostics (parse errors always; semantic check for documents
without imports — cross-file checking is the extension's `melt check`
path).

## `melt fmt [FILES...] [--check]`

Formats Gold sources to canonical layout in place (4-space indent, one
statement per line, `def name(...) -> T:` signatures, minimal precedence
parentheses). With no files it formats the project entry point.
`--check` prints `[melt] would reformat <path>` for each file that would
change and exits nonzero without writing. Files containing `#` comments
are refused with E0600 (comments are not preserved yet); `///` doc
comments are kept.

## Source paths

Explicit source arguments are tried exactly as typed first. When that path
does not exist, Melt falls back to local lookups only (never the network),
in this order, printing `[melt] found <path> for <typed>` to stderr unless
quiet:

1. The typed path with `.gold`, then `.gld`, appended (extensionless names).
2. `<dir>/gold/<file>` and `<dir>/src/<file>`, where `<dir>` is the typed
   path's directory — so `BenchTest/mandel.gold` finds
   `BenchTest/gold/mandel.gold`.
3. `gold/<path>`, `src/<path>`, and `examples/<path>` relative to the
   current directory — so `melt run hello.gold` in the repo root finds
   `examples/hello.gold`, and `melt run mandel` inside `BenchTest/` finds
   `gold/mandel.gold` (extensionless variants included).

If nothing matches, the original path is used and the usual
"could not open source" diagnostic names exactly what you typed. Existing
paths (files or executables) are never diverted by this fallback.

## Project discovery

Commands that need a project search the current directory and its parents
for a manifest: `melt.toml` first, then legacy `Gold.toml`. An explicit
source file also discovers its nearest ancestor manifest so dependencies
resolve. `package.entry` is relative to the manifest that declares it.

Import resolution order for `import <name>`:

1. The importing package's own manifest dependencies — `path` entry →
   that directory (relative to its manifest); `version` entry →
   `forge_package/<name>` (missing → E0403, "run `forge install <name>`").
2. `forge_package/<name>` in any enclosing project directory (transitive
   Forge dependencies).
3. The per-user store: `~/.gold/forge_package/<name>`
   (`%USERPROFILE%\.gold` on Windows; `MELT_USERSPACE` overrides the root).
4. The built-in standard library embedded in Melt.
5. A sibling `<name>.gold` or `<name>/mod.gold` next to the importing file.

Only actually-imported packages compile.

## Environment

| Variable | Effect |
| --- | --- |
| `MELT_CLANG` | Path to the Clang executable (must exist when set) |
| `MELT_RUSTC` | Path to `rustc` for native packages |
| `MELT_USERSPACE` | Root of the per-user Forge store (default `~/.gold`) |
| `FORGE_REGISTRY_URL` | Registry index URL or local path (default the shanbase registry) |

## Forge command reference

`--registry URL` is a global flag on every forge command (or use
`FORGE_REGISTRY_URL`). The default registry is
`https://github.com/shanbase/forge-registry.git`; a local directory works
and is how the test suite runs offline.

| Command | Behavior |
| --- | --- |
| `forge install <name>[@<version>] [--git URL \| --path DIR] [--force] [--user]` | Install into the project's `forge_package/<name>`, or the user store with `--user`. Adds `name = { version = "..." }` to the manifest (project mode) and records checksum/deps in `forge.lock`. Same-version reinstall with a matching checksum is a no-op; a checksum mismatch reinstalls automatically; `--force` always refetches. `--git`/`--path` bypass the registry and always refresh. |
| `forge add ...` | Alias for `install`. |
| `forge remove <name> [--user]` | Delete files, lock entry, and manifest dependency. |
| `forge list [--user]` | Locked/installed packages plus declared-but-missing dependencies. |
| `forge info <name> [--user]` | Lockfile details, or the registry entry (repo, versions, description) when not installed. |
| `forge search <query>` | Registry packages whose name contains the query. |
| `forge update [name] [--user]` | Reinstall one or every locked package at its latest registry version. |
| `forge registry` | Print the registry URL in effect. |

Install details (index format, subdirs, publishing, the user store) are in
[Forge](forge.md). Commit `melt.toml`/`Gold.toml` and `forge.lock`;
`forge_package/` is gitignored.
