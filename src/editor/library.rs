//! Saved drawings: the library state, its file operations, and slot naming.
//!
//! The reference has no save/load of drawings ([`REPORT.md`] §1: state lives in memory and
//! `localStorage` holds only the mute flag), so this is the minimum that does not contradict
//! it: named slots written through [`crate::persist`], chosen and applied by key or a click.
//!
//! ```ignore
//! let name = e.library.save(&e.drawing);   // "Drawing 1", or the selected slot
//! e.library.load(&mut e.drawing, &name);   // Err-safe: a bad file leaves the drawing alone
//! ```
//!
//! [`REPORT.md`]: the recon report under `~/dev/rdm/battle-draw-recon`

use crate::persist::{self, PersistError};
use crate::types::Drawing;
use std::path::PathBuf;

/// Prefix every automatically named slot carries.
pub const SLOT_PREFIX: &str = "Drawing ";

/// The saved-drawing library: names on disk, the current selection, and the last note.
pub struct Library {
    /// Names on disk, sorted, as `persist::list_in` reports them.
    pub names: Vec<String>,
    /// Whether the panel is showing.
    pub open: bool,
    /// Selected row, kept across a refresh where possible.
    pub sel: Option<usize>,
    /// Overrides the platform app-data dir. Tests point this at a temp dir.
    pub base: Option<PathBuf>,
    /// One short line for the panel header, such as `Saved Drawing 2`.
    pub note: Option<String>,
}

impl Default for Library {
    fn default() -> Self {
        Self::new()
    }
}

impl Library {
    pub fn new() -> Self {
        Self {
            names: Vec::new(),
            open: false,
            sel: None,
            base: None,
            note: None,
        }
    }

    /// The directory saves and loads use: the override, else the platform app-data dir.
    pub fn dir(&self) -> Option<PathBuf> {
        self.base.clone().or_else(persist::app_data_dir)
    }

    /// Re-read the names on disk.
    pub fn refresh(&mut self) {
        self.names = self.dir().map(|b| persist::list_in(&b)).unwrap_or_default();
        self.sel = self.sel.filter(|i| *i < self.names.len());
    }

    /// The slot an overwrite writes to: the selected row, or the first free auto-name.
    pub fn target_name(&self) -> String {
        if let Some(name) = self.sel.and_then(|i| self.names.get(i)) {
            return name.clone();
        }
        self.fresh_name()
    }

    /// The first free `Drawing N` name, never one already on disk.
    pub fn fresh_name(&self) -> String {
        let mut n = 1;
        loop {
            let name = format!("{SLOT_PREFIX}{n}");
            if !self.names.contains(&name) {
                return name;
            }
            n += 1;
        }
    }

    /// Writes `drawing` to disk; `Some(name)` when the file landed.
    ///
    /// `overwrite` writes the selected slot; without it a new slot is named, so pressing save
    /// twice never silently replaces the first drawing.
    pub fn save(&mut self, drawing: &Drawing, overwrite: bool) -> Option<String> {
        let name = if overwrite {
            self.target_name()
        } else {
            self.fresh_name()
        };
        let dir = self.dir()?;
        self.note = Some(match persist::save_to(&dir, &name, drawing) {
            Ok(()) => format!("Saved {name}"),
            Err(e) => format!("Save failed: {}", short(&e)),
        });
        self.refresh();
        self.sel = if overwrite {
            self.names.iter().position(|have| *have == name)
        } else {
            None
        };
        Some(name)
    }

    /// Replaces `drawing` with the saved one under `name`; false leaves it untouched.
    pub fn load(&mut self, drawing: &mut Drawing, name: &str) -> bool {
        let Some(dir) = self.dir() else { return false };
        match persist::load_from(&dir, name) {
            Ok(d) => {
                *drawing = d;
                self.note = Some(format!("Loaded {name}"));
                self.open = false;
                true
            }
            Err(e) => {
                self.note = Some(format!("Load failed: {}", short(&e)));
                false
            }
        }
    }

    /// Removes `name` from disk and from the list.
    pub fn delete(&mut self, name: &str) {
        let Some(dir) = self.dir() else { return };
        self.note = Some(match persist::delete_in(&dir, name) {
            Ok(()) => format!("Deleted {name}"),
            Err(e) => format!("Delete failed: {}", short(&e)),
        });
        self.refresh();
        self.sel = self
            .sel
            .filter(|i| *i < self.names.len())
            .or_else(|| self.names.len().checked_sub(1));
    }

    /// The selected name, for Enter and Delete on the panel.
    pub fn selected_name(&self) -> Option<&str> {
        self.sel.and_then(|i| self.names.get(i)).map(|s| s.as_str())
    }

    /// Moves the selection by `delta`, wrapping.
    pub fn move_sel(&mut self, delta: isize) {
        let n = self.names.len();
        if n == 0 {
            self.sel = None;
            return;
        }
        let i = self.sel.unwrap_or(0) as isize + delta;
        self.sel = Some(i.rem_euclid(n as isize) as usize);
    }
}

/// A one-word reason for the header, so the panel never shows a debug dump.
fn short(e: &PersistError) -> &'static str {
    match e {
        PersistError::Io(_) => "disk error",
        PersistError::Corrupt => "corrupt file",
        PersistError::Version(_) => "newer format",
        PersistError::Oversized => "too large",
        PersistError::BadName => "bad name",
    }
}

#[cfg(test)]
#[path = "library_tests.rs"]
mod tests;
