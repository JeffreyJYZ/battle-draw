//! Per-frame cost of the unit and terrain pass at a crowded field.
//!
//! `cargo test --release -- --ignored field_bench --nocapture` prints one line. It measures the
//! `Shape` build only: no window, no GPU, no snapshot rebuild, which is the part this file owns.
//! A unit is several compound fills (its feet, body, eyes, pupils and kit, one per layer) bent by
//! its motion row, so the cost that matters is the path each layer builds plus the shape's own op
//! list.

use super::field;
use crate::sim::pose;
use crate::sim::snapshot::{SnapMotion, SnapTerrain, SnapUnit, Snapshot};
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
        // A real stride phase, and a walk pose for a third of the field, so the gait and the
        // weapon bob both run.
        phase: i as f32 * 0.37,
        state: if i.is_multiple_of(3) { 1 } else { 0 },
        morale: 1.0,
        plague: false,
        bravery: 1.0,
        radius,
        color: crate::data::BRUSHES[brush as usize].color,
        pose: if i.is_multiple_of(3) {
            pose::POSE_WALK
        } else {
            pose::POSE_REST
        },
        pose_variant: 0,
    }
}

/// The motion row beside `unit(i)`: every channel non-zero somewhere.
fn motion(i: usize) -> SnapMotion {
    SnapMotion {
        mood: ((i % 9) as f32 - 4.0) * 0.2,
        angry: if i.is_multiple_of(5) { 1.0 } else { 0.0 },
        sway: ((i % 7) as f32 - 3.0) * 0.1,
        walk_phase: i as f32 * 0.37,
        eating: if i.is_multiple_of(13) { 0.5 } else { 0.0 },
        eat: if i.is_multiple_of(13) { 0.35 } else { 0.0 },
        undead: i.is_multiple_of(11),
        skeleton: i.is_multiple_of(17),
        time: i as f32 * 0.01,
        dart_seed: (0.618034 * i as f32) % 1.0,
        hop_lift: if i.is_multiple_of(19) { 4.0 } else { 0.0 },
    }
}

fn terrain(i: usize) -> SnapTerrain {
    // All seven kinds, so the bench measures every layer's full shading, the tree's canopy
    // included, not just the three ground shaders.
    let kind = (i % 7) as u8;
    let pos = Vec2 {
        x: (i as f32 * 57.0) % t::CANVAS_W,
        y: (i as f32 * 41.0) % t::CANVAS_H,
    };
    let radius = 16.0;
    let mut t = SnapTerrain {
        kind,
        pos,
        radius,
        canopy: if kind == 6 { 16.0 * 3.2 } else { 0.0 },
        ..SnapTerrain::default()
    };
    // The fluid rows carry the channels a live snapshot publishes, so the per-cell water and
    // ice paths are measured too, not just their base fills.
    use crate::sim::terrain::{Shape as Foot, Terrain, TerrainKind};
    let foot = |kind| Terrain {
        kind,
        pos,
        radius,
        hp: 0.4,
        shape: Foot::Circle,
    };
    if kind == 1 {
        t.water = foot(TerrainKind::Water).water_cells();
    } else if kind == 2 {
        t.ice = foot(TerrainKind::Ice).ice_sheet(&[]);
    }
    t
}

fn field_units(n: usize) -> (Snapshot, Vec<usize>) {
    let s = Snapshot {
        units: (0..n).map(unit).collect(),
        motion: (0..n).map(motion).collect(),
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

/// Mean seconds per frame to build the field for one snapshot.
fn cost_of(s: &Snapshot, order: &[usize]) -> f64 {
    for _ in 0..3 {
        let _ = field::shape(s, order, t::CANVAS_W, t::CANVAS_H);
    }
    let t = Instant::now();
    for _ in 0..FRAMES {
        let _ = field::shape(s, order, t::CANVAS_W, t::CANVAS_H);
    }
    t.elapsed().as_secs_f64() / f64::from(FRAMES)
}

#[test]
#[ignore]
fn field_bench() {
    let (s, order) = field_units(UNITS);
    let units_only = cost_of(&s, &order);
    let (rs, rorder) = field_units(REALISTIC);
    let realistic = cost_of(&rs, &rorder);
    let ops = field::shape(&s, &order, t::CANVAS_W, t::CANVAS_H).ops.len();

    // Terrain alone, for attribution: how much of the frame the layer pass is.
    let ts = Snapshot {
        terrains: (0..TERRAIN).map(terrain).collect(),
        ..Snapshot::default()
    };
    let terrain_only = cost_of(&ts, &[]);

    // Both together: the frame the brief's budget is about.
    let (mut both, border) = field_units(UNITS);
    both.terrains = (0..TERRAIN).map(terrain).collect();
    let combined = cost_of(&both, &border);

    println!(
        "FIELD BENCH {UNITS} units + {TERRAIN} terrain, {FRAMES} frames: \
         {:.2} ms per frame ({:.2} us per unit, {ops} shape ops); \
         {REALISTIC} units {:.2} ms; terrain alone {:.2} ms; together {:.2} ms",
        units_only * 1e3,
        units_only * 1e6 / UNITS as f64,
        realistic * 1e3,
        terrain_only * 1e3,
        combined * 1e3
    );
    // A 60 Hz frame is 16.7 ms. The motion rows add a handful of branches and at most one turn
    // per layer; the budget is the whole frame, units and terrain together.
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
    assert!(
        combined < 0.0167,
        "{UNITS} units + {TERRAIN} terrain cost {combined:.4} s, over one 60 Hz frame"
    );
}
