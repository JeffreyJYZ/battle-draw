//! The Mage's raise channel published from its cast sub-state and timer:
//! `St = clamp01(1 - (timer - now) / 0.5)` (`c3e6031.pretty.js:24092-24093`), written
//! `v_pose.w` (`:26292`) and read by the shape-21 staff branch (`:22213`).

use super::super::defs::index_of;
use super::super::world::{World, mk_unit};
use super::*;
use crate::types::Vec2;

const NOW: f32 = 10.0;

fn raise_of(brush: &str, sub_state: u8, timer: f32) -> f32 {
    let mut w = World::new(100.0, 100.0, 1);
    w.time = NOW;
    let mut u = mk_unit(0, 0, index_of(brush), Vec2 { x: 10.0, y: 10.0 });
    u.sub_state = sub_state;
    u.timer = timer;
    w.units.push(u);
    let mut s = Snapshot::default();
    s.rebuild(&w);
    s.motion[0].raise
}

#[test]
fn the_mage_raise_ramps_over_the_last_half_second_of_its_cast() {
    // The cast sets timer = now + z, z = [0.35, 0.55, 0.6] (`:19140`), so the three
    // spells start at 0.3, 0 and 0 and all reach 1 as the timer expires.
    assert!((raise_of("Mage", 1, NOW + 0.35) - 0.3).abs() < 1e-6);
    assert_eq!(raise_of("Mage", 2, NOW + 0.55), 0.0);
    assert_eq!(raise_of("Mage", 3, NOW + 0.6), 0.0);
    assert!((raise_of("Mage", 1, NOW + 0.25) - 0.5).abs() < 1e-6);
    assert_eq!(raise_of("Mage", 1, NOW), 1.0);
    assert_eq!(
        raise_of("Mage", 1, NOW - 1.0),
        1.0,
        "clamped past the timer"
    );
}

#[test]
fn no_cast_and_no_other_brush_publish_a_raise() {
    assert_eq!(raise_of("Mage", 0, NOW + 0.35), 0.0, "no cast, no raise");
    assert_eq!(raise_of("Soldier", 1, NOW + 0.35), 0.0);
    assert_eq!(raise_of("Necromancer", 1, NOW + 0.35), 0.0);
}
