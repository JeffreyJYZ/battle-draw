//! Barrel and mine stamps: a long run is objects in a row, not a flat band, and a
//! background gap stands between neighbours at stamp spacing.

use super::super::terrain_detail::{inside, spans_x};
use super::*;
use crate::sim::snapshot::{SnapTerrain, Snapshot};
use crate::types::Vec2;
use rune::shape::Op;

const BARREL_KIND: u8 = 5;
const MINE_KIND: u8 = 3;
const CX: f32 = 400.0;
const CY: f32 = 400.0;

fn stamp(kind: u8, x: f32, radius: f32) -> SnapTerrain {
    SnapTerrain {
        kind,
        pos: Vec2 { x, y: CY },
        radius,
        ..SnapTerrain::default()
    }
}

fn rendered(terrains: Vec<SnapTerrain>) -> Shape {
    let s = Snapshot {
        terrains,
        ..Snapshot::default()
    };
    crate::battle::field::shape(&s, &[], 1280.0, 720.0)
}

/// Every fill's contours, background excluded.
fn fills(sh: &Shape) -> Vec<(rune::Color, Vec<Vec<[f32; 2]>>)> {
    sh.ops
        .iter()
        .skip(1)
        .filter_map(|op| match op {
            Op::FillCompound {
                contours, color, ..
            } => Some((*color, contours.clone())),
            _ => None,
        })
        .collect()
}

fn covered(sh: &Shape, p: [f32; 2]) -> bool {
    fills(sh).iter().any(|(_, c)| inside(c, p))
}

/// Covered spans along the horizontal line `y`, over every fill together.
fn spans_at(sh: &Shape, y: f32) -> Vec<(f32, f32)> {
    let mut all: Vec<(f32, f32)> = fills(sh).iter().flat_map(|(_, c)| spans_x(c, y)).collect();
    all.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut merged: Vec<(f32, f32)> = Vec::new();
    for s in all {
        match merged.last_mut() {
            Some(last) if s.0 <= last.1 + 0.01 => last.1 = last.1.max(s.1),
            _ => merged.push(s),
        }
    }
    merged
}

fn width_at(sh: &Shape, y: f32) -> f32 {
    spans_at(sh, y).iter().map(|s| s.1 - s.0).sum()
}

#[test]
fn a_barrel_is_wider_at_its_bulge_than_at_its_ends() {
    // One stamp: the silhouette narrows to its rounded ends. A flat band would not.
    let r = 9.0;
    let sh = rendered(vec![stamp(BARREL_KIND, CX, r)]);
    let mid = width_at(&sh, CY);
    let near_top = width_at(&sh, CY - 1.15 * r + 1.5);
    let near_bottom = width_at(&sh, CY + 1.15 * r - 1.5);
    assert!(
        mid > near_top * 1.08 && mid > near_bottom * 1.08,
        "barrel mid {mid:.1} against ends {near_top:.1} / {near_bottom:.1}"
    );
    // And it carries its hoops: strokes in the darkened wood, at least two of them.
    let base = crate::battle::ground::terrain_color(crate::sim::terrain::TerrainKind::Barrel);
    let hoop = tint(base, 0.55);
    let hoops = sh
        .ops
        .iter()
        .filter(|op| match op {
            Op::Stroke { color, .. } => {
                (color.r - hoop.r).abs() < 0.02
                    && (color.g - hoop.g).abs() < 0.02
                    && (color.b - hoop.b).abs() < 0.02
            }
            _ => false,
        })
        .count();
    assert!(hoops >= 2, "barrel drew {hoops} hoop strokes");
}

#[test]
fn barrels_in_a_long_run_read_as_separate_objects() {
    // Eight stamps at the sim's spacing, the length a drawn stroke actually makes: a row
    // that meets at the bulge reads as one tube, so every height must part. The stamp
    // radius is the scene's brush width (12), wider than the kind's own 9: the silhouette
    // must still size to the kind and part.
    let r = 9.0;
    let spacing = 2.0 * r;
    let run: Vec<SnapTerrain> = (0..8)
        .map(|i| stamp(BARREL_KIND, CX + i as f32 * spacing, 12.0))
        .collect();
    let sh = rendered(run);
    let top_spans = spans_at(&sh, CY - 1.15 * r + 1.5);
    assert_eq!(top_spans.len(), 8, "barrel ends merged into {top_spans:?}");
    let mid_spans = spans_at(&sh, CY);
    assert_eq!(
        mid_spans.len(),
        8,
        "barrel bulges merged into a tube: {mid_spans:?}"
    );
    // A background column stands between neighbours at mid-body, where the bulge is widest.
    for pair in 0..7 {
        let mid = CX + pair as f32 * spacing + spacing * 0.5;
        assert!(
            !covered(&sh, [mid, CY]),
            "no gap between barrels at x {mid:.1}"
        );
    }
}

#[test]
fn a_mine_disc_stands_clear_of_its_spike_tips() {
    let r = 9.45;
    let sh = rendered(vec![stamp(MINE_KIND, CX, r)]);
    // The furthest ink along +x is a spike tip, clear past the disc's own edge (CX + r).
    let f = fills(&sh);
    let tip_x = f
        .iter()
        .flat_map(|(_, c)| c.iter().flatten())
        .map(|p| p[0])
        .fold(0.0f32, f32::max);
    assert!(
        tip_x > CX + r * MINE_DISC * SPIKE_REACH - 0.5,
        "spike tip at {tip_x:.1}, disc edge at {:.1}",
        CX + r * MINE_DISC
    );
    assert!(
        tip_x - (CX + r * MINE_DISC) > 0.8,
        "no gap between disc edge and spike tip: {:.1}",
        tip_x - (CX + r * MINE_DISC)
    );
    // The plate and its light ride on the disc: both colours present on one stamp.
    let has = |c: rune::Color| {
        f.iter().any(|(col, _)| {
            (col.r - c.r).abs() < 0.02 && (col.g - c.g).abs() < 0.02 && (col.b - c.b).abs() < 0.02
        })
    };
    assert!(has(rgba(MINE_PLATE)), "mine lost its pressure plate");
    assert!(has(tint(MINE_LIGHT, 0.5)), "mine lost its light");
}

#[test]
fn mines_in_a_run_read_as_separate_discs_with_gaps() {
    // Stamp radius is the scene brush width (12); the disc sizes to the kind's own 9.45.
    let r = 9.45;
    let spacing = 2.0 * r;
    let run: Vec<SnapTerrain> = (0..8)
        .map(|i| stamp(MINE_KIND, CX + i as f32 * spacing, 12.0))
        .collect();
    let sh = rendered(run);
    // One plate per mine: eight discs, not one strip.
    let plates = fills(&sh)
        .iter()
        .filter(|(c, _)| {
            (c.r - MINE_PLATE.0).abs() < 0.02
                && (c.g - MINE_PLATE.1).abs() < 0.02
                && (c.b - MINE_PLATE.2).abs() < 0.02
        })
        .count();
    assert_eq!(plates, 8, "a mine run drew {plates} plates");
    // At the disc's own centre height a background column stands between neighbours:
    // discs and spike tips alike stop short of the midpoint.
    let top_y = CY - 0.5 * MINE_SIDE * r * MINE_DISC;
    for pair in 0..7 {
        let mid = CX + pair as f32 * spacing + spacing * 0.5;
        assert!(
            !covered(&sh, [mid, top_y]),
            "mine discs run together at x {mid:.1}"
        );
    }
}
