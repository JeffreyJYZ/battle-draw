//! Deterministic proof of the flame's live-ice arm (`c3:3587-3595`).
//!
//! A flame over live ice lowers per-cell ice hp and, on an `rng.next() < 3*dt`
//! roll, raises one size-`0.8` Steam puff at `-PI/2`. The roll is the first
//! sim draw in `step` and precedes the deep-water roll (`c3:3600`), so one
//! pinned seed decides both branches. Every expected value is a local oracle,
//! not a production constant.

use super::step;
use crate::sim::dust::DustKind;
use crate::sim::projectile::Projectile;
use crate::sim::rng::Rng;
use crate::sim::terrain::{Shape, Terrain, TerrainKind};
use crate::sim::world::World;
use crate::types::Vec2;

const DT: f32 = 0.2;
const LIFE: f32 = 10.0;
/// An exact cell centre, so the harm reach clamps to `0.5 * TILE` yet lands.
const START: Vec2 = Vec2 { x: 404.0, y: 300.0 };
/// `c3:3594`.
const CHANCE_PER_S: f32 = 3.0;
/// `c3:3595`.
const PUFF_SIZE: f32 = 0.8;
/// `ICE_HP`, the whole-cell hp (`src/sim/terrain_consts.rs:19`).
const WHOLE_HP: f32 = 1.0;
const EPS: f32 = 1.0e-6;

/// First seed whose opening draw is on the requested side of `3 * dt`.
fn seed_with_first_draw(below: bool) -> u64 {
    for seed in 1..=10000 {
        if (Rng::new(seed).next_f32() < CHANCE_PER_S * DT) == below {
            return seed;
        }
    }
    panic!("no seed found");
}

fn field(iced: bool, seed: u64) -> World {
    let mut w = World::new(800.0, 600.0, seed);
    w.rng = Rng::new(seed);
    if iced {
        w.terrains.push(Terrain {
            kind: TerrainKind::Ice,
            pos: START,
            radius: 60.0,
            hp: WHOLE_HP,
            shape: Shape::Circle,
            afloat: false,
        });
        w.rebuild_water();
        assert_eq!(w.ice.hp_at(START), WHOLE_HP, "no live ice at the flame");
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
fn live_ice_cracks_and_raises_steam_on_the_roll() {
    let mut w = field(true, seed_with_first_draw(true));
    let puff = w.dust.written();
    let sounds = w.sounds.written();

    step(&mut w, 0, DT);

    assert!(
        w.ice.hp_at(START) < WHOLE_HP,
        "ice hp {} did not fall",
        w.ice.hp_at(START)
    );
    assert_eq!(w.dust.written() - puff, 1, "ice steam puff missing");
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
    // `c3:3595` only adds a puff: no sound and no deep-water life cut here.
    assert_eq!(w.sounds.written(), sounds, "ice arm sounded");
    assert!(
        (LIFE - w.projectiles[0].life - DT).abs() < EPS,
        "ice-only field took the deep-water life cut"
    );
}

#[test]
fn ice_cracks_but_stays_silent_when_the_roll_misses() {
    let mut w = field(true, seed_with_first_draw(false));
    let puff = w.dust.written();

    step(&mut w, 0, DT);

    assert!(w.ice.hp_at(START) < WHOLE_HP, "ice hp did not fall");
    assert_eq!(w.dust.written(), puff, "a missed roll still puffed");
}

#[test]
fn a_dry_flame_leaves_ice_alone_and_stays_silent() {
    let mut w = field(false, seed_with_first_draw(true));
    let puff = w.dust.written();
    let sounds = w.sounds.written();

    step(&mut w, 0, DT);

    assert_eq!(w.dust.written(), puff, "dry flame puffed");
    assert_eq!(w.sounds.written(), sounds, "dry flame sounded");
    assert!(
        (LIFE - w.projectiles[0].life - DT).abs() < EPS,
        "dry flame life lost {}",
        LIFE - w.projectiles[0].life
    );
}
