//! Deterministic proof of the bundle's non-alight Flame hit arm
//! (`c3e6031.pretty.js:3656`, `:3661`).
//!
//! `Projectile::alight` is the spawn default 0 (`c3:12708`) and the Flamethrower
//! closure (`:4844-4871`) never sets it; `:1986` is the Dragon's fireball and
//! `:22397` a kindled Archer's arrow, whose alight arms live in
//! `projectile_flame_alight_tests.rs`. This file covers `B.j(t,n,W.a,1)`: chance
//! `1 * flammability`, base `4 s`, no push, and a spend that zeroes.

use super::step;
use crate::sim::defs::index_of;
use crate::sim::fire::KINDLE_MIN;
use crate::sim::motion::motion_for;
use crate::sim::projectile::Projectile;
use crate::sim::rng::Rng;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const ANT_FLAMMABILITY: f32 = 0.8;
const ORIGINAL_DAMAGE: f32 = 2.0;
const NON_ALIGHT_SECONDS: f32 = 4.0;
const BUNDLE_PUSH: f32 = 0.35;
const DT: f32 = 0.2;
const EPS: f32 = 1.0e-6;

fn shot(alight: bool) -> Projectile {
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
        alight,
        apex: 0.0,
        shuriken: false,
    }
}

fn field(seed: u64) -> World {
    let mut w = World::new(800.0, 600.0, seed);
    w.rng = Rng::new(seed);
    w
}

fn ant(w: &mut World, id: u32, x: f32) {
    w.units
        .push(mk_unit(id, 1, index_of("Ant"), Vec2 { x, y: 100.0 }));
}

/// A non-alight hit applies the full damage, then zeroes the flame's damage.
#[test]
fn a_non_alight_hit_takes_full_damage_then_zeroes_it() {
    let mut w = field(3);
    ant(&mut w, 0, 140.0);
    let hp = w.units[0].hp;
    w.projectiles.push(shot(false));
    step(&mut w, 0, DT);
    assert!(
        (hp - w.units[0].hp - ORIGINAL_DAMAGE).abs() < EPS,
        "body lost {}",
        hp - w.units[0].hp
    );
    assert_eq!(w.projectiles[0].damage, 0.0, "c3:3661 non-alight spend");
}

/// `c3:3656` has no `B.p`: a surviving body keeps its velocity.
#[test]
fn a_non_alight_hit_does_not_push() {
    let mut w = field(5);
    ant(&mut w, 0, 140.0);
    w.projectiles.push(shot(false));
    step(&mut w, 0, DT);
    assert!(w.units[0].hp > 0.0, "control target died");
    assert!(w.units[0].vel.x.abs() < EPS, "pushed {}", w.units[0].vel.x);
    assert!(w.units[0].vel.y.abs() < EPS);
}

/// Seed 1 draws 0.6912974 (< `1 * 0.8`) then 0.9005137: the non-alight arm
/// kindles on a `4 s` base, not the alight `6.4 s`.
#[test]
fn a_non_alight_hit_kindles_on_the_four_second_arm() {
    let mut w = field(1);
    ant(&mut w, 0, 140.0);
    w.projectiles.push(shot(false));
    step(&mut w, 0, DT);
    let mut r = Rng::new(1);
    let chance = r.next_f32();
    let jitter = r.range(KINDLE_MIN, 1.0);
    assert!(chance < ANT_FLAMMABILITY, "seed 1 must pass the 1x gate");
    assert!(w.units[0].kindled, "non-alight hit did not kindle");
    assert!(
        (w.units[0].burning - NON_ALIGHT_SECONDS * jitter).abs() < 1e-3,
        "burn {}, expected {}",
        w.units[0].burning,
        NON_ALIGHT_SECONDS * jitter
    );
}

/// Seed 8 draws 0.8830454: above the non-alight `1 * 0.8` gate but below the
/// alight `2.5 * 0.8`, so the alight arm would ignite and this one must not.
#[test]
fn a_non_alight_hit_misses_a_draw_the_alight_arm_would_pass() {
    let mut w = field(8);
    ant(&mut w, 0, 140.0);
    w.projectiles.push(shot(false));
    step(&mut w, 0, DT);
    let chance = Rng::new(8).next_f32();
    assert!(chance > ANT_FLAMMABILITY, "seed 8 must fail the 1x gate");
    assert!(!w.units[0].kindled, "non-alight arm kindled past its gate");
    assert_eq!(w.units[0].burning, 0.0);
    assert_eq!(w.projectiles[0].damage, 0.0, "a hit still spends damage");
}

/// Two bodies in one tick each take the full pre-spend damage from the
/// snapshot, and the single `c3:3661` spend zeroes once afterwards.
#[test]
fn two_bodies_take_full_damage_in_one_tick_then_zero() {
    let mut w = field(11);
    ant(&mut w, 0, 140.0);
    ant(&mut w, 1, 170.0);
    let (hp0, hp1) = (w.units[0].hp, w.units[1].hp);
    w.projectiles.push(shot(false));
    step(&mut w, 0, DT);
    assert!((hp0 - w.units[0].hp - ORIGINAL_DAMAGE).abs() < EPS);
    assert!((hp1 - w.units[1].hp - ORIGINAL_DAMAGE).abs() < EPS);
    assert_eq!(w.stats.hits, 2);
    assert_eq!(w.projectiles[0].damage, 0.0);
}

/// A spent flame hits nothing on later ticks: the `c3:3604` gate needs
/// `damage > 0`, so no HP loss, no hit count and no kindle, while it still
/// flies and loses life.
#[test]
fn a_spent_non_alight_flame_hits_nothing_on_later_ticks() {
    let mut w = field(11);
    ant(&mut w, 0, 140.0);
    w.projectiles.push(shot(false));
    step(&mut w, 0, DT);
    // A fresh body ahead: only a flame that kept damage can reach it.
    ant(&mut w, 1, 200.0);
    let hp = w.units[1].hp;
    let hits = w.stats.hits;
    let life = w.projectiles[0].life;
    step(&mut w, 0, DT);
    assert_eq!(w.units[1].hp, hp, "a spent flame hit again");
    assert_eq!(w.stats.hits, hits);
    assert!((w.projectiles[0].life - (life - DT)).abs() < EPS);
    assert!(w.projectiles[0].alive);
}

/// A miss keeps the damage: only a hit spends it (`c3:3661` is inside `I`).
#[test]
fn a_non_alight_miss_keeps_its_damage() {
    let mut w = field(3);
    w.projectiles.push(shot(false));
    step(&mut w, 0, DT);
    assert_eq!(w.projectiles[0].damage, ORIGINAL_DAMAGE);
}

/// Life end removes the flame (`c3:3667-3669`).
#[test]
fn a_non_alight_flame_expires_at_life_end() {
    let mut w = field(3);
    let mut p = shot(false);
    p.life = 0.01;
    w.projectiles.push(p);
    step(&mut w, 0, DT);
    assert!(!w.projectiles[0].alive);
}

/// Control: the same fixture marked alight keeps the halving and the push.
#[test]
fn an_alight_control_still_halves_and_pushes() {
    let mut w = field(5);
    ant(&mut w, 0, 140.0);
    w.projectiles.push(shot(true));
    step(&mut w, 0, DT);
    assert_eq!(w.projectiles[0].damage, ORIGINAL_DAMAGE * 0.5);
    let mass = motion_for(index_of("Ant")).mass.max(0.25);
    let expected = BUNDLE_PUSH * ORIGINAL_DAMAGE / mass;
    assert!(
        (w.units[0].vel.x - expected).abs() < 1e-3,
        "alight push {}, expected {expected}",
        w.units[0].vel.x
    );
}
