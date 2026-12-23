//! Morale drives Flee: threshold, retreat direction, disengage, and regaining
//! control at the extracted rally gate.

use super::*;
use crate::sim::{defs, morale, state, step, world};

/// Wounds do not force Flee: `c3e6031.pretty.js:4319` is the `Gt` threat
/// weight, and the bundle's only generic Flee entry is the morale break
/// (`:6123-6132`). A wounded unit with steady nerve keeps fighting, which is
/// what lets it recover instead of routing forever.
#[test]
fn a_unit_below_half_hp_keeps_fighting_until_its_nerve_breaks() {
    let mut w = world::World::new(600.0, 600.0, 1);
    let soldier = defs::index_of("Soldier");
    w.units
        .push(world::mk_unit(0, 0, soldier, Vec2 { x: 200.0, y: 300.0 }));
    w.units
        .push(world::mk_unit(1, 1, soldier, Vec2 { x: 260.0, y: 300.0 }));
    w.units[0].state = state::ENGAGE;
    w.time = 10.0;
    w.units[0].hp = w.units[0].max_hp * 0.4;
    let goal = Some(Vec2 { x: 260.0, y: 300.0 });
    step::step(&mut w, 0, Some(1), goal, 1.0 / 60.0);
    assert_ne!(w.units[0].state, state::FLEE, "HP alone must not flee");
    // Broken nerve still does, at the Soldier's breakAt (0.22). Morale is its own
    // pass before the brain (`c3e6031.pretty.js:6098-6146`).
    w.units[0].morale = 0.1;
    crate::sim::step::morale_pass::pass(&mut w, 1.0 / 60.0);
    step::step(&mut w, 0, Some(1), goal, 1.0 / 60.0);
    assert_eq!(w.units[0].state, state::FLEE, "broken nerve must flee");
}

#[test]
fn flee_moves_away_from_the_threat() {
    let mut w = world::World::new(600.0, 600.0, 1);
    let soldier = defs::index_of("Soldier");
    w.units
        .push(world::mk_unit(0, 0, soldier, Vec2 { x: 200.0, y: 300.0 }));
    w.units
        .push(world::mk_unit(1, 1, soldier, Vec2 { x: 260.0, y: 300.0 }));
    w.units[0].state = state::FLEE;
    w.units[0].hp = w.units[0].max_hp * 0.3;
    let x0 = w.units[0].pos.x;
    for _ in 0..60 {
        step::step(
            &mut w,
            0,
            Some(1),
            Some(Vec2 { x: 260.0, y: 300.0 }),
            1.0 / 60.0,
        );
    }
    assert!(
        w.units[0].pos.x < x0,
        "fled toward, not away: {x0} -> {}",
        w.units[0].pos.x
    );
}

#[test]
fn a_healthy_unit_does_not_flee() {
    let mut w = world::World::new(600.0, 600.0, 1);
    let soldier = defs::index_of("Soldier");
    w.units
        .push(world::mk_unit(0, 0, soldier, Vec2 { x: 200.0, y: 300.0 }));
    w.units
        .push(world::mk_unit(1, 1, soldier, Vec2 { x: 240.0, y: 300.0 }));
    w.units[0].state = state::ENGAGE;
    for _ in 0..10 {
        step::step(&mut w, 0, Some(1), None, 1.0 / 60.0);
    }
    assert_ne!(w.units[0].state, state::FLEE);
}

#[test]
fn a_fleeing_unit_rallies_back_to_idle_after_min_flee_time() {
    let block = morale::for_unit("Soldier");
    let ctx = state::Ctx {
        hp_ratio: 1.0,
        dist: Some(10.0),
        engage_range: 30.0,
        alert_range: 90.0,
    };
    // Inside minFleeTime (2.5 s) it is still Flee.
    assert_eq!(
        state::decide_full(state::FLEE, &ctx, 0.0, 0.0, &block, 0.9, 1.0, false),
        state::FLEE
    );
    // Past 2.5 s with morale over rallyAt (0.55): regains control to Idle.
    assert_eq!(
        state::decide_full(state::FLEE, &ctx, 0.0, 0.0, &block, 0.9, 3.0, false),
        state::IDLE
    );
}

#[test]
fn a_unit_that_cannot_break_never_flees_from_morale() {
    let block = morale::for_unit("Zombie");
    assert!(!block.can_break);
    let ctx = state::Ctx {
        hp_ratio: 1.0,
        dist: Some(10.0),
        engage_range: 30.0,
        alert_range: 90.0,
    };
    assert_eq!(
        state::decide_full(state::ENGAGE, &ctx, 0.0, 0.0, &block, 0.0, 0.0, false),
        state::ENGAGE
    );
}

#[test]
fn morale_falls_when_the_odds_are_bad() {
    let block = morale::for_unit("Soldier");
    // Same HP, ten-to-one odds against: target morale is lower.
    let even = morale::target(&block, 1.0, 1.0, 1.0, 0.0, 0.0);
    let bad = morale::target(&block, 1.0, 1.0, 10.0, 0.0, 0.0);
    assert!(bad < even);
}
