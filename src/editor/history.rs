//! Stroke-level undo/redo.
//!
//! The reference has no undo: the bundle carries no `undo`/`redo` identifier and no
//! `ctrlKey`/`metaKey` read at all, and the report records "Undo not observed (no undo button)"
//! plus "no undo shortcut found in bundle". This stack is deliberately app-side only, so it is
//! never mistaken for a reimplementation of reference behaviour.

use crate::types::{Drawing, Stroke};

/// Depth the history is capped at, so a long session cannot grow without bound.
pub const UNDO_LIMIT: usize = 128;

/// What one reversible action did to the stroke list.
#[derive(Clone, Debug)]
pub enum Change {
    /// A stroke was appended at the end.
    Push(Stroke),
    /// A stroke was removed from `index`.
    Remove { index: usize, stroke: Stroke },
    /// Every stroke was removed (clear).
    Clear(Vec<Stroke>),
}

/// An undo/redo stack of [`Change`]s.
pub struct History {
    undo: Vec<Change>,
    redo: Vec<Change>,
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

impl History {
    pub fn new() -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    /// Whether an undo would change anything. Test-only today; the UI drives undo through
    /// [`History::undo`]'s return value.
    #[cfg(test)]
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether a redo would change anything.
    #[cfg(test)]
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// How many undo steps are stacked.
    #[cfg(test)]
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Records `change` as the next undoable step and drops any redo branch.
    pub fn record(&mut self, change: Change) {
        self.redo.clear();
        self.undo.push(change);
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
        }
    }

    /// Appends a stroke to `d` and records it.
    pub fn push(&mut self, d: &mut Drawing, stroke: Stroke) {
        d.strokes.push(stroke.clone());
        self.record(Change::Push(stroke));
    }

    /// Removes the stroke at `index` from `d` and records it.
    pub fn remove_at(&mut self, d: &mut Drawing, index: usize) -> bool {
        if index >= d.strokes.len() {
            return false;
        }
        let stroke = d.strokes.remove(index);
        self.record(Change::Remove { index, stroke });
        true
    }

    /// Empties `d` and records the whole list, so one undo brings it back.
    pub fn clear(&mut self, d: &mut Drawing) {
        if d.strokes.is_empty() {
            return;
        }
        let strokes = std::mem::take(&mut d.strokes);
        self.record(Change::Clear(strokes));
    }

    /// Reverses the last change; false when there is none.
    pub fn undo(&mut self, d: &mut Drawing) -> bool {
        let Some(change) = self.undo.pop() else {
            return false;
        };
        match &change {
            Change::Push(_) => {
                d.strokes.pop();
            }
            Change::Remove { index, stroke } => {
                let at = (*index).min(d.strokes.len());
                d.strokes.insert(at, stroke.clone());
            }
            Change::Clear(strokes) => {
                d.strokes.clone_from(strokes);
            }
        }
        self.redo.push(change);
        true
    }

    /// Reapplies the last undone change; false when there is none.
    pub fn redo(&mut self, d: &mut Drawing) -> bool {
        let Some(change) = self.redo.pop() else {
            return false;
        };
        match &change {
            Change::Push(stroke) => d.strokes.push(stroke.clone()),
            Change::Remove { index, .. } => {
                if *index < d.strokes.len() {
                    d.strokes.remove(*index);
                }
            }
            Change::Clear(_) => d.strokes.clear(),
        }
        self.undo.push(change);
        true
    }

    /// Drops all history, for a load that replaces the drawing wholesale.
    pub fn reset(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;
