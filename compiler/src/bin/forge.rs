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

use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    time::{SystemTime, UNIX_EPOCH},
};

use clap::{Parser, Subcommand};
use melt::{diagnostics::MeltError, project};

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

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), MeltError> {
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
            let (name, version) = split_name_version(&name);
            let root = operation_root(user)?;
            if user {
                fs::create_dir_all(&root)?;
            }
            let mut state = InstallState {
                registry: &registry,
                root: &root,
                entries: read_lock(&root),
                active: HashSet::new(),
            };
            let entry = state.install(
                &name,
                version.as_deref(),
                git.as_deref(),
                path.as_deref(),
                force,
            )?;
            write_lock(&root, &state.entries)?;
            if !user && find_manifest_path(&root).is_some() {
                project::add_version_dependency(&name, &entry.version)?;
            } else if !user {
                eprintln!(
                    "note: no melt.toml or Gold.toml found; run `melt init` to create a project that uses `{name}`"
                );
            }
            println!(
                "Installed `{}` {} into {}",
                entry.name,
                entry.version,
                forge_dir(&root, &entry.name).display()
            );
        }
        Commands::Remove { name, user } => {
            let root = operation_root(user)?;
            let mut removed = false;
            if !user
                && find_manifest_path(&root).is_some()
                && project::remove_path_dependency(&name).is_ok()
            {
                removed = true;
            }
            let mut entries = read_lock(&root);
            let before = entries.len();
            entries.retain(|entry| entry.name != name);
            if entries.len() != before {
                write_lock(&root, &entries)?;
                removed = true;
            }
            let dir = forge_dir(&root, &name);
            if dir.exists() {
                fs::remove_dir_all(&dir)?;
                removed = true;
            }
            if !removed {
                return Err(MeltError::Io(format!(
                    "`{name}` is not installed in {}",
                    root.display()
                )));
            }
            println!("Removed `{name}` from {}", root.display());
        }
        Commands::List { user } => {
            let root = operation_root(user)?;
            let entries = read_lock(&root);
            let mut installed: BTreeMap<String, String> = BTreeMap::new();
            for entry in &entries {
                installed.insert(entry.name.clone(), entry.version.clone());
            }
            let forge_root = root.join(project::FORGE_PACKAGE_DIR);
            if forge_root.is_dir()
                && let Ok(read) = fs::read_dir(&forge_root)
            {
                for item in read.flatten() {
                    let dir = item.path();
                    if dir.is_dir() && project::package_entry(&dir).is_ok() {
                        let name = item.file_name().to_string_lossy().into_owned();
                        installed.entry(name.clone()).or_insert_with(|| {
                            project::package_version(&dir).unwrap_or_else(|_| "unknown".to_owned())
                        });
                    }
                }
            }
            if installed.is_empty() {
                println!("No packages installed. Run `forge install <name>`.");
            } else {
                for (name, version) in &installed {
                    println!("{name} {version}");
                }
            }
            if !user && let Some(manifest_path) = find_manifest_path(&root) {
                let manifest = project::read_manifest(&manifest_path)?;
                let mut declared: Vec<_> = manifest.dependencies.keys().collect();
                declared.sort();
                for name in declared {
                    if !installed.contains_key(name) {
                        println!("{name} (declared, not installed — run `forge install {name}`)");
                    }
                }
            }
        }
        Commands::Info { name, user } => {
            let root = operation_root(user)?;
            if let Some(entry) = read_lock(&root)
                .into_iter()
                .find(|entry| entry.name == name)
            {
                println!("name:        {}", entry.name);
                println!("version:     {}", entry.version);
                println!("source:      {}", entry.source);
                if !entry.subdir.is_empty() {
                    println!("subdir:      {}", entry.subdir);
                }
                println!("checksum:    {}", entry.checksum);
                println!("path:        {}", forge_dir(&root, &name).display());
                if !entry.dependencies.is_empty() {
                    println!("depends on:  {}", entry.dependencies.join(", "));
                }
            } else {
                let index = fetch_registry(&registry)?;
                let entry = read_registry_entry(&index, &name)?.ok_or_else(|| {
                    MeltError::Io(format!(
                        "`{name}` is not installed and was not found in the registry at {registry}"
                    ))
                })?;
                println!("name:        {}", entry.name);
                if !entry.description.is_empty() {
                    println!("description: {}", entry.description);
                }
                println!("repository:  {}", entry.repository);
                if !entry.subdir.is_empty() {
                    println!("subdir:      {}", entry.subdir);
                }
                let versions: Vec<&str> =
                    entry.versions.iter().map(|v| v.version.as_str()).collect();
                println!("versions:    {}", versions.join(", "));
                let _ = fs::remove_dir_all(&index);
            }
        }
        Commands::Search { query } => {
            let index = fetch_registry(&registry)?;
            let packages_dir = index.join("packages");
            let mut matches: Vec<String> = Vec::new();
            if packages_dir.is_dir()
                && let Ok(read) = fs::read_dir(&packages_dir)
            {
                for item in read.flatten() {
                    let path = item.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("toml")
                        && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
                        && stem.to_lowercase().contains(&query.to_lowercase())
                    {
                        matches.push(stem.to_owned());
                    }
                }
            }
            matches.sort();
            if matches.is_empty() {
                println!("No packages matching `{query}` in the registry.");
            } else {
                for name in matches {
                    println!("{name}");
                }
            }
            let _ = fs::remove_dir_all(&index);
        }
        Commands::Update { name, user } => {
            let root = operation_root(user)?;
            let locked = read_lock(&root);
            let names: Vec<String> = match &name {
                Some(name) => vec![name.clone()],
                None => locked.iter().map(|e| e.name.clone()).collect(),
            };
            if names.is_empty() {
                println!("Nothing to update; no packages are locked.");
                return Ok(());
            }
            let mut state = InstallState {
                registry: &registry,
                root: &root,
                entries: locked,
                active: HashSet::new(),
            };
            for target in &names {
                let entry = state.install(target, None, None, None, true)?;
                if !user && find_manifest_path(&root).is_some() {
                    project::add_version_dependency(target, &entry.version)?;
                }
                println!("Updated `{}` to {}", entry.name, entry.version);
            }
            write_lock(&root, &state.entries)?;
        }
        Commands::Registry => {
            println!("{registry}");
        }
    }
    Ok(())
}

struct InstallState<'a> {
    registry: &'a str,
    root: &'a Path,
    entries: Vec<LockEntry>,
    active: HashSet<String>,
}

impl InstallState<'_> {
    /// Install `name` (optionally pinned) into `forge_package/<name>`,
    /// resolving transitive dependencies recursively. Returns the lock
    /// entry for the installed package.
    fn install(
        &mut self,
        name: &str,
        version_req: Option<&str>,
        git: Option<&str>,
        path: Option<&Path>,
        force: bool,
    ) -> Result<LockEntry, MeltError> {
        let target = forge_dir(self.root, name);
        if !force && git.is_none() && path.is_none() && target.is_dir() {
            let checksum_ok = self
                .entries
                .iter()
                .find(|e| e.name == name)
                .is_some_and(|entry| {
                    package_checksum(&target).is_ok_and(|sum| sum == entry.checksum)
                });
            let version_ok = project::package_version(&target)
                .is_ok_and(|v| version_req.is_none_or(|want| want == v));
            if checksum_ok && version_ok {
                return Ok(self
                    .entries
                    .iter()
                    .find(|e| e.name == name)
                    .unwrap()
                    .clone());
            }
            if version_ok {
                eprintln!("note: reinstalling `{name}` (missing lock entry or checksum mismatch)");
            }
        }
        if !self.active.insert(name.to_owned()) {
            return Err(MeltError::Io(format!(
                "cyclic package dependency involving `{name}`"
            )));
        }
        let result = self.install_inner(name, version_req, git, path, &target);
        self.active.remove(name);
        result
    }

    fn install_inner(
        &mut self,
        name: &str,
        version_req: Option<&str>,
        git: Option<&str>,
        path: Option<&Path>,
        target: &Path,
    ) -> Result<LockEntry, MeltError> {
        let mut cleanup: Vec<PathBuf> = Vec::new();
        let (source_root, version, source_desc, subdir) = if let Some(dir) = path {
            let dir = if dir.is_absolute() {
                dir.to_path_buf()
            } else {
                std::env::current_dir()?.join(dir)
            };
            let version = resolve_version(version_req, &project::package_version(&dir)?, name)?;
            (
                dir.clone(),
                version,
                format!("path:{}", dir.display()),
                String::new(),
            )
        } else if let Some(url) = git {
            let tmp = temp_dir(&format!("forge-{name}"));
            git_clone(url, None, &tmp)?;
            cleanup.push(tmp.clone());
            let version = resolve_version(version_req, &project::package_version(&tmp)?, name)?;
            (tmp, version, url.to_owned(), String::new())
        } else {
            let index = fetch_registry(self.registry)?;
            cleanup.push(index.clone());
            let entry = read_registry_entry(&index, name)?.ok_or_else(|| {
                MeltError::Io(format!(
                    "package `{name}` was not found in the registry at {}\nhelp: run `forge search {name}` or pass --git URL / --path DIR",
                    self.registry
                ))
            })?;
            let spec = resolve_registry_version(&entry, version_req, name)?;
            let version = spec.version.clone();
            let tmp = temp_dir(&format!("forge-{name}"));
            git_clone(&entry.repository, spec.ref_.as_deref(), &tmp)?;
            cleanup.push(tmp.clone());
            let source_root = if entry.subdir.is_empty() {
                tmp
            } else {
                tmp.join(&entry.subdir)
            };
            let manifest_version = project::package_version(&source_root).map_err(|_| {
                MeltError::Io(format!(
                    "registry package `{name}` from {} (subdir `{}`) has no valid melt.toml or Gold.toml",
                    entry.repository, entry.subdir
                ))
            })?;
            if manifest_version != version {
                return Err(MeltError::Io(format!(
                    "registry entry for `{name}` says version {version} but its melt.toml/Gold.toml says {manifest_version}; the registry index is out of date"
                )));
            }
            (
                source_root,
                version,
                entry.repository.clone(),
                entry.subdir.clone(),
            )
        };

        project::package_entry(&source_root).map_err(|message| {
            MeltError::Io(format!("`{name}` is not a valid Gold package: {message}"))
        })?;

        if target.exists() {
            fs::remove_dir_all(target)?;
        }
        copy_dir(&source_root, target)?;
        for dir in &cleanup {
            let _ = fs::remove_dir_all(dir);
        }

        let manifest =
            project::read_manifest(&project::manifest_in_dir(target).ok_or_else(|| {
                MeltError::Io(format!(
                    "installed package `{name}` has no melt.toml or Gold.toml in {}",
                    target.display()
                ))
            })?)?;
        let mut dep_names: Vec<String> = manifest.dependencies.keys().cloned().collect();
        dep_names.sort();
        let entry = LockEntry {
            name: name.to_owned(),
            version: version.clone(),
            source: source_desc,
            subdir,
            checksum: package_checksum(target)?,
            dependencies: dep_names.clone(),
        };
        self.upsert(entry.clone());

        for dependency in &dep_names {
            let declaration = manifest.dependencies[dependency].clone();
            if let Some(dep_path) = &declaration.path {
                // A path dependency inside a downloaded package is copied
                // from wherever it resolved inside that package's tree.
                let dep_target = forge_dir(self.root, dependency);
                if !dep_target.is_dir() {
                    project::package_entry(dep_path).map_err(|message| {
                        MeltError::Io(format!(
                            "package `{name}` depends on path package `{dependency}` at {}: {message}",
                            dep_path.display()
                        ))
                    })?;
                    if dep_target.exists() {
                        fs::remove_dir_all(&dep_target)?;
                    }
                    copy_dir(dep_path, &dep_target)?;
                    let dep_version = project::package_version(&dep_target)?;
                    let dep_manifest = project::read_manifest(
                        &project::manifest_in_dir(&dep_target).ok_or_else(|| {
                            MeltError::Io(format!(
                                "installed package `{dependency}` has no melt.toml or Gold.toml in {}",
                                dep_target.display()
                            ))
                        })?,
                    )?;
                    let dep_entry = LockEntry {
                        name: dependency.clone(),
                        version: dep_version,
                        source: format!("path:{}", dep_path.display()),
                        subdir: String::new(),
                        checksum: package_checksum(&dep_target)?,
                        dependencies: dep_manifest.dependencies.keys().cloned().collect(),
                    };
                    self.upsert(dep_entry);
                }
            } else {
                self.install(
                    dependency,
                    declaration.version.as_deref(),
                    None,
                    None,
                    false,
                )?;
            }
        }
        Ok(entry)
    }

    fn upsert(&mut self, entry: LockEntry) {
        if let Some(existing) = self.entries.iter_mut().find(|e| e.name == entry.name) {
            *existing = entry;
        } else {
            self.entries.push(entry);
        }
    }
}

fn split_name_version(spec: &str) -> (String, Option<String>) {
    match spec.split_once('@') {
        Some((name, version)) if !version.is_empty() => (name.to_owned(), Some(version.to_owned())),
        _ => (spec.to_owned(), None),
    }
}

fn resolve_version(want: Option<&str>, found: &str, name: &str) -> Result<String, MeltError> {
    match want {
        Some(want) if want != found => Err(MeltError::Io(format!(
            "`{name}`@{want} was requested but the source provides version {found}"
        ))),
        _ => Ok(found.to_owned()),
    }
}

fn resolve_registry_version<'a>(
    entry: &'a RegistryEntry,
    version_req: Option<&str>,
    name: &str,
) -> Result<&'a VersionSpec, MeltError> {
    if let Some(want) = version_req {
        return entry
            .versions
            .iter()
            .find(|v| v.version == want)
            .ok_or_else(|| {
                MeltError::Io(format!(
                    "package `{name}` has no version {want} in the registry (available: {})",
                    entry
                        .versions
                        .iter()
                        .map(|v| v.version.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            });
    }
    entry
        .versions
        .iter()
        .max_by(|a, b| compare_versions(&a.version, &b.version))
        .ok_or_else(|| MeltError::Io(format!("registry entry for `{name}` lists no versions")))
}

fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let key = |v: &str| {
        v.split(|c: char| !c.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    key(a).cmp(&key(b))
}

#[derive(Debug, Clone)]
struct RegistryEntry {
    name: String,
    description: String,
    repository: String,
    subdir: String,
    versions: Vec<VersionSpec>,
}

#[derive(Debug, Clone)]
struct VersionSpec {
    version: String,
    ref_: Option<String>,
}

fn read_registry_entry(index: &Path, name: &str) -> Result<Option<RegistryEntry>, MeltError> {
    let file = index.join("packages").join(format!("{name}.toml"));
    if !file.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(&file)?;
    let value: toml::Value = text.parse().map_err(|error| {
        MeltError::Io(format!(
            "invalid registry entry {}: {error}",
            file.display()
        ))
    })?;
    parse_registry_entry(&value, name).map(Some)
}

fn parse_registry_entry(
    value: &toml::Value,
    fallback_name: &str,
) -> Result<RegistryEntry, MeltError> {
    let package = value
        .get("package")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| MeltError::Io("registry entry is missing its [package] table".to_owned()))?;
    let get = |key: &str| package.get(key).and_then(toml::Value::as_str).unwrap_or("");
    let repository = get("repository");
    if repository.is_empty() {
        return Err(MeltError::Io(
            "registry entry is missing package.repository".to_owned(),
        ));
    }
    let mut versions = Vec::new();
    if let Some(list) = value.get("version").and_then(toml::Value::as_array) {
        for item in list {
            let version = item
                .get("version")
                .and_then(toml::Value::as_str)
                .ok_or_else(|| {
                    MeltError::Io("registry [[version]] entry is missing `version`".to_owned())
                })?;
            versions.push(VersionSpec {
                version: version.to_owned(),
                ref_: item
                    .get("ref")
                    .and_then(toml::Value::as_str)
                    .map(str::to_owned),
            });
        }
    }
    if versions.is_empty() && !get("version").is_empty() {
        let r = get("ref");
        versions.push(VersionSpec {
            version: get("version").to_owned(),
            ref_: (!r.is_empty()).then(|| r.to_owned()),
        });
    }
    let declared = get("name");
    Ok(RegistryEntry {
        name: if declared.is_empty() {
            fallback_name.to_owned()
        } else {
            declared.to_owned()
        },
        description: get("description").to_owned(),
        repository: repository.to_owned(),
        subdir: get("subdir").to_owned(),
        versions,
    })
}

/// Clone the registry index into a fresh temp directory and return its path.
fn fetch_registry(url: &str) -> Result<PathBuf, MeltError> {
    let dir = temp_dir("forge-registry");
    git_clone(url, None, &dir).map_err(|error| {
        MeltError::Io(format!(
            "could not fetch the Forge registry from {url}: {error}\nhelp: check your network connection, or set FORGE_REGISTRY_URL to a mirror"
        ))
    })?;
    Ok(dir)
}

fn git_clone(url: &str, git_ref: Option<&str>, dest: &Path) -> Result<(), MeltError> {
    let mut args = vec!["clone".to_owned(), "--depth".to_owned(), "1".to_owned()];
    if let Some(r) = git_ref {
        args.push("--branch".to_owned());
        args.push(r.to_owned());
    }
    args.push(url.to_owned());
    args.push(dest.to_string_lossy().into_owned());
    let output = Command::new("git")
        .args(&args)
        .output()
        .map_err(|error| MeltError::Io(format!("could not run `git clone`: {error}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: Vec<&str> = stderr
            .lines()
            .filter(|l| !l.is_empty())
            .rev()
            .take(2)
            .collect();
        let message: Vec<&str> = tail.into_iter().rev().collect();
        return Err(MeltError::Io(format!(
            "`git clone {url}` failed: {}",
            message.join(" ").trim()
        )));
    }
    Ok(())
}

fn temp_dir(tag: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("{tag}-{}-{nonce}", std::process::id()));
    let _ = fs::create_dir_all(&dir);
    dir
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), MeltError> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let entry_name = entry.file_name();
        if matches!(entry_name.to_str(), Some(".git" | "target" | ".melt")) && entry.path().is_dir()
        {
            continue;
        }
        let source = entry.path();
        let target = to.join(&entry_name);
        if source.is_dir() {
            copy_dir(&source, &target)?;
        } else {
            fs::copy(&source, &target)?;
        }
    }
    Ok(())
}

fn project_root() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if let Some(manifest) = project::find_manifest(Some(&cwd)) {
        return manifest.parent().map(Path::to_path_buf).unwrap_or(cwd);
    }
    cwd
}

fn operation_root(user: bool) -> Result<PathBuf, MeltError> {
    if user {
        project::user_space_root().map_err(MeltError::Io)
    } else {
        Ok(project_root())
    }
}

fn find_manifest_path(root: &Path) -> Option<PathBuf> {
    project::manifest_in_dir(root)
}

fn forge_dir(root: &Path, name: &str) -> PathBuf {
    root.join(project::FORGE_PACKAGE_DIR).join(name)
}

#[derive(Debug, Clone)]
struct LockEntry {
    name: String,
    version: String,
    source: String,
    subdir: String,
    checksum: String,
    dependencies: Vec<String>,
}

fn read_lock(root: &Path) -> Vec<LockEntry> {
    let file = root.join(project::LOCK_FILE);
    let Ok(text) = fs::read_to_string(&file) else {
        return Vec::new();
    };
    let Ok(value) = text.parse::<toml::Value>() else {
        return Vec::new();
    };
    let Some(list) = value.get("package").and_then(toml::Value::as_array) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for item in list {
        let get = |key: &str| {
            item.get(key)
                .and_then(toml::Value::as_str)
                .unwrap_or("")
                .to_owned()
        };
        let dependencies = item
            .get("dependencies")
            .and_then(toml::Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(toml::Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        entries.push(LockEntry {
            name: get("name"),
            version: get("version"),
            source: get("source"),
            subdir: get("subdir"),
            checksum: get("checksum"),
            dependencies,
        });
    }
    entries
}

fn write_lock(root: &Path, entries: &[LockEntry]) -> Result<(), MeltError> {
    let mut sorted: Vec<LockEntry> = entries.to_vec();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    sorted.dedup_by(|a, b| a.name == b.name);
    if sorted.is_empty() {
        let lock = root.join(project::LOCK_FILE);
        if lock.is_file() {
            fs::remove_file(&lock)?;
        }
        return Ok(());
    }
    let packages: Vec<toml::Value> = sorted
        .iter()
        .map(|entry| {
            let mut table = toml::map::Map::new();
            let mut put = |key: &str, value: &str| {
                table.insert(key.to_owned(), toml::Value::String(value.to_owned()));
            };
            put("name", &entry.name);
            put("version", &entry.version);
            put("source", &entry.source);
            if !entry.subdir.is_empty() {
                put("subdir", &entry.subdir);
            }
            put("checksum", &entry.checksum);
            table.insert(
                "dependencies".to_owned(),
                toml::Value::Array(
                    entry
                        .dependencies
                        .iter()
                        .map(|d| toml::Value::String(d.clone()))
                        .collect(),
                ),
            );
            toml::Value::Table(table)
        })
        .collect();
    let mut root_table = toml::map::Map::new();
    root_table.insert("package".to_owned(), toml::Value::Array(packages));
    let body = toml::to_string_pretty(&toml::Value::Table(root_table))
        .map_err(|error| MeltError::Io(format!("could not write forge.lock: {error}")))?;
    fs::write(
        root.join(project::LOCK_FILE),
        format!("# forge.lock — written by Forge. Do not edit by hand.\n\n{body}"),
    )?;
    Ok(())
}

/// SHA-256 over every file's relative path and contents, in sorted order.
/// Used to detect corrupted or hand-edited installs in `forge.lock`.
fn package_checksum(dir: &Path) -> Result<String, MeltError> {
    let mut files: Vec<PathBuf> = Vec::new();
    collect_files(dir, &mut files)?;
    files.sort();
    let mut hasher = Sha256::new();
    for file in &files {
        let relative = file
            .strip_prefix(dir)
            .unwrap_or(file)
            .to_string_lossy()
            .replace('\\', "/");
        hasher.update(relative.as_bytes());
        hasher.update(&[0]);
        hasher.update(&fs::read(file)?);
        hasher.update(&[0]);
    }
    Ok(hasher.finish_hex())
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), MeltError> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buffer_len: usize,
    total_len: u64,
}

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

impl Sha256 {
    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buffer: [0; 64],
            buffer_len: 0,
            total_len: 0,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total_len = self.total_len.wrapping_add(data.len() as u64);
        if self.buffer_len > 0 {
            let take = (64 - self.buffer_len).min(data.len());
            self.buffer[self.buffer_len..self.buffer_len + take].copy_from_slice(&data[..take]);
            self.buffer_len += take;
            data = &data[take..];
            if self.buffer_len == 64 {
                let block = self.buffer;
                self.compress(&block);
                self.buffer_len = 0;
            }
        }
        while data.len() >= 64 {
            let (block, rest) = data.split_at(64);
            let mut owned = [0u8; 64];
            owned.copy_from_slice(block);
            self.compress(&owned);
            data = rest;
        }
        if !data.is_empty() {
            self.buffer[..data.len()].copy_from_slice(data);
            self.buffer_len = data.len();
        }
    }

    fn finish_hex(mut self) -> String {
        let bit_len = self.total_len.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buffer_len != 56 {
            self.update(&[0]);
        }
        self.buffer[self.buffer_len..self.buffer_len + 8].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buffer;
        self.compress(&block);
        self.state
            .iter()
            .map(|word| format!("{word:08x}"))
            .collect()
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h) = (
            self.state[0],
            self.state[1],
            self.state[2],
            self.state[3],
            self.state[4],
            self.state[5],
            self.state[6],
            self.state[7],
        );
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (acc, value) in self.state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *acc = acc.wrapping_add(value);
        }
    }
}
