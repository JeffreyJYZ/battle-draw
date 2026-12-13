//! The brush-size stepper's geometry and painting: where it sits, what it clears, and the
//! dot it paints at each brush radius.

use super::*;
use crate::app::AppState;
use crate::ui::dump::{dump, row_with_key, text_of};
use crate::ui::layout;
use crate::ui::pills::{BRUSH_STEP_W, brush_stepper_rect, dot_diameter};
use crate::ui::theme as t;

#[test]
fn the_stepper_is_on_the_drawing_screen_and_absent_from_a_battle() {
    let rows = dump(AppState::headless(), REF);
    for key in [
        "brush-size",
        "brush-size-minus",
        "brush-size-plus",
        "brush-dot",
    ] {
        assert!(row_with_key(&rows, key).is_some(), "missing {key}");
    }
    assert_eq!(
        text_of(row_with_key(&rows, "brush-size-label").expect("no readout")),
        "14"
    );
    let group = row_with_key(&rows, "brush-size").expect("no stepper");
    assert!(
        group.contains("Brush size 14"),
        "group label must name the size: {group}"
    );
    let mut battle = crate::ui::dump::app_with_units();
    battle.start_battle();
    let rows = dump(battle, REF);
    for key in [
        "brush-size",
        "brush-size-minus",
        "brush-size-plus",
        "brush-dot",
        "team-toggle",
    ] {
        assert!(
            row_with_key(&rows, key).is_none(),
            "{key} leaked into battle"
        );
    }
}

#[test]
fn the_stepper_clears_the_toggle_the_panel_and_start_at_every_swept_size() {
    for size in SIZES {
        let rows = dump(crate::ui::dump::app_with_units(), size);
        let stp = rect_in(&rows, "brush-size");
        let tog = rect_in(&rows, "team-toggle");
        let panel = layout::panel_rect(size);
        let start = rect_in(&rows, "start");
        assert!(
            near(stp[2], BRUSH_STEP_W) && near(stp[3], t::TOGGLE_H),
            "{size:?} stepper size"
        );
        assert!(
            stp[0] + stp[2] <= tog[0] + 0.06,
            "{size:?} stepper meets toggle"
        );
        assert!(
            !overlaps(stp, panel),
            "{size:?} stepper overlaps panel {panel:?}"
        );
        assert!(!overlaps(stp, start), "{size:?} stepper meets START");
        let want = brush_stepper_rect(size);
        assert!(
            near(stp[0], want[0]) && near(stp[1], want[1]),
            "{size:?} stepper moved"
        );
        for key in [
            "brush-size-minus",
            "brush-size-plus",
            "brush-dot",
            "brush-dot-slot",
        ] {
            let r = rect_in(&rows, key);
            let inside = r[0] >= stp[0] - 0.06 && r[1] >= stp[1] - 0.06;
            let inside = inside && r[0] + r[2] <= stp[0] + stp[2] + 0.06;
            assert!(
                inside && r[1] + r[3] <= stp[1] + stp[3] + 0.06,
                "{size:?} {key} escapes"
            );
        }
        let lbl = rect_in(&rows, "brush-size-label");
        assert!(
            lbl[0] >= stp[0] && lbl[0] + lbl[2] <= stp[0] + stp[2] + 0.06,
            "{size:?} label escapes"
        );
    }
}

#[test]
fn the_dot_tracks_the_real_radius_and_clamps_to_its_slot() {
    // Sqrt mapping over the slot: 4 at the smallest radius, 20 at the largest.
    assert_eq!(dot_diameter(t::MIN_BRUSH_SIZE), 4.0);
    assert_eq!(
        dot_diameter(t::MAX_BRUSH_SIZE),
        20.0,
        "the largest brush fills the slot"
    );
    assert!(
        near(dot_diameter(10.0), 7.14),
        "10 separates from 4: {}",
        dot_diameter(10.0)
    );
    assert!(near(dot_diameter(14.0), 8.05), "{}", dot_diameter(14.0));
    assert!(near(dot_diameter(40.0), 11.69), "{}", dot_diameter(40.0));
    assert!(near(dot_diameter(100.0), 16.55), "{}", dot_diameter(100.0));
    let mut prev = 0.0f32;
    for size in [4.0, 14.0, 40.0, 100.0, 160.0] {
        let mut s = AppState::headless();
        s.editor.brush_size = size;
        let rows = dump(s, REF);
        let dot = rect_in(&rows, "brush-dot");
        let slot = rect_in(&rows, "brush-dot-slot");
        let want = dot_diameter(size);
        assert!(
            near(dot[2], want) && near(dot[3], want),
            "size {size}: dot {dot:?} not {want}"
        );
        assert!(
            dot[2] > prev + 1.0 && dot[2] <= slot[2] + 0.06,
            "size {size}: painted {dot:?} not strictly increasing inside slot {slot:?} after {prev}"
        );
        prev = dot[2];
        assert!(
            near(dot[0] + dot[2] * 0.5, slot[0] + slot[2] * 0.5),
            "size {size}: dot off-centre x"
        );
        assert!(
            near(dot[1] + dot[3] * 0.5, slot[1] + slot[3] * 0.5),
            "size {size}: dot off-centre y"
        );
        assert_eq!(
            text_of(row_with_key(&rows, "brush-size-label").expect("no readout")),
            format!("{}", size.round() as i32)
        );
    }
}
