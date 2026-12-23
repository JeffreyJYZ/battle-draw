//! Dry-landing mine arm of the arrow's `ft` path (`c3:3911-3912`, module 615's
//! `j` at `c3:20098-20102`), driven through production `step`. Bundle literals
//! are the oracles here, not the production constants, so a constant regression
//! is caught instead of mirrored.

use super::*;
use crate::sim::projectile::Projectile;
use crate::sim::rng::Rng;
use crate::sim::terrain::{MINE_RADIUS, TerrainKind, mine_state};
use crate::sim::world::mk_terrain;
use crate::types::Vec2;

/// `c3:20054`: `A = 0.5`. Seed 2 draws 0.087965 (< 0.5); seed 1 draws 0.691297.
const PASS_SEED: u64 = 2;
const FAIL_SEED: u64 = 1;
/// `c3:20037`: `m = 0.4`; `c3:14370`: the reach is `l = 9.45`, not the 13.45 pad.
const FUSE: f32 = 0.4;
const REACH: f32 = 9.45;

const AT: Vec2 = Vec2 { x: 400.0, y: 300.0 };

fn field(seed: u64, water: bool, mine: Option<Vec2>) -> World {
    let mut w = World::new(800.0, 600.0, seed);
    if let Some(pos) = mine {
        w.terrains
            .push(mk_terrain(TerrainKind::Mines, pos, MINE_RADIUS));
    }
    if water {
        w.terrains.push(mk_terrain(TerrainKind::Water, AT, 120.0));
        w.rebuild_water();
    }
    w
}

fn spent_arrow(pos: Vec2) -> Projectile {
    Projectile {
        pos,
        vel: Vec2 { x: 0.0, y: 0.0 },
        damage: 2.0,
        team: 0,
        alive: true,
        life: 0.01,
        max_life: 0.01,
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
    }
}

fn mine_arms(w: &World, from: u64) -> u64 {
    (from..w.sounds.written())
        .filter(|&s| w.sounds.kind_name(s).as_deref() == Some("MineArm"))
        .count() as u64
}

#[test]
fn a_dry_landing_arms_a_nearby_mine_and_sounds_it_once() {
    let mut w = field(PASS_SEED, false, Some(AT));
    let sound = w.sounds.written();
    w.projectiles.push(spent_arrow(AT));

    step(&mut w, 0, 0.02);

    assert!(!w.projectiles[0].alive, "the arrow never landed");
    assert_eq!(
        mine_state::fuse(&w, AT),
        Some(FUSE),
        "the roll passed but the mine kept no 0.4 s fuse"
    );
    assert_eq!(mine_arms(&w, sound), 1, "the arm was not sounded once");
}

#[test]
fn a_failed_roll_leaves_the_mine_live_and_silent() {
    let mut w = field(FAIL_SEED, false, Some(AT));
    let sound = w.sounds.written();
    w.projectiles.push(spent_arrow(AT));

    step(&mut w, 0, 0.02);

    assert_eq!(
        mine_state::fuse(&w, AT),
        None,
        "the failed roll still armed the mine"
    );
    assert_eq!(mine_arms(&w, sound), 0, "the failed roll sounded MineArm");
}

#[test]
fn a_deep_water_landing_does_not_arm_a_nearby_mine() {
    let mut w = field(PASS_SEED, true, Some(AT));
    let sound = w.sounds.written();
    w.projectiles.push(spent_arrow(AT));

    step(&mut w, 0, 0.02);

    assert_eq!(
        w.sounds.kind_name(sound).as_deref(),
        Some("Splash"),
        "the deep landing lost its Splash"
    );
    assert_eq!(
        mine_state::fuse(&w, AT),
        None,
        "the dry-only mine arm fired over deep water"
    );
    assert_eq!(mine_arms(&w, sound), 0, "deep water sounded MineArm");
}

#[test]
fn a_landing_with_no_mine_consumes_no_rng_draw() {
    let mut w = field(PASS_SEED, false, None);
    w.projectiles.push(spent_arrow(AT));

    step(&mut w, 0, 0.02);

    let expected = Rng::new(PASS_SEED).next_f32();
    assert!(
        (w.rng.next_f32() - expected).abs() < 1e-6,
        "a no-mine landing shifted the RNG stream"
    );
}

#[test]
fn a_mine_outside_the_9_45_reach_is_not_armed() {
    let far = Vec2 {
        x: AT.x + REACH + 1.0,
        y: AT.y,
    };
    let mut w = field(PASS_SEED, false, Some(far));
    w.projectiles.push(spent_arrow(AT));

    step(&mut w, 0, 0.02);

    assert_eq!(
        mine_state::fuse(&w, far),
        None,
        "the arm used the 13.45 body pad instead of the 9.45 reach"
    );
}
