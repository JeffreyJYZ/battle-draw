//! Exact `X` melee (`c3e6031.pretty.js:15888-15900`) driven through the
//! production step: 32 base damage, shield multiplier, push/stun by mass, and
//! the blocked-hit spark with its draws.

use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::dust::DustKind;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::step;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;
const PI: f32 = std::f32::consts::PI;
/// Extracted `r.h(t, e, 32, i)` (`:15892`).
const X_DAMAGE: f32 = 32.0;

/// Wet Cavalry in Engage 12 px from the foe, with a fixed seed.
fn wet_duel(foe: &str, seed: u64) -> World {
    let mut w = World::new(1280.0, 720.0, seed);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Cavalry"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    let mut v = mk_unit(1, 1, index_of(foe), Vec2 { x: 312.0, y: 300.0 });
    v.hp = 1e6;
    v.max_hp = 1e6;
    w.units.push(v);
    w.terrains.push(mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 300.0, y: 300.0 },
        200.0,
    ));
    w.rebuild_water();
    for u in &mut w.units {
        u.next_think = u64::MAX;
        u.react_target = Some(1);
        u.react = 0.0;
    }
    w.units[0].state = state::ENGAGE;
    w.units[0].facing = 0.0;
    w
}

#[test]
fn x_deals_32_damage_not_the_brush_55() {
    let mut w = wet_duel("Rat", 1);
    let hp0 = w.units[1].hp;
    step::step(&mut w, 0, Some(1), None, DT);
    let lost = hp0 - w.units[1].hp;
    assert!(
        (lost - X_DAMAGE).abs() < 0.2,
        "X dealt {lost}, not {X_DAMAGE}"
    );
}

#[test]
fn x_pushes_along_the_blow_and_stuns_by_mass() {
    let mut w = wet_duel("Rat", 1);
    step::step(&mut w, 0, Some(1), None, DT);
    // `100 * c / max(0.25, mass)`, Rat mass 0.3, and `0.25 * c` stun (`:15892`).
    let want = 100.0 / 0.3;
    assert!(
        (w.units[1].vel.x - want).abs() < 0.05,
        "push {} not {want}",
        w.units[1].vel.x
    );
    assert!(w.units[1].vel.y.abs() < 1e-4, "push left the blow axis");
    assert!(
        (w.units[1].stun - 0.25).abs() < 1e-5,
        "stun {} not 0.25",
        w.units[1].stun
    );
}

#[test]
fn a_shield_block_scales_the_blow_and_draws_the_spark_in_order() {
    // The Roman faces the attacker, so its shield block applies (`R`, `:11028`).
    let mut w = wet_duel("Roman", 1);
    w.units[1].facing = PI;
    let block = UNIT_DEFS[w.units[1].def]
        .shield
        .as_ref()
        .expect("Roman shield")
        .block;
    let m = 1.0 - block;
    let hp0 = w.units[1].hp;
    let dust0 = w.dust.written();
    let ox = w.units[0].pos.x - w.units[1].pos.x;
    let oy = w.units[0].pos.y - w.units[1].pos.y;
    let len = ox.det_hypot(oy);
    // `r.g` draws the side coin then the angle jitter, before `X`'s cooldown.
    let mut expect = w.rng.clone();
    let side = if expect.next_f32() < 0.5 { -1.0 } else { 1.0 };
    let want_angle = oy.det_atan2(ox) + side * (0.9 + 0.6 * expect.next_f32());
    let cd = expect.range(0.8, 1.25);
    let roll = expect.next_f32();
    if roll < 0.5 {
        expect.range(0.8, 1.25);
    }
    step::step(&mut w, 0, Some(1), None, DT);
    let lost = hp0 - w.units[1].hp;
    // The f32 HP is quantised at 1e6, so compare with an ulp-sized slack.
    assert!(
        (lost - X_DAMAGE * m).abs() < 0.2,
        "blocked X dealt {lost}, not {}",
        X_DAMAGE * m
    );
    assert!(
        (w.units[1].vel.x - 100.0 * m / 1.4).abs() < 0.05,
        "blocked push {}",
        w.units[1].vel.x
    );
    assert!((w.units[1].stun - 0.25 * m).abs() < 1e-5);
    assert_eq!(w.dust.written(), dust0 + 1, "no one spark on a block");
    let spark = w.dust.get(dust0).expect("spark request");
    assert_eq!(spark.kind, DustKind::Spark);
    assert!((spark.angle - want_angle).abs() < 1e-4, "spark angle");
    assert!((spark.size - 0.8).abs() < 1e-6);
    assert!((spark.x - (w.units[1].pos.x + ox / len * w.units[1].radius)).abs() < 1e-3);
    assert_eq!(w.units[0].cooldown, cd, "cooldown after the spark draws");
    assert_eq!(w.rng.next_u64(), expect.next_u64(), "RNG stream diverged");
}

#[test]
fn a_climbing_victim_takes_the_blow_but_no_push_or_stun() {
    // `r.p` returns whole when `climb > 0` (`:11238`).
    let mut w = wet_duel("Rat", 1);
    w.units[1].stance.climb = 1.0;
    step::step(&mut w, 0, Some(1), None, DT);
    assert_eq!(w.units[1].vel.x, 0.0);
    assert_eq!(w.units[1].stun, 0.0);
}

#[test]
fn a_shield_facing_away_blocks_nothing_and_raises_no_spark() {
    let mut w = wet_duel("Roman", 1);
    w.units[1].facing = 0.0;
    let hp0 = w.units[1].hp;
    let dust0 = w.dust.written();
    step::step(&mut w, 0, Some(1), None, DT);
    let lost = hp0 - w.units[1].hp;
    assert!(lost > 20.0, "a back-facing shield halved the blow: {lost}");
    assert_eq!(
        w.dust.written(),
        dust0,
        "a back-facing shield raised a spark"
    );
}

#[test]
fn a_target_outside_the_padded_reach_is_not_hit() {
    let mut w = wet_duel("Rat", 1);
    w.units[1].pos = Vec2 { x: 360.0, y: 300.0 };
    let hp0 = w.units[1].hp;
    step::step(&mut w, 0, Some(1), None, DT);
    assert_eq!(w.units[1].hp, hp0);
}
