use std::{
    env,
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
};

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
        return Err("Clang is missing and neither winget nor Chocolatey is available. Install LLVM/Clang or set MELT_CLANG to its executable path.".to_owned());
    }

    #[cfg(target_os = "macos")]
    {
        return run_installer("brew", &["install", "llvm"]);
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
        return Err("Clang is missing and Melt could not find apt-get, dnf, or pacman. Install LLVM/Clang with your system package manager or set MELT_CLANG.".to_owned());
    }
}

fn command_exists(name: &str) -> bool {
    find_on_path(Path::new(name)).is_some()
}

fn run_privileged_installer(program: &str, arguments: &[&str]) -> Result<(), String> {
    #[cfg(unix)]
    {
        let is_root = Command::new("id")
            .arg("-u")
            .output()
            .is_ok_and(|output| output.status.success() && output.stdout.starts_with(b"0"));
        if is_root {
            return run_installer(program, arguments);
        }
        let mut sudo_arguments = vec![program];
        sudo_arguments.extend_from_slice(arguments);
        return run_installer("sudo", &sudo_arguments);
    }
    #[allow(unreachable_code)]
    Err("automatic package installation is not supported on this platform".to_owned())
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
