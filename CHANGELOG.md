# Changelog

## 0.4.0

- Added Python-style `def` declarations and `True`/`False` literals while keeping `fn`, `true`, and `false` compatible.
- Made `and` and `or` short-circuit so the right side runs only when needed.
- Added `melt add PATH [--as NAME]` for simpler local package setup; the explicit `NAME --path PATH` form still works.
- Added `forge install --user` and related commands for packages shared from an optional per-user package store.
- Added local VS Code completions, hover and signature help, go-to-definition, document symbols, and Melt diagnostics.
- Added Windows packaging for Melt, Forge, and the VS Code extension, with setup, portable, and checksum release assets.
- Updated Gold examples and guides to use the new readable syntax and package workflow.
