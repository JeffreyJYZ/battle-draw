//! Control geometry: icon buttons, the wordmark inset, the toggle and the pills.

use crate::ui::layout::{content_rect, icon_rects, pill_width, toggle_rect, unit_pill_rect};
use crate::ui::theme as t;

/// The capture's own frame, where the reference numbers were measured.
const REF: (f32, f32) = (t::REF_W, t::REF_H);
/// Our window.
const VIEWPORT: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

#[test]
fn the_last_icon_is_flush_with_the_content_right_edge() {
    for viewport in [REF, VIEWPORT] {
        let c = content_rect(viewport);
        let rects = icon_rects(viewport);
        let last = rects.last().unwrap();
        assert!(
            ((c[0] + c[2]) - (last[0] + last[2])).abs() < 1e-3,
            "icon ends at {} but content ends at {}",
            last[0] + last[2],
            c[0] + c[2]
        );
    }
}

#[test]
fn icon_buttons_are_evenly_spaced() {
    let rects = icon_rects(VIEWPORT);
    assert_eq!(rects.len(), t::ICON_BTN_COUNT);
    for w in rects.windows(2) {
        assert!(((w[1][0] - w[0][0]) - (t::ICON_BTN + t::ICON_BTN_GAP)).abs() < 1e-4);
    }
}

#[test]
fn the_wordmark_keeps_its_own_8pt_inset() {
    // The icon inset is 0; the wordmark's left inset is separate and measured, not derived.
    assert_eq!(t::ICON_INSET, 0.0);
    assert_eq!(t::WORDMARK_X, 8.0);
    assert_eq!(t::WORDMARK_Y, 12.0);
}

#[test]
fn the_toggle_is_the_reference_121_by_28() {
    let g = toggle_rect(REF);
    assert!((g[2] - 121.0).abs() < 1e-3, "width {}", g[2]);
    assert!((g[3] - 28.0).abs() < 1e-3, "height {}", g[3]);
}

#[test]
fn the_toggle_is_flush_with_the_content_bottom_right() {
    let c = content_rect(REF);
    let g = toggle_rect(REF);
    assert!(((c[0] + c[2]) - (g[0] + g[2])).abs() < 1e-3);
    assert!(((c[1] + c[3]) - (g[1] + g[3])).abs() < 1e-3);
}

#[test]
fn the_toggle_knob_fits_its_track() {
    let travel = t::TOGGLE_TRACK_W - t::TOGGLE_KNOB - 2.0;
    assert!(travel > 0.0);
    assert!(travel + t::TOGGLE_KNOB <= t::TOGGLE_TRACK_W);
    let knob = t::TOGGLE_KNOB;
    let track = t::TOGGLE_TRACK_H;
    assert!(knob <= track, "a {knob} knob does not fit a {track} track");
}

#[test]
fn pills_sit_on_the_content_bottom_line() {
    let c = content_rect(REF);
    let u = unit_pill_rect(REF, 120.0);
    let g = toggle_rect(REF);
    assert!(
        (u[1] + u[3] - (c[1] + c[3])).abs() < 1e-3,
        "unit pill not flush"
    );
    assert!(
        (g[1] + g[3] - (c[1] + c[3])).abs() < 1e-3,
        "toggle not flush"
    );
    assert!((u[0] - c[0]).abs() < 1e-3, "unit pill not flush left");
    assert!(u[0] + u[2] < g[0], "pills overlap");
}

#[test]
fn the_unit_pill_fits_between_the_content_edge_and_the_panel() {
    let p = crate::ui::layout::panel_rect(REF);
    let u = unit_pill_rect(REF, 120.0);
    assert!(u[0] + u[2] < p[0], "unit pill overlaps the panel");
    let g = toggle_rect(REF);
    assert!(g[0] > p[0] + p[2], "toggle overlaps the panel");
}

#[test]
fn pill_width_follows_the_brush_name() {
    let short = pill_width("3  Rat");
    let long = pill_width("3  Flamethrower");
    assert!(long > short, "a longer name needs a wider pill");
    assert!(short >= t::UNIT_PILL_MIN_W);
}
