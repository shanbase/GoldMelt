# Gold for Visual Studio Code

Gold's VS Code extension provides syntax highlighting and local IntelliSense for `.gold` and legacy `.gld` files. It starts the compiler's Language Server Protocol service (`melt lsp`) on this computer over stdio. It has no network requirement at runtime and sends no source code away from the user's computer.

## Features

- Syntax highlighting, indentation, bracket matching, and `#` comments.
- Compiler-backed completion for Gold keywords, primitive types, builtins, and functions in the current project.
- Hover information for builtins and project function signatures.
- Go to Definition for functions across the current project and its loaded dependencies.
- Outline entries for parsed functions.
- Live parsing and semantic diagnostics from Melt; the extension also checks the project with `melt check` so imported packages and unsaved editor contents are checked.
- Compiler diagnostics from `melt check`, including unsaved editor contents and package source locations.

The extension launches the installed Melt executable and communicates with it through the standard LSP over local stdin/stdout. No remote service or telemetry is involved.

## Install the VSIX

Install `gold-language-0.4.2.vsix` from the project release, or build it from this directory with Node.js installed:

```powershell
npm ci
npx --yes @vscode/vsce package
code --install-extension .\gold-language-0.4.2.vsix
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

Open a Gold file in the Extension Development Host. The client is in `extension.js`; the Rust LSP implementation is in `compiler/src/lsp.rs`. Grammar and editor behavior are in `syntaxes/gold.tmLanguage.json` and `language-configuration.json`.

## Support boundaries

The LSP uses the compiler's existing frontend. Full project checks still run through `melt check`, which resolves project imports and reports dependency source locations. The LSP currently offers project-aware definition and completion, hover, signature help, and document function symbols. Cross-file references, rename, code actions, and semantic tokens are future work.
