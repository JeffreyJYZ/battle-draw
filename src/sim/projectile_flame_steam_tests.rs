//! Deterministic proof of the flame's deep-water arm (`c3:3596-3603`).
//!
//! Over deep water a flame loses `4 * dt` more life each tick and, on an
//! `rng.next() < 0.08` roll, raises one Steam puff and one Steam sound at the
//! tick's starting point. Every expected value is a local oracle, not a
//! production constant, so the tests fail if either number drifts. The dry
//! control keeps the ordinary single `dt` life step and stays silent.

use super::step;
use crate::sim::dust::DustKind;
use crate::sim::projectile::Projectile;
use crate::sim::rng::Rng;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain};
use crate::types::Vec2;

const DT: f32 = 0.2;
const LIFE: f32 = 10.0;
const START: Vec2 = Vec2 { x: 400.0, y: 300.0 };
/// `c3:3600`.
const CHANCE: f32 = 0.08;
/// `c3:3601`.
const PUFF_SIZE: f32 = 0.5;
/// `c3:3603`, `18 / X.c` with `X.c = 26` (`c3:11648`).
const SOUND_SIZE: f32 = 18.0 / 26.0;
/// The ordinary `dt` step plus the bundle's `4 * dt` cut (`c3:3599`, `:3667`).
const DEEP_LIFE_STEP: f32 = 5.0 * DT;
const EPS: f32 = 1.0e-6;

/// First seed whose opening draw is on the requested side of `CHANCE`. The
/// steam roll is the first sim draw in `step`, so this pins both branches.
fn seed_with_first_draw(below: bool) -> u64 {
    for seed in 1..=10000 {
        if (Rng::new(seed).next_f32() < CHANCE) == below {
            return seed;
        }
    }
    panic!("no seed found");
}

fn field(water: bool, seed: u64) -> World {
    let mut w = World::new(800.0, 600.0, seed);
    w.rng = Rng::new(seed);
    if water {
        w.terrains
            .push(mk_terrain(TerrainKind::Water, START, 120.0));
        w.rebuild_water();
        w.attach_ripple();
    }
    w.projectiles.push(Projectile {
        pos: START,
        vel: Vec2 { x: 0.0, y: 0.0 },
        damage: 2.0,
        team: 0,
        alive: true,
        life: LIFE,
        max_life: LIFE,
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
        alight: false,
        apex: 0.0,
        shuriken: false,
    });
    w
}

#[test]
fn deep_water_cuts_life_and_steams_on_the_roll() {
    let mut w = field(true, seed_with_first_draw(true));
    let sound = w.sounds.written();
    let puff = w.dust.written();

    step(&mut w, 0, DT);

    let lost = LIFE - w.projectiles[0].life;
    assert!((lost - DEEP_LIFE_STEP).abs() < EPS, "life lost {lost}");
    assert_eq!(w.sounds.written() - sound, 1, "steam sound missing");
    assert_eq!(
        w.sounds.kind_name(sound).as_deref(),
        Some("Steam"),
        "sound is not Steam"
    );
    assert_eq!(w.sounds.size(sound), Some(SOUND_SIZE), "steam size");
    assert_eq!(w.dust.written() - puff, 1, "steam puff missing");
    assert_eq!(w.steam.count(), 1, "steam field puff missing");
    let request = w.dust.get(puff).expect("no puff recorded");
    assert_eq!(request.kind, DustKind::Steam, "puff is not Steam");
    assert!(
        (request.size - PUFF_SIZE).abs() < EPS,
        "puff size {}",
        request.size
    );
    assert!(
        (request.angle + std::f32::consts::FRAC_PI_2).abs() < EPS,
        "puff angle {}",
        request.angle
    );
    assert!(
        (request.x - START.x).abs() < 1e-3 && (request.y - START.y).abs() < 1e-3,
        "puff not at the tick's start point"
    );
    // `c3:28031`: makeRipples splats Splash puffs only, so a Steam puff leaves
    // the surface flat.
    w.water.step_ripple(1.0 / 60.0);
    assert_eq!(
        w.water.ripple().expect("no ripple").peak(),
        0.0,
        "steam puff raised a ripple"
    );
}

#[test]
fn deep_water_still_cuts_life_when_the_roll_misses() {
    let mut w = field(true, seed_with_first_draw(false));
    let sound = w.sounds.written();
    let puff = w.dust.written();

    step(&mut w, 0, DT);

    let lost = LIFE - w.projectiles[0].life;
    assert!((lost - DEEP_LIFE_STEP).abs() < EPS, "life lost {lost}");
    assert_eq!(w.sounds.written(), sound, "miss still sounded");
    assert_eq!(w.dust.written(), puff, "miss still puffed");
    assert_eq!(w.steam.count(), 0, "miss still steamed");
}

#[test]
fn a_dry_flame_keeps_its_life_and_stays_silent() {
    let mut w = field(false, seed_with_first_draw(true));
    let sound = w.sounds.written();
    let puff = w.dust.written();

    step(&mut w, 0, DT);

    let lost = LIFE - w.projectiles[0].life;
    assert!((lost - DT).abs() < EPS, "dry flame life lost {lost}");
    assert_eq!(w.sounds.written(), sound, "dry flame sounded");
    assert_eq!(w.dust.written(), puff, "dry flame puffed");
    assert_eq!(w.steam.count(), 0, "dry flame steamed");
    assert!(w.projectiles[0].alive, "dry flame died early");
}
