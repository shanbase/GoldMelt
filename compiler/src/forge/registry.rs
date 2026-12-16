//! Forge registry access: fetching the registry index into a temp
//! directory and parsing its per-package entry files.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::diagnostics::MeltError;

#[derive(Debug, Clone)]
pub(super) struct RegistryEntry {
    pub(super) name: String,
    pub(super) description: String,
    pub(super) repository: String,
    pub(super) subdir: String,
    pub(super) versions: Vec<VersionSpec>,
}

#[derive(Debug, Clone)]
pub(super) struct VersionSpec {
    pub(super) version: String,
    pub(super) ref_: Option<String>,
}

pub(super) fn resolve_registry_version<'a>(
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

pub(super) fn read_registry_entry(
    index: &Path,
    name: &str,
) -> Result<Option<RegistryEntry>, MeltError> {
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
pub(super) fn fetch_registry(url: &str) -> Result<PathBuf, MeltError> {
    let dir = temp_dir("forge-registry");
    git_clone(url, None, &dir).map_err(|error| {
        MeltError::Io(format!(
            "could not fetch the Forge registry from {url}: {error}\nhelp: check your network connection, or set FORGE_REGISTRY_URL to a mirror"
        ))
    })?;
    Ok(dir)
}

pub(super) fn git_clone(url: &str, git_ref: Option<&str>, dest: &Path) -> Result<(), MeltError> {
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

pub(super) fn temp_dir(tag: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("{tag}-{}-{nonce}", std::process::id()));
    let _ = fs::create_dir_all(&dir);
    dir
}
