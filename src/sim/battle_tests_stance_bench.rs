//! The stance pass at crowd size: the existing `bench_5000` is all Soldiers, so it never runs a
//! prone roll or a tree scan. This one is the same shape with the two climbing brushes mixed in.

use super::*;
use crate::sim::{battle, world};
use crate::types::{Drawing, Vec2};
use std::time::Instant;

#[test]
#[ignore]
fn bench_stance_2000() {
    let mut b = battle::Battle::new_normal(
        &Drawing { strokes: vec![] },
        &Drawing { strokes: vec![] },
        1,
    );
    let sniper = defs::index_of("Sniper");
    let ape = defs::index_of("Ape");
    for i in 0..2000u32 {
        let def = match i % 4 {
            0 => sniper,
            1 => ape,
            _ => 0,
        };
        let mut u = world::mk_unit(
            i,
            if i % 2 == 0 { 0 } else { 1 },
            def,
            Vec2 {
                x: (i as f32) * 0.1 % 1280.0,
                y: (i as f32) * 0.2 % 720.0,
            },
        );
        u.id = i;
        b.world.units.push(u);
    }
    // A tree line, so the perch scans have somewhere to end up.
    for k in 0..40u32 {
        b.world.terrains.push(world::mk_terrain(
            crate::sim::terrain::TerrainKind::Tree,
            Vec2 {
                x: 40.0 + (k as f32) * 31.0,
                y: 200.0 + (k % 7) as f32 * 40.0,
            },
            5.5,
        ));
    }
    let t = Instant::now();
    // Long enough to reach the holdsGround stop and the prone ramp: a perf number on a path that
    // never fires would measure nothing.
    for _ in 0..900 {
        b.tick_force(1.0 / 60.0);
    }
    let prone = b
        .world
        .units
        .iter()
        .filter(|u| u.stance.prone > 0.0)
        .count();
    let perched = b.world.units.iter().filter(|u| u.stance.perch > 0).count();
    // Both counts depend on the layout: a crowded field fights inside the Sniper's 300 px prone
    // gate, so this is a cost measurement, not a behaviour one. `stance_tests_live` owns the proof
    // that both ramps fire from a live battle.
    println!(
        "BENCH STANCE 2000x900: {:?} ({prone} prone, {perched} perched)",
        t.elapsed()
    );
}
