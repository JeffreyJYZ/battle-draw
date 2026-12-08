//! The water outline's edge offset: the shader cuts the shore at
//! `t.r + 0.1 >= 0.5` (`c3e6031.pretty.js:22220`), so the outline crossing sits
//! at 0.4 of the raw wet channel, not 0.5.

use super::*;
use crate::sim::battle::Battle;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::mk_terrain;
use crate::types::{Drawing, Vec2};

#[test]
fn the_edge_offset_moves_the_outline_shore() {
    let at = Vec2 { x: 200.0, y: 160.0 };
    let r = 60.0;
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, 5);
    b.started = true;
    b.world.terrains.push(mk_terrain(TerrainKind::Water, at, r));
    b.world.rebuild_water();
    b.tick(1.0 / 60.0);
    // The field the battle just ran, not a hand-built one.
    let cells = b.world.water.window(&b.world.terrains[0]);
    let lat = Lattice::of(&cells, at, r);
    let out = outline(&cells, &lat);
    assert_eq!(out.len(), 1, "one pond is one outline");
    let out = &out[0];

    // Each row's right crossing, at the raw cut and at the shader's.
    let (mut raw, mut off) = (Vec::new(), Vec::new());
    for row in 0..lat.rows {
        let wet: Vec<f32> = (0..lat.cols)
            .map(|c| cover(&cells, row * lat.cols + c))
            .collect();
        let Some(hi) = (0..lat.cols).rev().find(|&c| wet[c] > 0.0) else {
            continue;
        };
        let (w, nw) = (wet[hi], wet.get(hi + 1).copied().unwrap_or(0.0));
        let edge = |cut: f32| {
            let t = if (w - nw).abs() > 1e-6 {
                (w - cut) / (w - nw)
            } else {
                0.5
            };
            let t = if hi + 1 < lat.cols {
                t
            } else {
                t.clamp(0.0, 0.5)
            };
            lat.left(hi) + lat.cell * 0.5 + lat.cell * t
        };
        raw.push(edge(0.5));
        off.push(edge(0.5 - EDGE_OFFSET));
    }
    assert!(!raw.is_empty(), "no water row was published");
    assert_eq!(out.len(), raw.len() * 2 + 1, "the loop is closed");
    let moved = raw
        .iter()
        .zip(&off)
        .filter(|(a, b)| (*a - **b).abs() > 1e-3)
        .count();
    assert!(moved > 0, "no row had a soft edge for the offset to move");
    for k in 0..raw.len() {
        assert!(
            (out[k][0] - off[k]).abs() < 1e-3,
            "row {k}: drew {} want {} (raw {})",
            out[k][0],
            off[k],
            raw[k]
        );
    }
}
