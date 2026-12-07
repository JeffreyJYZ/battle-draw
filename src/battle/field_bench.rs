//! Per-frame cost of the unit and terrain pass at a crowded field.
//!
//! `cargo test --release -- --ignored field_bench --nocapture` prints one line. It measures the
//! `Shape` build only: no window, no GPU, no snapshot rebuild, which is the part this file owns.
//! A unit is now several compound fills (its feet, body, eyes, pupils and kit, one per layer), so
//! the cost that matters is the path each layer builds plus the shape's own op list.

use super::field;
use crate::sim::snapshot::{SnapTerrain, SnapUnit, Snapshot};
use crate::types::{BrushId, Vec2};
use crate::ui::theme as t;
use std::time::Instant;

/// Units in the benchmark field: the audit's own crowding figure.
const UNITS: usize = 5000;
/// Units a real match reaches, for the number that matters in play.
const REALISTIC: usize = 600;
/// Terrain footprints, so the layer pass is measured over a realistic field too.
const TERRAIN: usize = 400;
/// Frames measured.
const FRAMES: u32 = 200;

fn unit(i: usize) -> SnapUnit {
    // Brush cycle over the bean brushes and the own-shape beasts, so the pass draws every
    // silhouette family rather than 5000 of one.
    let brush = (i % 22) as u32;
    let radius = crate::sim::defs::UNIT_DEFS[brush as usize].radius;
    SnapUnit {
        pos: Vec2 {
            x: (i as f32 * 37.0) % t::CANVAS_W,
            y: (i as f32 * 23.0) % t::CANVAS_H,
        },
        z: 0.0,
        facing: (i as f32 * 0.7) % std::f32::consts::TAU,
        hp_ratio: 1.0,
        team: (i % 2) as u8,
        alive: true,
        brush: BrushId(brush),
        phase: 0.0,
        state: 0,
        morale: 1.0,
        plague: false,
        bravery: 1.0,
        radius,
        color: crate::data::BRUSHES[brush as usize].color,
        pose: crate::sim::pose::POSE_REST,
        pose_variant: 0,
    }
}

fn terrain(i: usize) -> SnapTerrain {
    // All seven kinds, so the bench measures every layer's full shading, the tree's canopy
    // included, not just the three ground shaders.
    let kind = (i % 7) as u8;
    SnapTerrain {
        kind,
        pos: Vec2 {
            x: (i as f32 * 57.0) % t::CANVAS_W,
            y: (i as f32 * 41.0) % t::CANVAS_H,
        },
        radius: 16.0,
        canopy: if kind == 6 { 16.0 * 3.2 } else { 0.0 },
        ..SnapTerrain::default()
    }
}

fn field_units(n: usize) -> (Snapshot, Vec<usize>) {
    let s = Snapshot {
        units: (0..n).map(unit).collect(),
        ..Snapshot::default()
    };
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| {
        s.units[a]
            .pos
            .y
            .partial_cmp(&s.units[b].pos.y)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    (s, order)
}

/// Mean seconds per frame to build the field for `n` units.
fn cost(n: usize) -> f64 {
    let (s, order) = field_units(n);
    for _ in 0..3 {
        let _ = field::shape(&s, &order, t::CANVAS_W, t::CANVAS_H);
    }
    let t = Instant::now();
    for _ in 0..FRAMES {
        let _ = field::shape(&s, &order, t::CANVAS_W, t::CANVAS_H);
    }
    t.elapsed().as_secs_f64() / f64::from(FRAMES)
}

#[test]
#[ignore]
fn field_bench() {
    let p = t::palette();
    let _ = p.canvas;
    let units_only = cost(UNITS);
    let realistic = cost(REALISTIC);
    let (s, order) = field_units(UNITS);
    let ops = field::shape(&s, &order, t::CANVAS_W, t::CANVAS_H).ops.len();

    // Terrain alone, for attribution: how much of the frame the layer pass is.
    let ts = Snapshot {
        terrains: (0..TERRAIN).map(terrain).collect(),
        ..Snapshot::default()
    };
    for _ in 0..3 {
        let _ = field::shape(&ts, &[], t::CANVAS_W, t::CANVAS_H);
    }
    let t1 = Instant::now();
    for _ in 0..FRAMES {
        let _ = field::shape(&ts, &[], t::CANVAS_W, t::CANVAS_H);
    }
    let terrain_only = t1.elapsed().as_secs_f64() / f64::from(FRAMES);

    println!(
        "FIELD BENCH {UNITS} units + {TERRAIN} terrain, {FRAMES} frames: \
         {:.2} ms per frame ({:.2} us per unit, {ops} shape ops); \
         {REALISTIC} units {:.2} ms; terrain alone {:.2} ms",
        units_only * 1e3,
        units_only * 1e6 / UNITS as f64,
        realistic * 1e3,
        terrain_only * 1e3
    );
    // A 60 Hz frame is 16.7 ms. 5000 units at their own sizes, painted in layers, is far more work
    // than the one blob this replaced, so the budget is stated rather than assumed: measured 9.55 ms
    // at 5000 units (1.91 us per unit, 26838 shape ops), against 4.22 ms for the single-fill draw.
    assert!(
        units_only < 0.0167,
        "{units_only:.4} s per frame exceeds one 60 Hz frame"
    );
    assert!(
        realistic < 0.004,
        "{REALISTIC} units cost {realistic:.4} s, over a quarter of the budget"
    );
    assert!(
        terrain_only < 0.0167,
        "terrain {terrain_only:.4} s per frame exceeds one 60 Hz frame"
    );
}
