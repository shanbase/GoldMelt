# Installing Gold and Melt on Windows

Releases provide a per-user setup package and a portable ZIP. The setup
places `melt.exe` and `forge.exe` in `%LOCALAPPDATA%\Programs\GoldMelt`,
puts that directory first on the current user's PATH (so it wins over older
Melt copies), and can install the VS Code extension and LLVM.

## From a release

1. Download `GoldMelt-Setup-<version>-x64.exe` from the
   [GoldMelt releases](https://github.com/shanbase/GoldMelt/releases) and run it.
2. Keep **Install LLVM 23.1.7 for native builds** selected unless you
   already have Clang: it downloads the official ~640 MB MSI, verifies its
   SHA-256 (pinned in the installer script), and asks for administrator
   approval only to run LLVM's installer. GoldMelt itself stays per-user.
   If a Clang is already detected, the LLVM task is omitted.
3. Optionally select **Install Gold support in Visual Studio Code** to add
   the extension to an existing VS Code install.
4. Open a new terminal and check `melt --version` and `forge --version`.

The portable ZIP (`GoldMelt-<version>-portable-x64.zip`) contains the two
tools and the `.vsix`; extract it anywhere and put the folder on PATH (or
invoke by full path). To install the VSIX yourself:
`code --install-extension .\gold-language-<version>.vsix`.

## Building Gold programs

`melt check` needs no Clang. `melt build`/`melt run` need Clang 16+:
the setup can install LLVM for you, or install LLVM separately and make
`clang.exe` findable (PATH, a known install location, or `MELT_CLANG`).
Rust is only needed to build Melt itself or Rust packages.

```powershell
melt init hello
cd hello
melt run
```

## Building from source

With Rust stable, Node 22, and Inno Setup 6 installed, from the repo root:

```powershell
cargo build --release --locked -p melt --bins
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target/release/melt.exe dist/melt.exe
Copy-Item target/release/forge.exe dist/forge.exe
Push-Location vscode-gold
npm ci
npx --yes @vscode/vsce package --out "../dist/gold-language-0.4.4.vsix"
Pop-Location
iscc.exe "/DAppVersion=0.4.4" "/DStageDir=$((Resolve-Path dist).Path)" installer/GoldMelt.iss
```

The version string lives in three places that must move together:
`compiler/Cargo.toml`, `installer/GoldMelt.iss` (`AppVersion`), and
`vscode-gold/package.json` (plus its lockfile).

## Releases

Pushing a `v<version>` tag runs the **Windows installer and release**
workflow: it validates the tag against `compiler/Cargo.toml`, builds Melt
and Forge, packages the VS Code extension (`npm ci` + vsce), builds the
setup with Inno Setup, creates the portable ZIP and `SHA256SUMS.txt`, and
publishes all four as a GitHub release. A manual workflow run builds the
same artifacts without publishing.
