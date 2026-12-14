# Gold for Visual Studio Code

Gold's VS Code extension provides syntax highlighting and local IntelliSense for `.gold` and legacy `.gld` files. It has no network requirement and sends no source code away from the user's computer.

## Features

- Syntax highlighting, indentation, bracket matching, and `#` comments.
- Completion for Gold keywords, primitive types, builtins, local variables, project functions, and package functions described by local `Gold.toml` manifests.
- Hover information for builtins, types, keywords, and indexed function signatures.
- Go to Definition for Gold functions in the current project.
- Outline entries for functions and typed local variables.
- Signature help while entering function arguments.
- Compiler diagnostics from `melt check`, including unsaved editor contents and package source locations.

The extension runs its analysis inside the local VS Code extension host. Compiler diagnostics use the local Melt executable; no language server download, remote service, or telemetry is involved. Function indexing uses workspace files; package indexing includes project dependencies and the optional user store.

## Install the VSIX

Install `gold-language-0.4.0.vsix` from the project release, or build it from this directory with Node.js installed:

```powershell
npx --yes @vscode/vsce package
code --install-extension .\gold-language-0.4.0.vsix
```

Build Melt from the repository root and make `melt` available on `PATH`. If Melt is installed elsewhere, set **Gold: Melt Path** (`gold.meltPath`) to its executable path in VS Code settings. For example:

```json
{
  "gold.meltPath": "C:\\Tools\\Gold\\melt.exe"
}
```

The extension checks the edited file with Melt after a short pause. Use **Gold: Check File** from the Command Palette to check immediately. Set `gold.diagnosticsOnType` to `false` to check on save only. **Gold: Restart IntelliSense** refreshes the workspace symbol index.

Forge's shared user packages are indexed automatically from `~/.gold/forge_package` (`%USERPROFILE%\.gold\forge_package` on Windows). Set `gold.userSpace` to a different store root, or leave it blank to use `MELT_USERSPACE` / the default.

## Development

Load this extension directly while working on it:

```powershell
code --new-window "--extensionDevelopmentPath=$PWD\vscode-gold" .
```

Open a Gold file in the Extension Development Host. The implementation is dependency-free JavaScript in `extension.js`; grammar and editor behavior are in `syntaxes/gold.tmLanguage.json` and `language-configuration.json`.

## Support boundaries

Diagnostics are produced by Melt, so they follow the compiler's current parsing and type-checking support. Completion and navigation index source files and `Gold.toml` manifests in the open workspace; native package APIs can be completed from their manifest signatures. Semantic tokens from a compiler-backed LSP, refactoring, and cross-workspace package downloads are not part of this extension yet.
