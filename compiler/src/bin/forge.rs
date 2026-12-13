//! Forge — the Gold package manager.
//!
//! Forge fetches Gold packages into a per-user registry
//! (`~/.forge/packages/<name>`) and links them into a project as path
//! dependencies vendored under `<project>/vendor/<name>`.
//!
//! Commands:
//!   forge install <name> --git <url> | --path <dir> [--force]
//!   forge add <name> [--git <url> | --path <dir>] [--force]
//!   forge remove <name>
//!   forge list
//!   forge registry

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

use clap::{Parser, Subcommand};
use melt::{diagnostics::MeltError, project};

#[derive(Parser)]
#[command(
    name = "forge",
    version,
    about = "The Gold package manager: fetch, vendor, and link Gold packages",
    after_help = "Packages live in ~/.forge/packages (the registry) and are copied into a project's vendor/ directory when added."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Fetch a package into the Forge registry without linking it.
    Install {
        /// Package name used by `import` statements.
        name: String,
        /// Git URL to clone (requires a Gold.toml at the repo root).
        #[arg(long, conflicts_with = "path")]
        git: Option<String>,
        /// Local directory containing a Gold package.
        #[arg(long)]
        path: Option<PathBuf>,
        /// Replace an existing registry entry.
        #[arg(long)]
        force: bool,
    },
    /// Fetch (if needed), vendor, and register a package dependency.
    Add {
        /// Package name used by `import` statements.
        name: String,
        /// Git URL to clone.
        #[arg(long, conflicts_with = "path")]
        git: Option<String>,
        /// Local directory containing a Gold package.
        #[arg(long)]
        path: Option<PathBuf>,
        /// Replace an existing vendor copy and registry entry.
        #[arg(long)]
        force: bool,
    },
    /// Remove a package dependency from the nearest Gold.toml.
    Remove {
        /// Dependency name to remove.
        name: String,
    },
    /// List the dependencies of the nearest Gold project.
    List,
    /// Print the Forge registry location.
    Registry,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), MeltError> {
    match cli.command {
        Commands::Install {
            name,
            git,
            path,
            force,
        } => {
            let source = Source::resolve(git, path)?;
            let target = registry_dir()?.join(&name);
            fetch(&name, &source, &target, force)?;
            println!("Installed `{name}` into {}", target.display());
        }
        Commands::Add {
            name,
            git,
            path,
            force,
        } => {
            let manifest = project::find_manifest(None).ok_or_else(|| {
                MeltError::Io(format!(
                    "no {} found; run `melt init` or `forge init` first",
                    project::MANIFEST_FILE
                ))
            })?;
            let root = manifest
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("."));
            let registry_entry = registry_dir()?.join(&name);
            if git.is_some() || path.is_some() {
                let source = Source::resolve(git, path)?;
                // An explicit source always refreshes the registry entry.
                fetch(&name, &source, &registry_entry, true)?;
            } else if !is_package(&registry_entry) {
                return Err(MeltError::Io(format!(
                    "`{name}` is not in the Forge registry; fetch it first with `forge install {name} --git URL` or pass --git/--path"
                )));
            }
            let vendor = root.join("vendor").join(&name);
            if vendor.exists() {
                if !force {
                    return Err(MeltError::Io(format!(
                        "{} already exists; pass --force to replace it",
                        vendor.display()
                    )));
                }
                fs::remove_dir_all(&vendor)?;
            }
            copy_dir(&registry_entry, &vendor)?;
            project::add_path_dependency(&name, &vendor)?;
            println!("Added `{name}` to {}", manifest.display());
            println!("  vendored: {}", vendor.display());
        }
        Commands::Remove { name } => {
            project::remove_path_dependency(&name)?;
            println!("Removed `{name}` from the project manifest");
            println!("  note: vendored files were kept under vendor/{name}");
        }
        Commands::List => {
            let manifest_path = project::find_manifest(None).ok_or_else(|| {
                MeltError::Io(format!(
                    "no {} found in this directory tree",
                    project::MANIFEST_FILE
                ))
            })?;
            let manifest = project::read_manifest(&manifest_path)?;
            if manifest.dependencies.is_empty() {
                println!("No dependencies in {}", manifest_path.display());
            } else {
                let mut names: Vec<_> = manifest.dependencies.keys().collect();
                names.sort();
                for name in names {
                    println!("{name} -> {}", manifest.dependencies[name].display());
                }
            }
        }
        Commands::Registry => {
            println!("{}", registry_dir()?.display());
        }
    }
    Ok(())
}

enum Source {
    Git(String),
    Path(PathBuf),
}

impl Source {
    fn resolve(git: Option<String>, path: Option<PathBuf>) -> Result<Self, MeltError> {
        match (git, path) {
            (Some(url), None) => Ok(Self::Git(url)),
            (None, Some(dir)) => Ok(Self::Path(dir)),
            (None, None) => Err(MeltError::Io(
                "provide a source with --git URL or --path DIR".to_owned(),
            )),
            (Some(_), Some(_)) => unreachable!("clap conflicts_with"),
        }
    }
}

/// Fetch `source` into `target`, replacing it when `force` is set.
fn fetch(name: &str, source: &Source, target: &Path, force: bool) -> Result<(), MeltError> {
    if target.exists() {
        if !force {
            return Err(MeltError::Io(format!(
                "`{name}` is already installed at {}; pass --force to replace it",
                target.display()
            )));
        }
        fs::remove_dir_all(target)?;
    }
    fs::create_dir_all(target.parent().unwrap_or_else(|| Path::new(".")))?;
    match source {
        Source::Git(url) => {
            let status = Command::new("git")
                .args(["clone", "--depth", "1", url])
                .arg(target)
                .status()
                .map_err(|error| MeltError::Io(format!("could not run `git clone`: {error}")))?;
            if !status.success() {
                return Err(MeltError::Child(status.code().unwrap_or(1)));
            }
        }
        Source::Path(dir) => {
            if !is_package(dir) {
                return Err(MeltError::Io(format!(
                    "{} is not a Gold package (needs Gold.toml and src/lib.gold)",
                    dir.display()
                )));
            }
            copy_dir(dir, target)?;
        }
    }
    if project::package_entry(target).is_err() {
        return Err(MeltError::Io(format!(
            "fetched source for `{name}` is not a valid Gold package (needs Gold.toml and src/lib.gold)"
        )));
    }
    Ok(())
}

fn is_package(dir: &Path) -> bool {
    project::package_entry(dir).is_ok()
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), MeltError> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        if source.is_dir() {
            copy_dir(&source, &target)?;
        } else {
            fs::copy(&source, &target)?;
        }
    }
    Ok(())
}

fn registry_dir() -> Result<PathBuf, MeltError> {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .ok_or_else(|| MeltError::Io("could not determine your home directory".to_owned()))?;
    Ok(home.join(".forge").join("packages"))
}
