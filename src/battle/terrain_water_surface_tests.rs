//! Water: the moving surface, the half-depth line and the wobbled shore.

use super::*;
use crate::sim::snapshot::{SnapMotion, Snapshot};
use crate::sim::terrain_mask::{RippleView, WaterCells};
use crate::types::Vec2;
use rune::shape::Op;

/// A 9x9 field with a radial shore: level falls off from the middle outward, the wet coverage
/// follows it, and the depth channel crosses its half at a known ring, so every published
/// channel has something to draw.
fn cells() -> WaterCells {
    let n = 9u16;
    let (mut level, mut wet, mut deep) = (Vec::new(), Vec::new(), Vec::new());
    for r in 0..n {
        for c in 0..n {
            let d = ((c as f32 - 4.0).powi(2) + (r as f32 - 4.0).powi(2)).sqrt();
            level.push((1.0 - d / 5.0).clamp(0.0, 1.0));
            wet.push((1.5 - d * 0.3).clamp(0.0, 1.0));
            // Crosses 0.5 at d = 2, one ring two cells out from the centre.
            deep.push((0.9 - d * 0.2).clamp(0.0, 1.0));
        }
    }
    WaterCells {
        cols: n,
        rows: n,
        cell: 8.0,
        level,
        wet,
        deep,
        taint: Vec::new(),
        ripple: None,
    }
}

fn pond(cells: Option<WaterCells>) -> SnapTerrain {
    SnapTerrain {
        kind: 1,
        pos: crate::types::Vec2 { x: 400.0, y: 400.0 },
        radius: 40.0,
        water: cells,
        ..SnapTerrain::default()
    }
}

fn rendered(t: SnapTerrain, time: f32) -> Shape {
    let snap = Snapshot {
        terrains: vec![t],
        motion: vec![SnapMotion {
            time,
            ..SnapMotion::default()
        }],
        ..Snapshot::default()
    };
    crate::battle::field::shape(&snap, &[], 1280.0, 720.0)
}

fn strokes(sh: &Shape) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke { points, color, .. } => Some((*color, points.clone())),
            _ => None,
        })
        .collect()
}

fn near(a: rune::Color, b: (f32, f32, f32)) -> bool {
    (a.r - b.0).abs() < 0.02 && (a.g - b.1).abs() < 0.02 && (a.b - b.2).abs() < 0.02
}

#[test]
fn the_surface_moves_between_two_times() {
    let at = |time| strokes(&rendered(pond(Some(cells())), time));
    let (a, b) = (at(0.0), at(2.5));
    assert!(!a.is_empty(), "no surface at all");
    assert!(a != b, "the water drew the same surface at two times");
}

#[test]
fn the_half_depth_line_sits_where_the_depth_channel_is_half() {
    // `water.frag` draws its thin drop line at `|t.y - 0.5|`, the depth channel's half. The
    // fixture's channel is `0.9 - 0.2d`, so that ring is 16 px out from the centre.
    let st = strokes(&rendered(pond(Some(cells())), 0.0));
    let drop = st
        .iter()
        .find(|(c, p)| {
            near(
                *c,
                (WATER_DEEP.0 * 0.8, WATER_DEEP.1 * 0.8, WATER_DEEP.2 * 0.8),
            ) && p.len() >= 2
        })
        .expect("water drew no half-depth line");
    for p in &drop.1 {
        let d = (p[0] - 400.0).hypot(p[1] - 400.0);
        assert!(
            (d - 16.0).abs() <= 8.0,
            "a half-depth point {d:.1} px out is not on the ring"
        );
    }
}

#[test]
fn the_shore_rim_wobbles() {
    // The rim is the shader's wobbled cut, not a plain inset: the noise it is placed by varies
    // along it, and the rim is drawn at all.
    let st = strokes(&rendered(pond(Some(cells())), 0.0));
    let rim = st
        .iter()
        .find(|(c, p)| near(*c, RIM) && p.len() >= 8)
        .expect("water drew no shore rim");
    let w: Vec<f32> = rim.1.iter().map(|p| wobble(p[0], p[1])).collect();
    let (lo, hi) = w
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
    assert!(
        hi - lo > 0.02,
        "the shore is a plain inset: wobble spread {:.3}",
        hi - lo
    );
}

#[test]
fn the_shore_shape_is_time_invariant() {
    // c3:22220's wobble has no time term. The removed port drift slid x by 6 px/s and moved
    // the rim; the same field drawn at two times must give the same shore.
    let rim = |time| {
        strokes(&rendered(pond(Some(cells())), time))
            .into_iter()
            .find(|(c, p)| near(*c, RIM) && p.len() >= 8)
            .map(|(_, p)| p)
            .expect("water drew no shore rim")
    };
    assert_eq!(rim(0.0), rim(2.5), "the shore rim moved with time");
}

/// A live ripple field covering the fixture's lattice: a linear height ramp gives every wet
/// cell a nonzero slope, so the production ripple pass paints a crest band.
fn live_ripple() -> RippleView {
    let (cell, cols, rows) = (3.0f32, 64usize, 64usize);
    let mut height = Vec::with_capacity(cols * rows);
    for _ in 0..rows {
        for c in 0..cols {
            height.push(-(c as f32 * cell) * 0.1);
        }
    }
    RippleView {
        x0: 348.0,
        y0: 348.0,
        cols,
        rows,
        cell,
        height,
    }
}

#[test]
fn the_rim_is_painted_after_the_ripple_bands() {
    // c3:22220 composites its contour rim over the ripple lighting; a ripple must be clipped
    // beneath the rim. Drive the production draw function with a field carrying a live ripple.
    let mut f = cells();
    f.ripple = Some(live_ripple());
    let u = WaterUnion {
        lat: Lattice::of(&f, Vec2 { x: 400.0, y: 400.0 }, 40.0),
        cells: f,
    };
    let mut sh = Shape::new();
    draw_union(&mut sh, &u, 0.0);

    let last_ripple = sh
        .ops
        .iter()
        .rposition(
            |op| matches!(op, Op::FillCompound { color, .. } if color.r > 0.9 && color.g > 0.98),
        )
        .expect("the live ripple drew no crest band");
    let first_rim = sh
        .ops
        .iter()
        .position(|op| matches!(op, Op::Stroke { color, .. } if near(*color, RIM)))
        .expect("water drew no shore rim");
    assert!(
        last_ripple < first_rim,
        "the rim is painted before the ripples ({first_rim} < {last_ripple})"
    );
}
