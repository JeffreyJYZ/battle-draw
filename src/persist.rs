//! Versioned save/load of drawn armies.
//!
//! Call shape:
//! ```ignore
//! persist::save("my army", &drawing)?;          // app-data dir, name -> <name>.json
//! for name in persist::list() { /* ... */ }     // index.json, falls back to a dir scan
//! let d = persist::load("my army")?;            // Err(Corrupt) on a bad file, never a panic
//! ```
//! On disk: one `<name>.json` per drawing plus `index.json` holding the names.
//! File body: `{"v":1,"strokes":[{"points":[{"x":..,"y":..}],"width":..,"brush":..}]}`.

mod codec;

use crate::types::Drawing;
use codec::{SerDrawing, from_ser, to_ser};
use std::fs;
use std::path::{Path, PathBuf};

pub const VERSION: u32 = 1;
pub const MAX_BYTES: usize = 256 * 1024;

/// Serialises the shared index read-modify-write inside one process.
static INDEX_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
static SUFFIX_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A process-unique, monotonic suffix: pid plus an atomic counter plus nanos, so two
/// scratch names made in the same process on the same nanos tick still differ.
fn unique_suffix() -> String {
    let n = SUFFIX_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{}-{}-{}", std::process::id(), n, nanos)
}

#[derive(Debug)]
pub enum PersistError {
    Io(std::io::Error),
    Corrupt,
    Version(u32),
    Oversized,
    BadName,
}

impl std::fmt::Display for PersistError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for PersistError {}

pub fn app_data_dir() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        std::env::var("HOME")
            .ok()
            .map(|h| PathBuf::from(h).join("Library/Application Support/battle-draw"))
    } else if cfg!(target_os = "windows") {
        std::env::var("APPDATA")
            .ok()
            .map(|p| PathBuf::from(p).join("battle-draw"))
    } else {
        std::env::var("XDG_DATA_HOME")
            .ok()
            .or_else(|| {
                std::env::var("HOME")
                    .ok()
                    .map(|h| format!("{}/.local/share", h))
            })
            .map(|p| PathBuf::from(p).join("battle-draw"))
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('/') && !name.contains('\\') && !name.contains("..")
}

/// Write `text` to `path` through a uniquely named temp file then rename, so two writers
/// of the same path never leave a half-written file behind.
fn write_atomic(path: &Path, text: &str) -> Result<(), PersistError> {
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(format!(".tmp-{}", unique_suffix()));
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, text).map_err(PersistError::Io)?;
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        // A pre-existing target cannot be replaced in place on Windows.
        Err(_) if cfg!(target_os = "windows") => {
            let _ = fs::remove_file(path);
            fs::rename(&tmp, path).map_err(PersistError::Io)
        }
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            Err(PersistError::Io(e))
        }
    }
}

pub fn save_to(base: &Path, name: &str, drawing: &Drawing) -> Result<(), PersistError> {
    if !valid_name(name) {
        return Err(PersistError::BadName);
    }
    fs::create_dir_all(base).map_err(PersistError::Io)?;
    let ser = to_ser(drawing);
    let json = serde_json::to_string(&ser).map_err(|_| PersistError::Corrupt)?;
    if json.len() > MAX_BYTES {
        return Err(PersistError::Oversized);
    }
    write_atomic(&base.join(format!("{}.json", name)), &json)?;
    // the index is a shared read-modify-write: serialise it inside the process.
    let _guard = INDEX_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut idx = list_in(base);
    if !idx.iter().any(|n| n == name) {
        idx.push(name.to_string());
    }
    idx.sort();
    let idx_json = serde_json::to_string(&idx).map_err(|_| PersistError::Corrupt)?;
    write_atomic(&base.join("index.json"), &idx_json)?;
    Ok(())
}

pub fn load_from(base: &Path, name: &str) -> Result<Drawing, PersistError> {
    if !valid_name(name) {
        return Err(PersistError::BadName);
    }
    let file = base.join(format!("{}.json", name));
    let meta = fs::metadata(&file).map_err(PersistError::Io)?;
    if meta.len() as usize > MAX_BYTES {
        return Err(PersistError::Oversized);
    }
    let text = fs::read_to_string(&file).map_err(PersistError::Io)?;
    let ser: SerDrawing = serde_json::from_str(&text).map_err(|_| PersistError::Corrupt)?;
    if ser.v != VERSION {
        return Err(PersistError::Version(ser.v));
    }
    Ok(from_ser(ser))
}

pub fn list_in(base: &Path) -> Vec<String> {
    let idx_path = base.join("index.json");
    if let Ok(text) = fs::read_to_string(&idx_path) {
        if let Ok(v) = serde_json::from_str::<Vec<String>>(&text) {
            return v;
        }
    }
    // fallback: directory scan, so a lost index still lists the drawings
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(base) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("json") {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    if stem != "index" {
                        out.push(stem.to_string());
                    }
                }
            }
        }
    }
    out.sort();
    out
}

pub fn delete_in(base: &Path, name: &str) -> Result<(), PersistError> {
    if !valid_name(name) {
        return Err(PersistError::BadName);
    }
    let _ = fs::remove_file(base.join(format!("{}.json", name)));
    let _guard = INDEX_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut idx = list_in(base);
    idx.retain(|n| n != name);
    let idx_json = serde_json::to_string(&idx).map_err(|_| PersistError::Corrupt)?;
    write_atomic(&base.join("index.json"), &idx_json)?;
    Ok(())
}

fn app_base() -> Result<PathBuf, PersistError> {
    app_data_dir().ok_or(PersistError::Io(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "no app data dir",
    )))
}

// convenience wrappers over the platform app-data dir
pub fn save(name: &str, drawing: &Drawing) -> Result<(), PersistError> {
    save_to(&app_base()?, name, drawing)
}
pub fn load(name: &str) -> Result<Drawing, PersistError> {
    load_from(&app_base()?, name)
}
pub fn list() -> Vec<String> {
    app_data_dir().map(|b| list_in(&b)).unwrap_or_default()
}
pub fn delete(name: &str) -> Result<(), PersistError> {
    delete_in(&app_base()?, name)
}

#[cfg(test)]
#[path = "persist/tests.rs"]
mod tests;
