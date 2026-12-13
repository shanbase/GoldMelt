use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
};

use crate::project::{NativeUnit, RustSource};

pub fn resolve_clang() -> Result<PathBuf, String> {
    if let Some(configured) = env::var_os("MELT_CLANG") {
        let configured = PathBuf::from(configured);
        if configured.is_file() {
            return Ok(configured);
        }
        if let Some(found) = find_on_path(&configured) {
            return Ok(found);
        }
        return Err(format!(
            "MELT_CLANG points to `{}` but that executable was not found; update MELT_CLANG or unset it to use automatic detection",
            configured.display()
        ));
    }

    if let Some(clang) = find_on_path(Path::new("clang")) {
        return Ok(clang);
    }
    if let Some(clang) = known_location() {
        return Ok(clang);
    }

    eprintln!("Clang was not found. Melt will try to install LLVM/Clang.");
    install_clang()?;

    find_on_path(Path::new("clang"))
        .or_else(known_location)
        .ok_or_else(|| "Clang installation completed, but clang could not be found. Add its bin folder to PATH or set MELT_CLANG to the executable path.".to_owned())
}

/// Locate the Rust compiler. Native packages are built with `rustc`
/// (or `cargo` when the package ships a Cargo.toml).
pub fn resolve_rustc() -> Result<PathBuf, String> {
    if let Some(configured) = env::var_os("MELT_RUSTC") {
        let configured = PathBuf::from(configured);
        if configured.is_file() {
            return Ok(configured);
        }
        if let Some(found) = find_on_path(&configured) {
            return Ok(found);
        }
        return Err(format!(
            "MELT_RUSTC points to `{}` but that executable was not found; update MELT_RUSTC or unset it to use automatic detection",
            configured.display()
        ));
    }
    if let Some(rustc) = find_on_path(Path::new("rustc")) {
        return Ok(rustc);
    }
    if let Some(home) = env::var_os("USERPROFILE").or_else(|| env::var_os("HOME")) {
        let candidate = PathBuf::from(home)
            .join(".cargo")
            .join("bin")
            .join(if cfg!(windows) { "rustc.exe" } else { "rustc" });
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err("rustc was not found on PATH or in ~/.cargo/bin. Install Rust from https://rustup.rs or set MELT_RUSTC to the rustc executable.".to_owned())
}

fn resolve_cargo() -> Result<PathBuf, String> {
    if let Some(cargo) = find_on_path(Path::new("cargo")) {
        return Ok(cargo);
    }
    if let Some(home) = env::var_os("USERPROFILE").or_else(|| env::var_os("HOME")) {
        let candidate = PathBuf::from(home)
            .join(".cargo")
            .join("bin")
            .join(if cfg!(windows) { "cargo.exe" } else { "cargo" });
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(
        "cargo was not found; native packages with a Cargo.toml need the Cargo toolchain."
            .to_owned(),
    )
}

/// Compile one native package to a static library and return its path.
/// The library exports `{package}__{function}` symbols that the generated
/// LLVM IR calls directly.
pub fn build_native_unit(
    unit: &NativeUnit,
    out_dir: &Path,
    release: bool,
) -> Result<PathBuf, String> {
    let work = out_dir.join("native").join(&unit.lib_name);
    fs::create_dir_all(&work).map_err(|error| {
        format!(
            "could not create native build directory {}: {error}",
            work.display()
        )
    })?;
    let library = work.join(if cfg!(windows) {
        format!("{}.lib", unit.lib_name)
    } else {
        format!("lib{}.a", unit.lib_name)
    });

    if let Some(cargo_toml) = &unit.cargo_toml {
        let cargo = resolve_cargo()?;
        let status = Command::new(cargo)
            .arg("build")
            .arg("--release")
            .arg("--manifest-path")
            .arg(cargo_toml)
            .status()
            .map_err(|error| {
                format!(
                    "could not start cargo to build `{}`: {error}",
                    unit.lib_name
                )
            })?;
        if !status.success() {
            return Err(format!(
                "cargo build failed for native package `{}` (exit status {status})",
                unit.lib_name
            ));
        }
        let target = cargo_toml
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("target")
            .join("release");
        return find_static_library(&target, &unit.lib_name).ok_or_else(|| {
            format!(
                "cargo build for `{}` finished but no static library was found in {}",
                unit.lib_name,
                target.display()
            )
        });
    }

    let source = match &unit.source {
        RustSource::Embedded(text) => {
            let path = work.join("lib.rs");
            fs::write(&path, text).map_err(|error| {
                format!(
                    "could not write embedded native source {}: {error}",
                    path.display()
                )
            })?;
            path
        }
        RustSource::Path(path) => path.clone(),
    };
    let rustc = resolve_rustc()?;
    let opt_level = if release { "3" } else { "1" };
    let status = Command::new(rustc)
        .arg("--edition=2021")
        .arg("--crate-type=staticlib")
        .arg(format!("-Copt-level={opt_level}"))
        .arg("-Cdebuginfo=0")
        .arg(&source)
        .arg("-o")
        .arg(&library)
        .status()
        .map_err(|error| {
            format!(
                "could not start rustc to build `{}`: {error}",
                unit.lib_name
            )
        })?;
    if !status.success() {
        return Err(format!(
            "rustc failed to build native package `{}` (exit status {status})",
            unit.lib_name
        ));
    }
    Ok(library)
}

fn find_static_library(dir: &Path, name: &str) -> Option<PathBuf> {
    let mut candidates = vec![
        dir.join(format!("lib{name}.a")),
        dir.join(format!("{name}.lib")),
        dir.join(format!("lib{name}.lib")),
    ];
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            if (file.starts_with(&format!("lib{name}")) || file.starts_with(name))
                && (file.ends_with(".a") || file.ends_with(".lib"))
            {
                candidates.push(entry.path());
            }
        }
    }
    candidates.into_iter().find(|path| path.is_file())
}

fn find_on_path(program: &Path) -> Option<PathBuf> {
    let direct = program.to_path_buf();
    if direct.components().count() > 1 {
        return direct.is_file().then_some(direct);
    }

    let extensions: Vec<String> = if cfg!(windows) {
        env::var_os("PATHEXT")
            .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".into())
            .to_string_lossy()
            .split(';')
            .map(str::to_owned)
            .collect()
    } else {
        vec![String::new()]
    };

    let directories = env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).collect::<Vec<_>>())
        .unwrap_or_default();
    for directory in directories {
        let exact = directory.join(program);
        if exact.is_file() {
            return Some(exact);
        }
        for extension in &extensions {
            let mut name = program.as_os_str().to_os_string();
            name.push(extension);
            let candidate = directory.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn known_location() -> Option<PathBuf> {
    #[cfg(windows)]
    let paths = [
        PathBuf::from(r"C:\Program Files\LLVM\bin\clang.exe"),
        PathBuf::from(r"C:\Program Files (x86)\LLVM\bin\clang.exe"),
    ];
    #[cfg(target_os = "macos")]
    let paths = [
        PathBuf::from("/opt/homebrew/opt/llvm/bin/clang"),
        PathBuf::from("/usr/local/opt/llvm/bin/clang"),
    ];
    #[cfg(all(unix, not(target_os = "macos")))]
    let paths = [
        PathBuf::from("/usr/bin/clang"),
        PathBuf::from("/usr/local/bin/clang"),
    ];

    paths.into_iter().find(|path| path.is_file())
}

fn install_clang() -> Result<(), String> {
    #[cfg(windows)]
    {
        if command_exists("winget") {
            return run_installer(
                "winget",
                &[
                    "install",
                    "--id",
                    "LLVM.LLVM",
                    "--exact",
                    "--source",
                    "winget",
                    "--silent",
                    "--accept-source-agreements",
                    "--accept-package-agreements",
                ],
            );
        }
        if command_exists("choco") {
            return run_installer("choco", &["install", "llvm", "--yes", "--no-progress"]);
        }
        Err("Clang is missing and neither winget nor Chocolatey is available. Install LLVM/Clang or set MELT_CLANG to its executable path.".to_owned())
    }

    #[cfg(target_os = "macos")]
    {
        run_installer("brew", &["install", "llvm"])
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if command_exists("apt-get") {
            return run_privileged_installer("apt-get", &["install", "-y", "clang"]);
        }
        if command_exists("dnf") {
            return run_privileged_installer("dnf", &["install", "-y", "clang"]);
        }
        if command_exists("pacman") {
            return run_privileged_installer("pacman", &["-S", "--noconfirm", "clang"]);
        }
        Err("Clang is missing and Melt could not find apt-get, dnf, or pacman. Install LLVM/Clang with your system package manager or set MELT_CLANG.".to_owned())
    }
}

fn command_exists(name: &str) -> bool {
    find_on_path(Path::new(name)).is_some()
}

#[cfg(all(unix, not(target_os = "macos")))]
fn run_privileged_installer(program: &str, arguments: &[&str]) -> Result<(), String> {
    let is_root = Command::new("id")
        .arg("-u")
        .output()
        .is_ok_and(|output| output.status.success() && output.stdout.starts_with(b"0"));
    if is_root {
        return run_installer(program, arguments);
    }
    let mut sudo_arguments = vec![program];
    sudo_arguments.extend_from_slice(arguments);
    run_installer("sudo", &sudo_arguments)
}

fn run_installer(program: &str, arguments: &[&str]) -> Result<(), String> {
    eprintln!("Installing Clang with `{program}`. The package manager may ask for permission.");
    let status: ExitStatus = Command::new(program)
        .args(arguments)
        .status()
        .map_err(|error| format!("could not start `{program}` to install Clang: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "`{program}` could not install Clang (exit status {status}). Install LLVM/Clang manually or set MELT_CLANG."
        ))
    }
}
