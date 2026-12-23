//! The fear field: splat, sample, decay, and its bite on morale.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::fmath::Det;
use crate::sim::morale::{self, for_unit};
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

#[test]
fn a_splat_falls_off_with_distance_and_stops_at_the_radius() {
    let mut f = FearField::new(1280.0, 720.0);
    f.splat(0, 400.0, 300.0, 1.0, DEATH_RADIUS);
    let at = f.sample(0, 400.0, 300.0);
    let near = f.sample(0, 430.0, 300.0);
    let out = f.sample(0, 400.0 + DEATH_RADIUS + 20.0, 300.0);
    assert!(at > 0.0);
    assert!(near > 0.0 && near < at, "{near} vs {at}");
    assert_eq!(out, 0.0);
}

#[test]
fn the_field_halves_every_four_seconds_and_zeroes_below_the_floor() {
    let mut f = FearField::new(1280.0, 720.0);
    f.splat(0, 400.0, 300.0, 1.0, DEATH_RADIUS);
    let v0 = f.sample(0, 400.0, 300.0);
    f.decay(HALF_LIFE);
    let v1 = f.sample(0, 400.0, 300.0);
    assert!((v1 - v0 * 0.5).abs() < 1e-4, "{v1} is not half of {v0}");
    for _ in 0..20 {
        f.decay(HALF_LIFE);
    }
    assert_eq!(f.sample(0, 400.0, 300.0), 0.0);
}

/// The noise layer is separate and decays at its own 1.5 s half-life
/// (`c3:13041`), while the faction layers keep their 4 s one.
#[test]
fn the_noise_layer_halves_every_one_and_a_half_seconds() {
    let mut f = FearField::new(1280.0, 720.0);
    f.splat(0, 400.0, 300.0, 1.0, DEATH_RADIUS);
    let t0 = f.sample(0, 400.0, 300.0);
    f.splat_noise(400.0, 300.0, 1.0, DEATH_RADIUS);
    let n0 = f.sample_noise(400.0, 300.0);
    assert!(n0 > 0.0);
    assert_eq!(
        f.sample(0, 400.0, 300.0),
        t0,
        "noise leaked into a faction layer"
    );
    assert_eq!(
        f.sample_noise(900.0, 300.0),
        0.0,
        "noise reached 500 px away"
    );
    f.decay(NOISE_HALF_LIFE);
    let n1 = f.sample_noise(400.0, 300.0);
    let t1 = f.sample(0, 400.0, 300.0);
    assert!(
        (n1 - n0 * 0.5).abs() < 1e-4,
        "noise {n1} is not half of {n0}"
    );
    let team_factor = 0.5f32.det_powf(NOISE_HALF_LIFE / HALF_LIFE);
    assert!(
        (t1 - t0 * team_factor).abs() < 1e-4,
        "faction layer used the noise half-life"
    );
}

#[test]
fn each_team_has_its_own_layer() {
    let mut f = FearField::new(1280.0, 720.0);
    f.splat(0, 400.0, 300.0, 1.0, DEATH_RADIUS);
    assert!(f.sample(0, 400.0, 300.0) > 0.0);
    assert_eq!(f.sample(1, 400.0, 300.0), 0.0);
}

/// A real death raises fear at a nearby body, not at a distant one, and that
/// fear lowers the morale target beside the casualty term.
#[test]
fn a_death_raises_fear_which_bites_morale_with_casualties() {
    let mut w = World::new(1280.0, 720.0, 5);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 200.0, y: 300.0 },
    ));
    w.units.push(mk_unit(
        1,
        0,
        index_of("Cheetah"),
        Vec2 { x: 240.0, y: 300.0 },
    ));
    w.units.push(mk_unit(
        2,
        0,
        index_of("Cheetah"),
        Vec2 { x: 900.0, y: 300.0 },
    ));
    crate::sim::damage::apply(&mut w, 0, 10_000.0, -1);
    assert!(!w.units[0].alive);
    let near = w.records.fear.sample(0, w.units[1].pos.x, w.units[1].pos.y);
    let far = w.records.fear.sample(0, w.units[2].pos.x, w.units[2].pos.y);
    assert!(near > 0.0, "the death never raised fear");
    assert_eq!(far, 0.0, "fear reached a unit 700 px away");

    let block = for_unit("Cheetah");
    let casualty = 0.5;
    let calm = morale::target(&block, 1.0, 1.0, 1.0, 0.0, casualty);
    let afraid = morale::target(&block, 1.0, 1.0, 1.0, near, casualty);
    assert!(afraid < calm, "fear did not bite alongside casualties");
    assert!((calm - afraid - near * block.fear_weight).abs() < 1e-6);
}

/// The step samples the field into the unit: `u.fear[i]` is no longer a
/// constant zero.
#[test]
fn the_step_samples_the_field_into_the_unit() {
    let mut w = World::new(1280.0, 720.0, 9);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Cheetah"),
        Vec2 { x: 200.0, y: 300.0 },
    ));
    w.records.fear.splat(0, 200.0, 300.0, 0.8, 90.0);
    let expect = w.records.fear.sample(0, 200.0, 300.0);
    crate::sim::step::perception::pass(&mut w);
    crate::sim::step::step(&mut w, 0, None, None, 1.0 / 60.0);
    assert!(w.units[0].fear > 0.0 && (w.units[0].fear - expect).abs() < 1e-6);
}

/// One nearby death leaves fear at the unit's feet, but a steady unit (full
/// HP, no casualties, even odds) must not break from it.
#[test]
fn a_single_nearby_death_does_not_break_a_steady_unit() {
    let mut w = World::new(1280.0, 720.0, 3);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 200.0, y: 300.0 },
    ));
    w.units.push(mk_unit(
        1,
        0,
        index_of("Cheetah"),
        Vec2 { x: 240.0, y: 300.0 },
    ));
    crate::sim::damage::apply(&mut w, 0, 10_000.0, -1);
    assert!(!w.units[0].alive);
    let fear = w.records.fear.sample(0, 240.0, 300.0);
    assert!(fear > 0.0, "the death left no fear at all");
    w.units[1].morale = 1.0;
    for _ in 0..240 {
        crate::sim::step::step(&mut w, 1, None, None, 1.0 / 60.0);
        assert_ne!(
            w.units[1].state,
            crate::sim::state::FLEE,
            "one body broke a steady unit"
        );
    }
}

/// A pile of bodies still moves morale measurably, but it must no longer rout:
/// 25 Soldier deaths at a Cheetah's feet leave it shaken, above its threshold.
#[test]
fn a_cluster_of_deaths_moves_morale_but_does_not_rout() {
    let mut w = World::new(1280.0, 720.0, 3);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Cheetah"),
        Vec2 { x: 400.0, y: 300.0 },
    ));
    let (death, _) = crate::sim::morale_table::fear_weights("Soldier");
    for _ in 0..25 {
        w.records.fear.splat(0, 400.0, 300.0, death, DEATH_RADIUS);
    }
    let fear = w.records.fear.sample(0, 400.0, 300.0);
    assert!(fear > 0.0, "the pile left no field");
    let block = for_unit("Cheetah");
    let calm = morale::target(&block, 1.0, 1.0, 1.0, 0.0, 0.0);
    let shaken = morale::target(&block, 1.0, 1.0, 1.0, fear, 0.0);
    assert!(
        shaken < calm - 0.01,
        "the pile never moved morale: {calm} -> {shaken}"
    );
    assert!(
        !morale::breaks(&block, shaken),
        "the pile routed it: {shaken} < {}",
        block.break_at
    );
    w.units[0].morale = 1.0;
    for _ in 0..120 {
        crate::sim::step::step(&mut w, 0, None, None, 1.0 / 60.0);
        assert_ne!(w.units[0].state, crate::sim::state::FLEE);
    }
}
