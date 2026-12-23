//! Cohort casualty tests. Kept separate from `colony_tests.rs` (the food/egg
//! colony suite) so the two features do not share a file.

use super::super::damage;
use super::super::defs::index_of;
use super::super::morale;
use super::super::world::{World, mk_unit};
use crate::types::Vec2;

/// The ant's damage reaction is its colony alarm (`module527.txt:356-371`),
/// never the Cheetah's held-bite abort it was once misattributed to: a hit
/// from a hazard leaves sub_state 2 (the Cheetah's bite marker) untouched.
#[test]
fn a_damaged_ant_keeps_its_sub_state() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Ant"), Vec2 { x: 100.0, y: 100.0 }));
    w.units[0].sub_state = 2;
    let max = w.units[0].max_hp;
    damage::apply(&mut w, 0, max * 0.4, -1);
    assert_eq!(
        w.units[0].sub_state, 2,
        "an ant ran the Cheetah's hold abort on damage"
    );
}

/// A cohort's casualty ratio rises as its members die and feeds morale
/// (`c3e6031:2867`, `6107`).
#[test]
fn cohort_casualties_move_morale() {
    let mut w = World::new(600.0, 600.0, 1);
    for k in 0..4 {
        let mut u = mk_unit(
            k,
            0,
            index_of("Ape"),
            Vec2 {
                x: 100.0 + k as f32 * 10.0,
                y: 100.0,
            },
        );
        u.cohort = 0;
        w.units.push(u);
    }
    w.join_cohort(0, 0);
    w.cohorts[0].joined = 4;
    w.cohorts[0].size = 4;
    assert_eq!(w.casualty_ratio(0), 0.0);
    w.units[0].alive = false;
    w.units[1].alive = false;
    w.update_cohorts(0.0);
    assert!((w.casualty_ratio(0) - 0.5).abs() < 1e-6);
    // The Ape's target drops by casualtyWeight 0.15 * 0.5 = 0.075.
    let block = morale::for_unit("Ape");
    let fresh = morale::target(&block, 1.0, 1.0, 1.0, 0.0, 0.0);
    let mauled = morale::target(&block, 1.0, 1.0, 1.0, 0.0, w.casualty_ratio(0));
    assert!((fresh - mauled - 0.075).abs() < 1e-5);
}

/// An ungrouped unit has no casualty term.
#[test]
fn an_ungrouped_unit_has_no_casualty_penalty() {
    let w = World::new(100.0, 100.0, 1);
    assert_eq!(w.casualty_ratio(-1), 0.0);
}
