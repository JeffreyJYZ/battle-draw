//! One transition test per state pair implemented.

use super::*;

#[test]
fn transition_idle_to_engage() {
    let ctx = state::Ctx {
        hp_ratio: 1.0,
        dist: Some(10.0),
        engage_range: 30.0,
        alert_range: 90.0,
    };
    assert_eq!(state::decide(state::IDLE, &ctx, 0.0, 0.0), state::ENGAGE);
}

#[test]
fn transition_idle_to_advance() {
    let ctx = state::Ctx {
        hp_ratio: 1.0,
        dist: Some(500.0),
        engage_range: 30.0,
        alert_range: 90.0,
    };
    assert_eq!(state::decide(state::IDLE, &ctx, 0.0, 0.0), state::ADVANCE);
}

#[test]
fn transition_advance_to_engage() {
    let ctx = state::Ctx {
        hp_ratio: 1.0,
        dist: Some(10.0),
        engage_range: 30.0,
        alert_range: 90.0,
    };
    assert_eq!(state::decide(state::ADVANCE, &ctx, 0.0, 0.0), state::ENGAGE);
}

#[test]
fn transition_idle_to_alert() {
    let ctx = state::Ctx {
        hp_ratio: 1.0,
        dist: Some(60.0),
        engage_range: 30.0,
        alert_range: 90.0,
    };
    assert_eq!(state::decide(state::IDLE, &ctx, 0.0, 0.0), state::ALERT);
}

#[test]
fn transition_alert_to_advance_after_hold() {
    let ctx = state::Ctx {
        hp_ratio: 1.0,
        dist: Some(60.0),
        engage_range: 30.0,
        alert_range: 90.0,
    };
    assert_eq!(state::decide(state::ALERT, &ctx, 0.0, 1.0), state::ALERT);
    assert_eq!(state::decide(state::ALERT, &ctx, 2.0, 1.0), state::ADVANCE);
}

#[test]
fn transition_alert_to_engage() {
    let ctx = state::Ctx {
        hp_ratio: 1.0,
        dist: Some(10.0),
        engage_range: 30.0,
        alert_range: 90.0,
    };
    assert_eq!(state::decide(state::ALERT, &ctx, 0.0, 99.0), state::ENGAGE);
}

#[test]
fn transition_engage_to_charge_via_strike() {
    let mut w = world::World::new(400.0, 400.0, 1);
    let ant = defs::index_of("Ant");
    w.units
        .push(world::mk_unit(0, 0, ant, Vec2 { x: 100.0, y: 100.0 }));
    w.units
        .push(world::mk_unit(1, 1, ant, Vec2 { x: 108.0, y: 100.0 }));
    w.units[0].state = state::ENGAGE;
    assert!(damage::strike(&mut w, 0, 1, false));
    assert_eq!(w.units[0].state, state::CHARGE);
}

#[test]
fn transition_charge_to_engage_after_timer() {
    let ctx = state::Ctx {
        hp_ratio: 1.0,
        dist: Some(10.0),
        engage_range: 30.0,
        alert_range: 90.0,
    };
    assert_eq!(state::decide(state::CHARGE, &ctx, 0.0, 1.0), state::CHARGE);
    assert_eq!(state::decide(state::CHARGE, &ctx, 2.0, 1.0), state::ENGAGE);
}

/// Below half HP is not a Flee trigger. The bundle's `0.5 * maxHp` test
/// (`c3e6031.pretty.js:4319`) is `Gt`, the threat-weighting helper, and the
/// only generic entry to Flee is the morale break (`:6123-6132`); HP reaches
/// it through the morale wound term (`:6108`, `:6115`). Reading it as a state
/// rule sent wounded units to Flee forever, because the rally guard
/// (`:6141-6143`) sits behind the same test.
#[test]
fn transition_below_half_hp_alone_does_not_flee() {
    let ctx = state::Ctx {
        hp_ratio: 0.4,
        dist: Some(10.0),
        engage_range: 30.0,
        alert_range: 90.0,
    };
    assert_eq!(state::decide(state::ENGAGE, &ctx, 0.0, 0.0), state::ENGAGE);
}

#[test]
fn transition_engage_to_advance_past_hysteresis() {
    let ctx = state::Ctx {
        hp_ratio: 1.0,
        dist: Some(100.0),
        engage_range: 30.0,
        alert_range: 90.0,
    };
    assert_eq!(state::decide(state::ENGAGE, &ctx, 0.0, 0.0), state::ADVANCE);
}
