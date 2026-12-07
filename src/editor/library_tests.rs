//! Saved library and undo, round-tripped through a temp dir.

use super::*;
use crate::editor::EditorState;
use crate::types::{Stroke, Vec2};

fn tmp_lib() -> Library {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "battle-draw-library-{}-{}",
        std::process::id(),
        nanos()
    ));
    let _ = std::fs::remove_dir_all(&p);
    let mut lib = Library::new();
    lib.base = Some(p);
    lib
}

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn stroke(brush: u32, x: f32) -> Stroke {
    Stroke {
        points: vec![
            Vec2 { x, y: 10.0 },
            Vec2 {
                x: x + 20.0,
                y: 10.0,
            },
        ],
        width: 8.0,
        brush,
    }
}

#[test]
fn save_clear_load_restores_the_stroke_list() {
    let mut lib = tmp_lib();
    let mut e = EditorState::new();
    e.drawing.strokes.push(stroke(0, 100.0));
    e.drawing.strokes.push(stroke(2, 300.0));

    let name = lib.save(&e.drawing, false).expect("saved");
    e.clear();
    assert!(e.drawing.strokes.is_empty(), "clear must empty the canvas");

    assert!(lib.load(&mut e.drawing, &name));
    assert_eq!(e.drawing.strokes.len(), 2);
    assert_eq!(e.drawing.strokes[0].brush, 0);
    assert_eq!(e.drawing.strokes[1].brush, 2);
    assert_eq!(e.drawing.strokes[1].points[0].x, 300.0);
}

#[test]
fn a_fresh_save_takes_the_first_free_auto_name() {
    let mut lib = tmp_lib();
    let e = EditorState::new();
    assert_eq!(lib.save(&e.drawing, false).unwrap(), "Drawing 1");
    assert_eq!(lib.save(&e.drawing, false).unwrap(), "Drawing 2");
    assert_eq!(lib.names, vec!["Drawing 1", "Drawing 2"]);
}

#[test]
fn saving_onto_a_selected_slot_overwrites_it() {
    let mut lib = tmp_lib();
    let mut e = EditorState::new();
    e.drawing.strokes.push(stroke(0, 10.0));
    lib.save(&e.drawing, false);
    e.drawing.strokes.push(stroke(1, 50.0));
    lib.save(&e.drawing, false); // Drawing 2

    lib.sel = Some(0);
    let name = lib.save(&e.drawing, true).unwrap();
    assert_eq!(name, "Drawing 1");
    assert_eq!(lib.names.len(), 2, "an overwrite must not add a slot");
    let mut loaded = Drawing::default();
    assert!(lib.load(&mut loaded, "Drawing 1"));
    assert_eq!(loaded.strokes.len(), 2);
}

#[test]
fn deleting_a_slot_removes_it_from_disk_and_the_list() {
    let mut lib = tmp_lib();
    let e = EditorState::new();
    lib.save(&e.drawing, false);
    lib.save(&e.drawing, false);
    lib.delete("Drawing 1");
    assert_eq!(lib.names, vec!["Drawing 2"]);
    assert!(!lib.load(&mut Drawing::default(), "Drawing 1"));
}

#[test]
fn a_load_failure_leaves_the_drawing_alone() {
    let mut lib = tmp_lib();
    let mut e = EditorState::new();
    e.drawing.strokes.push(stroke(4, 1.0));
    assert!(!lib.load(&mut e.drawing, "nope"));
    assert_eq!(e.drawing.strokes.len(), 1, "a bad load must not clear");
    assert!(lib.note.as_deref().unwrap_or("").contains("failed"));
}

#[test]
fn selection_moves_and_wraps() {
    let mut lib = tmp_lib();
    let e = EditorState::new();
    lib.save(&e.drawing, false);
    lib.save(&e.drawing, false);
    lib.sel = Some(0);
    lib.move_sel(-1);
    assert_eq!(lib.sel, Some(1), "an up-key at the top wraps to the last");
    lib.move_sel(1);
    assert_eq!(lib.sel, Some(0));
}
