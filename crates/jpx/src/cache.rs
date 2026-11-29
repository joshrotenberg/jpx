//! On-disk cache of input documents for `--cache` and `--from`.
//!
//! Each entry is a directory named by its handle, holding `doc.json` (the
//! parsed input as compact JSON) and `schema.json` (its merged JSON Schema).
//! The handle is the first 12 hex digits of the SHA-256 of the document with
//! its object keys sorted, so the same data gets the same handle in every
//! build. `doc.json`'s modification time records when the entry was last
//! written or read, and pruning removes the least recently used entries.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, bail};
use serde_json::Value;
use sha2::{Digest, Sha256};

const HANDLE_LEN: usize = 12;
const MIN_PREFIX: usize = 4;
/// Entries not used for this long are removed when a new entry is written.
const MAX_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);
/// After age pruning, the least recently used entries are removed until the
/// cache is at most this large.
const MAX_TOTAL_BYTES: u64 = 1 << 30;

/// A cached document.
pub(crate) struct Entry {
    pub handle: String,
    pub doc: PathBuf,
    pub bytes: u64,
    pub last_used: SystemTime,
}

/// The result of storing a document.
pub(crate) struct Stored {
    pub handle: String,
    pub doc: PathBuf,
    pub bytes: u64,
}

/// `$JPX_CACHE_DIR`, else `$XDG_CACHE_HOME/jpx`, else `~/.cache/jpx`.
pub(crate) fn cache_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("JPX_CACHE_DIR").filter(|d| !d.is_empty()) {
        let dir = PathBuf::from(dir);
        return Ok(if dir.is_absolute() {
            dir
        } else {
            std::env::current_dir()?.join(dir)
        });
    }
    if let Some(dir) = std::env::var_os("XDG_CACHE_HOME").filter(|d| !d.is_empty()) {
        let dir = PathBuf::from(dir);
        if !dir.is_absolute() {
            bail!("XDG_CACHE_HOME must be an absolute path; set JPX_CACHE_DIR instead");
        }
        return Ok(dir.join("jpx"));
    }
    match dirs::home_dir() {
        Some(home) => Ok(home.join(".cache").join("jpx")),
        None => bail!("cannot find the home directory; set JPX_CACHE_DIR"),
    }
}

fn is_handle(name: &str) -> bool {
    name.len() == HANDLE_LEN
        && name
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn handle_for(value: &Value) -> Result<String> {
    let canonical = serde_json::to_vec(&crate::output::sort_value_keys(value))?;
    let digest = Sha256::digest(&canonical);
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    Ok(hex[..HANDLE_LEN].to_string())
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path.parent().expect("cache file has a parent");
    let tmp = dir.join(format!(
        ".{}.tmp-{}",
        path.file_name().unwrap().to_string_lossy(),
        std::process::id()
    ));
    fs::write(&tmp, bytes).with_context(|| format!("Failed to write {}", tmp.display()))?;
    fs::rename(&tmp, path).with_context(|| format!("Failed to write {}", path.display()))?;
    Ok(())
}

fn touch(path: &Path) {
    if let Ok(file) = fs::OpenOptions::new().write(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
}

/// Save a document and its schema, returning its handle. Storing the same
/// data again reuses the entry and marks it used.
pub(crate) fn store(value: &Value) -> Result<Stored> {
    let handle = handle_for(value)?;
    let root = cache_dir()?;
    let dir = root.join(&handle);
    let doc = dir.join("doc.json");
    if doc.is_file() {
        touch(&doc);
    } else {
        fs::create_dir_all(&dir)
            .with_context(|| format!("Failed to create cache directory {}", dir.display()))?;
        let mut schema = serde_json::to_vec_pretty(&jpx_engine::schema::infer_schema(value))?;
        schema.push(b'\n');
        atomic_write(&dir.join("schema.json"), &schema)?;
        // doc.json is written last: an entry counts as cached once it exists.
        atomic_write(&doc, &serde_json::to_vec(value)?)?;
        prune(&root, &handle)?;
    }
    let bytes = fs::metadata(&doc)?.len();
    Ok(Stored { handle, doc, bytes })
}

/// Every complete entry, most recently used first.
pub(crate) fn list() -> Result<Vec<Entry>> {
    let root = cache_dir()?;
    let mut entries = Vec::new();
    let Ok(read) = fs::read_dir(&root) else {
        return Ok(entries);
    };
    for item in read.flatten() {
        let name = item.file_name().to_string_lossy().into_owned();
        if !is_handle(&name) {
            continue;
        }
        let doc = item.path().join("doc.json");
        let Ok(meta) = fs::metadata(&doc) else {
            continue;
        };
        entries.push(Entry {
            handle: name,
            doc,
            bytes: meta.len(),
            last_used: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
        });
    }
    entries.sort_by(|a, b| b.last_used.cmp(&a.last_used).then(a.handle.cmp(&b.handle)));
    Ok(entries)
}

/// The `doc.json` of the entry whose handle starts with `prefix`, marked used.
pub(crate) fn resolve(prefix: &str) -> Result<PathBuf> {
    if prefix.len() < MIN_PREFIX
        || prefix.len() > HANDLE_LEN
        || !prefix
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        bail!(
            "'{prefix}' is not a cache handle: use the {HANDLE_LEN} lowercase hex digits printed by --cache, or at least {MIN_PREFIX} of them"
        );
    }
    let matches: Vec<Entry> = list()?
        .into_iter()
        .filter(|e| e.handle.starts_with(prefix))
        .collect();
    match matches.as_slice() {
        [] => bail!(
            "No cached document matches '{prefix}' in {}. Cache one with `cmd | jpx --cache`; list entries with --cache-list.",
            cache_dir()?.display()
        ),
        [entry] => {
            touch(&entry.doc);
            Ok(entry.doc.clone())
        }
        many => bail!(
            "'{prefix}' matches {} cached documents ({}); use more digits.",
            many.len(),
            many.iter()
                .map(|e| e.handle.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn remove_entry(root: &Path, handle: &str) -> Result<()> {
    let dir = root.join(handle);
    fs::remove_dir_all(&dir).with_context(|| format!("Failed to remove {}", dir.display()))
}

/// Remove every entry. Returns how many entries and bytes were removed.
pub(crate) fn clean() -> Result<(usize, u64)> {
    let root = cache_dir()?;
    let entries = list()?;
    let bytes = entries.iter().map(|e| e.bytes).sum();
    for entry in &entries {
        remove_entry(&root, &entry.handle)?;
    }
    Ok((entries.len(), bytes))
}

/// Drop entries unused for `MAX_AGE`, then the least recently used until the
/// cache fits in `MAX_TOTAL_BYTES`. The entry just written is always kept.
fn prune(root: &Path, keep: &str) -> Result<()> {
    let now = SystemTime::now();
    let mut entries = list()?;
    entries.retain(|e| {
        let stale = now
            .duration_since(e.last_used)
            .is_ok_and(|age| age > MAX_AGE);
        if stale && e.handle != keep {
            let _ = remove_entry(root, &e.handle);
            false
        } else {
            true
        }
    });
    let mut total: u64 = entries.iter().map(|e| e.bytes).sum();
    // `list` is most recent first, so evict from the end.
    while total > MAX_TOTAL_BYTES {
        let Some(oldest) = entries.pop() else { break };
        if oldest.handle == keep {
            break;
        }
        let _ = remove_entry(root, &oldest.handle);
        total -= oldest.bytes;
    }
    Ok(())
}

/// "3m ago"-style age for `--cache-list`.
pub(crate) fn age(since: SystemTime) -> String {
    let secs = SystemTime::now()
        .duration_since(since)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    match secs {
        0..60 => format!("{secs}s ago"),
        60..3600 => format!("{}m ago", secs / 60),
        3600..86400 => format!("{}h ago", secs / 3600),
        _ => format!("{}d ago", secs / 86400),
    }
}
