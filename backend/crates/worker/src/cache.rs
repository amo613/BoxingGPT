//! Stage cache: `MEDIA_ROOT/analysis/<key>/` with files and a `manifest.json`;
//! written under a temporary name first, then renamed.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// sha256 hex of bytes.
pub fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Key of a stage: sha256 over its name, code version and everything it depends on.
pub fn stage_key(stage: &str, code_version: u32, parts: &Value) -> String {
    sha256_hex(
        json!({"stage": stage, "code_version": code_version, "parts": parts})
            .to_string()
            .as_bytes(),
    )
}

/// The cache folder.
#[derive(Clone, Debug)]
pub struct Cache {
    root: PathBuf,
}

impl Cache {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Folder of a key.
    pub fn dir(&self, key: &str) -> PathBuf {
        self.root.join(key)
    }

    /// Whether a complete entry exists.
    pub fn has(&self, key: &str) -> bool {
        self.dir(key).join("manifest.json").is_file()
    }

    /// Start writing an entry.
    pub fn begin(&self, key: &str) -> Result<StageWriter> {
        let tmp = self.root.join(format!(".{key}.tmp-{}", std::process::id()));
        if tmp.exists() {
            std::fs::remove_dir_all(&tmp)?;
        }
        std::fs::create_dir_all(&tmp)?;
        Ok(StageWriter {
            tmp,
            target: self.dir(key),
        })
    }
}

/// An entry being written.
pub struct StageWriter {
    tmp: PathBuf,
    target: PathBuf,
}

impl StageWriter {
    /// Path of a file inside the entry.
    pub fn path(&self, name: &str) -> PathBuf {
        self.tmp.join(name)
    }

    /// Write the manifest (files with checksums plus `meta`) and publish the entry.
    pub fn commit(self, stage: &str, meta: Value) -> Result<PathBuf> {
        let mut files = serde_json::Map::new();
        for e in walk(&self.tmp)? {
            let rel = e.strip_prefix(&self.tmp)?.to_string_lossy().to_string();
            files.insert(rel, Value::String(sha256_hex(&std::fs::read(&e)?)));
        }
        let manifest = json!({"stage": stage, "files": files, "meta": meta});
        std::fs::write(
            self.tmp.join("manifest.json"),
            serde_json::to_vec_pretty(&manifest)?,
        )?;
        if self.target.exists() {
            std::fs::remove_dir_all(&self.target)?;
        }
        std::fs::rename(&self.tmp, &self.target)
            .with_context(|| format!("publishing {}", self.target.display()))?;
        Ok(self.target)
    }
}

fn walk(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            out.extend(walk(&p)?);
        } else {
            out.push(p);
        }
    }
    out.sort();
    Ok(out)
}

/// sha256 of a media file, remembered next to it (keyed by size and modification time).
pub fn media_sha256(path: &Path) -> Result<String> {
    let meta = std::fs::metadata(path)?;
    let stamp = format!(
        "{}:{}",
        meta.len(),
        meta.modified()?
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    );
    let side = path.with_extension("sha256");
    if let Ok(text) = std::fs::read_to_string(&side)
        && let Some((s, h)) = text.trim().split_once(' ')
        && s == stamp
    {
        return Ok(h.to_string());
    }
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 4 << 20];
    loop {
        let n = std::io::Read::read(&mut f, &mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    let _ = std::fs::write(&side, format!("{stamp} {hex}\n"));
    Ok(hex)
}
