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
    /// Every stroke was removed (clear).
    Clear(Vec<Stroke>),
    /// One stroke was cut into its surviving pieces (erase): the whole list before and after.
    Replace {
        before: Vec<Stroke>,
        after: Vec<Stroke>,
    },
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

    /// Empties `d` and records the whole list, so one undo brings it back.
    pub fn clear(&mut self, d: &mut Drawing) {
        if d.strokes.is_empty() {
            return;
        }
        let strokes = std::mem::take(&mut d.strokes);
        self.record(Change::Clear(strokes));
    }

    /// Replaces the whole stroke list with `after`, recording the previous list so one undo
    /// restores it. Used by the radius eraser, which rewrites one stroke as its surviving pieces.
    /// A no-op (records nothing) when the two lists are identical.
    pub fn replace(&mut self, d: &mut Drawing, after: Vec<Stroke>) {
        let before = std::mem::replace(&mut d.strokes, after);
        if before.len() == d.strokes.len()
            && before.iter().zip(&d.strokes).all(|(a, b)| {
                a.brush == b.brush
                    && a.width == b.width
                    && a.points.len() == b.points.len()
                    && a.points.iter().zip(&b.points).all(|(p, q)| p == q)
            })
        {
            return;
        }
        self.record(Change::Replace {
            before,
            after: d.strokes.clone(),
        });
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
            Change::Clear(strokes) => {
                d.strokes.clone_from(strokes);
            }
            Change::Replace { before, .. } => {
                d.strokes.clone_from(before);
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
            Change::Clear(_) => d.strokes.clear(),
            Change::Replace { after, .. } => d.strokes.clone_from(after),
        }
        self.undo.push(change);
        true
    }
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;
