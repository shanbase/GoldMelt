# Gold Language for Visual Studio Code

This small, local extension adds TextMate syntax highlighting for Gold source files. It contains no language server or runtime dependencies.

Gold uses `.gold` as its preferred source extension and continues to accept `.gld`; both are registered with VS Code. The grammar follows the lexer and parser in this repository. It highlights function declarations and calls, control-flow and import keywords, primitive and array types, built-in functions, operators, numeric and boolean literals, strings and escapes, and `#` line comments.

Gold itself does not currently accept structs, enums, block comments, attributes, a null literal, nested arrays, or arrays of `unit`. The grammar has no rules for unsupported declarations and marks invalid array type elements as illegal.

## Load directly from this directory

From the GoldMelt repository root, run:

```powershell
code --new-window "--extensionDevelopmentPath=$PWD\vscode-gold" .
```

VS Code opens an Extension Development Host with the grammar loaded directly from this directory. Open a `.gld` or `.gold` file to see the highlighting. Reload that window after changing the grammar.

This workflow does not package or publish the extension. VS Code's persistent `--install-extension` command accepts an extension identifier or a `.vsix` file; direct source-folder loading is done with `--extensionDevelopmentPath`. No packaging tools are required for local development.

## Development

1. Edit `syntaxes/gold.tmLanguage.json`.
2. Run the command above from the repository root.
3. Open `examples/hello.gld`, `examples/arithmetic.gld`, or `examples/expanded.gold` in the Extension Development Host.
4. Use **Developer: Inspect Editor Tokens and Scopes** from the Command Palette to inspect the TextMate scopes applied to a token.

The extension is declarative: `package.json` registers the `gold` language ID and `source.gold` grammar scope. There is no extension activation code, build step, or Marketplace publishing configuration.
