//! What the tree says, not just its shape: labels, counts and the absence of debug text.

use super::dump::{dump, label_of, row_with_key, text_of};
use super::theme as t;
use crate::app::AppState;

const SIZE: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

#[test]
fn every_chip_draws_its_brush_name() {
    let rows = dump(AppState::new(), SIZE);
    let names: Vec<&str> = (0..8u32)
        .map(|i| label_of(row_with_key(&rows, &format!("chip-{i}")).unwrap()))
        .collect();
    assert_eq!(names[0], "Soldier");
    assert_eq!(names[7], "Ninja");
}

#[test]
fn the_counts_panel_is_absent_until_the_drawing_spawns_units() {
    let rows = dump(AppState::new(), SIZE);
    assert!(
        row_with_key(&rows, "counts").is_none(),
        "the reference shows no pill on an empty canvas"
    );
}

#[test]
fn the_counts_panel_reports_a_real_count() {
    let drawn = dump(super::dump::app_with_units(), SIZE);
    let row = row_with_key(&drawn, "count-0").unwrap();
    let n_row = row_with_key(&drawn, "count-n").unwrap();
    let count: u32 = text_of(n_row).trim().parse().unwrap();
    assert!(count > 0, "a drawn stroke must show its units: {row}");
}

#[test]
fn the_counts_panel_groups_per_brush() {
    // Two brushes in the drawing -> two rows, not one collapsed total.
    let mut state = super::dump::app_with_units();
    state.editor.drawing.strokes.push(crate::types::Stroke {
        points: vec![
            crate::types::Vec2 { x: 860.0, y: 320.0 },
            crate::types::Vec2 {
                x: 1080.0,
                y: 320.0,
            },
        ],
        width: 12.0,
        brush: 2,
    });
    let rows = dump(state, SIZE);
    assert!(row_with_key(&rows, "count-0").is_some());
    assert!(row_with_key(&rows, "count-2").is_some());
}

#[test]
fn the_toggle_reads_off_by_default() {
    let rows = dump(AppState::new(), SIZE);
    let row = row_with_key(&rows, "team-toggle").unwrap();
    assert_eq!(label_of(row), "Team battle");
    assert!(row.contains("role=switch"), "{row}");
}

#[test]
fn no_debug_string_is_drawn() {
    let rows = dump(AppState::new(), SIZE);
    for row in &rows {
        for needle in ["size 12", "strokes ", "brush Soldier", "hud", "strokes="] {
            assert!(
                !text_of(row).contains(needle),
                "debug text {needle:?} is on screen: {row}"
            );
        }
    }
    assert!(row_with_key(&rows, "hud").is_none());
}

#[test]
fn the_canvas_is_the_first_thing_painted_and_covers_the_window() {
    let rows = dump(AppState::new(), SIZE);
    let canvas = row_with_key(&rows, "canvas").unwrap();
    assert!(canvas.contains("role=image"), "{canvas}");
    assert!(
        rows[1].contains("canvas"),
        "canvas is not first child: {:?}",
        rows[0]
    );
    let [x, y, w, h] = super::dump::rect_of(canvas);
    assert_eq!((x, y, w, h), (0.0, 0.0, SIZE.0, SIZE.1));
}
