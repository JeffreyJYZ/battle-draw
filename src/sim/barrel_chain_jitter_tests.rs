//! Fail-on-old tests for the bounded Barrel chain-arm jitter slice
//! (`A(0.15)`, `c3:18220-18223`, `:18249-18254`). Every case drives the
//! production `apply_barrels`/`apply_barrel_shot` entry points and reads the
//! public fuse table, so the module compiles against pre-change production and
//! the three jitter cases fail there (old chain arms the fixed 3.5 s).

use super::mine_test_util::{CENTRE, body, sound_count};
use super::{apply_barrel_shot, apply_barrels};
use crate::sim::rng::Rng;
use crate::sim::specials::BARREL_BLAST_RADIUS;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain};
use crate::types::Vec2;

const TOUCH_FUSE: f32 = 3.5;
/// 3.5 s is 211 `SIM_DT` decrements, plus the first pass that only arms on touch.
const TOUCH_PASSES: usize = 212;
const CHAIN_LO: f32 = 0.09;
const CHAIN_HI: f32 = 0.21;

fn barrel(w: &mut World, at: Vec2) {
    w.terrains.push(mk_terrain(TerrainKind::Barrel, at, 9.0));
}

fn barrel_at(w: &World, at: Vec2) -> bool {
    w.terrains
        .iter()
        .any(|t| t.kind == TerrainKind::Barrel && t.pos == at)
}

fn fuse_at(w: &World, at: Vec2) -> Option<f32> {
    w.barrel_fuses
        .iter()
        .find(|(p, _)| *p == at)
        .map(|(_, f)| *f)
}

/// Touch arms on the first pass without detonating; later passes only tick.
fn touch(w: &mut World) {
    body(w, "Soldier", CENTRE);
    apply_barrels(w);
}

fn finish_touch(w: &mut World) -> usize {
    for pass in 2..=TOUCH_PASSES {
        apply_barrels(w);
        if !barrel_at(w, CENTRE) {
            return pass;
        }
    }
    panic!("the touched barrel never detonated");
}

fn neighbour(seed: u64) -> (World, Vec2) {
    let mut w = World::new(400.0, 400.0, seed);
    let at = Vec2 {
        x: CENTRE.x + 60.0,
        y: CENTRE.y,
    };
    barrel(&mut w, CENTRE);
    barrel(&mut w, at);
    touch(&mut w);
    assert_eq!(finish_touch(&mut w), TOUCH_PASSES);
    (w, at)
}

fn chain_fuse(seed: u64) -> f32 {
    let (w, at) = neighbour(seed);
    fuse_at(&w, at).expect("the 70 px neighbour was never chain-armed")
}

#[test]
fn chain_arm_fuse_lies_in_the_bundle_jitter_bounds() {
    let f = chain_fuse(1);
    assert!(
        (CHAIN_LO..CHAIN_HI).contains(&f),
        "chain fuse {f} is outside the bundle's 0.09..0.21 s window"
    );
    let expected = 0.15 * Rng::new(1).range(0.6, 1.4);
    assert_eq!(f, expected, "chain fuse is not the seeded A(0.15) draw");
}

#[test]
fn chain_arm_jitter_differs_across_rng_outcomes() {
    let a = chain_fuse(1);
    let b = chain_fuse(8);
    assert!(a != b, "two seeds gave the same chain fuse: {a}");
    assert!(
        (CHAIN_LO..CHAIN_HI).contains(&a),
        "seed 1 fuse {a} out of bounds"
    );
    assert!(
        (CHAIN_LO..CHAIN_HI).contains(&b),
        "seed 8 fuse {b} out of bounds"
    );
}

#[test]
fn chain_arm_draws_one_rng_per_neighbour_in_terrain_order() {
    let mut w = World::new(400.0, 400.0, 1);
    let first = Vec2 {
        x: CENTRE.x + 60.0,
        y: CENTRE.y,
    };
    let second = Vec2 {
        x: CENTRE.x - 60.0,
        y: CENTRE.y,
    };
    barrel(&mut w, CENTRE);
    barrel(&mut w, second);
    barrel(&mut w, first);
    touch(&mut w);
    assert_eq!(finish_touch(&mut w), TOUCH_PASSES);
    // chain_arm runs before barrel_death, so the ordered draws are seed 1's
    // first two `rng.range(0.6,1.4)` values, one per neighbour in terrain order.
    let mut control = Rng::new(1);
    let e1 = 0.15 * control.range(0.6, 1.4);
    let e2 = 0.15 * control.range(0.6, 1.4);
    assert_eq!(fuse_at(&w, second), Some(e1), "wrong first ordered draw");
    assert_eq!(fuse_at(&w, first), Some(e2), "wrong second ordered draw");
}

#[test]
fn direct_touch_still_arms_the_fixed_3_5_second_fuse() {
    let mut w = World::new(400.0, 400.0, 1);
    barrel(&mut w, CENTRE);
    touch(&mut w);
    assert_eq!(fuse_at(&w, CENTRE), Some(TOUCH_FUSE));
    assert!(barrel_at(&w, CENTRE), "touch detonated on the first pass");
    assert_eq!(sound_count(&w, "Explosion"), 0);
    assert_eq!(finish_touch(&mut w), TOUCH_PASSES);
    assert!(!barrel_at(&w, CENTRE), "the fixed touch fuse never expired");
    assert_eq!(sound_count(&w, "Explosion"), 1);
}

#[test]
fn shot_puncture_rules_stay_4_5_and_9_seconds() {
    let mut w = World::new(400.0, 400.0, 5); // first draw 0.047 is below the gate
    barrel(&mut w, CENTRE);
    apply_barrel_shot(&mut w, 0, true, 3.0);
    assert_eq!(
        fuse_at(&w, CENTRE),
        Some(4.5),
        "pen > 2 lost its 4.5 s fuse"
    );
    let mut arrow = World::new(400.0, 400.0, 8); // 0.883 would skip a shot
    barrel(&mut arrow, CENTRE);
    apply_barrel_shot(&mut arrow, 0, false, 3.0);
    assert_eq!(
        fuse_at(&arrow, CENTRE),
        Some(9.0),
        "the arrow lost its 9 s fuse"
    );
}

#[test]
fn chain_reach_stays_within_70_px() {
    let mut w = World::new(400.0, 400.0, 1);
    let edge = Vec2 {
        x: CENTRE.x + BARREL_BLAST_RADIUS,
        y: CENTRE.y,
    };
    let beyond = Vec2 {
        x: CENTRE.x + BARREL_BLAST_RADIUS + 1.0,
        y: CENTRE.y,
    };
    barrel(&mut w, CENTRE);
    barrel(&mut w, edge);
    barrel(&mut w, beyond);
    touch(&mut w);
    assert_eq!(finish_touch(&mut w), TOUCH_PASSES);
    assert!(
        fuse_at(&w, edge).is_some(),
        "a 70 px barrel missed the chain"
    );
    assert!(
        fuse_at(&w, beyond).is_none(),
        "a 71 px barrel joined the chain"
    );
}
