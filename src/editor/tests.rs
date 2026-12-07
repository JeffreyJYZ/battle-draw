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
fn cycle_brush_stays_on_its_own_tab() {
    let mut e = EditorState::new();
    for _ in 0..9 {
        e.cycle_brush();
        assert!(e.selected_brush < 8, "left the Army row");
    }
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

fn temp_library(prefix: &str) -> EditorState {
    let mut e = EditorState::new();
    let mut p = std::env::temp_dir();
    p.push(format!(
        "{prefix}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&p);
    e.library.base = Some(p);
    e
}

#[test]
fn save_clear_load_restores_the_stroke_list_through_the_editor() {
    let mut e = temp_library("battle-draw-save-load");
    e.plan_push(Stroke {
        points: vec![Vec2 { x: 100.0, y: 200.0 }, Vec2 { x: 300.0, y: 200.0 }],
        width: 12.0,
        brush: 0,
    });
    e.plan_push(Stroke {
        points: vec![Vec2 { x: 500.0, y: 200.0 }],
        width: 8.0,
        brush: 2,
    });
    let name = e.save(false).expect("saved");
    e.clear();
    assert!(e.drawing.strokes.is_empty(), "clear must empty the canvas");

    e.library.sel = e.library.names.iter().position(|n| *n == name);
    assert!(e.load_selected(), "load must restore");
    assert_eq!(e.drawing.strokes.len(), 2);
    assert_eq!(e.drawing.strokes[0].width, 12.0);
    assert_eq!(e.drawing.strokes[1].brush, 2);
    assert!(!e.history.can_undo(), "a load resets the undo stack");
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
