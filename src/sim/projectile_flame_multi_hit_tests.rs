//! Deterministic proof of the bundle's per-tick flame loop (`c3:3618-3659`).
//!
//! The fixture is a synthetic alight flame (the Dragon's fireball, `c3:1986`,
//! or a kindled Archer's arrow, `:22397`; the Flamethrower closure never sets
//! `alight`, `:12708`), so this file pins the alight halving. Every flammable
//! body inside `radius + j` takes a hit in the same tick, at the pre-spend
//! damage, and `c3:3661` halves once after the loop. The non-alight zeroing and
//! its multi-body tick are proven in `projectile_flame_non_alight_tests.rs`.
//! All expected values are local constants, not production ones.

use super::step;
use crate::sim::defs::index_of;
use crate::sim::fire::KINDLE_MIN;
use crate::sim::projectile::Projectile;
use crate::sim::rng::Rng;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const ORIGINAL_DAMAGE: f32 = 2.0;
const HALF_DAMAGE: f32 = 1.0;
const ANT_FLAMMABILITY: f32 = 0.8;
const ALIGHT_KINDLE_CHANCE: f32 = 2.5;
const ALIGHT_SECONDS: f32 = 6.4;
const DT: f32 = 0.2;
const EPS: f32 = 1.0e-6;
const SEED: u64 = 11;

fn shot() -> Projectile {
    Projectile {
        pos: Vec2 { x: 100.0, y: 100.0 },
        vel: Vec2 { x: 800.0, y: 0.0 },
        damage: ORIGINAL_DAMAGE,
        team: 0,
        alive: true,
        life: 10.0,
        max_life: 10.0,
        blast: 0.0,
        min_falloff: 0.0,
        push: 0.0,
        stun: 0.0,
        noise_radius: 0.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner: -1,
        alight: true,
        apex: 0.0,
        shuriken: false,
    }
}

fn field() -> World {
    let mut w = World::new(800.0, 600.0, SEED);
    w.rng = Rng::new(SEED);
    w
}

fn ant(w: &mut World, id: u32, x: f32) {
    w.units
        .push(mk_unit(id, 1, index_of("Ant"), Vec2 { x, y: 100.0 }));
}

/// `c3:3644-3658` runs `B.h`/`B.j`/`B.p` on every body in the sweep, so two
/// Ants in one segment each take the full damage before the single halving.
#[test]
fn every_in_reach_body_takes_full_damage_in_one_tick() {
    let mut w = field();
    ant(&mut w, 0, 140.0);
    ant(&mut w, 1, 170.0);
    let hp0 = w.units[0].hp;
    let hp1 = w.units[1].hp;
    w.projectiles.push(shot());
    step(&mut w, 0, DT);
    assert!(
        (hp0 - w.units[0].hp - ORIGINAL_DAMAGE).abs() < EPS,
        "near body lost {}, expected {ORIGINAL_DAMAGE}",
        hp0 - w.units[0].hp
    );
    assert!(
        (hp1 - w.units[1].hp - ORIGINAL_DAMAGE).abs() < EPS,
        "far body lost {}, expected full {ORIGINAL_DAMAGE}",
        hp1 - w.units[1].hp
    );
    assert_eq!(
        w.stats.hits, 2,
        "multi-hit tick counted {} hits",
        w.stats.hits
    );
    assert!(
        (w.projectiles[0].damage - HALF_DAMAGE).abs() < EPS,
        "two hits halved damage {} times, expected once",
        (ORIGINAL_DAMAGE / w.projectiles[0].damage).log2()
    );
}

/// A body met on the next tick takes the once-halved damage, not a second
/// full hit: `c3:3661` halves once per tick, and the earlier multi-hit tick
/// still applies only one factor.
#[test]
fn a_later_tick_hits_at_half_damage_after_a_multi_hit_tick() {
    let mut w = field();
    ant(&mut w, 0, 140.0);
    ant(&mut w, 1, 170.0);
    ant(&mut w, 2, 205.0);
    let hp2 = w.units[2].hp;
    w.projectiles.push(shot());
    step(&mut w, 0, DT);
    step(&mut w, 0, DT);
    assert!(
        (hp2 - w.units[2].hp - HALF_DAMAGE).abs() < EPS,
        "third body lost {}, expected {HALF_DAMAGE}",
        hp2 - w.units[2].hp
    );
}

/// The bundle calls `B.j` once per in-reach body (`c3:3645`): one chance draw
/// then one `fire::kindle` jitter draw per body, nearest first. A fixed seed
/// pins both the count and the order; no draw is added or dropped elsewhere.
#[test]
fn multi_hit_keeps_one_kindle_draw_pair_per_body_in_order() {
    let mut w = field();
    ant(&mut w, 0, 140.0);
    ant(&mut w, 1, 170.0);
    w.projectiles.push(shot());
    step(&mut w, 0, DT);
    let mut r = Rng::new(SEED);
    let chance0 = r.next_f32();
    let jitter0 = r.range(KINDLE_MIN, 1.0);
    let chance1 = r.next_f32();
    let jitter1 = r.range(KINDLE_MIN, 1.0);
    let expected_next = r.next_f32();
    assert!(
        chance0 < ALIGHT_KINDLE_CHANCE * ANT_FLAMMABILITY
            && chance1 < ALIGHT_KINDLE_CHANCE * ANT_FLAMMABILITY,
        "seed {SEED} must kindle both Ants"
    );
    assert!(
        (w.units[0].burning - ALIGHT_SECONDS * jitter0).abs() < EPS,
        "near body jitter out of draw order"
    );
    assert!(
        (w.units[1].burning - ALIGHT_SECONDS * jitter1).abs() < EPS,
        "far body jitter out of draw order"
    );
    assert_eq!(
        w.rng.next_f32().to_bits(),
        expected_next.to_bits(),
        "unexpected RNG draw count"
    );
}
