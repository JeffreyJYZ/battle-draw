//! Exact wet Engage steering and `X` melee RNG (`c3e6031.pretty.js:15729-15743`,
//! `:15888-15900`), driven through the production step and goal functions.

use super::tests::{no_pause, world_with};
use super::*;
use crate::sim::rng::Rng;
use crate::sim::state;
use crate::sim::step;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::mk_terrain;
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;
/// Inside `radius + radius + 8` (Cavalry 13.5 + Rat 4.6 + 8 = 26.1).
const CONTACT: f32 = 20.0;

/// Wet Cavalry in Engage at `foe_dx` from it, with a fixed RNG seed.
fn wet_world(seed: u64, foe_dx: f32) -> World {
    let mut w = world_with(
        "Cavalry",
        "Rat",
        Vec2 { x: 100.0, y: 100.0 },
        Vec2 {
            x: 100.0 + foe_dx,
            y: 100.0,
        },
    );
    w.rng = Rng::new(seed);
    w.terrains.push(mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 100.0, y: 100.0 },
        200.0,
    ));
    w.rebuild_water();
    no_pause(&mut w);
    w.units[0].state = state::ENGAGE;
    w.units[0].facing = 0.0;
    w
}

#[test]
fn wet_engage_stops_steering_inside_melee_reach() {
    let mut w = wet_world(1, CONTACT);
    w.units[0].cooldown = 1.0;
    let x0 = w.units[0].pos.x;
    let hp0 = w.units[1].hp;
    step::step(&mut w, 0, Some(1), None, DT);
    assert!(
        w.units[0].pos.x <= x0 + 1e-3,
        "closed in inside reach: {x0} -> {}",
        w.units[0].pos.x
    );
    assert!(
        w.units[0].vel.x <= 1e-3,
        "kept steering at the target: vel.x {}",
        w.units[0].vel.x
    );
    assert_eq!(w.units[1].hp, hp0, "struck while cooling down");
}

#[test]
fn wet_engage_still_closes_outside_melee_reach() {
    let mut w = wet_world(1, 40.0);
    w.units[0].cooldown = 1.0;
    for _ in 0..5 {
        step::step(&mut w, 0, Some(1), None, DT);
    }
    assert!(
        w.units[0].vel.x > 1.0,
        "outside reach it should walk: vel.x {}",
        w.units[0].vel.x
    );
}

#[test]
fn wet_engage_lands_exactly_one_blow_per_cooldown_at_contact() {
    let mut w = wet_world(1, CONTACT);
    let hp0 = w.units[1].hp;
    step::step(&mut w, 0, Some(1), None, DT);
    assert!(w.units[1].hp < hp0, "no blow at contact");
    let hp1 = w.units[1].hp;
    let cd = w.units[0].cooldown;
    assert!((0.8..=1.25).contains(&cd), "cooldown {cd} outside X's band");
    step::step(&mut w, 0, Some(1), None, DT);
    assert_eq!(w.units[1].hp, hp1, "a second blow inside the cooldown");
}

#[test]
fn melee_draws_cooldown_then_recoil_in_the_bundle_order() {
    // Seed 2's second draw is 0.2001 (< 0.5), so the recoil branch runs.
    let mut w = wet_world(2, CONTACT);
    let mut expect = w.rng.clone();
    let cd = expect.range(0.8, 1.25);
    let roll = expect.next_f32();
    assert!(
        roll < 0.5,
        "fixture seed no longer rolls the recoil: {roll}"
    );
    let hold = expect.range(0.8, 1.25);
    step::step(&mut w, 0, Some(1), None, DT);
    assert_eq!(w.units[0].cooldown, cd, "wrong cooldown draw");
    assert_eq!(w.units[0].sub_state, 2, "the recoil subState was not set");
    assert_eq!(w.units[0].timer, w.time + hold, "wrong recoil hold draw");
    assert_eq!(w.rng.next_u64(), expect.next_u64(), "RNG stream diverged");
}

#[test]
fn a_high_recoil_roll_leaves_the_substate_alone() {
    // Seed 1's second draw is 0.801 (>= 0.5), so only two draws are consumed.
    let mut w = wet_world(1, CONTACT);
    let mut expect = w.rng.clone();
    let cd = expect.range(0.8, 1.25);
    let roll = expect.next_f32();
    assert!(roll >= 0.5, "fixture seed no longer rolls high: {roll}");
    step::step(&mut w, 0, Some(1), None, DT);
    assert_eq!(w.units[0].cooldown, cd);
    assert_eq!(w.units[0].sub_state, 0, "recoil set on a high roll");
    assert_eq!(w.units[0].timer, 0.0, "hold timer set on a high roll");
    assert_eq!(w.rng.next_u64(), expect.next_u64(), "RNG stream diverged");
}

#[test]
fn the_recoil_hold_steers_away_at_run_speed() {
    let mut w = world_with(
        "Cavalry",
        "Rat",
        Vec2 { x: 300.0, y: 300.0 },
        Vec2 { x: 400.0, y: 300.0 },
    );
    w.units[0].sub_state = 2;
    w.units[0].timer = 10.0;
    let g = charge_goal(&w, 0, 1);
    assert!(g.x < 0.0, "the recoil did not steer away: {g:?}");
    assert!(
        (g.x.det_hypot(g.y) - 150.0).abs() < 1e-3,
        "the recoil is not runSpeed long: {g:?}"
    );
}

#[test]
fn the_contact_brake_is_cavalry_wet_engage_only() {
    // Dry Cavalry Charge keeps its lead pursuit.
    let mut c = world_with(
        "Cavalry",
        "Rat",
        Vec2 { x: 300.0, y: 300.0 },
        Vec2 { x: 312.0, y: 300.0 },
    );
    no_pause(&mut c);
    c.units[0].state = state::CHARGE;
    step::step(&mut c, 0, Some(1), None, DT);
    assert!(
        c.units[0].vel.x > 0.0,
        "the wet brake leaked onto a dry Charge: vel.x {}",
        c.units[0].vel.x
    );
    // A generic-brush Engage still walks in. 2026-12-23: this control used a
    // Boar, then a Rat, but both now run their own bundle brains
    // (`src/sim/boar.rs`, `src/sim/rat.rs`), so it uses a Zombie, which still
    // takes the generic Engage path.
    let mut b = world_with(
        "Zombie",
        "Rat",
        Vec2 { x: 300.0, y: 300.0 },
        Vec2 { x: 312.0, y: 300.0 },
    );
    no_pause(&mut b);
    b.units[0].state = state::ENGAGE;
    step::step(&mut b, 0, Some(1), None, DT);
    assert!(
        b.units[0].vel.x > 0.0,
        "the wet brake leaked onto a generic Engage: vel.x {}",
        b.units[0].vel.x
    );
}
