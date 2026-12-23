//! Tests for the ant retreat sub-state (item 3) and cohort casualties (item 4).
//! Kept separate from `colony_tests.rs` (the food/egg colony suite) so the two
//! features do not share a file.

use super::super::colony::retreat_on_damage;
use super::super::damage;
use super::super::defs::index_of;
use super::super::morale;
use super::super::state;
use super::super::world::{World, mk_unit};
use crate::types::Vec2;

/// The extracted ant `onDamaged` retreat (`c3e6031:23353-23356`): an ant in the
/// mid-strike sub-state that takes >= 30% of maxHp in one blow drops to the
/// retreat state; a lighter blow leaves it fighting.
#[test]
fn an_ant_retreats_only_when_the_blow_is_heavy_enough() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Ant"), Vec2 { x: 100.0, y: 100.0 }));
    w.units[0].sub_state = state::CARRY_HOLD; // mid-strike marker 2
    let max = w.units[0].max_hp;
    // A light blow (10% of maxHp) does not trigger the retreat.
    assert!(!retreat_on_damage(&mut w, 0, max * 0.1));
    assert_eq!(w.units[0].sub_state, state::CARRY_HOLD);
    // A heavy blow (>= 30%) retreats to Home.
    assert!(retreat_on_damage(&mut w, 0, max * 0.31));
    assert_eq!(w.units[0].sub_state, state::ANT_HOME);
    assert_eq!(w.units[0].state, state::IDLE);
    assert!((w.units[0].timer - (w.time + state::RETREAT_HOLD)).abs() < 1e-6);
}

/// The retreat only fires from the mid-strike sub-state, not from Foraging.
#[test]
fn an_ant_out_of_the_carry_state_does_not_retreat() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Ant"), Vec2 { x: 100.0, y: 100.0 }));
    w.units[0].sub_state = state::ANT_FORAGING;
    let max = w.units[0].max_hp;
    assert!(!retreat_on_damage(&mut w, 0, max));
    assert_eq!(w.units[0].sub_state, state::ANT_FORAGING);
}

/// The damage applier routes an ant blow into the retreat hook.
#[test]
fn damage_through_the_applier_retreats_an_ant() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Ant"), Vec2 { x: 100.0, y: 100.0 }));
    w.units[0].sub_state = state::CARRY_HOLD;
    let max = w.units[0].max_hp;
    damage::apply(&mut w, 0, max * 0.4, -1);
    assert_eq!(w.units[0].sub_state, state::ANT_HOME);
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
