//! Fail-on-old tests for the 2026-12-16 fixed-3.5 s Barrel fuse slice (`S()`,
//! `c3:18255-18263`). Every assertion uses public entry points that exist before
//! the change, so the module compiles against the old tree and fails there.
//! Bundle literals (3.5 s = 211 decrements, 8 px touch, 70 px chain) keep it
//! honest; no new fuse state is read directly. The shot case now takes 9 s
//! (`c3:18241`) with the body placed outside the touch pad so only the shot
//! arms it.

use super::mine_test_util::{CENTRE, body, sound_count};
use super::{apply_barrel_shot, apply_barrels};
use crate::sim::rng::Rng;
use crate::sim::terrain::TerrainKind;
use crate::sim::terrain::mine_state::SIM_DT;
use crate::sim::world::{World, mk_terrain};
use crate::types::Vec2;

/// The bundle's fixed `aimY = time + 3.5` at 60 Hz. With `SIM_DT = 1/60` in
/// f32, 210 subtractions leave a small positive residue, so the fuse reaches
/// zero on the 211th decrement (the mine's 0.4 s reaches zero on the 24th).
const FUSE_TICKS: usize = 211;
/// A non-penetrating shot takes `onPunctured`'s 9 s (`c3:18241`): 540 f32
/// decrements of `SIM_DT`, with 539 leaving a positive residue.
const SHOT_SLOW_FUSE: f32 = 9.0;
const SHOT_SLOW_TICKS: usize = 540;

fn barrel(w: &mut World, at: Vec2) {
    w.terrains.push(mk_terrain(TerrainKind::Barrel, at, 9.0));
}

fn barrel_at(w: &World, at: Vec2) -> bool {
    w.terrains
        .iter()
        .any(|t| t.kind == TerrainKind::Barrel && t.pos == at)
}

#[test]
fn touch_arms_the_barrel_without_detonating_on_the_first_pass() {
    let mut w = World::new(400.0, 400.0, 1);
    barrel(&mut w, CENTRE);
    let i = body(&mut w, "Soldier", CENTRE);
    apply_barrels(&mut w);
    assert!(
        barrel_at(&w, CENTRE),
        "touch detonated the barrel on tick 1"
    );
    assert_eq!(w.units[i].hp, 1e6, "touch fired the blast on tick 1");
    assert_eq!(
        sound_count(&w, "Explosion"),
        0,
        "touch emitted Explosion on tick 1"
    );
}

#[test]
fn the_fixed_3_5_fuse_detonates_after_211_steps_not_on_touch() {
    let mut w = World::new(400.0, 400.0, 1);
    barrel(&mut w, CENTRE);
    let i = body(&mut w, "Soldier", CENTRE);
    apply_barrels(&mut w); // tick 1: the touch arms the fuse
    for _ in 0..(FUSE_TICKS - 1) {
        apply_barrels(&mut w);
    }
    assert!(barrel_at(&w, CENTRE), "the 3.5 s fuse expired early");
    assert_eq!(
        sound_count(&w, "Explosion"),
        0,
        "a blast fired before the fuse ran out"
    );
    apply_barrels(&mut w); // the 211th fuse decrement, then expiry
    assert!(!barrel_at(&w, CENTRE), "the 3.5 s fuse never expired");
    assert!(w.units[i].hp < 1e6, "the expired barrel did no damage");
    assert_eq!(
        sound_count(&w, "Explosion"),
        1,
        "the fuse did not blast exactly once"
    );
}

#[test]
fn a_shot_arms_the_fuse_and_detonates_only_after_it_expires() {
    let mut w = World::new(400.0, 400.0, 0); // seed 0 rolls 0.124, below the 60 % gate
    barrel(&mut w, CENTRE);
    // The body stands inside the 70 px blast but outside the 8 px touch pad,
    // so only the shot arms the barrel.
    let i = body(
        &mut w,
        "Soldier",
        Vec2 {
            x: CENTRE.x + 40.0,
            y: CENTRE.y,
        },
    );
    apply_barrel_shot(&mut w, 0, true, 1.0);
    assert_eq!(
        w.barrel_fuses.first().map(|(_, f)| *f),
        Some(SHOT_SLOW_FUSE),
        "the shot did not arm the bundle's 9 s fuse"
    );
    assert!(
        barrel_at(&w, CENTRE),
        "the shot detonated the barrel on its impact tick"
    );
    assert_eq!(
        sound_count(&w, "Explosion"),
        0,
        "shot impact fired the blast"
    );
    assert_eq!(w.units[i].hp, 1e6, "shot impact damaged a body");
    for _ in 0..SHOT_SLOW_TICKS {
        apply_barrels(&mut w);
    }
    assert!(
        !barrel_at(&w, CENTRE),
        "the shot-armed barrel never detonated"
    );
    assert_eq!(
        sound_count(&w, "Explosion"),
        1,
        "the shot fuse did not blast exactly once"
    );
}

#[test]
fn the_70px_chain_arms_neighbours_through_the_same_fuse() {
    let mut w = World::new(400.0, 400.0, 1);
    let neighbour = Vec2 {
        x: CENTRE.x + 60.0,
        y: CENTRE.y,
    };
    barrel(&mut w, CENTRE);
    barrel(&mut w, neighbour);
    let i = body(&mut w, "Soldier", CENTRE);
    apply_barrels(&mut w); // tick 1: only the touched barrel arms
    assert!(
        barrel_at(&w, CENTRE) && barrel_at(&w, neighbour),
        "tick 1 detonated a chained barrel"
    );
    assert_eq!(
        sound_count(&w, "Explosion"),
        0,
        "the chain blasted on tick 1"
    );
    for _ in 0..FUSE_TICKS {
        apply_barrels(&mut w);
    }
    assert!(!barrel_at(&w, CENTRE), "the touched barrel never detonated");
    assert!(
        barrel_at(&w, neighbour),
        "the chained barrel blasted without its own fuse"
    );
    assert_eq!(
        sound_count(&w, "Explosion"),
        1,
        "the touched barrel did not blast exactly once"
    );
    // The 60 px neighbour was chain-armed with the bundle's A(0.15) jitter
    // (`c3:18220-18223`, `:18249-18254`): one `rng.range(0.6,1.4)` draw in
    // terrain order, so seed 1's fuse has its own strict tick count here.
    let mut jitter = 0.15 * Rng::new(1).range(0.6, 1.4);
    let mut chain_ticks = 0;
    while jitter > 0.0 {
        jitter -= SIM_DT;
        chain_ticks += 1;
    }
    assert!(
        (6..=13).contains(&chain_ticks),
        "the seeded chain fuse left the bundle's 6-13 tick window"
    );
    for _ in 0..(chain_ticks - 1) {
        apply_barrels(&mut w);
    }
    assert!(
        barrel_at(&w, neighbour),
        "the jittered chain fuse expired early"
    );
    assert_eq!(
        sound_count(&w, "Explosion"),
        1,
        "an early chain blast fired"
    );
    apply_barrels(&mut w);
    assert!(
        !barrel_at(&w, neighbour),
        "the chained barrel never detonated"
    );
    assert_eq!(
        sound_count(&w, "Explosion"),
        2,
        "the 70 px chain did not blast exactly twice"
    );
    assert!(w.units[i].hp < 1e6, "the chain did no damage");
}
