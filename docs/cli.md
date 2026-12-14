# Melt command reference

Run `melt --help` for command summaries and `melt COMMAND --help` for argument details. `melt --version` prints the compiler version. Source files use `.gold` (preferred) or `.gld` (legacy).

## `melt init [DIRECTORY]`

Create `Gold.toml` and `src/main.gold` in the given directory, or in the current directory when omitted. Melt refuses to replace an existing manifest.

## `melt add PATH [--as NAME]`

Add a local Gold package by directory. Melt reads its name from `Gold.toml` and uses it as the import name. `--as NAME` selects another import name.

The explicit form `melt add NAME --path DIRECTORY` remains available for scripts and existing instructions.

Add a local path dependency to the nearest `Gold.toml`. The directory must contain a valid `Gold.toml` and `src/lib.gold` (legacy `src/lib.gld` is accepted). The path is stored relative to the consuming manifest. Built-in package names (`math`, `text`, `nn`, `file`, `time`, `term`, `window`) are reserved and available without adding them; the legacy `g*` names (`gmath`, `gwindow`, ...) remain as aliases.

## User-scoped Forge packages

Forge also accepts `forge install NAME --user` to share a package with your user account. Use `forge list --user`, `forge remove NAME --user`, and `forge update --user` to manage that store. `MELT_USERSPACE` changes its root; the default is `~/.gold` (`%USERPROFILE%\.gold` on Windows).

## `melt check [SOURCE]`

Load modules and dependencies, parse, and type-check without invoking Clang or producing an executable. If `SOURCE` is omitted, use `package.entry` from the nearest `Gold.toml` in the current directory tree.

## `melt build [SOURCE] [--release] [-o PATH] [-v] [-q]`

Check and compile Gold source to a native executable. `--release` enables Clang `-O2`; the default uses `-O0 -g`. `-o` or `--output` sets the executable path. By default, Melt writes the executable and textual LLVM IR to `.melt/build/`.

`melt build` prints one `Compiling <package>` line per compiled unit (dependencies first, the main module last) and a final `Finished in <seconds>s`, measured from the start of the build, on stderr. Add `--verbose` (`-v`) for source/function counts, native library paths, the Clang version, and artifact paths; `-q`/`--quiet` suppresses progress entirely. On a Clang failure, Melt prints the executed compiler command, exit status, and Clang output.

## `melt run [SOURCE_OR_EXECUTABLE]`

Compile and run a `.gold` or `.gld` source file. With no argument, use the project entry point. If the argument has a different extension, run it as an existing native executable; this includes `.melt/build/program.exe` on Windows.

- `--release` compiles with `-O2` instead of the default `-O0 -g` debug build.
- `-q` / `--quiet` suppresses compiler progress output so only the program's own output is shown.
- `-v` / `--verbose` adds compilation details (counts, tool versions, artifact paths) to stderr.

## `melt clean`

Remove `.melt/build/` under the nearest project root (or the current directory when there is no project), including generated LLVM IR and native build outputs. Other contents of `.melt/` are preserved — that directory is Melt's per-project state root, and `build/` is only its artifact subdirectory.

## Project discovery

When a command needs a project and no explicit source was provided, Melt searches the current directory and its parents for `Gold.toml`. `package.entry` is relative to that manifest. For an explicitly supplied source file, Melt also looks for the nearest parent manifest so its dependencies are available.

## Packages from Forge

`forge install <name>` downloads a package into `forge_package/<name>`, records a `version` dependency in `Gold.toml`, and writes `forge.lock`. Melt then resolves that import from `forge_package/` for both `run` and `build` — only imported packages are compiled. See [Forge](forge.md).
