//! Editor counts pill: per-brush counts from the drawing's strokes.

use crate::app::AppState;
use crate::battle::hud;
use crate::sim::snapshot::Snapshot;
use crate::types::{Stroke, Vec2};
use crate::ui::dump::{dump, row_with_key};
use crate::ui::theme as t;

const SIZE: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

fn push(s: &mut AppState, brush: u32, y: f32) {
    s.editor.drawing.strokes.push(Stroke {
        points: vec![Vec2 { x: 100.0, y }, Vec2 { x: 500.0, y }],
        width: 12.0,
        brush,
    });
}

#[test]
fn editor_counts_match_spawned_counts_brush_by_brush() {
    let mut s = AppState::new();
    push(&mut s, 0, 400.0);
    push(&mut s, 2, 500.0);
    let editor = s.editor.unit_counts();

    let mut s2 = AppState::new();
    push(&mut s2, 0, 400.0);
    push(&mut s2, 2, 500.0);
    s2.start_battle();
    let mut snap = Snapshot::default();
    snap.rebuild(&s2.battle.as_ref().unwrap().world);
    let battle = hud::counts(&snap);
    assert_eq!(editor, battle, "editor vs spawned");

    let rows = dump(s, SIZE);
    assert!(row_with_key(&rows, "counts").is_some());
    for (brush, _) in &editor {
        let key = format!("count-{brush}");
        assert!(
            row_with_key(&rows, &key).is_some(),
            "missing row {key}"
        );
    }
}

#[test]
fn empty_drawing_shows_no_pill() {
    let s = AppState::new();
    let rows = dump(s, SIZE);
    assert!(row_with_key(&rows, "counts").is_none());
}

#[test]
fn clearing_returns_to_no_pill() {
    let mut s = AppState::new();
    push(&mut s, 0, 400.0);
    s.editor.clear();
    let rows = dump(s, SIZE);
    assert!(row_with_key(&rows, "counts").is_none());
}

#[test]
fn pausing_the_editor_renders_the_paused_pill() {
    let mut s = AppState::new();
    s.paused = true;
    let rows = dump(s, SIZE);
    let pill = row_with_key(&rows, "paused").expect("no paused pill");
    assert!(pill.contains("PAUSED"), "{pill}");
}

#[test]
fn unpausing_removes_the_paused_pill() {
    let s = AppState::new();
    let rows = dump(s, SIZE);
    assert!(row_with_key(&rows, "paused").is_none());
}




