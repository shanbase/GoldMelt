//! Forge — the Gold package manager.
//!
//! Forge downloads packages from the official Forge Registry index
//! (<https://github.com/shanbase/forge-registry>) into a project's
//! `forge_package/<name>` directory, records the resolution in
//! `forge.lock`, and registers a version dependency in the project
//! manifest (`melt.toml`, or legacy `Gold.toml`). Use
//! `--user` to install into the per-user package store instead.
//! Melt resolves `import <name>` against `forge_package/` automatically,
//! so an installed package participates in compilation on the next
//! `melt run` / `melt build` with no further configuration.
//!
//! Commands:
//!   forge install <name>[@<version>] [--git URL | --path DIR] [--force] [--user]
//!   forge add <name>[@<version>]          (alias for install)
//!   forge remove <name> [--user]
//!   forge list [--user]
//!   forge info <name> [--user]
//!   forge search <query>
//!   forge update [name]
//!   forge registry
//!
//! The registry URL defaults to the official index repository and can be
//! overridden with `--registry URL` or the `FORGE_REGISTRY_URL` env var
//! (a local path works too, which is how the test suite runs offline).

mod install;
mod lock;
mod registry;

use std::{path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};

use crate::diagnostics::MeltError;

const DEFAULT_REGISTRY: &str = "https://github.com/shanbase/forge-registry.git";

#[derive(Parser)]
#[command(
    name = "forge",
    version,
    about = "The Gold package manager: install project or user packages",
    after_help = "Project packages live in ./forge_package/<name>. Use --user to share packages from ~/.gold/forge_package; set MELT_USERSPACE to change that root."
)]
struct Cli {
    /// Forge Registry index repository URL (or local path).
    #[arg(long, global = true)]
    registry: Option<String>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Install a package from the registry into this project.
    Install {
        /// Package name, optionally pinned as `name@version`.
        name: String,
        /// Explicit Git repository URL instead of the registry.
        #[arg(long, conflicts_with = "path")]
        git: Option<String>,
        /// Explicit local package directory instead of the registry.
        #[arg(long)]
        path: Option<PathBuf>,
        /// Re-download even if the same version is already installed.
        #[arg(long)]
        force: bool,
        /// Install into the optional user package store instead of this project.
        #[arg(long)]
        user: bool,
    },
    /// Alias for `install` (kept for compatibility with older projects).
    Add {
        /// Package name, optionally pinned as `name@version`.
        name: String,
        #[arg(long, conflicts_with = "path")]
        git: Option<String>,
        #[arg(long)]
        path: Option<PathBuf>,
        #[arg(long)]
        force: bool,
        /// Install into the optional user package store instead of this project.
        #[arg(long)]
        user: bool,
    },
    /// Remove a package's files, lock entry, and manifest dependency.
    Remove {
        /// Package name to remove.
        name: String,
        /// Remove from the optional user package store.
        #[arg(long)]
        user: bool,
    },
    /// List installed packages and declared dependencies.
    List {
        /// List packages in the optional user package store.
        #[arg(long)]
        user: bool,
    },
    /// Show information about an installed or registry package.
    Info {
        /// Package name.
        name: String,
        /// Look in the optional user package store.
        #[arg(long)]
        user: bool,
    },
    /// Search the registry index by name.
    Search {
        /// Substring to match against package names.
        query: String,
    },
    /// Update installed packages to their latest registry version.
    Update {
        /// Package to update; defaults to every locked package.
        name: Option<String>,
        /// Update packages in the optional user package store.
        #[arg(long)]
        user: bool,
    },
    /// Print the registry URL in use.
    Registry,
}

pub fn run() -> ExitCode {
    match dispatch(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(cli: Cli) -> Result<(), MeltError> {
    let registry = cli
        .registry
        .or_else(|| std::env::var("FORGE_REGISTRY_URL").ok())
        .unwrap_or_else(|| DEFAULT_REGISTRY.to_owned());
    match cli.command {
        Commands::Install {
            name,
            git,
            path,
            force,
            user,
        }
        | Commands::Add {
            name,
            git,
            path,
            force,
            user,
        } => {
            install::install_cmd(&registry, name, git, path, force, user)?;
        }
        Commands::Remove { name, user } => install::remove_cmd(name, user)?,
        Commands::List { user } => install::list_cmd(user)?,
        Commands::Info { name, user } => install::info_cmd(&registry, name, user)?,
        Commands::Search { query } => install::search_cmd(&registry, query)?,
        Commands::Update { name, user } => install::update_cmd(&registry, name, user)?,
        Commands::Registry => {
            println!("{registry}");
        }
    }
    Ok(())
}
