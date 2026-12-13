//! The pre-existing pill cases: unit pill width and the team toggle's own geometry.

use super::*;
use crate::ui::layout;
use crate::ui::theme as t;

#[test]
fn unit_pill_never_unreadable() {
    for name in ["Rat", "Flamethrower", "Banana Peel", "Necromancer"] {
        assert!(layout::pill_width(name) >= t::UNIT_PILL_MIN_W);
    }
}
#[test]
fn the_toggle_is_the_reference_size() {
    let r = layout::toggle_rect((t::REF_W, t::REF_H));
    assert!(near(r[2], 121.0) && near(r[3], 28.0));
}
#[test]
fn the_toggle_fits_its_own_contents() {
    let label = "Team battle".chars().count() as f32 * 6.2;
    let need = 6.0 + t::TOGGLE_TRACK_W + 5.0 + label + 6.0;
    assert!(need <= 121.0, "contents need {need} of 121");
}
#[test]
fn toggle_knob_stays_inside_its_track() {
    let travel = t::TOGGLE_TRACK_W - t::TOGGLE_KNOB - 2.0;
    assert!(travel > 0.0 && travel + t::TOGGLE_KNOB <= t::TOGGLE_TRACK_W);
}
