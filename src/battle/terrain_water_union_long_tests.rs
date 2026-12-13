//! A long water run at field scale: the bridged capsule must fall off toward its edge
//! and read as one surface, not a ladder of bars at the joints.

use super::*;
use crate::battle::terrain_water::WATER_BAND;
use crate::sim::snapshot::{SnapTerrain, Snapshot};
use crate::types::Vec2;
use rune::shape::Op;

/// A nine-dab water stroke as the sim publishes it: dabs at the 40 px stamp spacing, the
/// field shelved once over all of them, so the union grid is the field-scale shape.
fn long_run() -> (Vec<SnapTerrain>, WaterUnion) {
    use crate::sim::terrain::{Shape as Foot, Terrain, TerrainKind};
    use crate::sim::terrain_mask::WaterField;
    let ts: Vec<Terrain> = (0..9)
        .map(|i| Terrain {
            kind: TerrainKind::Water,
            pos: Vec2 {
                x: 200.0 + i as f32 * 40.0,
                y: 200.0,
            },
            radius: 20.0,
            hp: 0.0,
            shape: Foot::Circle,
            afloat: false,
        })
        .collect();
    let field = WaterField::over(&ts, 1280.0, 720.0);
    let rows: Vec<SnapTerrain> = ts
        .iter()
        .map(|t| SnapTerrain {
            kind: 1,
            pos: t.pos,
            radius: t.radius,
            water: Some(field.window(t)),
            ..SnapTerrain::default()
        })
        .collect();
    let u = WaterUnion::of(&rows).expect("nine dabs merge");
    (rows, u)
}

#[test]
fn a_long_run_bridge_falls_off_toward_the_capsule_edge() {
    // At a joint between dabs the bridged cells above and below the discs are shore cells:
    // their wet (and deep) must fall off toward the capsule edge, not flood at the centres'
    // values, or every joint paints as a solid bar past the rim. The centreline stays wet.
    let (_, u) = long_run();
    let (cols, rows) = (usize::from(u.cells.cols), usize::from(u.cells.rows));
    let col_at = |x: f32| ((x - u.lat.x0) / u.lat.cell).floor() as usize;
    let row_at = |y: f32| ((y - u.lat.y0) / u.lat.cell).floor() as usize;
    let mid_row = row_at(200.0);
    for joint in 0..8 {
        let x = 220.0 + joint as f32 * 40.0;
        let c = col_at(x);
        let top = (0..rows)
            .find(|&r| u.cells.wet[r * cols + c] > 0.0)
            .expect("joint column is wet");
        let edge_wet = u.cells.wet[top * cols + c];
        assert!(
            edge_wet < 0.65,
            "joint at x {x} flooded its edge cell at wet {edge_wet:.2}"
        );
        assert!(
            u.cells.wet[mid_row * cols + c] > 0.9,
            "joint at x {x} broke the centreline at wet {:.2}",
            u.cells.wet[mid_row * cols + c]
        );
        assert!(
            u.cells.deep[top * cols + c] <= u.cells.deep[mid_row * cols + c] + 1e-6,
            "joint at x {x} is deeper at its edge than at its centreline"
        );
    }
}

#[test]
fn a_long_run_paints_no_bar_past_its_rim_and_waves_span_the_run() {
    // The ladder, as drawn: solid (high-alpha) wet fills standing past the shore rim at
    // every joint, with the wave lines broken between them. High-coverage ink must stay
    // within a sub-cell margin of the rim, and wave points must run the run's length.
    let (rows, _) = long_run();
    let snap = Snapshot {
        terrains: rows,
        ..Snapshot::default()
    };
    let sh = crate::battle::field::shape(&snap, &[], 1280.0, 720.0);
    let near = |c: rune::Color, rgb: (f32, f32, f32)| {
        (c.r - rgb.0).abs() < 0.02 && (c.g - rgb.1).abs() < 0.02 && (c.b - rgb.2).abs() < 0.02
    };
    let rim: Vec<[f32; 2]> = sh
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke { points, color, .. } if near(*color, (0.16, 0.42, 0.55)) => {
                Some(points.clone())
            }
            _ => None,
        })
        .flatten()
        .collect();
    assert!(rim.len() >= 8, "the long run drew no shore rim");
    let (mut rx0, mut ry0, mut rx1, mut ry1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in &rim {
        rx0 = rx0.min(p[0]);
        ry0 = ry0.min(p[1]);
        rx1 = rx1.max(p[0]);
        ry1 = ry1.max(p[1]);
    }
    let margin = 4.0;
    for op in &sh.ops {
        if let Op::FillCompound {
            contours, color, ..
        } = op
            && color.a >= 0.6
        {
            for p in contours.iter().flatten() {
                assert!(
                    p[0] >= rx0 - margin
                        && p[0] <= rx1 + margin
                        && p[1] >= ry0 - margin
                        && p[1] <= ry1 + margin,
                    "solid fill ink at {p:?} stands past the rim ({rx0:.0}..{rx1:.0} x {ry0:.0}..{ry1:.0})"
                );
            }
        }
    }
    // Wave strokes: the band colour lit at 1.1 or 0.9, width 1.2. Their points must step
    // along the whole run with no joint-sized gaps.
    let is_wave = |c: &rune::Color| {
        near(*c, (WATER_BAND.0, WATER_BAND.1, WATER_BAND.2))
            || near(
                *c,
                (WATER_BAND.0 * 1.1, WATER_BAND.1 * 1.1, WATER_BAND.2 * 1.1),
            )
            || near(
                *c,
                (WATER_BAND.0 * 0.9, WATER_BAND.1 * 0.9, WATER_BAND.2 * 0.9),
            )
    };
    let mut xs: Vec<f32> = sh
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke {
                points,
                color,
                width,
                ..
            } if (*width - 1.2).abs() < 0.01 && is_wave(color) => {
                Some(points.iter().map(|p| p[0]).collect::<Vec<f32>>())
            }
            _ => None,
        })
        .flatten()
        .collect();
    assert!(!xs.is_empty(), "the long run drew no wave lines");
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    xs.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    let worst = xs.windows(2).map(|w| w[1] - w[0]).fold(0.0f32, f32::max);
    assert!(
        worst <= 20.0,
        "wave ink gaps {worst:.1} px along the run, a joint-sized break"
    );
}
