//! Cavalry brain tests: the extracted state table and Charge goal, all
//! deterministic on a bare `World`.

use super::*;
use crate::sim::defs;
use crate::sim::state;
use crate::sim::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

pub(super) fn world_with(me: &str, foe: &str, at: Vec2, foe_at: Vec2) -> World {
    let mut w = World::new(1280.0, 720.0, 1);
    w.units.push(mk_unit(0, 0, defs::index_of(me), at));
    let mut v = mk_unit(1, 1, defs::index_of(foe), foe_at);
    v.hp = 1e6;
    v.max_hp = 1e6;
    w.units.push(v);
    w
}

/// A unit that will run `step` this tick without its reaction pause swallowing
/// the movement: the target it sees is the one its pause was armed for.
pub(super) fn no_pause(w: &mut World) {
    for u in &mut w.units {
        u.next_think = u64::MAX;
        u.react_target = Some(1);
        u.react = 0.0;
    }
}

#[test]
fn the_bundle_numbers_are_the_extracted_ones() {
    // `N = 290` and `minSpeed: 130` (`c3e6031.pretty.js:15575-15578`), the charge
    // band `240` and keep `380` (`:15744`), the lead cap `0.4` (`:15757`).
    assert_eq!(FULL_SPEED, 290.0);
    assert_eq!(MIN_SPEED, 130.0);
    assert_eq!(CHARGE_RANGE, 240.0);
    assert_eq!(CHARGE_KEEP, 380.0);
    assert_eq!(LEAD_MAX, 0.4);
}

#[test]
fn cavalry_never_alerts_and_advances_outside_the_band() {
    // The brain has no Alert branch at all; the generic machine's Alert is
    // mapped away (`:15664-15769`).
    assert_eq!(
        next_state(state::IDLE, state::ALERT, 100.0, false, false),
        state::CHARGE
    );
    assert_eq!(
        next_state(state::ALERT, state::ALERT, 100.0, false, false),
        state::CHARGE
    );
    assert_eq!(
        next_state(state::IDLE, state::ALERT, 500.0, false, false),
        state::ADVANCE
    );
    assert_eq!(
        next_state(state::IDLE, state::IDLE, f32::INFINITY, false, false),
        state::ADVANCE,
        "no target still advances on the centroid"
    );
}

#[test]
fn a_charging_cavalry_keeps_its_charge_out_to_the_sight_range() {
    // The hysteresis `m` creates: `(!m && d > 240) || d > 380` (`:15744`).
    assert_eq!(
        next_state(state::CHARGE, state::ADVANCE, 300.0, false, false),
        state::CHARGE
    );
    assert_eq!(
        next_state(state::ADVANCE, state::ADVANCE, 300.0, false, false),
        state::ADVANCE
    );
    assert_eq!(
        next_state(state::CHARGE, state::ENGAGE, 400.0, false, false),
        state::ADVANCE
    );
}

#[test]
fn wet_cavalry_engages_and_burning_cavalry_flees() {
    // Water first (`:15729-15731`), burn before it (`:15675-15690`).
    assert_eq!(
        next_state(state::IDLE, state::ALERT, 100.0, true, false),
        state::ENGAGE
    );
    assert_eq!(
        next_state(state::IDLE, state::ALERT, 400.0, true, false),
        state::ADVANCE
    );
    assert_eq!(
        next_state(state::IDLE, state::IDLE, 100.0, false, true),
        state::FLEE
    );
    assert_eq!(
        next_state(state::IDLE, state::FLEE, 100.0, false, false),
        state::FLEE
    );
}

#[test]
fn an_alerted_cavalry_charges_and_moves_within_one_tick() {
    let mut w = world_with(
        "Cavalry",
        "Rat",
        Vec2 { x: 300.0, y: 300.0 },
        Vec2 { x: 400.0, y: 300.0 },
    );
    no_pause(&mut w);
    w.units[0].state = state::ALERT;
    w.units[0].timer = 0.0;
    step::step(&mut w, 0, Some(1), None, 1.0 / 60.0);
    let speed = w.units[0].vel.x.det_hypot(w.units[0].vel.y);
    assert_eq!(
        w.units[0].state,
        state::CHARGE,
        "Alert must map to Charge, not brake"
    );
    assert!(
        speed > 0.0,
        "an alerted Cavalry stood still (speed {speed})"
    );
}

#[test]
fn the_charge_goal_leads_a_moving_target_at_full_speed() {
    let mut w = world_with(
        "Cavalry",
        "Rat",
        Vec2 { x: 0.0, y: 0.0 },
        Vec2 { x: 100.0, y: 0.0 },
    );
    w.units[1].vel = Vec2 { x: 0.0, y: 50.0 };
    let g = charge_goal(&w, 0, 1);
    // `w = min(100/290, 0.4)`, `x = 100`, `k = 50*w`, normalised to `N` (`:15757-15762`).
    assert!(
        (g.x.det_hypot(g.y) - FULL_SPEED).abs() < 0.01,
        "goal {g:?} is not N long"
    );
    assert!(g.y > 0.0, "the goal ignored the target's velocity: {g:?}");
    assert!(
        (g.x - 285.79).abs() < 0.1 && (g.y - 49.33).abs() < 0.1,
        "goal {g:?}"
    );
}

#[test]
fn a_live_trample_hold_is_not_refreshed_by_later_hits() {
    // Bundle hold branch (`:15701-15720`) re-runs the trample gate every tick
    // but never re-arms; the arm at `:15763-15766` is the base Charge branch,
    // reached only after the hold expires. The `sub_state == 0` guard is that.
    let mut w = world_with(
        "Cavalry",
        "Rat",
        Vec2 { x: 300.0, y: 300.0 },
        Vec2 { x: 312.0, y: 300.0 },
    );
    w.units[0].vel = Vec2 { x: 290.0, y: 0.0 };
    w.units[0].facing = 0.0;
    w.units[0].sub_state = 1;
    w.units[0].timer = 5.0;
    strike(&mut w, 0, Some(1));
    assert_eq!(w.units[0].timer, 5.0, "a mid-hold hit moved the hold timer");
    assert_eq!(w.units[0].sub_state, 1);
    w.units[0].timer = w.time;
    strike(&mut w, 0, Some(1));
    assert_eq!(w.units[0].sub_state, 1);
    assert!(
        w.units[0].timer > w.time,
        "the expired hold was not re-armed"
    );
}

#[test]
fn the_hold_walks_along_the_heading_not_at_the_target() {
    let mut w = world_with(
        "Cavalry",
        "Rat",
        Vec2 { x: 300.0, y: 300.0 },
        Vec2 { x: 300.0, y: 400.0 },
    );
    w.units[0].vel = Vec2 { x: 290.0, y: 0.0 };
    w.units[0].sub_state = 1;
    w.units[0].timer = 10.0;
    let g = charge_goal(&w, 0, 1);
    // subState 1: `goalX = cos(heading) * N` (`:15704-15705`).
    assert!(g.y.abs() < 1e-3, "the hold turned toward the target: {g:?}");
    assert!(
        (g.x - FULL_SPEED).abs() < 1e-3,
        "the hold is not N long: {g:?}"
    );
}
