//! The `forge.lock` file: lock entries, lock read/write, and the
//! package checksum (SHA-256) used to detect corrupted installs.

use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{diagnostics::MeltError, project};

#[derive(Debug, Clone)]
pub(super) struct LockEntry {
    pub(super) name: String,
    pub(super) version: String,
    pub(super) source: String,
    pub(super) subdir: String,
    pub(super) checksum: String,
    pub(super) dependencies: Vec<String>,
}

pub(super) fn read_lock(root: &Path) -> Vec<LockEntry> {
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

pub(super) fn write_lock(root: &Path, entries: &[LockEntry]) -> Result<(), MeltError> {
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
pub(super) fn package_checksum(dir: &Path) -> Result<String, MeltError> {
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
