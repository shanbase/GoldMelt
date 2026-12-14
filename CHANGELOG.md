# Changelog

## 0.4.2

- Put the GoldMelt install directory first on the user's `PATH`, so it wins over older Melt copies.

## 0.4.1

- The Windows setup now offers LLVM 23.1.7 installation by default, verifies the official MSI with SHA-256, and prompts for elevation only to run LLVM's installer.
- The setup detects an existing Clang installation and omits the LLVM download task when available.

## 0.4.0

- Added Python-style `def` declarations and `True`/`False` literals while keeping `fn`, `true`, and `false` compatible.
- Made `and` and `or` short-circuit so the right side runs only when needed.
- Added `melt add PATH [--as NAME]` for simpler local package setup; the explicit `NAME --path PATH` form still works.
- Added `forge install --user` and related commands for packages shared from an optional per-user package store.
- Added local VS Code completions, hover and signature help, go-to-definition, document symbols, and Melt diagnostics.
- Added Windows packaging for Melt, Forge, and the VS Code extension, with setup, portable, and checksum release assets.
- Updated Gold examples and guides to use the new readable syntax and package workflow.
