# Install Gold and Melt on Windows

GoldMelt releases provide a per-user Windows installer and a portable archive. The installer places `melt.exe` and `forge.exe` in `%LOCALAPPDATA%\Programs\GoldMelt`, puts that directory first on the current user's `PATH`, and includes the Gold VS Code extension. Installing the VS Code extension is optional. The LLVM 23.1.7 build-tools task is selected by default and downloads the official roughly 640 MB Windows MSI with SHA-256 verification. Windows asks for administrator approval to run LLVM's installer; GoldMelt itself remains a per-user install. If Clang is already available, the LLVM task is omitted.

## Install from a release

1. Download `GoldMelt-Setup-<version>-x64.exe` from the [GoldMelt releases](https://github.com/shanbase/GoldMelt/releases).
2. Run the installer. Keep **Install LLVM 23.1.7 for native builds** selected to install the compiler toolchain, and select **Install Gold support in Visual Studio Code** if you want the installer to add the extension to an existing VS Code installation.
3. Open a new PowerShell window and check `melt --version` and `forge --version`.
4. To install the VSIX yourself, download `gold-language-<version>.vsix` and run `code --install-extension .\\gold-language-<version>.vsix`.

The portable ZIP contains the two command-line tools and the VSIX. Add the extracted directory to `PATH`, or invoke the executables by their full paths.

## Build Gold programs

Melt compiles Gold source to native programs and requires Clang/LLVM 16 or newer to build them. The setup can install LLVM 23.1.7 automatically; if you skip that task, install LLVM separately and make `clang.exe` available on `PATH` (or set `MELT_CLANG` to its full path). `melt check` performs frontend checks without Clang. The Melt toolchain searches common installation paths and can offer to install Clang when a supported package manager is available.

Forge installs packages into the current project. From a directory containing `Gold.toml`, use commands such as `forge search math` and `forge install math`; then import the package from Gold source.

## Build from source

With Rust stable and Inno Setup 6 installed, build the tools and extension package from the repository root:

```powershell
cargo build --release --locked -p melt --bins
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target/release/melt.exe dist/melt.exe
Copy-Item target/release/forge.exe dist/forge.exe
Push-Location vscode-gold
npx --yes @vscode/vsce package --out "../dist/gold-language-0.4.2.vsix"
Pop-Location
iscc.exe "/DAppVersion=0.4.2" "/DStageDir=$((Resolve-Path dist).Path)" installer/GoldMelt.iss
```

The Windows release workflow runs these packaging steps on a Windows runner. Pushing a version tag such as `v0.4.2` builds and publishes the installer, portable archive, VSIX, and SHA-256 checksums to the GitHub release. A manual workflow run uploads the same files as a downloadable Actions artifact.
