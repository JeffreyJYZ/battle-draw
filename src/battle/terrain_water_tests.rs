//! Water: the per-cell depth ramp, the moving surface and the wobbled shore.

use super::*;
use crate::sim::snapshot::{SnapMotion, Snapshot};
use crate::sim::terrain_mask::WaterCells;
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

/// Every flat fill in a built shape, in paint order.
fn fills(sh: &Shape) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::FillCompound {
                contours, color, ..
            } => Some((*color, contours.iter().flatten().copied().collect())),
            _ => None,
        })
        .collect()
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

/// A channel value in its quantised band, the middle of the run it batches to.
fn band(v: f32) -> f32 {
    (v * MIX_BANDS as f32).round().min(MIX_BANDS as f32) / MIX_BANDS as f32
}

#[test]
fn the_drawn_ramp_follows_the_published_cells() {
    let f = cells();
    let sh = rendered(pond(Some(f.clone())), 0.0);
    let depth = |c: rune::Color| (WATER_BAND.0 - c.r) / (WATER_BAND.0 - WATER_DEEP.0);
    // The mix each published cell should draw at: its deep channel, in its quantised band.
    let published: Vec<f32> = f.deep.iter().map(|&g| band(g)).collect();
    let mut drawn: Vec<i32> = Vec::new();
    for (c, p) in fills(&sh) {
        let d = depth(c);
        assert!(
            published.iter().any(|q| (q - d).abs() < 0.02),
            "a fill at depth {d:.3} is not a published deep band"
        );
        drawn.push((d * 100.0).round() as i32);
        // Every run stays on the published lattice, never off in the field.
        let (mut x0, mut x1) = (f32::MAX, f32::MIN);
        for q in &p {
            x0 = x0.min(q[0]);
            x1 = x1.max(q[0]);
        }
        assert!(
            x0 >= 352.0 && x1 <= 440.0,
            "a run at {x0}..{x1} left the lattice"
        );
    }
    drawn.sort_unstable();
    drawn.dedup();
    assert!(
        drawn.len() > 2,
        "the drawn ramp has {} distinct depths, not more than two",
        drawn.len()
    );
}

#[test]
fn the_band_mix_follows_the_deep_channel_not_the_level() {
    // `water.frag` mixes band to deep by `m.g`, the softened deep mask. A field whose raw
    // level is uniformly deep but whose deep channel falls off must still draw the deep
    // channel's ramp: keyed to `level` it would be one flat colour.
    let mut f = cells();
    f.level.iter_mut().for_each(|l| *l = 1.0);
    let bands: Vec<f32> = f.deep.iter().map(|&g| band(g)).collect();
    let mut drawn: Vec<i32> = fills(&rendered(pond(Some(f)), 0.0))
        .iter()
        .map(|(c, _)| {
            let d = (WATER_BAND.0 - c.r) / (WATER_BAND.0 - WATER_DEEP.0);
            assert!(
                bands.iter().any(|q| (q - d).abs() < 0.02),
                "a fill at {d:.3} is not a deep-channel band"
            );
            (d * 100.0).round() as i32
        })
        .collect();
    drawn.sort_unstable();
    drawn.dedup();
    assert!(
        drawn.len() > 2,
        "the deep channel drew {} distinct mixes",
        drawn.len()
    );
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
