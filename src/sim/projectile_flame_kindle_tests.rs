//! Deterministic proof of the alight kindle arm (`c3:3645`).
//!
//! The fixture is a synthetic alight flame: the bundle's alight projectiles are
//! the Dragon's fireball (`c3:1986`) and a kindled Archer's arrow (`:22397`),
//! while the Flamethrower closure never sets it (`:12708`). A hit takes the
//! alight `B.j` arm: chance `2.5 * flammability`, base `1.6 * W.a = 6.4 s`. The
//! non-alight arm (`1 * flammability`, `W.a = 4 s`) is proven in
//! `projectile_flame_non_alight_tests.rs`. Expected values are local
//! constants, not production ones, so these tests go red on a wrong arm.

use super::step;
use crate::sim::defs::index_of;
use crate::sim::fire::KINDLE_MIN;
use crate::sim::projectile::Projectile;
use crate::sim::rng::Rng;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const ANT_FLAMMABILITY: f32 = 0.8;
const OLD_CHANCE: f32 = 1.0;
const ALIGHT_CHANCE: f32 = 2.5;
const OLD_SECONDS: f32 = 4.0;
const ALIGHT_SECONDS: f32 = 6.4;
const DT: f32 = 0.2;

fn shot() -> Projectile {
    Projectile {
        pos: Vec2 { x: 100.0, y: 100.0 },
        vel: Vec2 { x: 800.0, y: 0.0 },
        damage: 2.0,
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

/// One flame hit on a single Ant with a known RNG state; the first draw is the
/// chance and the second is `fire::kindle`'s `range(0.5, 1)`.
fn burn_after_hit(seed: u64) -> f32 {
    let mut w = World::new(800.0, 600.0, 3);
    w.rng = Rng::new(seed);
    w.units
        .push(mk_unit(0, 1, index_of("Ant"), Vec2 { x: 140.0, y: 100.0 }));
    w.projectiles.push(shot());
    step(&mut w, 0, DT);
    w.units[0].burning
}

/// Seed 8 draws 0.8830454 then 0.3662179: above the old `1*0.8 = 0.8` gate
/// but below the alight `2.5*0.8 = 2.0` gate, so only the fix ignites.
#[test]
fn alight_kindle_lights_on_a_draw_the_old_arm_rejects() {
    let burn = burn_after_hit(8);
    let mut r = Rng::new(8);
    let chance = r.next_f32();
    let jitter = r.range(KINDLE_MIN, 1.0);
    assert!(
        (OLD_CHANCE * ANT_FLAMMABILITY..ALIGHT_CHANCE * ANT_FLAMMABILITY).contains(&chance),
        "seed 8 left the two arms"
    );
    assert!(burn > 0.0, "alight flame did not kindle: {burn}");
    assert!(
        (burn - ALIGHT_SECONDS * jitter).abs() < 1e-3,
        "burn {burn}, expected {}",
        ALIGHT_SECONDS * jitter
    );
}

/// Seed 1 draws 0.6912974 then 0.8010273: both arms light, but only the
/// alight 6.4 s base can put the timer past the old 4 s maximum.
#[test]
fn alight_kindle_burns_past_the_old_four_second_maximum() {
    let burn = burn_after_hit(1);
    let mut r = Rng::new(1);
    let chance = r.next_f32();
    let jitter = r.range(KINDLE_MIN, 1.0);
    assert!(
        chance < OLD_CHANCE * ANT_FLAMMABILITY,
        "seed 1 no longer lights the old arm"
    );
    assert!(OLD_SECONDS * jitter <= OLD_SECONDS, "old timer bound");
    assert!(
        burn > OLD_SECONDS,
        "alight burn {burn} did not beat old max"
    );
    assert!(
        (burn - ALIGHT_SECONDS * jitter).abs() < 1e-3,
        "burn {burn}, expected {}",
        ALIGHT_SECONDS * jitter
    );
}
