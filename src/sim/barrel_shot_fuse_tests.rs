//! Fail-on-old tests for the shot-puncture barrel fuse arm
//! (`onPunctured`, `c3:18235-18244`). Each case drives the production
//! `apply_barrel_shot` entry point and reads the public fuse table, so the
//! assertions fail against the old always-3.5 s, no-RNG production.

use super::mine_test_util::CENTRE;
use super::{apply_barrel_shot, apply_barrels};
use crate::sim::rng::Rng;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain};

const FAST_FUSE: f32 = 4.5;
const SLOW_FUSE: f32 = 9.0;
/// 4.5 s and 9 s in `SIM_DT = 1/60` f32 steps; one less leaves a residue.
const FAST_TICKS: usize = 270;
const SLOW_TICKS: usize = 540;

fn barrel(w: &mut World) {
    w.terrains
        .push(mk_terrain(TerrainKind::Barrel, CENTRE, 9.0));
}

fn barrel_at(w: &World) -> bool {
    w.terrains
        .iter()
        .any(|t| t.kind == TerrainKind::Barrel && t.pos == CENTRE)
}

fn fuse(w: &World) -> Option<f32> {
    w.barrel_fuses.first().map(|(_, f)| *f)
}

fn advance(w: &mut World, n: usize) {
    for _ in 0..n {
        apply_barrels(w);
    }
}

#[test]
fn shot_gate_skip_leaves_the_barrel_unarmed_and_draws_one_rng() {
    let mut w = World::new(400.0, 400.0, 1); // first draw 0.691 is above 0.6
    barrel(&mut w);
    let mut control = Rng::new(1);
    let _gate_draw = control.next_f32();
    apply_barrel_shot(&mut w, 0, true, 3.0);
    assert_eq!(fuse(&w), None, "a gated-out shot armed the barrel");
    assert!(barrel_at(&w), "the gated-out shot detonated the barrel");
    assert_eq!(
        w.rng.next_f32(),
        control.next_f32(),
        "the 60 % gate drew more than one RNG value"
    );
    advance(&mut w, SLOW_TICKS);
    assert!(barrel_at(&w), "the gated-out barrel detonated later");
}

#[test]
fn a_penetrating_shot_arms_the_4_5_second_fuse() {
    let mut w = World::new(400.0, 400.0, 5); // first draw 0.047 is below 0.6
    barrel(&mut w);
    apply_barrel_shot(&mut w, 0, true, 3.0);
    assert_eq!(fuse(&w), Some(FAST_FUSE), "pen > 2 did not give 4.5 s");
    advance(&mut w, FAST_TICKS - 1);
    assert!(barrel_at(&w), "the 4.5 s fuse expired early");
    advance(&mut w, 1);
    assert!(!barrel_at(&w), "the 4.5 s fuse never expired");
}

#[test]
fn penetration_at_the_density_boundary_takes_9_seconds() {
    let mut w = World::new(400.0, 400.0, 5);
    barrel(&mut w);
    apply_barrel_shot(&mut w, 0, true, 2.0);
    assert_eq!(fuse(&w), Some(SLOW_FUSE), "pen == 2 must not take 4.5 s");
    advance(&mut w, SLOW_TICKS - 1);
    assert!(barrel_at(&w), "the 9 s fuse expired early");
    advance(&mut w, 1);
    assert!(!barrel_at(&w), "the 9 s fuse never expired");
}

#[test]
fn an_arrow_arms_9_seconds_without_a_gate_roll() {
    let mut w = World::new(400.0, 400.0, 8); // first draw 0.883 would skip a shot
    barrel(&mut w);
    let mut control = Rng::new(8);
    apply_barrel_shot(&mut w, 0, false, 3.0);
    assert_eq!(fuse(&w), Some(SLOW_FUSE), "an arrow did not take 9 s");
    assert_eq!(
        w.rng.next_f32(),
        control.next_f32(),
        "an arrow consumed a 60 % gate draw"
    );
    advance(&mut w, SLOW_TICKS - 1);
    assert!(barrel_at(&w), "the arrow's 9 s fuse expired early");
    advance(&mut w, 1);
    assert!(!barrel_at(&w), "the arrow's 9 s fuse never expired");
}

#[test]
fn an_already_armed_barrel_keeps_its_timer_after_a_later_shot() {
    let mut w = World::new(400.0, 400.0, 0);
    barrel(&mut w);
    apply_barrel_shot(&mut w, 0, true, 3.0);
    let armed = fuse(&w);
    assert_eq!(armed, Some(FAST_FUSE), "the first shot did not arm 4.5 s");
    let mut control = Rng::new(0);
    let _gate_draw = control.next_f32();
    apply_barrel_shot(&mut w, 0, true, 1.0);
    assert_eq!(fuse(&w), armed, "a later shot reset the armed fuse");
    assert_eq!(w.barrel_fuses.len(), 1, "a second fuse entry was added");
    assert_eq!(
        w.rng.next_f32(),
        control.next_f32(),
        "a shot at an armed barrel consumed a gate draw"
    );
    advance(&mut w, FAST_TICKS - 1);
    assert!(barrel_at(&w), "the shortened fuse expired early");
    advance(&mut w, 1);
    assert!(!barrel_at(&w), "the kept fuse never expired");
}
