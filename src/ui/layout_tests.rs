//! Drawing-area, panel, tab and chip geometry, asserted against the reference numbers.

use crate::ui::hit::{hit_chip, hit_tab};
use crate::ui::layout::{center, chip_rects, content_rect, panel_rect, tab_rects, tab_row_width};
use crate::ui::theme as t;

/// The capture's own frame, where the reference numbers were measured.
const REF: (f32, f32) = (t::REF_W, t::REF_H);
/// Our window.
const VIEWPORT: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);
const TABS: [&str; 4] = ["Army", "Animals", "Mythical", "Terrain"];

#[test]
fn content_box_is_the_reference_size_at_the_reference_frame() {
    let c = content_rect(REF);
    assert!((c[0] - 10.0).abs() < 1e-3, "left {}", c[0]);
    assert!((c[1] - 10.0).abs() < 1e-3, "top {}", c[1]);
    assert!((c[2] - 1238.0).abs() < 1e-3, "width {}", c[2]);
    assert!((c[3] - 764.0).abs() < 1e-3, "height {}", c[3]);
    assert!(
        (c[2] / c[3] - 1.6204).abs() < 1e-3,
        "aspect {}",
        c[2] / c[3]
    );
}

#[test]
fn content_aspect_holds_at_our_window() {
    let c = content_rect(VIEWPORT);
    let aspect = c[2] / c[3];
    assert!(
        (aspect - 1.6204).abs() < 1e-3,
        "content is {}x{} = {aspect}, want 1.6204",
        c[2],
        c[3]
    );
}

#[test]
fn panel_is_the_reference_406_by_83() {
    let p = panel_rect(REF);
    assert!((p[2] - 406.0).abs() < 1e-3, "width {}", p[2]);
    assert!((p[3] - 83.0).abs() < 1e-3, "height {}", p[3]);
}

#[test]
fn panel_is_centred_on_the_drawing_area() {
    for viewport in [REF, VIEWPORT] {
        let c = content_rect(viewport);
        let p = panel_rect(viewport);
        let left = p[0] - c[0];
        let right = (c[0] + c[2]) - (p[0] + p[2]);
        assert!((left - right).abs() <= 1.0, "left {left} right {right}");
    }
}

#[test]
fn panel_bottom_is_flush_with_the_content_bottom() {
    for viewport in [REF, VIEWPORT] {
        let c = content_rect(viewport);
        let p = panel_rect(viewport);
        assert_eq!(t::PANEL_BOTTOM, 0.0);
        assert!(
            (p[1] + p[3] - (c[1] + c[3])).abs() < 1e-3,
            "panel bottom {} vs content bottom {}",
            p[1] + p[3],
            c[1] + c[3]
        );
    }
}

#[test]
fn chips_are_42_by_38_on_a_50_pitch() {
    let p = panel_rect(REF);
    let rects = chip_rects(p, 8);
    for r in &rects {
        assert!((r[2] - 42.0).abs() < 1e-3, "chip width {}", r[2]);
        assert!((r[3] - 38.0).abs() < 1e-3, "chip height {}", r[3]);
    }
    for w in rects.windows(2) {
        assert!(
            (w[1][0] - w[0][0] - 50.0).abs() < 1e-3,
            "pitch {}",
            w[1][0] - w[0][0]
        );
    }
}

#[test]
fn chip_rows_sit_inside_the_panel() {
    let p = panel_rect(REF);
    for r in &chip_rects(p, 8) {
        assert!(r[0] >= p[0], "chip starts left of panel");
        assert!(
            r[0] + r[2] <= p[0] + p[2] + 1e-3,
            "chip ends right of panel"
        );
        assert!(r[1] + r[3] <= p[1] + p[3], "chip ends below panel");
    }
}

#[test]
fn tab_row_is_the_reference_270_wide() {
    let width = tab_row_width(&TABS);
    assert!((width - 270.0).abs() < 1.0, "tab row is {width}, want 270");
    assert!(width < 326.0 * 0.9, "the row must not be 21% too wide");
}

#[test]
fn every_tab_sits_inside_the_panel() {
    let p = panel_rect(REF);
    for r in &tab_rects(p, &TABS) {
        assert!(r[0] >= p[0] && r[0] + r[2] <= p[0] + p[2] + 1e-3);
        assert!(r[1] >= p[1] && r[1] + r[3] <= p[1] + p[3]);
    }
}

#[test]
fn tabs_are_centred_and_do_not_overlap() {
    let p = panel_rect(REF);
    let rects = tab_rects(p, &TABS);
    let first = rects.first().unwrap();
    let last = rects.last().unwrap();
    let left = first[0] - p[0];
    let right = (p[0] + p[2]) - (last[0] + last[2]);
    assert!((left - right).abs() <= 1.0, "left {left} right {right}");
    for w in rects.windows(2) {
        assert!(w[0][0] + w[0][2] <= w[1][0], "tabs overlap");
    }
}

#[test]
fn chip_hit_test_round_trips() {
    let p = panel_rect(VIEWPORT);
    let rects = chip_rects(p, 8);
    for (i, r) in rects.iter().enumerate() {
        let (x, y) = center(*r);
        assert_eq!(hit_chip(&rects, x, y), Some(i));
    }
    assert_eq!(hit_chip(&rects, p[0] + 1.0, p[1] + 1.0), None);
}

#[test]
fn tab_hit_test_round_trips() {
    let p = panel_rect(VIEWPORT);
    let rects = tab_rects(p, &TABS);
    for (i, r) in rects.iter().enumerate() {
        let (x, y) = center(*r);
        assert_eq!(hit_tab(&rects, x, y), Some(i), "tab {i} missed");
    }
    assert_eq!(hit_tab(&rects, p[0] + 1.0, p[1] + 1.0), None);
}


#[cfg(test)]
#[path = "layout_sweep_tests.rs"]
mod layout_sweep_tests;
