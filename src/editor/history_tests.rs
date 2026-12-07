//! Undo/redo stack behaviour.

use super::*;
use crate::types::{Stroke, Vec2};

fn stroke(brush: u32) -> Stroke {
    Stroke {
        points: vec![Vec2 { x: 0.0, y: 0.0 }],
        width: 4.0,
        brush,
    }
}

#[test]
fn a_new_stack_cannot_undo_or_redo() {
    let h = History::new();
    assert!(!h.can_undo());
    assert!(!h.can_redo());
}

#[test]
fn undo_removes_the_last_pushed_stroke_and_redo_puts_it_back() {
    let mut d = Drawing::default();
    let mut h = History::new();
    h.push(&mut d, stroke(0));
    h.push(&mut d, stroke(1));
    assert_eq!(d.strokes.len(), 2);

    assert!(h.undo(&mut d));
    assert_eq!(d.strokes.len(), 1);
    assert_eq!(d.strokes[0].brush, 0);
    assert!(h.can_redo());

    assert!(h.redo(&mut d));
    assert_eq!(d.strokes.len(), 2);
    assert_eq!(d.strokes[1].brush, 1);
}

#[test]
fn clear_is_one_undoable_step() {
    let mut d = Drawing::default();
    let mut h = History::new();
    h.push(&mut d, stroke(0));
    h.push(&mut d, stroke(1));
    h.clear(&mut d);
    assert!(d.strokes.is_empty());

    assert!(h.undo(&mut d));
    assert_eq!(d.strokes.len(), 2, "one undo restores the whole clear");

    assert!(h.redo(&mut d));
    assert!(d.strokes.is_empty());
}

#[test]
fn erasing_one_stroke_undoes_that_removal_only() {
    let mut d = Drawing::default();
    let mut h = History::new();
    h.push(&mut d, stroke(7));
    h.push(&mut d, stroke(8));
    assert!(h.remove_at(&mut d, 0));
    assert_eq!(d.strokes.len(), 1);
    assert_eq!(d.strokes[0].brush, 8);

    assert!(h.undo(&mut d));
    assert_eq!(d.strokes.len(), 2);
    assert_eq!(d.strokes[0].brush, 7, "restored at its old index");
}

#[test]
fn a_new_action_after_undo_drops_the_redo_branch() {
    let mut d = Drawing::default();
    let mut h = History::new();
    h.push(&mut d, stroke(0));
    h.undo(&mut d);
    assert!(h.can_redo());
    h.push(&mut d, stroke(9));
    assert!(!h.can_redo(), "a new stroke drops the stale redo");
    assert_eq!(d.strokes[0].brush, 9);
}

#[test]
fn undo_on_an_empty_stack_is_a_no_op() {
    let mut d = Drawing::default();
    let mut h = History::new();
    assert!(!h.undo(&mut d));
    assert!(!h.redo(&mut d));
}

#[test]
fn the_stack_is_capped_and_drops_the_oldest_first() {
    let mut d = Drawing::default();
    let mut h = History::new();
    for i in 0..(UNDO_LIMIT as u32 + 5) {
        h.push(&mut d, stroke(i));
    }
    assert_eq!(h.undo_len(), UNDO_LIMIT);
    for _ in 0..UNDO_LIMIT {
        assert!(h.undo(&mut d));
    }
    assert!(!h.can_undo());
    // the first five pushes were dropped, so five strokes survive the full unwind
    assert_eq!(d.strokes.len(), 5);
}

#[test]
fn clearing_an_empty_drawing_records_nothing() {
    let mut d = Drawing::default();
    let mut h = History::new();
    h.clear(&mut d);
    assert!(!h.can_undo());
}

#[test]
fn reset_forgets_both_directions() {
    let mut d = Drawing::default();
    let mut h = History::new();
    h.push(&mut d, stroke(0));
    h.undo(&mut d);
    h.reset();
    assert!(!h.can_undo());
    assert!(!h.can_redo());
}
