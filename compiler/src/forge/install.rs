//! Forge install operations: install/add/update/remove/list/info/search,
//! plus the recursive `InstallState` installer that resolves and copies
//! packages (and their dependencies) into `forge_package/<name>`.

use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use crate::{diagnostics::MeltError, project};

use super::{
    lock::{LockEntry, package_checksum, read_lock, write_lock},
    registry::{
        fetch_registry, git_clone, read_registry_entry, resolve_registry_version, temp_dir,
    },
};

pub(super) fn install_cmd(
    registry: &str,
    name: String,
    git: Option<String>,
    path: Option<PathBuf>,
    force: bool,
    user: bool,
) -> Result<(), MeltError> {
    let (name, version) = split_name_version(&name);
    let root = operation_root(user)?;
    if user {
        fs::create_dir_all(&root)?;
    }
    let mut state = InstallState {
        registry,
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
    Ok(())
}

pub(super) fn remove_cmd(name: String, user: bool) -> Result<(), MeltError> {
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
    Ok(())
}

pub(super) fn list_cmd(user: bool) -> Result<(), MeltError> {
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
    Ok(())
}

pub(super) fn info_cmd(registry: &str, name: String, user: bool) -> Result<(), MeltError> {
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
        let index = fetch_registry(registry)?;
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
        let versions: Vec<&str> = entry.versions.iter().map(|v| v.version.as_str()).collect();
        println!("versions:    {}", versions.join(", "));
        let _ = fs::remove_dir_all(&index);
    }
    Ok(())
}

pub(super) fn search_cmd(registry: &str, query: String) -> Result<(), MeltError> {
    let index = fetch_registry(registry)?;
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
    Ok(())
}

pub(super) fn update_cmd(
    registry: &str,
    name: Option<String>,
    user: bool,
) -> Result<(), MeltError> {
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
        registry,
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
