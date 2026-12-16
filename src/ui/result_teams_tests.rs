//! Icon tests for the result team rows.

use super::*;
use crate::sim::battle::Band;
use crate::ui::result_probe::frame;
use crate::ui::result_state::{Outcome, Report, TeamId};

fn outcome() -> Outcome {
    Outcome {
        winner: Some(TeamId::Red),
        series: vec![],
        duration: 0.0,
        band: Band::Decisive,
        kills: vec![],
    }
}

fn report() -> Report {
    Report::from_counts(vec![(0, 6, 4), (7, 3, 0)], vec![(0, 4, 0), (2, 3, 0)])
}

#[test]
fn icon_slot_is_28x22_for_a_brush_row() {
    let rows = frame(outcome(), report());
    let e = rows
        .iter()
        .find(|e| e.key.as_deref() == Some("report-unit-icon-0-0"))
        .expect("icon slot");
    assert!((e.rect[2] - 28.0).abs() < 0.5, "width {}", e.rect[2]);
    assert!((e.rect[3] - 22.0).abs() < 0.5, "height {}", e.rect[3]);
}

#[test]
fn a_brush_row_has_a_canvas_child() {
    let rows = frame(outcome(), report());
    assert!(
        rows.iter()
            .any(|e| e.key.as_deref() == Some("report-unit-icon-canvas-0-0")),
        "expected a canvas inside the brush row's icon slot"
    );
}

#[test]
fn the_total_row_slot_has_no_canvas() {
    let rows = frame(outcome(), report());
    assert!(
        rows.iter()
            .any(|e| e.key.as_deref() == Some("report-unit-icon-0-2")),
        "expected the Total row's icon slot"
    );
    assert!(
        !rows
            .iter()
            .any(|e| e.key.as_deref() == Some("report-unit-icon-canvas-0-2")),
        "Total row must not draw a canvas"
    );
}

#[test]
fn sprite_shape_is_non_empty_for_a_real_brush() {
    let b = crate::data::brush_by_id(crate::types::BrushId(0)).expect("brush 0");
    assert!(!chip::sprite_shape(b, 20.0).is_empty());
}

#[test]
fn icon_slot_uses_the_reference_minus_two_vertical_margin() {
    let rows = frame(outcome(), report());
    let row = rows
        .iter()
        .find(|e| e.key.as_deref() == Some("report-unit-0-0"))
        .expect("unit row");
    let icon = rows
        .iter()
        .find(|e| e.key.as_deref() == Some("report-unit-icon-0-0"))
        .expect("icon slot");
    // The -2 top margin puts the slot's top exactly 2 px above its flex row's top.
    // At the old -3 margin this read -2.875, so the assertion fails on the old code.
    assert!(
        (icon.rect[1] - row.rect[1] + 2.0).abs() < 0.01,
        "icon top {} row top {}",
        icon.rect[1],
        row.rect[1]
    );
    assert!(
        (row.rect[3] - 18.0).abs() < 0.01,
        "row height {}",
        row.rect[3]
    );
}
