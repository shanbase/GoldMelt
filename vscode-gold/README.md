# Gold for Visual Studio Code

Syntax highlighting and a local language server for `.gold` and legacy
`.gld` files. The extension starts Melt's built-in LSP server (`melt lsp`)
on your machine over stdio — no network, no telemetry, source never leaves
the computer.

## Features

- Syntax highlighting, indentation, bracket matching, `#` comments.
- **Completions** for keywords, types, builtins, and project/imported
  functions (triggered by `.`, `(`, `:`).
- **Hover** signatures for builtins and project functions.
- **Signature help** while typing a call.
- **Go to Definition** for functions in the current project and its loaded
  dependencies.
- **Document symbols** (function outline).
- **Diagnostics twice over:** the LSP reports parse/semantic errors for
  standalone documents, and the extension additionally runs `melt check`
  on the edited file (debounced) so imports, packages, and unsaved
  contents are checked with the compiler's own diagnostics.

## Settings

| Setting | Default | Meaning |
| --- | --- | --- |
| `gold.meltPath` | `melt` | Path to the Melt executable (the LSP and `melt check` both use it) |
| `gold.userSpace` | blank | Per-user Forge store root, passed to Melt as `MELT_USERSPACE`; blank uses the env var or `~/.gold` |
| `gold.diagnosticsOnType` | `true` | Run `melt check` after edits (off = on save only) |
| `gold.diagnosticDelay` | `450` ms | Debounce before checking (100–3000) |

Commands: **Gold: Check File** (check now) and **Gold: Restart
IntelliSense** (refresh the workspace index).

## Install

Use the VSIX from the [GoldMelt releases](https://github.com/shanbase/GoldMelt/releases)
(`gold-language-<version>.vsix`), or build it here:

```powershell
npm ci
npx --yes @vscode/vsce package
code --install-extension .\gold-language-<version>.vsix
```

Melt must be buildable/runnable: install GoldMelt (see
[docs/windows-install.md](../docs/windows-install.md)) or set
`gold.meltPath` to a `melt.exe` you built from the repo.

## Development

```powershell
code --new-window "--extensionDevelopmentPath=$PWD\vscode-gold" .
```

The client is `extension.js` (vscode-languageclient launching
`<meltPath> lsp` with `shell: false`); the server is `compiler/src/lsp.rs`.
Grammar lives in `syntaxes/gold.tmLanguage.json`, editor behavior in
`language-configuration.json`.

## Support boundaries

The LSP reuses Melt's frontend for single documents; full-project
correctness (imports, dependencies, cross-file locations) comes from the
extension's `melt check` runs. Not yet supported: rename, code actions,
semantic tokens, and cross-file references — go-to-definition and
completion are project-aware, the rest is future work.
