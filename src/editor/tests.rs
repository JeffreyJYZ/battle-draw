//! Editor state tests: defaults, clearing, cycling, the spawn count, and the tab jump.

use super::*;
use crate::types::Vec2;

#[test]
fn editor_state_defaults() {
    let e = EditorState::new();
    assert_eq!(e.brush_size, theme::DEFAULT_BRUSH_SIZE);
    assert!(e.drawing.strokes.is_empty());
    assert_eq!(e.screen, Screen::Editor);
    assert!(!e.team_battle);
}

#[test]
fn clear_removes_strokes() {
    let mut e = EditorState::new();
    e.plan_push(Stroke {
        points: vec![Vec2 { x: 0.0, y: 0.0 }],
        width: 4.0,
        brush: 0,
    });
    e.clear();
    assert!(e.drawing.strokes.is_empty());
}

#[test]
fn clear_is_undoable_back_to_the_whole_list() {
    let mut e = EditorState::new();
    e.plan_push(Stroke {
        points: vec![Vec2 { x: 0.0, y: 0.0 }],
        width: 4.0,
        brush: 0,
    });
    e.plan_push(Stroke {
        points: vec![Vec2 { x: 5.0, y: 5.0 }],
        width: 4.0,
        brush: 1,
    });
    e.clear();
    assert!(e.drawing.strokes.is_empty());
    assert!(e.undo());
    assert_eq!(e.drawing.strokes.len(), 2, "one undo restores the clear");
}

#[test]
fn cycle_category_wraps() {
    let mut e = EditorState::new();
    e.cycle_category();
    assert_eq!(e.tab_index, 1);
    for _ in 0..3 {
        e.cycle_category();
    }
    assert_eq!(e.tab_index, 0);
}

#[test]
fn brush_selection_stays_inside_the_current_tab() {
    // `cycle_brush` was removed when brush cycling went: the reference's hint
    // bar lists no `]`-cycles-brush binding (PARITY.md #5). A brush change now
    // goes through the palette, which sets `selected_brush` within its own tab,
    // so the invariant to keep is that the default selection belongs to the
    // default tab.
    let e = EditorState::new();
    assert_eq!(e.tab_index, 0, "the panel opens on the first tab");
    assert!(
        e.selected_brush < 8,
        "the default brush belongs to the Army row, got {}",
        e.selected_brush
    );
    assert_eq!(e.tab_for_selected(), e.tab_index);
}

#[test]
fn unit_count_starts_at_zero_and_rises_with_a_stroke() {
    let mut e = EditorState::new();
    assert_eq!(e.unit_count(), 0);
    assert!(!e.has_units());
    e.drawing.strokes.push(Stroke {
        points: vec![Vec2 { x: 100.0, y: 400.0 }, Vec2 { x: 400.0, y: 400.0 }],
        width: 12.0,
        brush: 0,
    });
    assert!(e.unit_count() > 0, "a drawn stroke must spawn units");
    assert!(e.has_units());
}

#[test]
fn brush_name_matches_the_selection() {
    let e = EditorState::new();
    assert_eq!(e.brush_name(), "Soldier");
}

#[test]
fn jumping_to_the_selected_brush_lands_on_its_tab() {
    let mut e = EditorState::new();
    e.selected_brush = 16; // Zombie, the first Mythical brush
    e.show_selected_brush();
    assert_eq!(e.tab_index, 2);
    assert_eq!(e.brush_name(), "Zombie");
}

#[test]
fn undo_and_redo_round_trip_a_gesture() {
    let mut e = EditorState::new();
    e.plan_push(Stroke {
        points: vec![Vec2 { x: 1.0, y: 2.0 }],
        width: 4.0,
        brush: 0,
    });
    assert!(e.undo());
    assert!(e.drawing.strokes.is_empty());
    assert!(e.redo());
    assert_eq!(e.drawing.strokes.len(), 1);
}
